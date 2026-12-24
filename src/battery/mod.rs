//! The batteries of the mouse, the keyboard, the headset and more, shown on
//! the taskbar.
mod draw;
mod hid;
mod hub;
mod icue;
pub mod read;
pub mod system;
mod widget;

pub use icue::fetch as fetch_icue;
pub use system::laptop as laptop_level;
pub use widget::{class_of, covered, notify, pointer, rect_of, screen_of, screens, Screen};

use crate::process::{task, wide};
use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// The computer itself.
    Laptop,
    Mouse,
    Keyboard,
    Headset,
    Controller,
    #[default]
    Other,
}

impl Kind {
    /// As the pages call it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Laptop => "laptop",
            Kind::Mouse => "mouse",
            Kind::Keyboard => "keyboard",
            Kind::Headset => "headset",
            Kind::Controller => "controller",
            Kind::Other => "other",
        }
    }
}

/// Who asks: each has a thread of its own, so that a device that takes its
/// time holds up only its like.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Source {
    /// Flix Desk itself (read.rs).
    Own,
    /// Battery Hub's files, iCUE and Windows.
    Others,
    /// The computer's own battery: Windows always knows it, see `laptop`.
    Computer,
}

#[derive(Clone, Serialize, Debug)]
pub struct Device {
    #[serde(skip)]
    key: String,
    #[serde(skip)]
    source: Source,
    kind: Kind,
    name: String,
    percent: Option<u8>,
    charging: bool,
    #[serde(skip)]
    patience: u32,
    /// Its last levels, if it doesn't say whether it charges.
    #[serde(skip)]
    levels: VecDeque<(u8, Instant)>,
    /// How many times in a row it gave no answer.
    #[serde(skip)]
    fails: u32,
    /// The person was told that it is low.
    #[serde(skip)]
    told: bool,
}

impl Device {
    #[cfg(test)]
    fn sample(kind: Kind, percent: u8, charging: bool) -> Self {
        Self { key: String::new(), source: Source::Others, kind, name: String::new(), percent: Some(percent), charging, patience: 1, levels: VecDeque::new(), fails: 0, told: false }
    }

    fn known(&self) -> bool {
        self.percent.is_some() && self.fails < self.patience
    }

    /// Whether the level climbs. One point more is often nothing, and a jump
    /// is a battery that has rested; after Battery Hub (inferCharging).
    fn climbs(&mut self, percent: u8, now: Instant) -> bool {
        const LONG: Duration = Duration::from_secs(1800);
        if let Some((last, at)) = self.levels.back().copied() {
            let coarse = percent % 5 == 0 && last % 5 == 0;
            if percent < last || now - at > LONG || percent - last > 5 && !coarse {
                self.levels.clear();
            }
        }
        self.levels.retain(|l| now - l.1 <= LONG);
        self.levels.push_back((percent, now));
        percent - self.levels[0].0 >= 2
    }
}

/// What the person did on the taskbar.
pub enum Event {
    /// They were dragged to there on this screen.
    Moved(String, i32),
    Open,
    Hide,
}

struct State {
    settings: Settings,
    devices: Vec<Device>,
    /// Read again now, not when it's due; for each source.
    ask: [bool; 2],
    read_once: [bool; 2],
    /// iCUE runs, and whether it can be asked; empty if it doesn't.
    icue: &'static str,
    /// The program that this part began as is running.
    rival: bool,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    /// The hidden window that owns the row, once it is there.
    window: AtomicIsize,
}

impl Shared {
    fn poke(&self, message: u32) {
        let window = self.window.load(Ordering::Acquire);
        if window != 0 {
            unsafe { PostMessageW(window as _, message, 0, 0) };
        }
    }
}

#[derive(Clone)]
pub struct Battery(Arc<Shared>);

impl Battery {
    pub fn start(settings: Settings, on_event: impl Fn(Event) + Send + 'static) -> Self {
        let state = State { settings, devices: Vec::new(), ask: [true; 2], read_once: [false; 2], icue: "", rival: false };
        let shared = Arc::new(Shared { state: Mutex::new(state), wake: Condvar::new(), window: AtomicIsize::new(0) });
        let window = shared.clone();
        let own = shared.clone();
        task("batteries", move || run(&own, Source::Own, |_| read::all()));
        let others = shared.clone();
        std::thread::spawn(move || {
            let (mut hub, mut icue) = (hub::Hub::default(), icue::Icue::default());
            run(&others, Source::Others, |asked| ask_others(&others, &mut hub, &mut icue, asked));
        });
        task("battery row", move || widget::run(window, Box::new(on_event)));
        Self(shared)
    }

    pub fn apply(&self, settings: Settings) {
        {
            let mut s = self.0.state.lock().unwrap();
            if settings.battery.on && !s.settings.battery.on {
                s.ask = [true; 2];
            }
            s.settings = settings;
        }
        self.0.wake.notify_all();
        self.0.poke(widget::CHANGED);
    }

    pub fn refresh(&self) {
        self.0.state.lock().unwrap().ask = [true; 2];
        self.0.wake.notify_all();
    }

    /// See `State::icue`.
    pub fn icue(&self) -> &'static str {
        self.0.state.lock().unwrap().icue
    }

    /// The state in the words of app.js, and the devices that answer.
    pub fn status(&self) -> (&'static str, Vec<Device>) {
        let s = self.0.state.lock().unwrap();
        let devices: Vec<Device> = s.devices.iter().filter(|d| d.known()).cloned().collect();
        let state = match () {
            _ if !s.settings.battery.on => "off",
            _ if s.rival => "conflict",
            _ if !devices.is_empty() => "on",
            _ if s.read_once != [true; 2] => "starting",
            _ => "noDevice",
        };
        (state, devices)
    }
}

/// Both would ask the same devices and draw at the same place. A trial build
/// (see setup.rs) goes ahead, to be compared with it.
fn rival() -> bool {
    if crate::setup::trial() {
        return false;
    }
    unsafe {
        let mutex = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide("Flix-batteryHub.SingleInstance").as_ptr());
        if !mutex.is_null() {
            CloseHandle(mutex);
        }
        !mutex.is_null()
    }
}

/// Everything that Flix Desk has no reader of its own for.
fn ask_others(shared: &Shared, hub: &mut hub::Hub, icue: &mut icue::Icue, asked: bool) -> Vec<read::Reading> {
    let (state, mut out) = icue.read();
    shared.state.lock().unwrap().icue = state;
    out.extend(system::read());
    // What answers Flix Desk itself isn't asked twice. The INZONE H9 can't be shared at all.
    let mut own: Vec<String> = vec!["054c:0e53".into()];
    {
        let s = shared.state.lock().unwrap();
        own.extend(s.devices.iter().filter(|d| d.source == Source::Own && d.percent.is_some()).filter_map(|d| usb(&d.key)).map(|(v, p)| format!("{v:04x}:{p:04x}")));
    }
    let mut more = hub.read(&own, asked);
    if out.iter().any(|r| r.key.starts_with("icue:")) {
        // iCUE has its devices to itself.
        more.retain(|r| !r.key.starts_with(&format!("{}:", 0x1b1c)));
    }
    // The same device through Windows: the direct way is more exact.
    let known: Vec<String> = more.iter().filter(|r| r.percent.is_some()).filter_map(|r| system::address(&r.key)).collect();
    out.retain(|r| !system::address(&r.key).is_some_and(|a| known.contains(&a)));
    out.extend(more);
    out
}

/// Asks the devices when it's time to, on a thread of its own: an answer can
/// take a second or two.
fn run(shared: &Shared, source: Source, mut read: impl FnMut(bool) -> Vec<read::Reading>) {
    let mine = source as usize;
    let mut last = None::<Instant>;
    let mut retries = 0;
    loop {
        let on = {
            let mut s = shared.state.lock().unwrap();
            let wait = if s.rival { 3 } else { s.settings.battery.refresh_seconds as u64 };
            let due = last.is_none_or(|t| t.elapsed() >= Duration::from_secs(wait));
            // The others leave out what the first one reads.
            let early = source == Source::Others && !s.read_once[0] && !s.rival;
            if !s.settings.battery.on || early || !s.ask[mine] && !due {
                let left = last.map_or(1, |t| wait.saturating_sub(t.elapsed().as_secs()).max(1));
                let _ = shared.wake.wait_timeout(s, Duration::from_secs(if left > 3600 { 3600 } else { left })).unwrap();
                continue;
            }
            let asked = std::mem::take(&mut s.ask[mine]);
            s.rival = rival();
            (!s.rival).then_some(asked)
        };
        last = Some(Instant::now());
        let Some(asked) = on else {
            shared.poke(widget::CHANGED);
            continue;
        };
        let readings = read(asked);
        // A device whose first answer was lost is asked again soon.
        let lost = {
            let mut s = shared.state.lock().unwrap();
            merge(&mut s.devices, readings, source);
            s.read_once[mine] = true;
            source == Source::Own && s.devices.iter().any(|d| d.source == source && d.percent.is_none() && d.fails > 0 && d.kind != Kind::Headset)
        };
        shared.wake.notify_all();
        shared.poke(widget::DEVICES);
        if lost && retries < 5 {
            retries += 1;
            std::thread::sleep(Duration::from_secs(4));
            shared.state.lock().unwrap().ask[mine] = true;
        }
    }
}

/// The maker's and the product's number: in the path of a device that Flix Desk
/// reads itself they are written vid_1532&pid_00a4, and Battery Hub's names
/// begin with them as 5426:164.
fn usb(key: &str) -> Option<(u16, u16)> {
    let key = key.to_lowercase();
    let of = |mark: &str| key.split_once(mark).and_then(|(_, id)| u16::from_str_radix(id.get(..4)?, 16).ok());
    of("vid_").zip(of("pid_")).or_else(|| {
        let mut parts = key.split(':');
        Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
    })
}

/// Costs nothing to ask, so it is up to date all the time: a cable that is put
/// in shows at once.
fn laptop(devices: &mut Vec<Device>, battery: Option<(u8, bool)>) {
    devices.retain(|d| d.source != Source::Computer || battery.is_some());
    let Some((percent, charging)) = battery else { return };
    if let Some(d) = devices.iter_mut().find(|d| d.source == Source::Computer) {
        (d.percent, d.charging) = (Some(percent), charging);
        return;
    }
    let device = Device { key: "computer".into(), source: Source::Computer, kind: Kind::Laptop, name: String::new(), percent: Some(percent), charging, patience: 1, levels: VecDeque::new(), fails: 0, told: false };
    devices.insert(0, device);
}

/// So many misses in a row and a device is forgotten.
const LONG_AWAY: u32 = 60;

fn merge(devices: &mut Vec<Device>, readings: Vec<read::Reading>, source: Source) {
    // The others name every device that is there: one that isn't named is gone.
    let gone = |d: &Device| source == Source::Others && readings.iter().all(|r| r.key != d.key);
    devices.iter_mut().filter(|d| d.source == source).for_each(|d| d.fails = if gone(d) { LONG_AWAY } else { d.fails + 1 });
    for r in readings {
        let index = devices.iter().position(|d| d.key == r.key).unwrap_or_else(|| {
            devices.push(Device { key: r.key.clone(), source, kind: r.kind, name: String::new(), percent: None, charging: false, patience: 0, levels: VecDeque::new(), fails: 1, told: false });
            devices.len() - 1
        });
        let d = &mut devices[index];
        (d.name, d.patience) = (r.name, r.patience);
        if let Some(percent) = r.percent {
            d.charging = r.charging.unwrap_or_else(|| d.climbs(percent, Instant::now()));
            (d.percent, d.fails) = (r.percent, 0);
        }
    }
    // A device that came back another way (on its cable, on its dock) is one
    // device: the old way goes at once, and what the person was told stays.
    let mine = |d: &Device| d.source == source;
    let live: Vec<Kind> = devices.iter().filter(|d| mine(d) && d.fails == 0).map(|d| d.kind).collect();
    let told: Vec<Kind> = devices.iter().filter(|d| mine(d) && d.told && d.fails > 0).map(|d| d.kind).collect();
    devices.retain(|d| !mine(d) || d.fails == 0 || d.fails < LONG_AWAY && (source == Source::Others || !live.contains(&d.kind)));
    for d in devices.iter_mut().filter(|d| mine(d) && d.fails == 0 && told.contains(&d.kind)) {
        d.told = true;
    }
    // One that slept when Flix Desk asked it may have answered the others.
    let own: Vec<_> = devices.iter().filter(|d| d.source == Source::Own && d.fails == 0).filter_map(|d| usb(&d.key)).collect();
    devices.retain(|d| d.source == Source::Own || usb(&d.key).is_none_or(|u| !own.contains(&u)));
    devices.sort_by_key(|d| d.kind);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_computers_own_battery_comes_first_and_stays() {
        let mut d = Vec::new();
        super::merge(&mut d, vec![read::Reading { key: "a".into(), kind: Kind::Mouse, percent: Some(50), patience: 1, ..Default::default() }], Source::Others);
        laptop(&mut d, Some((77, false)));
        laptop(&mut d, Some((78, true)));
        // The others name what they know, and it isn't among that.
        super::merge(&mut d, vec![], Source::Others);
        super::merge(&mut d, vec![], Source::Own);
        assert_eq!(d.iter().filter(|d| d.known()).map(|d| (d.kind, d.percent, d.charging)).collect::<Vec<_>>(), [(Kind::Laptop, Some(78), true)]);
        assert_eq!(d[0].kind, Kind::Laptop);
        laptop(&mut d, None);
        assert!(d.iter().all(|d| d.kind != Kind::Laptop));
    }

    fn reading(key: &str, kind: Kind, percent: Option<u8>) -> read::Reading {
        read::Reading { key: key.into(), kind, percent, charging: Some(false), patience: 3, ..Default::default() }
    }

    fn merge(devices: &mut Vec<Device>, readings: Vec<read::Reading>) {
        super::merge(devices, readings, Source::Own);
    }

    #[test]
    fn each_source_counts_its_own_misses() {
        let mut d = Vec::new();
        merge(&mut d, vec![reading("air", Kind::Mouse, Some(80))]);
        super::merge(&mut d, vec![read::Reading { charging: None, ..reading("alpha", Kind::Headset, Some(50)) }], Source::Others);
        for _ in 0..5 {
            merge(&mut d, vec![reading("air", Kind::Mouse, Some(80))]);
        }
        assert_eq!(d.iter().filter(|d| d.known()).count(), 2);
        // One that sleeps stays for a while, one that was unplugged goes at once.
        let quiet = |key| read::Reading { percent: None, ..reading(key, Kind::Headset, None) };
        super::merge(&mut d, vec![quiet("alpha")], Source::Others);
        assert!(d.iter().any(|d| d.key == "alpha" && d.known()));
        super::merge(&mut d, vec![], Source::Others);
        assert_eq!(d.iter().map(|d| &d.key[..]).collect::<Vec<_>>(), ["air"]);
        // Without a word from the device: it charges when the level climbs.
        for (percent, charging) in [(50, false), (51, false), (52, true), (53, true), (52, false), (90, false)] {
            super::merge(&mut d, vec![read::Reading { charging: None, ..reading("alpha", Kind::Headset, Some(percent)) }], Source::Others);
            assert_eq!(d.iter().find(|d| d.key == "alpha").map(|d| d.charging), Some(charging), "{percent}");
        }
    }

    #[test]
    fn a_device_that_answers_both_is_there_once() {
        let path = r"\\?\HID#VID_1532&PID_00A4&MI_00#7&1";
        let mut d = Vec::new();
        merge(&mut d, vec![reading(path, Kind::Mouse, None)]);
        super::merge(&mut d, vec![reading("5426:164:a", Kind::Mouse, Some(57)), reading("5426:165:b", Kind::Keyboard, Some(90))], Source::Others);
        assert_eq!(d.iter().filter(|d| d.known()).count(), 2);
        merge(&mut d, vec![reading(path, Kind::Mouse, Some(57))]);
        assert_eq!(d.iter().map(|d| &d.key[..]).collect::<Vec<_>>(), [path, "5426:165:b"]);
    }

    #[test]
    fn a_device_goes_after_three_misses_and_moves_without_a_double() {
        let mut d = Vec::new();
        merge(&mut d, vec![reading("air", Kind::Mouse, Some(80)), reading("inzone", Kind::Headset, None)]);
        assert_eq!(d.iter().filter(|d| d.known()).count(), 1);
        for left in [1, 1, 0] {
            merge(&mut d, vec![reading("inzone", Kind::Headset, None)]);
            assert_eq!(d.iter().filter(|d| d.known()).count(), left);
        }
        merge(&mut d, vec![reading("air", Kind::Mouse, Some(79))]);
        d.iter_mut().for_each(|d| d.told = true);
        merge(&mut d, vec![reading("cable", Kind::Mouse, Some(79))]);
        let mice: Vec<_> = d.iter().filter(|d| d.kind == Kind::Mouse).collect();
        assert!(mice.len() == 1 && mice[0].key == "cable" && mice[0].told);
    }
}
