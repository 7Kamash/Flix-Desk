//! Keeps each Windows process that draws a part of the desktop fitted with the
//! module that styles it, for as long as that part is switched on.
use crate::process::{exports, image_path, pids, wide, Process};
use crate::settings::{Settings, GLASS};
use crate::symbols;
use std::collections::HashMap;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::RestartManager::*;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId};

const TICK: Duration = Duration::from_millis(120);
/// The offsets for the builds of Windows known when Flix Desk was made, so that
/// nothing has to be downloaded on those.
const KNOWN: [(&str, &str); 4] = [
    ("4C925DE550AA42E6A4A9111D084EAE511", include_str!("../native/symbols/4C925DE550AA42E6A4A9111D084EAE511.txt")),
    ("786A3A161D8FA48D74B7D7EE48508A9D1", include_str!("../native/symbols/786A3A161D8FA48D74B7D7EE48508A9D1.txt")),
    ("ADBB1022E7494C0A9A302251BCF8FD3D1", include_str!("../native/symbols/ADBB1022E7494C0A9A302251BCF8FD3D1.txt")),
    ("F006349087044EE4AF8D328EDFB47BC51", include_str!("../native/symbols/F006349087044EE4AF8D328EDFB47BC51.txt")),
];
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// How long ago the mouse or the keyboard was last used, in ms.
fn since_input() -> u32 {
    let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe { if GetLastInputInfo(&mut last) == 0 { 0 } else { GetTickCount().wrapping_sub(last.dwTime) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Part {
    Taskbar,
    Start,
    Notify,
    SettingsApp,
    Explorer,
    Toolbar,
    Logo,
    /// The glass look of folder windows, in place of Explorer and Toolbar.
    Folders,
    Volume,
}

struct Module {
    part: Part,
    /// The DLL's file name.
    file: &'static str,
    bytes: &'static [u8],
    /// The name of its settings file, which is also the mod's own name.
    id: &'static str,
    programs: &'static [&'static str],
}

static MODULES: [Module; 9] = [
    Module {
        part: Part::Taskbar,
        file: "gb-taskbar.dll",
        bytes: include_bytes!("../native/out/gb-taskbar.dll"),
        id: "taskbar-icon-size",
        programs: &["explorer.exe"],
    },
    Module {
        part: Part::Start,
        file: "gb-start.dll",
        bytes: include_bytes!("../native/out/gb-start.dll"),
        id: "windows-11-start-menu-styler",
        programs: &["startmenuexperiencehost.exe", "searchhost.exe", "searchapp.exe"],
    },
    Module {
        part: Part::Notify,
        file: "gb-notify.dll",
        bytes: include_bytes!("../native/out/gb-notify.dll"),
        id: "windows-11-notification-center-styler",
        programs: &["shellexperiencehost.exe", "shellhost.exe"],
    },
    Module {
        part: Part::SettingsApp,
        file: "gb-settings.dll",
        bytes: include_bytes!("../native/out/gb-settings.dll"),
        id: "windows-11-settings-styler",
        programs: &["systemsettings.exe"],
    },
    Module {
        part: Part::Explorer,
        file: "ExplorerBlurMica.dll",
        bytes: include_bytes!("../native/explorer/ExplorerBlurMica.dll"),
        id: "ExplorerBlurMica",
        programs: &["explorer.exe"],
    },
    // What ExplorerBlurMica can't do any more: the toolbar.
    Module {
        part: Part::Toolbar,
        file: "gb-files.dll",
        bytes: include_bytes!("../native/out/gb-files.dll"),
        id: "gb-files",
        programs: &["explorer.exe"],
    },
    // The colors of the Start button and the search button.
    Module {
        part: Part::Logo,
        file: "gb-logo.dll",
        bytes: include_bytes!("../native/out/gb-logo.dll"),
        id: "gb-logo",
        programs: &["explorer.exe"],
    },
    Module {
        part: Part::Folders,
        file: "gb-folders.dll",
        bytes: include_bytes!("../native/out/gb-folders.dll"),
        id: "windows-11-file-explorer-styler",
        programs: &["explorer.exe"],
    },
    // The volume of one program, by the wheel over its button.
    Module {
        part: Part::Volume,
        file: "gb-volume.dll",
        bytes: include_bytes!("../native/out/gb-volume.dll"),
        id: "taskbar-volume-control-per-app",
        programs: &["explorer.exe"],
    },
];

fn wanted(part: Part, s: &Settings) -> bool {
    match part {
        Part::Taskbar => s.taskbar.on || s.glass.on,
        Part::Start => s.start.on,
        Part::Notify => s.notify.on,
        Part::SettingsApp => s.settings_app.on,
        Part::Explorer => s.explorer.on && s.explorer.effect != GLASS,
        Part::Toolbar => s.explorer.on && s.explorer.effect != GLASS && s.explorer.clear_winui_bg,
        Part::Folders => s.explorer.on && s.explorer.effect == GLASS,
        Part::Volume => s.volume.on,
        Part::Logo => s.logo.center || s.logo.tidy || s.logo.icons || !s.logo.start.is_empty() || !s.logo.search.is_empty() || second_battery(s),
    }
}

/// Windows shows the battery that is already in our row.
fn second_battery(s: &Settings) -> bool {
    let b = &s.battery;
    b.on && b.show_laptop && b.hide_windows && crate::battery::laptop_level().is_some()
}

fn cfg(part: Part, s: &Settings) -> String {
    match part {
        Part::Taskbar => s.taskbar_cfg(),
        Part::Start => s.start_cfg(),
        Part::Notify => s.notify.cfg(),
        Part::SettingsApp => s.settings_app.cfg(),
        // Both read the same file.
        Part::Explorer | Part::Toolbar => s.explorer_ini(),
        Part::Folders => crate::looks::folders(&s.explorer.glass),
        Part::Volume => crate::looks::volume(s),
        Part::Logo => format!(
            "start={}\nsearch={}\ncenter={}\ntidy={}\nswitches={}\nbattery={}\nicons={}\n",
            s.logo.start, s.logo.search, s.logo.center as u8, s.logo.tidy as u8, s.control.on as u8, if second_battery(s) { "hide" } else { "show" }, s.logo.icons as u8
        ),
    }
}

/// How one part is doing, for the window. The names are what app.js knows.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    Off,
    /// Its Windows process isn't running, so there is nothing to style yet.
    Waiting,
    Starting,
    On,
    Failed,
    /// Another program (Windhawk, TranslucentTB) already styles this part.
    Conflict,
    /// The offsets for this build of Windows aren't here yet.
    Symbols,
    /// Switched off after its process kept crashing.
    Paused,
    /// What is there now leaves only when Explorer starts again.
    Restart,
}

struct Load {
    state: State,
    base: usize,
    applied: String,
    stopping: bool,
    /// Not looked at again before this moment.
    next: Instant,
}

struct Target {
    process: Process,
    program: String,
    loads: HashMap<Part, Load>,
    fitted: Option<Instant>,
}

#[derive(Default)]
struct Shared {
    settings: Option<Settings>,
    /// Goes up with each change of the settings.
    version: u64,
    states: HashMap<Part, State>,
    symbols: Option<Result<(), String>>,
    /// The same for the modules that are off at first.
    more: HashMap<Part, Result<(), String>>,
    retry: bool,
    restart_explorer: bool,
    stop: bool,
    stopped: bool,
}

#[derive(Clone)]
pub struct Engine {
    shared: Arc<(Mutex<Shared>, Condvar)>,
    dir: PathBuf,
}

pub struct Status {
    pub states: HashMap<Part, State>,
    pub symbols_error: Option<String>,
}

impl Engine {
    /// `dir` is Flix Desk's own folder.
    pub fn start(dir: &Path, settings: Settings) -> Result<Self, String> {
        let log = Log::open(dir);
        let engine_dir = unpack(dir)?;
        let engine = Self { shared: Arc::default(), dir: dir.into() };
        crate::setup::corner(dir, settings.logo.center);
        engine.shared.0.lock().unwrap().settings = Some(settings);
        let shared = engine.shared.clone();
        crate::process::task("engine", move || Worker::new(shared, engine_dir, log).run());
        Ok(engine)
    }

    fn change(&self, f: impl FnOnce(&mut Shared)) {
        f(&mut self.shared.0.lock().unwrap());
        self.shared.1.notify_all();
    }

    pub fn apply(&self, settings: Settings) {
        crate::setup::corner(&self.dir, settings.logo.center);
        self.change(|s| {
            s.settings = Some(settings);
            s.version += 1;
        });
    }

    pub fn retry(&self) {
        self.change(|s| s.retry = true);
    }

    pub fn restart_explorer(&self) {
        self.change(|s| s.restart_explorer = true);
    }

    pub fn status(&self) -> Status {
        let s = self.shared.0.lock().unwrap();
        Status {
            states: s.states.clone(),
            symbols_error: s.symbols.iter().chain(s.more.values()).find_map(|r| r.as_ref().err().cloned()),
        }
    }

    /// Gives Windows its own look back. Waits for it, but not forever.
    pub fn stop(&self) {
        self.change(|s| s.stop = true);
        let guard = self.shared.0.lock().unwrap();
        let _ = self.shared.1.wait_timeout_while(guard, Duration::from_secs(7), |s| !s.stopped);
        crate::setup::corner(&self.dir, false);
    }
}

struct Log(Option<std::fs::File>);

impl Log {
    fn open(dir: &Path) -> Self {
        let path = dir.join("glassbar.log");
        let big = std::fs::metadata(&path).is_ok_and(|m| m.len() > 200_000);
        let mut options = std::fs::OpenOptions::new();
        options.create(true).write(true);
        if big { options.truncate(true) } else { options.append(true) };
        let mut log = Self(options.open(path).ok());
        log.add(&format!("--- Flix Desk {}", env!("CARGO_PKG_VERSION")));
        log
    }

    fn add(&mut self, text: &str) {
        if let Some(file) = &mut self.0 {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let _ = writeln!(file, "{t} {text}");
        }
    }
}

/// Puts the modules in a folder of their own version, where the app packages
/// that draw Start and the notifications may read them.
fn unpack(dir: &Path) -> Result<PathBuf, String> {
    let mut sum = 0xcbf29ce484222325u64;
    for byte in MODULES.iter().flat_map(|m| m.bytes) {
        sum = (sum ^ *byte as u64).wrapping_mul(0x100000001b3);
    }
    let root = dir.join("engine");
    let engine = root.join(format!("{sum:016x}"));
    let fail = |e: std::io::Error| e.to_string();
    for sub in ["config", "symbols", "logs"] {
        std::fs::create_dir_all(engine.join(sub)).map_err(fail)?;
    }
    for (id, text) in KNOWN {
        let path = engine.join("symbols").join(format!("{id}.txt"));
        if !path.exists() {
            std::fs::write(path, text.replace('\r', "")).map_err(fail)?;
        }
    }
    for old in std::fs::read_dir(&root).into_iter().flatten().flatten().filter(|o| o.path() != engine) {
        // What an older Flix Desk downloaded is still good.
        for file in std::fs::read_dir(old.path().join("symbols")).into_iter().flatten().flatten() {
            let to = engine.join("symbols").join(file.file_name());
            if to.extension().is_some_and(|e| e == "txt") && !to.exists() {
                let _ = std::fs::copy(file.path(), to);
            }
        }
        // One that is still in use stays until the next start.
        let _ = std::fs::remove_dir_all(old.path());
    }
    for m in &MODULES {
        let path = engine.join(m.file);
        if std::fs::metadata(&path).map_or(true, |f| f.len() != m.bytes.len() as u64) {
            std::fs::write(&path, m.bytes).map_err(fail)?;
        }
    }
    let grant = |path: &Path, rights: &str| {
        let icacls = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("System32\\icacls.exe");
        std::process::Command::new(icacls)
            .arg(path)
            // ALL APPLICATION PACKAGES and ALL RESTRICTED APPLICATION PACKAGES
            .args(["/grant", &format!("*S-1-15-2-1:(OI)(CI){rights}"), &format!("*S-1-15-2-2:(OI)(CI){rights}"), "/Q"])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
    };
    grant(&engine, "(RX)").map_err(fail)?;
    grant(&engine.join("logs"), "(M)").map_err(fail)?;
    Ok(engine)
}

/// Restarts of Explorer that aren't over. Flix Desk may not end before: there
/// would be no taskbar and no desktop.
static RESTARTS: AtomicU32 = AtomicU32::new(0);

pub fn wait_for_explorer() {
    while RESTARTS.load(Ordering::SeqCst) > 0 {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Ends Explorer and starts it again.
pub fn restart_explorer() {
    wait_for_explorer();
    RESTARTS.fetch_add(1, Ordering::SeqCst);
    renew_explorer();
    RESTARTS.fetch_sub(1, Ordering::SeqCst);
}

fn renew_explorer() {
    let explorer = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("explorer.exe");
    let path = explorer.to_string_lossy().to_lowercase();
    let all = || pids().into_iter().filter(|pid| image_path(*pid).is_some_and(|p| p.to_lowercase() == path));
    let shell = shell_pid();
    let back = |tenths: u32| {
        (0..tenths).any(|_| {
            std::thread::sleep(Duration::from_millis(100));
            shell_pid().is_some_and(|pid| Some(pid) != shell)
        })
    };
    // As installers do it: Explorer saves where the desktop's icons are, and
    // opens its folder windows again.
    let old: Vec<u32> = all().collect();
    if renew(&old) && back(50) {
        return;
    }
    for process in all().filter(|pid| old.contains(pid)).filter_map(Process::open) {
        process.terminate();
    }
    if !back(10) {
        let _ = std::process::Command::new(explorer).current_dir(system()).spawn();
        back(50);
    }
}

/// Windows' Restart Manager ends these processes and starts them again.
fn renew(pids: &[u32]) -> bool {
    let list: Vec<RM_UNIQUE_PROCESS> = pids
        .iter()
        .filter_map(|pid| Some(RM_UNIQUE_PROCESS { dwProcessId: *pid, ProcessStartTime: Process::open(*pid)?.started()? }))
        .collect();
    unsafe {
        let (mut session, mut key) = (0, [0u16; CCH_RM_SESSION_KEY as usize + 1]);
        if RmStartSession(&mut session, 0, key.as_mut_ptr()) != 0 {
            return false;
        }
        // Windows would give an Explorer that doesn't answer half a minute. It
        // has saved what it wants to keep long before that.
        let (over, wait) = std::sync::mpsc::channel::<()>();
        let old = pids.to_vec();
        let watch = std::thread::spawn(move || {
            let late = wait.recv_timeout(Duration::from_secs(6)).is_err();
            if late {
                old.into_iter().filter_map(Process::open).for_each(|process| process.terminate());
            }
            late
        });
        let gone = RmRegisterResources(session, 0, std::ptr::null(), list.len() as u32, list.as_ptr(), 0, std::ptr::null()) == 0
            && RmShutdown(session, RmForceShutdown as u32, None) == 0;
        let _ = over.send(());
        // Ended by force, Windows brings it back by itself: not a second one.
        let done = !watch.join().unwrap_or(true) && gone && RmRestart(session, 0, None) == 0;
        RmEndSession(session);
        done
    }
}

/// Windows' own programs start in this folder.
fn system() -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("System32")
}

fn shell_pid() -> Option<u32> {
    let mut pid = 0;
    unsafe {
        let window = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        if !window.is_null() {
            GetWindowThreadProcessId(window, &mut pid);
        }
    }
    (pid != 0).then_some(pid)
}

struct Worker {
    shared: Arc<(Mutex<Shared>, Condvar)>,
    dir: PathBuf,
    log: Log,
    seen: Vec<u32>,
    targets: Vec<Target>,
    /// Where `GB_Command` and `GB_Status` are in each module.
    entries: HashMap<Part, (usize, usize)>,
    cfgs: HashMap<Part, String>,
    /// Where an older Flix Desk's modules are that stay in Explorer until it
    /// restarts: they read their settings there.
    elder: Vec<PathBuf>,
    /// Other programs that style the taskbar, by process number.
    rivals: Vec<u32>,
    crashes: HashMap<String, Vec<Instant>>,
    paused: Vec<String>,
    /// Parts that are out for the same reason, while the others go on.
    halted: Vec<Part>,
    halted_after: u32,
    /// Whose names were asked for already.
    asked: Vec<Part>,
    restarting: Option<Instant>,
    /// The settings as they were last taken, and which change that was: a
    /// copy is made only when they are new.
    settings: Option<Arc<Settings>>,
    version: u64,
    /// When the files of the modules were last made from them. Only a change
    /// makes them different, but now and then they are made anyway.
    written: Option<Instant>,
}

impl Worker {
    fn new(shared: Arc<(Mutex<Shared>, Condvar)>, dir: PathBuf, log: Log) -> Self {
        let entries = MODULES
            .iter()
            .filter(|m| !matches!(m.part, Part::Explorer | Part::Toolbar))
            .map(|m| {
                let e = exports(m.bytes);
                (m.part, (e["GB_Command"], e["GB_Status"]))
            })
            .collect();
        Self {
            shared,
            dir,
            log,
            seen: Vec::new(),
            targets: Vec::new(),
            entries,
            cfgs: HashMap::new(),
            elder: Vec::new(),
            rivals: Vec::new(),
            crashes: HashMap::new(),
            paused: Vec::new(),
            halted: Vec::new(),
            halted_after: 0,
            asked: Vec::new(),
            restarting: None,
            settings: None,
            version: 0,
            written: None,
        }
    }

    fn run(mut self) {
        self.fetch_symbols(None);
        loop {
            let (settings, symbols, more, stop) = {
                let mut s = self.shared.0.lock().unwrap();
                if std::mem::take(&mut s.retry) {
                    self.paused.clear();
                    self.crashes.clear();
                    self.halted.clear();
                    self.halted_after = 0;
                    for load in self.targets.iter_mut().flat_map(|t| t.loads.values_mut()) {
                        load.next = Instant::now();
                    }
                }
                let restart = std::mem::take(&mut s.restart_explorer);
                if self.settings.is_none() || s.version != self.version {
                    self.settings = s.settings.clone().map(Arc::new);
                    self.version = s.version;
                    self.written = None;
                }
                let out = (self.settings.clone().expect("settings"), matches!(s.symbols, Some(Ok(()))), [Part::Folders, Part::Volume].map(|p| s.more.get(&p).map(Result::is_ok)), s.stop);
                drop(s);
                if restart {
                    self.kill_explorer();
                }
                out
            };
            if !stop {
                if self.written.is_none_or(|at| at.elapsed() >= Duration::from_secs(10)) {
                    self.write_cfgs(&settings);
                    self.written = Some(Instant::now());
                }
                for part in [Part::Folders, Part::Volume] {
                    if wanted(part, &settings) && !self.asked.contains(&part) {
                        self.asked.push(part);
                        self.fetch_symbols(Some(part));
                    }
                }
            }
            self.find_processes();
            let mut busy = false;
            for i in 0..self.targets.len() {
                let program = self.targets[i].program.clone();
                for m in MODULES.iter().filter(|m| m.programs.contains(&program.as_str())) {
                    let on = !stop && wanted(m.part, &settings) && !self.paused.contains(&program) && !self.halted.contains(&m.part);
                    let ready = match m.part {
                        Part::Taskbar => symbols,
                        // Without them the toolbar only leaves its place empty.
                        Part::Folders => more[0].is_some(),
                        Part::Volume => more[1] == Some(true),
                        _ => true,
                    };
                    busy |= self.step(i, m, on, ready);
                }
            }
            self.publish(&settings);
            let mut s = self.shared.0.lock().unwrap();
            if stop && !busy {
                s.stopped = true;
                self.shared.1.notify_all();
                return;
            }
            // A change that came in meanwhile is taken up at once.
            if !s.retry && !s.restart_explorer && s.stop == stop {
                self.rest(s, busy);
            }
        }
    }

    /// Looking at every process costs something. A program that must be
    /// styled is opened by the person, so while nobody touches the mouse or
    /// the keyboard, once a second is enough.
    fn rest(&self, mut s: MutexGuard<Shared>, busy: bool) {
        // A game has the processor for itself.
        let least = if crate::battery::covered().is_some() { 5 } else { 1 };
        for turn in 1.. {
            let (guard, wait) = self.shared.1.wait_timeout(s, TICK).unwrap();
            s = guard;
            if busy || !wait.timed_out() || turn == 8 || turn >= least && since_input() < 3000 {
                return;
            }
        }
    }

    /// Downloads happen on a thread of their own, and again after a failure.
    fn fetch_symbols(&self, part: Option<Part>) {
        let shared = self.shared.clone();
        let dir = self.dir.join("symbols");
        std::thread::spawn(move || loop {
            let result = std::thread::scope(|scope| {
                let files = match part {
                    None => symbols::windows_files(),
                    Some(Part::Folders) => symbols::folder_files(),
                    Some(_) => symbols::button_files(),
                };
                let prepare = if part.is_some() { symbols::prepare_more } else { symbols::prepare };
                let jobs: Vec<_> = files
                    .into_iter()
                    .map(|file| scope.spawn({ let dir = &dir; move || prepare(dir, &file) }))
                    .collect();
                jobs.into_iter().map(|j| j.join().unwrap_or(Err("crash".into()))).collect::<Result<(), String>>()
            });
            let done = result.is_ok();
            {
                let mut s = shared.0.lock().unwrap();
                match part {
                    None => s.symbols = Some(result),
                    Some(part) => drop(s.more.insert(part, result)),
                }
                if s.stop {
                    return;
                }
            }
            shared.1.notify_all();
            if done {
                return;
            }
            std::thread::sleep(Duration::from_secs(30));
        });
    }

    fn write_cfgs(&mut self, settings: &Settings) {
        for m in &MODULES {
            let text = cfg(m.part, settings);
            if self.cfgs.get(&m.part) == Some(&text) {
                continue;
            }
            let (path, body) = match m.part {
                Part::Explorer | Part::Toolbar => (self.dir.join("config.ini"), text.clone()),
                // Turned on with a file named `debug` in Flix Desk's folder.
                _ => {
                    let debug = self.dir.join("..\\..\\debug").exists();
                    let head = if debug { "__log=1\n" } else { "" };
                    (self.dir.join("config").join(format!("{}.cfg", m.id)), format!("{head}{text}"))
                }
            };
            match std::fs::write(&path, body) {
                Ok(()) => {
                    if m.part == Part::Explorer {
                        for dir in &self.elder {
                            let _ = std::fs::write(dir.join("config.ini"), &text);
                        }
                    }
                    self.cfgs.insert(m.part, text);
                }
                Err(e) => self.log.add(&format!("{}: {e}", path.display())),
            }
        }
    }

    fn find_processes(&mut self) {
        let now = pids();
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()).to_lowercase() + "\\";
        for pid in now.iter().filter(|p| !self.seen.contains(p)) {
            let Some(path) = image_path(*pid) else { continue };
            let path = path.to_lowercase();
            let name = path.rsplit('\\').next().unwrap_or_default();
            if name == "translucenttb.exe" {
                self.rivals.push(*pid);
            }
            // Windows' own programs only, wherever a namesake may be.
            if !path.starts_with(&root) || !MODULES.iter().any(|m| m.programs.contains(&name)) {
                continue;
            }
            let Some(process) = Process::open(*pid) else {
                self.log.add(&format!("{name} {pid}: no access"));
                continue;
            };
            self.targets.push(Target { process, program: name.into(), loads: HashMap::new(), fitted: None });
        }
        self.rivals.retain(|p| now.contains(p));
        self.seen = now;

        let gone: Vec<Target> = {
            let (alive, gone) = std::mem::take(&mut self.targets).into_iter().partition(|t| t.process.alive());
            self.targets = alive;
            gone
        };
        for t in gone {
            self.seen.retain(|p| *p != t.process.pid);
            let ours = self.restarting.is_some_and(|at| at.elapsed() < Duration::from_secs(15));
            // Explorer's own code after a crash is not always one of Windows'
            // errors. The one with the taskbar doesn't end by itself either.
            let (code, folders) = (t.process.ended(), t.loads.get(&Part::Folders).is_some_and(|l| l.base != 0));
            let crashed = code >= 0xC000_0000 || t.program == "explorer.exe" && (code != 0 || t.loads.get(&Part::Taskbar).is_some_and(|l| l.base != 0));
            if ours || !crashed || t.fitted.is_none_or(|at| at.elapsed() > Duration::from_secs(20)) {
                continue;
            }
            self.log.add(&format!("{} {} ended with {code:#x} soon after it was styled", t.program, t.process.pid));
            // It reaches deepest into Explorer: it goes first, and the rest stays.
            if folders && !self.halted.contains(&Part::Folders) {
                self.halted_after += 1;
                if self.halted_after >= 2 {
                    self.log.add("the glass look of folder windows: switched off after 2 crashes");
                    self.halted.push(Part::Folders);
                }
                continue;
            }
            let list = self.crashes.entry(t.program.clone()).or_default();
            list.retain(|at| at.elapsed() < Duration::from_secs(120));
            list.push(Instant::now());
            if list.len() >= 3 {
                self.log.add(&format!("{}: switched off after 3 crashes", t.program));
                self.paused.push(t.program);
            }
        }
    }

    fn kill_explorer(&mut self) {
        self.restarting = Some(Instant::now());
        self.log.add("restarting Explorer");
        RESTARTS.fetch_add(1, Ordering::SeqCst);
        std::thread::spawn(|| {
            renew_explorer();
            RESTARTS.fetch_sub(1, Ordering::SeqCst);
        });
    }

    /// Moves one module in one process a step on. True if it isn't done yet.
    fn step(&mut self, index: usize, m: &Module, on: bool, symbols: bool) -> bool {
        let target = &mut self.targets[index];
        let idle = target.process.idle();
        if target.process.frozen() {
            // It goes on when it wakes up. Looking into it until then is of no use.
            return false;
        }
        let now = Instant::now();
        let entry = self.entries.get(&m.part).copied();

        if !target.loads.contains_key(&m.part) {
            // An older Flix Desk's module stays in until the new one can go in.
            if on && m.part == Part::Taskbar && !symbols {
                return true;
            }
            // First look: it may already be in, from before Flix Desk was
            // started, or another program may be there.
            let Some(modules) = target.process.modules() else { return false };
            let ours = self.dir.join(m.file).to_string_lossy().to_lowercase();
            let mut load = Load { state: State::Off, base: 0, applied: String::new(), stopping: false, next: now };
            for module in &modules {
                let path = module.path.to_lowercase();
                let file = path.rsplit('\\').next().unwrap_or_default();
                if path == ours {
                    load.base = module.base;
                    load.state = State::Starting;
                } else if file == m.file.to_lowercase() {
                    // An older Flix Desk's: it leaves, then the new one goes in.
                    let command = entry.and_then(|_| {
                        exports(&std::fs::read(&module.path).ok()?).get("GB_Command").copied()
                    });
                    if let Some(command) = command {
                        if idle {
                            target.process.call(module.base + command, 2);
                        }
                        return true;
                    }
                    // Those without a way out go on as they are.
                    let dir = Path::new(&module.path).parent().map(Path::to_owned).unwrap_or_default();
                    if entry.is_none() && dir.parent().is_some_and(|root| Some(root) == self.dir.parent()) {
                        if let Some(text) = self.cfgs.get(&m.part) {
                            let _ = std::fs::write(dir.join("config.ini"), text);
                        }
                        if !self.elder.contains(&dir) {
                            self.elder.push(dir);
                        }
                        load.base = module.base;
                        load.state = State::On;
                        break;
                    }
                    load.state = State::Conflict;
                } else if path.contains("\\windhawk\\") && file.starts_with(m.id) {
                    load.state = State::Conflict;
                }
            }
            if m.part == Part::Taskbar && !self.rivals.is_empty() {
                load.state = State::Conflict;
            }
            if load.state == State::Conflict {
                load.next = now + Duration::from_secs(3);
            }
            target.loads.insert(m.part, load);
        }

        let load = target.loads.get_mut(&m.part).unwrap();
        match load.state {
            State::Conflict | State::Failed => {
                if now >= load.next {
                    target.loads.remove(&m.part);
                }
                false
            }
            State::Off | State::Waiting | State::Symbols | State::Paused | State::Restart => {
                load.state = State::Off;
                if !on {
                    return false;
                }
                // Only in the Explorer that has the taskbar: the first one goes
                // in before it is there, the second one looks for it.
                let shell = shell_pid();
                if match m.part {
                    Part::Taskbar => shell.is_some_and(|pid| pid != target.process.pid),
                    Part::Logo | Part::Volume => shell != Some(target.process.pid),
                    _ => false,
                } {
                    load.state = State::Waiting;
                    return false;
                }
                if !symbols {
                    load.state = State::Symbols;
                    return false;
                }
                // Both would draw the same windows. Explorer's own module
                // leaves only when Explorer does, ours in a moment.
                let others: &[Part] = match m.part {
                    Part::Folders => &[Part::Explorer, Part::Toolbar],
                    Part::Explorer | Part::Toolbar => &[Part::Folders],
                    _ => &[],
                };
                if target.loads.iter().any(|(part, l)| others.contains(part) && l.base != 0) {
                    let stays = m.part == Part::Folders && target.loads.get(&Part::Explorer).is_some_and(|l| l.base != 0);
                    target.loads.get_mut(&m.part).unwrap().state = if stays { State::Restart } else { State::Waiting };
                    return false;
                }
                // The buttons are there a moment after the taskbar.
                if m.part == Part::Volume && !target.process.modules().is_some_and(|l| l.iter().any(|x| x.path.to_lowercase().ends_with("\\taskbar.view.dll"))) {
                    target.loads.get_mut(&m.part).unwrap().state = State::Waiting;
                    return false;
                }
                let load = target.loads.get_mut(&m.part).unwrap();
                let Some(text) = self.cfgs.get(&m.part) else { return false };
                load.applied = text.clone();
                load.base = 0;
                load.stopping = false;
                if m.part == Part::Explorer {
                    // Explorer's own module opens explorerframe.dll by name
                    // only. Without it the top of a window stays black.
                    target.process.enter(&system());
                }
                let sent = target.process.load(&self.dir.join(m.file));
                self.log.add(&format!("{} {} <- {}: {sent}", target.program, target.process.pid, m.file));
                load.state = if sent { State::Starting } else { State::Failed };
                load.next = now + Duration::from_secs(60);
                target.fitted = Some(now);
                true
            }
            State::Starting => {
                if load.base == 0 {
                    let ours = self.dir.join(m.file).to_string_lossy().to_lowercase();
                    let modules = target.process.modules().unwrap_or_default();
                    match modules.iter().find(|x| x.path.to_lowercase() == ours) {
                        Some(module) => load.base = module.base,
                        // The call is over and it isn't there: it was refused.
                        None if idle => {
                            self.log.add(&format!("{} {}: {} didn't load", target.program, target.process.pid, m.file));
                            load.state = State::Failed;
                            load.next = now + Duration::from_secs(60);
                            return false;
                        }
                        None => return true,
                    }
                }
                let Some((_, status)) = entry else {
                    load.state = State::On;
                    return false;
                };
                match target.process.read_i32(load.base + status) {
                    Some(1) => {
                        self.log.add(&format!("{} {}: {} is on", target.program, target.process.pid, m.file));
                        load.state = State::On;
                    }
                    Some(2) => {
                        self.log.add(&format!("{} {}: {} failed to start", target.program, target.process.pid, m.file));
                        // Out again, and another try in a minute.
                        if let Some((command, _)) = entry {
                            target.process.call(load.base + command, 2);
                        }
                        load.state = State::Failed;
                        load.next = now + Duration::from_secs(60);
                        return false;
                    }
                    _ => {}
                }
                true
            }
            State::On => {
                let Some((command, _)) = entry else {
                    // Explorer's own module reads its file again for each new
                    // window, and stays in until Explorer restarts.
                    return false;
                };
                if load.stopping {
                    let there = target.process.modules().is_some_and(|l| l.iter().any(|x| x.base == load.base));
                    if !there && idle {
                        self.log.add(&format!("{} {}: {} is out", target.program, target.process.pid, m.file));
                        target.loads.remove(&m.part);
                        return false;
                    }
                    return true;
                }
                if !idle {
                    return true;
                }
                if !on {
                    load.stopping = target.process.call(load.base + command, 2);
                    return load.stopping;
                }
                if let Some(text) = self.cfgs.get(&m.part).filter(|text| **text != load.applied) {
                    if target.process.call(load.base + command, 1) {
                        load.applied = text.clone();
                    }
                }
                false
            }
        }
    }

    fn publish(&self, settings: &Settings) {
        let mut states = HashMap::new();
        for m in &MODULES {
            let targets = || self.targets.iter().filter(|t| m.programs.contains(&t.program.as_str()));
            // Several processes may share a module: the worst news wins.
            let rank = |s: &State| match s {
                State::Failed => 6,
                State::Conflict => 5,
                State::Symbols | State::Restart => 4,
                State::Starting => 3,
                State::On => 2,
                _ => 0,
            };
            let state = if !wanted(m.part, settings) {
                State::Off
            } else if self.halted.contains(&m.part) || m.programs.iter().any(|p| self.paused.iter().any(|x| x == p)) {
                State::Paused
            } else {
                let best = targets().filter_map(|t| t.loads.get(&m.part)).map(|l| l.state).max_by_key(rank);
                best.filter(|s| rank(s) > 0).unwrap_or(State::Waiting)
            };
            states.insert(m.part, state);
        }
        self.shared.0.lock().unwrap().states = states;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// XAML asks these modules for a class. One that can't answer ends the
    /// whole process, as gb-folders.dll did to Explorer.
    #[test]
    fn stylers_answer_xaml() {
        for m in MODULES.iter().filter(|m| matches!(m.part, Part::Start | Part::Notify | Part::SettingsApp | Part::Folders | Part::Logo)) {
            let names = exports(m.bytes);
            assert!(names.contains_key("DllGetClassObject") && names.contains_key("DllCanUnloadNow"), "{}", m.file);
        }
    }

    /// Built after the last change of what it is built from: the two that are
    /// made here know that their names are in files of their own.
    #[test]
    fn modules_are_not_older_than_their_source() {
        let mark: Vec<u8> = "more-".encode_utf16().flat_map(u16::to_le_bytes).collect();
        for m in MODULES.iter().filter(|m| matches!(m.part, Part::Folders | Part::Volume)) {
            assert!(m.bytes.windows(mark.len()).any(|w| w == mark), "{}", m.file);
        }
    }
}
