//! What can be dropped on the dock: files, folders, shortcuts, apps from the
//! Start menu, and links from a browser.
use super::icons;
use super::window;
use crate::settings::DockItem;
use std::cell::RefCell;
use windows::core::{implement, Interface, Ref, Result, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::POINTL;
use windows::Win32::System::Com::{
    CoCreateInstance, CoTaskMemFree, IDataObject, IPersistFile, CLSCTX_INPROC_SERVER, DVASPECT_CONTENT, FORMATETC, STGM_READ, TYMED_HGLOBAL,
};
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{IDropTarget, IDropTarget_Impl, RegisterDragDrop, ReleaseStgMedium, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_MOVE, DROPEFFECT_NONE};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::*;

/// The Alt key, in the state of the keys that comes with a drag.
const ALT: u32 = 0x20;

/// What someone holds over the dock.
#[derive(Clone, Default)]
pub struct Load {
    pub items: Vec<DockItem>,
    pub files: Vec<String>,
    /// Only documents: a program can open them.
    pub documents: bool,
    /// A single picture, or a file with icons.
    pub picture: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Effect {
    None,
    Add,
    /// The files go to the Recycle Bin.
    Move,
    /// A program opens them, or they become an icon.
    Copy,
}

#[implement(IDropTarget)]
struct Target {
    window: isize,
    load: RefCell<Option<Load>>,
}

pub fn register(window: windows_sys::Win32::Foundation::HWND) {
    let target: IDropTarget = Target { window: window as isize, load: RefCell::new(None) }.into();
    let _ = unsafe { RegisterDragDrop(windows::Win32::Foundation::HWND(window), &target) };
}

impl Target {
    fn over(&self, keys: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) {
        let load = self.load.borrow();
        let wish = load.as_ref().map_or(Effect::None, |load| window::drag_over(self.window, load, (at.x, at.y), keys.0 & ALT != 0));
        tell(effect, wish);
    }
}

/// Only what the other side allows makes a drop happen.
fn tell(effect: *mut DROPEFFECT, wish: Effect) {
    let allowed = unsafe { *effect };
    let order = match wish {
        Effect::None => [DROPEFFECT_NONE; 3],
        Effect::Add => [DROPEFFECT_LINK, DROPEFFECT_COPY, DROPEFFECT_MOVE],
        Effect::Move => [DROPEFFECT_MOVE, DROPEFFECT_COPY, DROPEFFECT_LINK],
        Effect::Copy => [DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_MOVE],
    };
    unsafe { *effect = order.into_iter().find(|e| e.0 & allowed.0 != 0).unwrap_or(DROPEFFECT_NONE) };
}

impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(&self, data: Ref<IDataObject>, keys: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        *self.load.borrow_mut() = data.as_ref().and_then(read);
        self.over(keys, at, effect);
        Ok(())
    }

    fn DragOver(&self, keys: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.over(keys, at, effect);
        Ok(())
    }

    fn DragLeave(&self) -> Result<()> {
        *self.load.borrow_mut() = None;
        window::drag_out(self.window);
        Ok(())
    }

    fn Drop(&self, _: Ref<IDataObject>, keys: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.over(keys, at, effect);
        let load = self.load.borrow_mut().take();
        if let Some(load) = load {
            window::dropped(self.window, load, (at.x, at.y), keys.0 & ALT != 0);
        }
        // The other side must not delete a file that "moved" here: Windows
        // itself takes it to the Recycle Bin.
        if unsafe { *effect } == DROPEFFECT_MOVE {
            unsafe { *effect = DROPEFFECT_NONE };
        }
        Ok(())
    }
}

fn text(p: PWSTR) -> String {
    let text = unsafe { p.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(p.0 as _)) };
    text
}

fn read(data: &IDataObject) -> Option<Load> {
    let mut load = Load::default();
    unsafe {
        if let Ok(list) = SHCreateShellItemArrayFromDataObject::<_, IShellItemArray>(data) {
            for i in 0..list.GetCount().unwrap_or(0).min(40) {
                let Ok(item) = list.GetItemAt(i) else { continue };
                let name = item.GetDisplayName(SIGDN_NORMALDISPLAY).map(text).unwrap_or_default();
                match item.GetDisplayName(SIGDN_FILESYSPATH).map(text) {
                    Ok(path) => {
                        load.items.push(from_file(&path, &name));
                        load.files.push(path);
                    }
                    Err(_) => load.items.push(DockItem { name, path: item.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING).map(text).map(shell_name).unwrap_or_default(), ..Default::default() }),
                }
            }
        }
    }
    if load.items.is_empty() {
        load.items.extend(link(data));
    }
    load.items.retain(|i| !i.path.is_empty());
    let end = |f: &str| f.rsplit(['.', '\\']).next().unwrap_or("").to_lowercase();
    load.documents = !load.files.is_empty()
        && load.files.len() == load.items.len()
        && load.files.iter().all(|f| !["exe", "lnk", "url", "bat", "cmd"].contains(&end(f).as_str()) && !std::path::Path::new(f).is_dir());
    if let [file] = &load.files[..] {
        load.picture = ["png", "ico", "jpg", "jpeg", "bmp", "exe", "dll"].contains(&end(file).as_str()).then(|| file.clone());
    }
    (!load.items.is_empty()).then_some(load)
}

/// Names of things that aren't files start with two colons.
fn shell_name(path: String) -> String {
    if path.starts_with("::") { format!("shell:{path}") } else { path }
}

pub fn from_file(path: &str, name: &str) -> DockItem {
    let lower = path.to_lowercase();
    let stem = |end: &str| if name.to_lowercase().ends_with(end) { name[..name.len() - end.len()].to_owned() } else { name.to_owned() };
    let plain = |name: String| DockItem { name, path: path.into(), ..Default::default() };
    if lower.ends_with(".lnk") {
        let name = stem(".lnk");
        return follow(path).map(|item| DockItem { name: name.clone(), ..item }).unwrap_or_else(|| plain(name));
    }
    if lower.ends_with(".url") {
        let text = std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        let value = |key: &str| text.lines().find_map(|l| l.trim().strip_prefix(key)?.trim_start().strip_prefix('=')).map(|v| v.trim().to_owned());
        if let Some(url) = value("URL") {
            let icon = value("IconFile").filter(|i| !i.is_empty()).map(|file| match value("IconIndex").as_deref() {
                None | Some("0" | "") => file.clone(),
                Some(n) => format!("{file},{n}"),
            });
            return DockItem { name: stem(".url"), path: url, icon: icon.unwrap_or_default(), ..Default::default() };
        }
    }
    plain(if lower.ends_with(".exe") { stem(".exe") } else { name.to_owned() })
}

/// Where a shortcut leads.
fn follow(path: &str) -> Option<DockItem> {
    let word = |buffer: &[u16]| String::from_utf16_lossy(&buffer[..buffer.iter().position(|c| *c == 0).unwrap_or(0)]);
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        link.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(path), STGM_READ).ok()?;
        let mut item = DockItem::default();
        let mut buffer = [0u16; 2048];
        if link.GetPath(&mut buffer, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32).is_ok() {
            item.path = word(&buffer);
        }
        if item.path.is_empty() {
            let list = link.GetIDList().ok()?;
            let target: IShellItem = SHCreateItemFromIDList(list).ok()?;
            CoTaskMemFree(Some(list as _));
            item.path = shell_name(target.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING).map(text).ok()?);
        }
        buffer = [0; 2048];
        if link.GetArguments(&mut buffer).is_ok() {
            item.args = word(&buffer);
        }
        buffer = [0; 2048];
        if link.GetWorkingDirectory(&mut buffer).is_ok() {
            let dir = word(&buffer);
            let own = item.path.rsplit_once('\\').map_or("", |p| p.0);
            if !dir.trim_end_matches('\\').eq_ignore_ascii_case(own) {
                item.dir = dir;
            }
        }
        buffer = [0; 2048];
        let mut index = 0;
        if link.GetIconLocation(&mut buffer, &mut index).is_ok() {
            let file = word(&buffer);
            if !file.is_empty() && !(index == 0 && icons::expand(&file).eq_ignore_ascii_case(&icons::expand(&item.path))) {
                item.icon = if index == 0 { file } else { format!("{file},{index}") };
            }
        }
        (!item.path.is_empty()).then_some(item)
    }
}

fn bytes(data: &IDataObject, format: PCWSTR) -> Option<Vec<u8>> {
    unsafe {
        let ask = FORMATETC { cfFormat: RegisterClipboardFormatW(format) as u16, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
        let mut medium = data.GetData(&ask).ok()?;
        let memory = medium.u.hGlobal;
        let start = GlobalLock(memory).cast::<u8>();
        let out = (!start.is_null()).then(|| std::slice::from_raw_parts(start, GlobalSize(memory)).to_vec());
        let _ = GlobalUnlock(memory);
        ReleaseStgMedium(&mut medium);
        out
    }
}

/// A link from a browser, with the name the browser gives it.
fn link(data: &IDataObject) -> Option<DockItem> {
    let word = |bytes: &[u8]| -> String { String::from_utf16_lossy(&bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect::<Vec<_>>()) };
    let url = word(&bytes(data, windows::core::w!("UniformResourceLocatorW"))?);
    icons::scheme(&url)?;
    // In the list of files that would come of it, the first one's name.
    let name = bytes(data, windows::core::w!("FileGroupDescriptorW")).and_then(|b| Some(word(b.get(76..)?))).unwrap_or_default();
    let name = name.trim_end_matches(".url").trim().to_owned();
    let host = url.split('/').nth(2).unwrap_or(&url).to_owned();
    Some(DockItem { name: if name.is_empty() { host } else { name }, path: url, ..Default::default() })
}
