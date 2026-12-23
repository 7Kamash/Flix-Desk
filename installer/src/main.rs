//! One program: the installer, then its payload (a zip), then a trailer of
//! "GLASSBAR" and the payload's offset (u64, little-endian), as pack.js writes
//! it. A copy without the payload is "Uninstall GlassBar.exe". No admin
//! rights: GlassBar goes to %LOCALAPPDATA%\Programs\GlassBar.
#![windows_subsystem = "windows"]

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, WebviewUrl, WebviewWindowBuilder};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::{CreateEventW, OpenEventW, OpenMutexW, SetEvent, WaitForMultipleObjects, EVENT_MODIFY_STATE, SYNCHRONIZATION_SYNCHRONIZE};
use windows_sys::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs, SHGetKnownFolderPath};
use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;

const MAGIC: &[u8; 8] = b"GLASSBAR";
const NO_WINDOW: u32 = 0x0800_0000;
const PROGRAM: &str = "GlassBar.exe";
const UNINSTALLER: &str = "Uninstall GlassBar.exe";
const MANIFEST: &str = "files.txt";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const ENTRY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\GlassBar";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn local() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
}

/// The settings, and what GlassBar unpacks and keeps while it runs.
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

fn payload() -> Option<Payload> {
    let path = std::env::current_exe().ok()?;
    let mut file = File::open(&path).ok()?;
    let size = file.seek(SeekFrom::End(0)).ok()?;
    file.seek(SeekFrom::Start(size.checked_sub(16)?)).ok()?;
    let mut tail = [0u8; 16];
    file.read_exact(&mut tail).ok()?;
    let offset = u64::from_le_bytes(tail[8..].try_into().ok()?);
    (&tail[..8] == MAGIC && offset < size - 16).then(|| Payload { path, offset, len: size - 16 - offset })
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
            Ok(())
        }
    }
}

// ---- a GlassBar that is running

fn running() -> bool {
    unsafe {
        let mutex = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide("Local\\GlassBar").as_ptr());
        !mutex.is_null() && CloseHandle(mutex) != 0
    }
}

/// "Quit" leaves the look on, for a newer GlassBar; "Stop" gives Windows its
/// own look back first.
fn end(how: &str) -> Result<(), String> {
    let start = Instant::now();
    while running() {
        if start.elapsed() > Duration::from_secs(30) {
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
    let _ = Command::new("powershell").args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script]).creation_flags(NO_WINDOW).status();
}

/// Where the shortcuts are, or would be: on the desktop and in the start menu.
fn links() -> [PathBuf; 2] {
    [FOLDERID_Desktop, FOLDERID_Programs].map(|id| unsafe {
        let mut text = std::ptr::null_mut();
        let ok = SHGetKnownFolderPath(&id, 0, std::ptr::null_mut(), &mut text) == 0;
        let length = if ok { (0..).take_while(|i| *text.add(*i) != 0).count() } else { 0 };
        let path = if ok { String::from_utf16_lossy(std::slice::from_raw_parts(text, length)) } else { String::new() };
        CoTaskMemFree(text.cast());
        PathBuf::from(path).join("GlassBar.lnk")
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

fn installed_dir() -> Option<PathBuf> {
    get(ENTRY, "InstallLocation").map(PathBuf::from).filter(|d| d.join(PROGRAM).is_file())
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
    let [desktop, start] = links().map(|l| new || l.exists());
    let autostart = new || get(RUN, "GlassBar").is_some();
    match payload() {
        Some(p) => {
            let size = open(&p).map_or(0, |mut z| (0..z.len()).filter_map(|i| z.by_index_raw(i).ok().map(|f| f.size())).sum());
            let old = installed_dir();
            Info { mode: "install", version, installed: old.is_some(), dir: old.unwrap_or_else(|| local().join("Programs").join("GlassBar")).display().to_string(), size_mb: (size >> 20).max(1), lang, autostart, desktop, start }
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

/// "GlassBar.exe" and "new": "GlassBar.exe.new".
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

fn put_in(files: &[PathBuf]) -> bool {
    files.iter().all(|f| {
        let old = beside(f, "old");
        let _ = std::fs::remove_file(&old);
        (!f.exists() || rename(f, &old)) && rename(&beside(f, "new"), f)
    })
}

fn put_back(files: &[PathBuf]) {
    for f in files {
        let old = beside(f, "old");
        if old.exists() {
            let _ = std::fs::remove_file(f);
            rename(&old, f);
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

/// What GlassBar starts to bring itself up to date (src/update.rs). It ends
/// with the new version running, or with the old one as it was.
fn do_update(p: &Payload, dir: &Path) -> Result<(), String> {
    let program = dir.join(PROGRAM);
    if !program.is_file() || !dir.join(UNINSTALLER).is_file() {
        return Err("not here".into());
    }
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
    if put_in(&files) && starts(&program) {
        clear(&files, "old");
        let _ = put(ENTRY, "DisplayVersion", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    put_back(&files);
    clear(&files, "new");
    for name in PERSONAL {
        let copy = kept.join(name);
        if copy.is_file() {
            let _ = std::fs::copy(copy, data().join(name));
        }
    }
    // The old one says what happened, and doesn't offer this version by itself.
    let _ = std::fs::write(data().join("update.json"), serde_json::json!({ "told": env!("CARGO_PKG_VERSION"), "failed": env!("CARGO_PKG_VERSION") }).to_string());
    let _ = Command::new(&program).current_dir(dir).spawn();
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
    // The uninstaller: this program without its payload.
    let source = File::open(&p.path).map_err(|e| e.to_string())?;
    let mut out = File::create(dir.join(UNINSTALLER)).map_err(|e| e.to_string())?;
    std::io::copy(&mut source.take(p.offset), &mut out).map_err(|_| "disk")?;
    files.push(MANIFEST.into());
    std::fs::write(dir.join(MANIFEST), files.join("\n")).map_err(|e| e.to_string())?;

    // The first time: the language chosen here. Everything else has its default.
    let settings = data().join("settings.json");
    if !settings.exists() {
        std::fs::create_dir_all(data()).map_err(|e| e.to_string())?;
        std::fs::write(&settings, serde_json::json!({ "lang": if choice.lang == "en" { "en" } else { "ar" }, "seen": env!("CARGO_PKG_VERSION") }).to_string()).map_err(|e| e.to_string())?;
    }
    let program = dir.join(PROGRAM);
    autostart(choice.autostart.then_some(&program))?;
    for (link, on) in links().iter().zip([choice.desktop, choice.start]) {
        if on {
            shortcut(link, &program);
        } else {
            let _ = std::fs::remove_file(link);
        }
    }
    let text = |p: &Path| p.display().to_string();
    for (name, value) in [
        ("DisplayName", "GlassBar".into()),
        ("DisplayVersion", env!("CARGO_PKG_VERSION").into()),
        ("Publisher", "GlassBar".into()),
        ("InstallLocation", text(dir)),
        ("DisplayIcon", text(&program)),
        ("UninstallString", format!("\"{}\"", text(&dir.join(UNINSTALLER)))),
        ("QuietUninstallString", format!("\"{}\" --uninstall", text(&dir.join(UNINSTALLER)))),
    ] {
        put(ENTRY, name, &value)?;
    }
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

/// Removes what the installer and GlassBar put on the computer. The settings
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
    let _ = std::fs::remove_file(data().join("glassbar.log"));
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
    let _ = std::fs::remove_dir_all(local().join("local.glassbar"));
    autostart(None)?;
    for link in links() {
        let _ = std::fs::remove_file(link);
    }
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(ENTRY).as_ptr()) };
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
        let _ = std::fs::write(std::env::temp_dir().join("glassbar-setup-error.txt"), e);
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
                .title("GlassBar Setup")
                .inner_size(860.0 * zoom, 560.0 * zoom)
                .resizable(false)
                .maximizable(false)
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .center()
                // Nothing of the installer stays behind in the person's folders.
                .data_directory(std::env::temp_dir().join("glassbar-setup"))
                .build()?;
            window.set_zoom(zoom)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("GlassBar setup");
}
