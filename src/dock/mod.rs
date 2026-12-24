//! The dock: a row of icons at the edge of the screen, in the look and with
//! the ways of the person's Winstep Nexus.
mod drop;
pub mod glass;
mod icons;
mod menu;
mod open;
mod out;
mod window;

pub use open::filled;

use crate::process::wide;
use crate::settings::{Dock as Look, DockItem, Settings};
use std::collections::HashSet;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::time::Duration;
use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::UI::Shell::PickIconDlg;
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

/// What the person did on the dock.
pub enum Event {
    /// Added, moved or removed something.
    Items(Vec<DockItem>),
    Lock(bool),
    /// The row was dragged to this edge of this screen, or to none, and to
    /// this place.
    Place(String, String, [f64; 2]),
    /// It is in the hand, and would stay at this edge of this screen; "" is
    /// somewhere in the open.
    Near(String, String),
    /// The wheel over it, while things are arranged.
    Size(u32),
    /// Pressed on this screen, while things are arranged.
    Pick(String),
    /// Wants to arrange the desktop.
    Arrange,
    /// Every row is where it should be.
    Placed,
    /// All of the arranging is given up.
    Cancel,
    Hide,
    Open,
    /// Wants to change this one.
    Edit(usize),
}

struct State {
    look: Look,
    arabic: bool,
    /// The whole row can be dragged now.
    placing: bool,
    /// Its settings are open then.
    picked: bool,
    accent: u32,
    /// Nexus itself is running.
    rival: bool,
    /// The worker looked at everything once.
    ready: bool,
    /// Pictures for the window to take, by `key`.
    pictures: Vec<(String, icons::Picture)>,
    /// The paths of the items that run.
    runs: HashSet<String>,
    bin_full: bool,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    window: AtomicIsize,
    /// Changes from the dock that aren't in the settings yet.
    pending: AtomicU32,
}

impl Shared {
    fn poke(&self) {
        let window = self.window.load(Ordering::Acquire);
        if window != 0 {
            unsafe { PostMessageW(window as _, window::CHANGED, 0, 0) };
        }
    }
}

/// The program's color, as in ui/app.js.
pub fn accent(settings: &Settings) -> u32 {
    crate::paint::color(match settings.accent.as_str() {
        "orange" => "#ff7a00",
        "blue" => "#2f7df6",
        "yellow" => "#f5b800",
        "green" => "#20b254",
        "purple" => "#8b5cf6",
        "red" => "#ee3344",
        own => own,
    })
    .unwrap_or(0xFFFF_7A00)
}

/// Two items with the same key have the same picture.
fn key(item: &DockItem, bin_full: bool) -> String {
    let full = item.path == icons::BIN && item.icon.is_empty() && bin_full;
    format!("{}|{}|{full}", item.icon, if item.icon.is_empty() { &item.path } else { "" })
}

#[derive(Clone)]
pub struct Dock(Arc<Shared>);

impl Dock {
    pub fn start(settings: &Settings, on_event: impl Fn(Event) + Send + 'static) -> Self {
        let state = State {
            look: settings.dock.clone(),
            arabic: settings.lang == "ar",
            placing: false,
            picked: false,
            accent: accent(settings),
            rival: false,
            ready: false,
            pictures: Vec::new(),
            runs: HashSet::new(),
            bin_full: false,
        };
        let shared = Arc::new(Shared { state: Mutex::new(state), wake: Condvar::new(), window: AtomicIsize::new(0), pending: AtomicU32::new(0) });
        let (worker, view, after) = (shared.clone(), shared.clone(), shared.clone());
        // One after the other, in the order they happened.
        let (send, receive) = mpsc::channel();
        std::thread::spawn(move || {
            for event in receive {
                on_event(event);
                after.pending.fetch_sub(1, Ordering::AcqRel);
                after.poke();
            }
        });
        crate::process::task("dock programs", move || work(&worker));
        crate::process::task("dock", move || window::run(view, send));
        Self(shared)
    }

    pub fn apply(&self, settings: &Settings) {
        {
            let mut s = self.0.state.lock().unwrap();
            s.look = settings.dock.clone();
            s.arabic = settings.lang == "ar";
            s.accent = accent(settings);
        }
        self.0.wake.notify_all();
        self.0.poke();
    }

    /// Lets the row be dragged to another place, or ends that.
    pub fn place(&self, on: bool) {
        let mut s = self.0.state.lock().unwrap();
        (s.placing, s.picked) = (on, false);
        drop(s);
        self.0.poke();
    }

    /// Its settings are open while things are arranged.
    pub fn pick(&self, on: bool) {
        self.0.state.lock().unwrap().picked = on;
        self.0.poke();
    }

    /// The state in the words of app.js.
    pub fn status(&self) -> &'static str {
        let s = self.0.state.lock().unwrap();
        match () {
            _ if !s.look.on => "off",
            _ if !s.ready => "starting",
            _ if s.rival => "conflict",
            _ => "on",
        }
    }
}

/// An item's picture for the panel, as `size` × `size` colors.
pub fn picture(item: &DockItem, size: i32) -> Option<Vec<u8>> {
    crate::paint::start();
    unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) };
    icons::load(item, false).map(|p| p.scaled(size).rgba())
}

/// The item that a file, a folder or a shortcut makes.
pub fn item(path: &str) -> DockItem {
    unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) };
    let name = path.trim_end_matches('\\').rsplit('\\').next().unwrap_or(path);
    drop::from_file(path, name)
}

/// Windows' own list of the icons in a program, to choose one.
pub fn choose_icon(window: isize, file: &str) -> Option<String> {
    let mut path = wide(file);
    path.resize(1024, 0);
    let mut index = 0;
    if unsafe { PickIconDlg(window as _, path.as_mut_ptr(), path.len() as u32, &mut index) } == 0 {
        return None;
    }
    let end = path.iter().position(|c| *c == 0)?;
    let file = String::from_utf16_lossy(&path[..end]);
    Some(if index == 0 { file } else { format!("{file},{index}") })
}

/// Finds the pictures and sees which programs run, on a thread of its own.
fn work(shared: &Shared) {
    crate::paint::start();
    unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) };
    let mut programs = open::Programs::default();
    let mut found: HashSet<String> = HashSet::new();
    let mut turn = 0u32;
    let mut seen: Vec<u32> = Vec::new();
    // Which programs belong to the items that were there last.
    let mut owners: (Vec<DockItem>, Vec<open::Owner>) = Default::default();
    loop {
        let look = shared.state.lock().unwrap().look.clone();
        if look.on {
            let now = crate::process::pids();
            if now != seen {
                programs.refresh(&now);
                seen = now;
            }
            let rival = !crate::setup::trial() && programs.has("\\winstep\\nexus.exe");
            let bin = turn % 3 == 0 && look.items.iter().any(|i| i.path == icons::BIN) && open::bin_full();
            let (bin_full, changed) = {
                let mut s = shared.state.lock().unwrap();
                let before = (s.rival, s.ready, s.bin_full);
                (s.rival, s.ready) = (rival, true);
                if turn % 3 == 0 {
                    s.bin_full = bin;
                }
                (s.bin_full, before != (s.rival, s.ready, s.bin_full))
            };
            if changed {
                shared.poke();
            }
            if !rival {
                for item in look.items.iter().filter(|i| i.path != icons::LINE) {
                    let key = key(item, bin_full);
                    if found.contains(&key) {
                        continue;
                    }
                    if let Some(picture) = icons::load(item, bin_full) {
                        // Large enough for the largest dock there can be.
                        let picture = if picture.size > 128 { picture.scaled(128) } else { picture };
                        shared.state.lock().unwrap().pictures.push((key.clone(), picture));
                        shared.poke();
                    }
                    found.insert(key);
                }
                if look.dots {
                    let windows = open::windows();
                    if owners.0 != look.items {
                        let all = open::Owner::all(&look.items);
                        owners = (look.items.clone(), all);
                    }
                    let runs = owners.1.iter().filter(|o| o.runs(&programs, &windows)).map(|o| o.path.clone()).collect();
                    let mut s = shared.state.lock().unwrap();
                    if s.runs != runs {
                        s.runs = runs;
                        drop(s);
                        shared.poke();
                    }
                }
            }
            turn = turn.wrapping_add(1);
        }
        let s = shared.state.lock().unwrap();
        if s.look == look {
            let rest = Duration::from_secs(if look.on { 2 } else { 3600 });
            drop(shared.wake.wait_timeout(s, rest));
        }
    }
}
