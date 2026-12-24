//! One program: the installer, then its payload (a zip), then a trailer of
//! "FLIXDESK" and the payload's offset (u64, little-endian), as pack.js writes
//! it. A signature would come after all that. A copy without the payload is
//! "Uninstall Flix Desk.exe". No admin
//! rights: Flix Desk goes to %LOCALAPPDATA%\Programs\Flix Desk.
#![windows_subsystem = "windows"]

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, WebviewUrl, WebviewWindowBuilder};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::{CreateEventW, OpenEventW, OpenMutexW, SetEvent, WaitForMultipleObjects, EVENT_MODIFY_STATE, SYNCHRONIZATION_SYNCHRONIZE};
use windows_sys::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs, SHGetKnownFolderPath};
use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;

const MAGIC: &[u8; 8] = b"FLIXDESK";
const NO_WINDOW: u32 = 0x0800_0000;
const PROGRAM: &str = "FlixDesk.exe";
const UNINSTALLER: &str = "Uninstall Flix Desk.exe";
/// Until 1.3 it was called GlassBar: the program, its uninstaller and its
/// shortcuts. An update takes them away. What nobody sees, such as the folder
/// of the settings, still has that name, so nothing has to be moved.
const OLD: [&str; 3] = ["GlassBar.exe", "Uninstall GlassBar.exe", "GlassBar.lnk"];
const LINK: &str = "Flix Desk.lnk";
const MANIFEST: &str = "files.txt";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const ENTRY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\GlassBar";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn local() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
}

/// The settings, and what Flix Desk unpacks and keeps while it runs.
fn data() -> PathBuf {
    local().join("GlassBar")
}

fn here() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default()
}

// ---- the payload

struct Payload {
    path: PathBuf,
    offset: u64,
    len: u64,
}

fn part<const N: usize>(file: &mut File, at: u64) -> Option<[u8; N]> {
    let mut bytes = [0; N];
    file.seek(SeekFrom::Start(at)).ok()?;
    file.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

/// Where a program says that its signature is, and what it says: 0 without one.
/// The signature is the end of the file.
fn signature(file: &mut File) -> Option<(u64, u64)> {
    let header = u32::from_le_bytes(part(file, 0x3C)?) as u64;
    // "PE", and of 64 bits.
    let known = part(file, header)? == *b"PE\0\0" && part(file, header + 24)? == 0x20Bu16.to_le_bytes();
    let entry = header + 24 + 112 + 4 * 8;
    known.then_some(())?;
    Some((entry, u32::from_le_bytes(part(file, entry)?) as u64))
}

fn payload() -> Option<Payload> {
    payload_of(std::env::current_exe().ok()?)
}

fn payload_of(path: PathBuf) -> Option<Payload> {
    let mut file = File::open(&path).ok()?;
    let size = file.seek(SeekFrom::End(0)).ok()?;
    let end = signature(&mut file).map(|(_, at)| at).filter(|at| (1..size).contains(at)).unwrap_or(size);
    // Up to seven zeros are put before a signature.
    (0..8).find_map(|zeros| {
        let last = end.checked_sub(16 + zeros)?;
        let tail: [u8; 16] = part(&mut file, last)?;
        let offset = u64::from_le_bytes(tail[8..].try_into().ok()?);
        (&tail[..8] == MAGIC && offset < last).then(|| Payload { path: path.clone(), offset, len: last - offset })
    })
}

/// This program without its payload. It isn't signed then, and doesn't say so.
fn bare(p: &Payload, to: &Path) -> Result<(), String> {
    let mut source = File::open(&p.path).map_err(|e| e.to_string())?;
    let signed = signature(&mut source).filter(|(_, at)| *at > 0);
    source.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    let mut out = File::create(to).map_err(|e| e.to_string())?;
    std::io::copy(&mut source.take(p.offset), &mut out).map_err(|_| "disk")?;
    if let Some((entry, _)) = signed {
        out.seek(SeekFrom::Start(entry)).and_then(|_| out.write_all(&[0; 8])).map_err(|_| "disk")?;
    }
    Ok(())
}

fn open(p: &Payload) -> Result<zip::ZipArchive<std::io::Cursor<Vec<u8>>>, String> {
    let mut file = File::open(&p.path).map_err(|e| e.to_string())?;
    file.seek(SeekFrom::Start(p.offset)).map_err(|e| e.to_string())?;
    let mut bytes = Vec::with_capacity(p.len as usize);
    file.take(p.len).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())
}

// ---- the registry

fn put(key: &str, name: &str, value: &str) -> Result<(), String> {
    let text = wide(value);
    let code = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), REG_SZ, text.as_ptr().cast(), (text.len() * 2) as u32) };
    if code == ERROR_SUCCESS { Ok(()) } else { Err(format!("registry {code}")) }
}

fn put_number(key: &str, name: &str, value: u32) {
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), REG_DWORD, (&raw const value).cast(), 4) };
}

fn get(key: &str, name: &str) -> Option<String> {
    let mut text = [0u16; 1024];
    let mut size = size_of_val(&text) as u32;
    let code = unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), text.as_mut_ptr().cast(), &mut size) };
    (code == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&text[..(size as usize / 2).saturating_sub(1)]))
}

fn autostart(on: Option<&Path>) -> Result<(), String> {
    match on {
        Some(program) => put(RUN, "GlassBar", &format!("\"{}\" --tray", program.display())),
        None => {
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), wide("GlassBar").as_ptr()) };
            // The program makes it for itself, see src/early.rs.
            let _ = Command::new("schtasks").args(["/Delete", "/TN", "Flix Desk", "/F"]).creation_flags(NO_WINDOW).stdout(Stdio::null()).stderr(Stdio::null()).status();
            Ok(())
        }
    }
}

// ---- a Flix Desk that is running

fn running() -> bool {
    unsafe {
        let mutex = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide("Local\\GlassBar").as_ptr());
        !mutex.is_null() && CloseHandle(mutex) != 0
    }
}

/// "Quit" leaves the look on, for a newer Flix Desk; "Stop" gives Windows its
/// own look back first.
fn end(how: &str) -> Result<(), String> {
    let start = Instant::now();
    // Explorer may take half a minute to close, and restarts before the end.
    let patience = Duration::from_secs(90);
    while running() {
        if start.elapsed() > patience {
            return Err("running".into());
        }
        // Again after a while: it may have been starting just now.
        if start.elapsed().as_millis() / 100 % 80 == 0 {
            unsafe {
                let event = OpenEventW(EVENT_MODIFY_STATE, 0, wide(&format!("Local\\GlassBar.{how}")).as_ptr());
                if !event.is_null() {
                    SetEvent(event);
                    CloseHandle(event);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // Its file is free a moment later.
    std::thread::sleep(Duration::from_millis(400));
    Ok(())
}

/// Whatever happened to Explorer meanwhile, the person gets the taskbar back.
fn taskbar_back() {
    for _ in 0..40 {
        if taskbar() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default());
    let _ = Command::new(windows.join("explorer.exe")).current_dir(windows.join("System32")).spawn();
}

fn powershell(script: &str) {
    let _ = Command::new("powershell").args(["-NoProfile", "-Command", script]).creation_flags(NO_WINDOW).status();
}

/// Where the shortcuts are, or would be: on the desktop and in the start menu.
fn links(name: &str) -> [PathBuf; 2] {
    [FOLDERID_Desktop, FOLDERID_Programs].map(|id| unsafe {
        let mut text = std::ptr::null_mut();
        let ok = SHGetKnownFolderPath(&id, 0, std::ptr::null_mut(), &mut text) == 0;
        let length = if ok { (0..).take_while(|i| *text.add(*i) != 0).count() } else { 0 };
        let path = if ok { String::from_utf16_lossy(std::slice::from_raw_parts(text, length)) } else { String::new() };
        CoTaskMemFree(text.cast());
        PathBuf::from(path).join(name)
    })
}

fn shortcut(link: &Path, target: &Path) {
    let q = |p: &Path| p.display().to_string().replace('\'', "''");
    powershell(&format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{2}');$s.TargetPath='{0}';$s.WorkingDirectory='{1}';$s.IconLocation='{0},0';$s.Save()",
        q(target), q(target.parent().unwrap_or(target)), q(link)
    ));
}

// ---- the work

#[derive(Serialize)]
struct Info {
    mode: &'static str,
    version: String,
    dir: String,
    installed: bool,
    size_mb: u64,
    lang: String,
    /// What the switches start with. An update keeps what is there.
    autostart: bool,
    desktop: bool,
    start: bool,
}

/// The program in a folder, whichever name it has.
fn program_in(dir: &Path) -> Option<PathBuf> {
    [PROGRAM, OLD[0]].map(|name| dir.join(name)).into_iter().find(|p| p.is_file())
}

fn installed_dir() -> Option<PathBuf> {
    get(ENTRY, "InstallLocation").map(PathBuf::from).filter(|d| program_in(d).is_some())
}

fn linked(place: usize) -> bool {
    [LINK, OLD[2]].iter().any(|name| links(name)[place].exists())
}

/// The files of an older version that this one has no more.
fn leaving(dir: &Path, files: &[PathBuf]) -> Vec<PathBuf> {
    let list = std::fs::read_to_string(dir.join(MANIFEST)).unwrap_or_default();
    let safe = list.lines().filter(|l| !l.is_empty() && !l.contains("..") && !l.contains(':'));
    safe.chain([OLD[1]]).map(|name| dir.join(name.replace('/', "\\"))).filter(|f| f.is_file() && !files.contains(f)).collect()
}

/// What Windows shows of it in its list of programs.
fn enter(dir: &Path) -> Result<(), String> {
    let text = |p: &Path| p.display().to_string();
    for (name, value) in [
        ("DisplayName", "Flix Desk".into()),
        ("DisplayVersion", env!("CARGO_PKG_VERSION").into()),
        ("Publisher", "Flix".into()),
        ("InstallLocation", text(dir)),
        ("DisplayIcon", text(&dir.join(PROGRAM))),
        ("UninstallString", format!("\"{}\"", text(&dir.join(UNINSTALLER)))),
        ("QuietUninstallString", format!("\"{}\" --uninstall", text(&dir.join(UNINSTALLER)))),
    ] {
        put(ENTRY, name, &value)?;
    }
    Ok(())
}

/// The shortcuts and the start with Windows go to the program's new name, and
/// so do shortcuts that were pinned to the taskbar.
fn follow(dir: &Path) {
    let program = dir.join(PROGRAM);
    for (new, old) in links(LINK).iter().zip(links(OLD[2])) {
        if old.exists() {
            shortcut(new, &program);
            if new.exists() {
                let _ = std::fs::remove_file(old);
            }
        }
    }
    if get(RUN, "GlassBar").is_some() {
        let _ = autostart(Some(&program));
    }
    let pinned = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar");
    if pinned.is_dir() {
        let q = |p: &Path| p.display().to_string().replace('\'', "''");
        powershell(&format!(
            "$w=New-Object -ComObject WScript.Shell;Get-ChildItem -LiteralPath '{}' -Filter *.lnk|%{{$s=$w.CreateShortcut($_.FullName);if($s.TargetPath -eq '{}'){{$s.TargetPath='{2}';$s.IconLocation='{2},0';$s.Save()}}}}",
            q(&pinned), q(&dir.join(OLD[0])), q(&program)
        ));
    }
}

/// The language of the settings that are there, or none.
fn language() -> Option<String> {
    let text = std::fs::read_to_string(data().join("settings.json")).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?["lang"].as_str().map(str::to_owned)
}

#[tauri::command]
fn info() -> Info {
    let lang = language().unwrap_or_else(|| "ar".into());
    let version = env!("CARGO_PKG_VERSION").to_owned();
    let new = installed_dir().is_none();
    let [desktop, start] = [0, 1].map(|place| new || linked(place));
    let autostart = new || get(RUN, "GlassBar").is_some();
    match payload() {
        Some(p) => {
            let size = open(&p).map_or(0, |mut z| (0..z.len()).filter_map(|i| z.by_index_raw(i).ok().map(|f| f.size())).sum());
            let old = installed_dir();
            Info { mode: "install", version, installed: old.is_some(), dir: old.unwrap_or_else(|| local().join("Programs").join("Flix Desk")).display().to_string(), size_mb: (size >> 20).max(1), lang, autostart, desktop, start }
        }
        None => Info { mode: "uninstall", version, installed: true, dir: here().display().to_string(), size_mb: 0, lang, autostart, desktop, start },
    }
}

#[derive(Deserialize)]
struct Choice {
    dir: String,
    desktop: bool,
    start: bool,
    autostart: bool,
    lang: String,
}

/// The settings, the favorites and the khatma.
const PERSONAL: [&str; 2] = ["settings.json", "desk.json"];

/// Copies them, so that whatever a new version does with them can be undone.
/// The five newest copies stay, each named after the version it was for.
fn keep_personal() -> Result<PathBuf, String> {
    let folder = data().join("backup");
    let version = get(ENTRY, "DisplayVersion").filter(|v| v.bytes().all(|b| b.is_ascii_digit() || b == b'.')).unwrap_or_else(|| "0".into());
    let to = folder.join(&version);
    std::fs::create_dir_all(&to).map_err(|_| "backup")?;
    for name in PERSONAL {
        let from = data().join(name);
        if from.is_file() {
            std::fs::copy(&from, to.join(name)).map_err(|_| "backup")?;
        }
    }
    let mut all: Vec<_> = std::fs::read_dir(&folder).into_iter().flatten().flatten()
        .filter_map(|f| Some((std::fs::metadata(f.path().join(PERSONAL[0])).ok()?.modified().ok()?, f.path()))).filter(|(_, p)| *p != to).collect();
    all.sort();
    for (_, old) in all.iter().rev().skip(4) {
        PERSONAL.iter().for_each(|name| drop(std::fs::remove_file(old.join(name))));
        let _ = std::fs::remove_dir(old);
    }
    Ok(to)
}

/// "FlixDesk.exe" and "new": "FlixDesk.exe.new".
fn beside(file: &Path, end: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(".");
    name.push(end);
    PathBuf::from(name)
}

/// The files of an update, all of them beside the ones that are in use.
fn lay_out(p: &Payload, dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut zip = open(p)?;
    let mut files = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let Some(name) = entry.enclosed_name().filter(|_| entry.is_file()) else { continue };
        let target = dir.join(&name);
        std::fs::create_dir_all(target.parent().unwrap_or(dir)).map_err(|_| "folder")?;
        let mut out = File::create(beside(&target, "new")).map_err(|_| "folder")?;
        // The unpacking also compares the checksums.
        std::io::copy(&mut entry, &mut out).and_then(|_| out.sync_all()).map_err(|_| "disk")?;
        files.push(target);
    }
    let uninstaller = dir.join(UNINSTALLER);
    let mut out = File::create(beside(&uninstaller, "new")).map_err(|_| "folder")?;
    std::io::copy(&mut File::open(&p.path).map_err(|e| e.to_string())?.take(p.offset), &mut out).map_err(|_| "disk")?;
    files.push(uninstaller);
    let names: Vec<String> = files.iter().filter_map(|f| Some(f.strip_prefix(dir).ok()?.to_string_lossy().replace('\\', "/"))).filter(|n| n != UNINSTALLER).collect();
    let manifest = dir.join(MANIFEST);
    std::fs::write(beside(&manifest, "new"), names.iter().map(String::as_str).chain([MANIFEST]).collect::<Vec<_>>().join("\n")).map_err(|_| "disk")?;
    files.push(manifest);
    Ok(files)
}

/// Renames, for as long as someone, a virus scanner for instance, still has it.
fn rename(from: &Path, to: &Path) -> bool {
    (0..50).any(|_| std::fs::rename(from, to).is_ok() || { std::thread::sleep(Duration::from_millis(100)); false })
}

/// Every file there was becomes "old", also one that has no new one.
fn put_in(files: &[PathBuf], leaving: &[PathBuf]) -> bool {
    files.iter().chain(leaving).all(|f| {
        let (new, old) = (beside(f, "new"), beside(f, "old"));
        let _ = std::fs::remove_file(&old);
        (!f.exists() || rename(f, &old)) && (leaving.contains(f) || rename(&new, f))
    })
}

/// `fresh` are those that weren't there before.
fn put_back(files: &[PathBuf], fresh: &[PathBuf]) {
    for f in files {
        let old = beside(f, "old");
        if old.exists() {
            let _ = std::fs::remove_file(f);
            rename(&old, f);
        } else if fresh.contains(f) {
            let _ = std::fs::remove_file(f);
        }
    }
}

fn clear(files: &[PathBuf], end: &str) {
    files.iter().for_each(|f| drop(std::fs::remove_file(beside(f, end))));
}

/// Starts the new program and waits until it says that it runs.
fn starts(program: &Path) -> bool {
    unsafe {
        let ready = CreateEventW(std::ptr::null(), 1, 0, wide("Local\\GlassBar.Ready").as_ptr());
        let child = Command::new(program).arg("--updated").current_dir(program.parent().unwrap_or(program)).spawn();
        let Ok(mut child) = child else {
            CloseHandle(ready);
            return false;
        };
        let both = [ready, child.as_raw_handle() as HANDLE];
        let good = WaitForMultipleObjects(2, both.as_ptr(), 0, 60_000) == WAIT_OBJECT_0;
        if !good {
            let _ = child.kill();
            let _ = child.wait();
        }
        CloseHandle(ready);
        good
    }
}

/// What Flix Desk starts to bring itself up to date (src/update.rs). It ends
/// with the new version running, or with the old one as it was.
fn do_update(p: &Payload, dir: &Path) -> Result<(), String> {
    let before = program_in(dir).filter(|_| [UNINSTALLER, OLD[1]].iter().any(|name| dir.join(name).is_file())).ok_or("not here")?;
    let kept = keep_personal()?;
    // All of this while the old version still runs: without room on the
    // disk, for instance, nothing has happened yet.
    let files = lay_out(p, dir).inspect_err(|_| {
        for f in [PROGRAM, UNINSTALLER, MANIFEST] {
            let _ = std::fs::remove_file(beside(&dir.join(f), "new"));
        }
    })?;
    if let Err(e) = end("Quit") {
        clear(&files, "new");
        return Err(e);
    }
    taskbar_back();
    let gone = leaving(dir, &files);
    let fresh: Vec<PathBuf> = files.iter().filter(|f| !f.exists()).cloned().collect();
    let all = [&files[..], &gone].concat();
    if put_in(&files, &gone) && starts(&dir.join(PROGRAM)) {
        clear(&all, "old");
        let _ = enter(dir);
        follow(dir);
        return Ok(());
    }
    put_back(&all, &fresh);
    clear(&files, "new");
    for name in PERSONAL {
        let copy = kept.join(name);
        if copy.is_file() {
            let _ = std::fs::copy(copy, data().join(name));
        }
    }
    // The old one says what happened, and doesn't offer this version by itself.
    let _ = std::fs::write(data().join("update.json"), serde_json::json!({ "told": env!("CARGO_PKG_VERSION"), "failed": env!("CARGO_PKG_VERSION") }).to_string());
    let _ = Command::new(&before).current_dir(dir).spawn();
    Err("taken back".into())
}

fn do_install(say: &dyn Fn(u64, u64, &str), p: &Payload, choice: &Choice) -> Result<(), String> {
    let dir = Path::new(&choice.dir);
    std::fs::create_dir_all(dir).map_err(|_| "folder")?;
    end("Quit")?;
    taskbar_back();
    if data().join(PERSONAL[0]).is_file() {
        keep_personal()?;
    }
    let mut zip = open(p)?;
    let total: u64 = (0..zip.len()).filter_map(|i| zip.by_index_raw(i).ok().map(|f| f.size())).sum();
    let (mut done, mut files, mut buffer) = (0, Vec::new(), vec![0u8; 1 << 18]);
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let Some(name) = entry.enclosed_name().filter(|_| entry.is_file()) else { continue };
        let (target, shown) = (dir.join(&name), name.to_string_lossy().replace('\\', "/"));
        std::fs::create_dir_all(target.parent().unwrap_or(dir)).map_err(|_| "folder")?;
        // Whole, or not at all.
        let part = target.with_extension("part");
        let mut out = File::create(&part).map_err(|_| "folder")?;
        loop {
            let n = entry.read(&mut buffer).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            out.write_all(&buffer[..n]).map_err(|_| "disk")?;
            done += n as u64;
            say(done, total, &shown);
        }
        drop(out);
        std::fs::rename(&part, &target).map_err(|e| format!("{shown}: {e}"))?;
        files.push(shown);
    }
    let own: Vec<PathBuf> = files.iter().map(|name| dir.join(name.replace('/', "\\"))).chain([dir.join(MANIFEST)]).collect();
    for old in leaving(dir, &own) {
        let _ = std::fs::remove_file(old);
    }
    // The uninstaller: this program without its payload.
    bare(p, &dir.join(UNINSTALLER))?;
    files.push(MANIFEST.into());
    std::fs::write(dir.join(MANIFEST), files.join("\n")).map_err(|e| e.to_string())?;

    // The first time: the language chosen here, and a mark that gives the look
    // of a new installation (src/settings.rs).
    let settings = data().join("settings.json");
    if !settings.exists() {
        std::fs::create_dir_all(data()).map_err(|e| e.to_string())?;
        std::fs::write(&settings, serde_json::json!({ "lang": if choice.lang == "en" { "en" } else { "ar" }, "seen": env!("CARGO_PKG_VERSION"), "first": true }).to_string()).map_err(|e| e.to_string())?;
    }
    let program = dir.join(PROGRAM);
    follow(dir);
    autostart(choice.autostart.then_some(&program))?;
    for (link, on) in links(LINK).iter().zip([choice.desktop, choice.start]) {
        if on {
            shortcut(link, &program);
        } else {
            let _ = std::fs::remove_file(link);
        }
    }
    enter(dir)?;
    put_number(ENTRY, "NoModify", 1);
    put_number(ENTRY, "NoRepair", 1);
    put_number(ENTRY, "EstimatedSize", (total >> 10) as u32);
    say(total, total, "");
    Ok(())
}

#[tauri::command]
fn install(app: AppHandle, choice: Choice) {
    std::thread::spawn(move || {
        let last = std::cell::Cell::new(Instant::now() - Duration::from_secs(1));
        let say = |done: u64, total: u64, file: &str| {
            if done == total || last.get().elapsed().as_millis() > 40 {
                last.set(Instant::now());
                let _ = app.emit("progress", serde_json::json!({ "done": done, "total": total, "file": file }));
            }
        };
        let result = payload().ok_or_else(|| "no payload".to_string()).and_then(|p| do_install(&say, &p, &choice));
        let _ = match result {
            Ok(()) => app.emit("finished", ()),
            Err(e) => app.emit("failed", e),
        };
    });
}

fn taskbar() -> bool {
    unsafe { !FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null()).is_null() }
}

/// Explorer lets go of the module in it only when it ends. Windows starts it
/// again by itself; if it doesn't, this does.
fn restart_explorer() {
    let _ = Command::new("taskkill").args(["/F", "/IM", "explorer.exe"]).creation_flags(NO_WINDOW).status();
    taskbar_back();
}

/// Removes what the installer and Flix Desk put on the computer. The settings
/// stay unless they are to go too.
fn do_uninstall(settings: bool) -> Result<(), String> {
    let dir = here();
    let list = std::fs::read_to_string(dir.join(MANIFEST)).map_err(|_| "not here")?;
    end("Stop")?;
    taskbar_back();
    let engine = data().join("engine");
    let gone = || !engine.exists() || std::fs::remove_dir_all(&engine).is_ok();
    if !gone() {
        // Its modules are still in Windows, because it was ended by force: it
        // takes them out itself.
        if Command::new(dir.join(PROGRAM)).arg("--tray").spawn().is_ok() {
            std::thread::sleep(Duration::from_secs(4));
            end("Stop")?;
        }
        if !gone() {
            restart_explorer();
            std::thread::sleep(Duration::from_secs(1));
            gone();
        }
    }
    for file in list.lines().filter(|l| !l.is_empty() && !l.contains("..") && !l.contains(':')) {
        let _ = std::fs::remove_file(dir.join(file));
    }
    let _ = std::fs::remove_dir(dir.join("licenses"));
    let _ = std::fs::remove_file(data().join("glassbar.log"));
    let _ = std::fs::remove_file(data().join("icon.png"));
    let _ = std::fs::remove_dir_all(data().join("update"));
    if settings {
        for folder in ["audio", "backup", "icue"] {
            let _ = std::fs::remove_dir_all(data().join(folder));
        }
        for file in ["settings.json", "desk.json", "settings.good.json", "desk.good.json", "settings.broken.json", "desk.broken.json", "update.json"] {
            let _ = std::fs::remove_file(data().join(file));
        }
    }
    let _ = std::fs::remove_dir(data());
    // What its windows' browser engine kept: nothing of the person's.
    // It lets go of its files a moment after the program.
    let kept = local().join("local.glassbar");
    for _ in 0..50 {
        if !kept.exists() || std::fs::remove_dir_all(&kept).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    autostart(None)?;
    for link in [LINK, OLD[2]].map(links).concat() {
        let _ = std::fs::remove_file(link);
    }
    for key in [ENTRY, r"Software\Classes\AppUserModelId\FlixDesk"] {
        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(key).as_ptr()) };
    }
    Ok(())
}

/// This program can't delete itself: a command does, once it has closed. The
/// folder goes too, if nothing else is in it.
fn vanish() {
    let dir = here();
    let _ = Command::new("cmd")
        .raw_arg(format!("/c ping 127.0.0.1 -n 3 >nul & del /f /q \"{}\" & rmdir \"{}\"", dir.join(UNINSTALLER).display(), dir.display()))
        .current_dir(std::env::temp_dir())
        .creation_flags(NO_WINDOW)
        .spawn();
}

#[tauri::command]
fn uninstall(app: AppHandle, settings: bool) {
    std::thread::spawn(move || {
        let _ = match do_uninstall(settings) {
            Ok(()) => app.emit("removed", ()),
            Err(e) => app.emit("failed", e),
        };
    });
}

#[tauri::command]
fn launch(app: AppHandle, dir: String) -> Result<(), String> {
    Command::new(Path::new(&dir).join(PROGRAM)).current_dir(&dir).spawn().map_err(|e| e.to_string())?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
fn leave(app: AppHandle, removed: bool) {
    if removed {
        vanish();
    }
    app.exit(0);
}

/// Without a window: `--install [folder] [--shortcuts] [--autostart]`,
/// `--update <folder>` and `--uninstall [--settings]`. It ends with 0 when all went well.
fn silent() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| args.iter().any(|a| a == name);
    let result = match args.first()?.as_str() {
        "--install" => {
            let was = info();
            let dir = args.get(1).filter(|a| !a.starts_with("--")).cloned().unwrap_or(was.dir);
            let choice = Choice {
                dir,
                desktop: has("--shortcuts") || was.installed && was.desktop,
                start: has("--shortcuts") || was.installed && was.start,
                autostart: has("--autostart") || was.installed && was.autostart,
                lang: "ar".into(),
            };
            payload().ok_or_else(|| "no payload".to_string()).and_then(|p| do_install(&|_, _, _| {}, &p, &choice))
        }
        "--update" => payload().ok_or_else(|| "no payload".to_string()).and_then(|p| do_update(&p, Path::new(args.get(1).map_or("", String::as_str)))),
        "--uninstall" => do_uninstall(has("--settings")).map(|()| vanish()),
        _ => return None,
    };
    if let Err(e) = &result {
        let _ = std::fs::write(std::env::temp_dir().join("flix-desk-setup-error.txt"), e);
    }
    Some(i32::from(result.is_err()))
}

fn main() {
    if let Some(code) = silent() {
        std::process::exit(code);
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![info, install, uninstall, launch, leave])
        .setup(|app| {
            // On a small screen everything in the window gets smaller with it.
            let zoom = app.primary_monitor()?.map_or(1.0, |m| {
                let (w, h) = (m.work_area().size.width as f64 / m.scale_factor(), m.work_area().size.height as f64 / m.scale_factor());
                (w * 0.7 / 860.0).min(h * 0.7 / 560.0).clamp(0.75, 1.0)
            });
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Flix Desk Setup")
                .inner_size(860.0 * zoom, 560.0 * zoom)
                .resizable(false)
                .maximizable(false)
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .center()
                // Nothing of the installer stays behind in the person's folders.
                .data_directory(std::env::temp_dir().join("flix-desk-setup"))
                .build()?;
            window.set_zoom(zoom)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Flix Desk setup");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder as GlassBar 1.3 left it, with this version's files beside.
    fn folder(name: &str) -> (PathBuf, Vec<PathBuf>) {
        let dir = std::env::temp_dir().join("flix-desk-test-setup").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("licenses")).unwrap();
        for file in [OLD[0], OLD[1], "licenses/README.txt", "licenses/Gone.txt", "mine.txt"] {
            std::fs::write(dir.join(file), "old").unwrap();
        }
        std::fs::write(dir.join(MANIFEST), "GlassBar.exe\nlicenses/README.txt\nlicenses/Gone.txt\n../mine.txt\nfiles.txt").unwrap();
        let files: Vec<PathBuf> = [PROGRAM, r"licenses\README.txt", UNINSTALLER, MANIFEST].iter().map(|f| dir.join(f)).collect();
        for file in &files {
            std::fs::write(beside(file, "new"), "new").unwrap();
        }
        (dir, files)
    }

    fn all(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = [dir.to_owned(), dir.join("licenses")].iter().flat_map(|d| std::fs::read_dir(d).unwrap().flatten())
            .filter(|f| f.path().is_file()).map(|f| format!("{}={}", f.file_name().to_string_lossy(), std::fs::read_to_string(f.path()).unwrap().lines().next().unwrap())).collect();
        names.sort();
        names
    }

    /// A setup as pack.js makes it, and the same one with a signature, as Windows
    /// has them: zeros up to a multiple of eight, the signature, and where it is.
    #[test]
    fn a_signed_setup_still_finds_its_files() {
        let dir = std::env::temp_dir().join("flix-desk-test-setup").join("signed");
        std::fs::create_dir_all(&dir).unwrap();
        for more in 0..8 {
            let mut own = vec![0u8; 1024];
            own[0x3C] = 0x80;
            own[0x80..0x84].copy_from_slice(b"PE\0\0");
            own[0x98..0x9A].copy_from_slice(&0x20Bu16.to_le_bytes());
            let zip = vec![7u8; 300 + more];
            let plain = [&own[..], &zip, MAGIC, &1024u64.to_le_bytes()].concat();
            let mut signed = plain.clone();
            signed.resize(plain.len().next_multiple_of(8), 0);
            let at = signed.len() as u32;
            signed[0x80 + 168..0x80 + 172].copy_from_slice(&at.to_le_bytes());
            signed[0x80 + 172..0x80 + 176].copy_from_slice(&520u32.to_le_bytes());
            signed.extend([9u8; 520]);
            for (name, bytes) in [("plain.exe", &plain), ("signed.exe", &signed)] {
                let path = dir.join(name);
                std::fs::write(&path, bytes).unwrap();
                let p = payload_of(path).unwrap();
                assert_eq!((p.offset, p.len), (1024, zip.len() as u64), "{name}, {more}");
                bare(&p, &dir.join("bare.exe")).unwrap();
                assert!(std::fs::read(dir.join("bare.exe")).unwrap() == own, "{name}, {more}");
            }
            // Without a payload it is the uninstaller.
            assert!(payload_of(dir.join("bare.exe")).is_none());
        }
    }

    /// The same with a real one. GB_SETUP is a setup, signed or not.
    #[test]
    #[ignore]
    fn the_files_in_a_setup() {
        let p = payload_of(std::env::var("GB_SETUP").unwrap().into()).unwrap();
        let names: Vec<String> = open(&p).unwrap().file_names().map(str::to_owned).collect();
        println!("{names:?} from {} on, {} bytes", p.offset, p.len);
        assert!(names.contains(&PROGRAM.to_string()));
    }

    #[test]
    fn a_shortcut_is_made() {
        let link = std::env::temp_dir().join("flix-desk-test-setup").join("It's a test.lnk");
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        let _ = std::fs::remove_file(&link);
        shortcut(&link, &std::env::current_exe().unwrap());
        assert!(std::fs::metadata(&link).unwrap().len() > 100);
    }

    #[test]
    fn the_old_name_goes_when_the_new_program_runs() {
        let (dir, files) = folder("goes");
        assert!(program_in(&dir).unwrap().ends_with(OLD[0]));
        let gone = leaving(&dir, &files);
        assert_eq!(gone, [OLD[0], r"licenses\Gone.txt", OLD[1]].map(|f| dir.join(f)));
        assert!(put_in(&files, &gone));
        clear(&[&files[..], &gone].concat(), "old");
        assert_eq!(all(&dir), ["FlixDesk.exe=new", "README.txt=new", "Uninstall Flix Desk.exe=new", "files.txt=new", "mine.txt=old"]);
        assert!(program_in(&dir).unwrap().ends_with(PROGRAM));
    }

    #[test]
    fn everything_is_back_when_it_does_not() {
        // It didn't start, or a file couldn't even be put in.
        for broken in [false, true] {
            let (dir, files) = folder(if broken { "half" } else { "back" });
            let before: Vec<String> = all(&dir).into_iter().filter(|n| !n.contains(".new")).collect();
            let gone = leaving(&dir, &files);
            let fresh: Vec<PathBuf> = files.iter().filter(|f| !f.exists()).cloned().collect();
            if broken {
                std::fs::remove_file(beside(&files[2], "new")).unwrap();
            }
            assert_eq!(put_in(&files, &gone), !broken);
            put_back(&[&files[..], &gone].concat(), &fresh);
            clear(&files, "new");
            assert_eq!(all(&dir), before);
        }
    }
}
