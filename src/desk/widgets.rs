//! The clock, the date, the prayer times, the adhkar, the verse and the
//! hadith on the desktop: each has a small window of its own on each screen,
//! drawn when something about it changes. All of it belongs to the thread
//! that keeps the desktop.
use super::*;
use crate::calendar::{self, arabic};
use crate::face::{Face, Hand, Scene, Spot, ITEMS};
use crate::ink::{Color, Taste};
use crate::prayer::{Reckoning, Today};
use crate::texts::{self, Hadith, Verse, VERSES};
use crate::voice::{self, Heard, Playing, What};
use crate::wall::{Lies, Soft, Wall as Paper};
use crate::{numbers, plate, setup, snow};
use std::cell::RefCell;
use std::hash::{BuildHasher, Hash, Hasher};
use std::time::{Duration, Instant};
use windows::core::{implement, Ref, Result};
use windows::Win32::Foundation::POINTL;
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::Ole::{IDropTarget, IDropTarget_Impl, RegisterDragDrop, RevokeDragDrop, DROPEFFECT, DROPEFFECT_NONE};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_LBUTTON, VK_RBUTTON};

const MINUTE: f64 = 60e3;
const DAY: f64 = 864e5;
/// The pill of the adhkar takes so long to open.
const GROWS: f32 = 0.3;

thread_local! {
    /// What the mouse did, until the loop has time for it: a window can hear
    /// of something while another one is being drawn.
    static MOUSE: RefCell<Vec<(HWND, u32, WPARAM, LPARAM)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        // It is set where the pointer moves.
        WM_SETCURSOR => return 1,
        WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_MOUSEWHEEL | WM_CAPTURECHANGED => {
            MOUSE.with_borrow_mut(|m| m.push((window, message, w, l)));
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(window, message, w, l)
}

/// A file that is dragged over a widget is on its way to the desktop below.
#[implement(IDropTarget)]
struct Passes {
    window: usize,
    shared: Arc<Shared>,
}

impl IDropTarget_Impl for Passes_Impl {
    fn DragEnter(&self, _: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        unsafe { *effect = DROPEFFECT_NONE };
        pass(&self.shared, self.window as HWND, Vec::new());
        Ok(())
    }

    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        unsafe { *effect = DROPEFFECT_NONE };
        Ok(())
    }

    fn DragLeave(&self) -> Result<()> {
        Ok(())
    }

    fn Drop(&self, _: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        unsafe { *effect = DROPEFFECT_NONE };
        Ok(())
    }
}

fn window(shared: &Arc<Shared>) -> HWND {
    let class = wide("FlixDeskWidget");
    unsafe {
        let own = GetModuleHandleW(std::ptr::null());
        let mut c: WNDCLASSW = std::mem::zeroed();
        (c.lpszClassName, c.hInstance, c.style) = (class.as_ptr(), own, CS_DBLCLKS);
        c.lpfnWndProc = Some(procedure);
        // The second time it is there already.
        RegisterClassW(&c);
        let w = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class.as_ptr(), wide("Flix Desk").as_ptr(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), own, std::ptr::null());
        let yes = 1i32;
        DwmSetWindowAttribute(w, DWMWA_EXCLUDED_FROM_PEEK as u32, (&raw const yes).cast(), 4);
        let target: IDropTarget = Passes { window: w as usize, shared: shared.clone() }.into();
        let _ = RegisterDragDrop(windows::Win32::Foundation::HWND(w), &target);
        w
    }
}

fn destroy(window: HWND) {
    unsafe {
        let _ = RevokeDragDrop(windows::Win32::Foundation::HWND(window));
        DestroyWindow(window);
    }
}

/// Where a picture begins from above: a row for each of its columns, or
/// i32::MAX. Its shadow doesn't count, and neither does what is small beside
/// it: the drops of water around the digits, or a line of small text.
fn outline(pixels: &[[u8; 4]], width: usize) -> Vec<i32> {
    let most = pixels.iter().map(|p| p[3]).max().unwrap_or(0) as u32;
    let solid: Vec<bool> = pixels.iter().map(|p| p[3] as u32 * 5 > most * 2).collect();
    let small = (pixels.len() / width.max(1)) as i32 / 8;
    let mut large = vec![false; pixels.len()];
    let mut seen = vec![false; pixels.len()];
    for from in 0..pixels.len() {
        if !solid[from] || seen[from] {
            continue;
        }
        // All that hangs together with it.
        let mut part = vec![from];
        seen[from] = true;
        let (mut l, mut t, mut r, mut b) = (i32::MAX, i32::MAX, 0, 0);
        let mut n = 0;
        while n < part.len() {
            let (x, y) = (part[n] % width, part[n] / width);
            (l, t, r, b) = (l.min(x as i32), t.min(y as i32), r.max(x as i32), b.max(y as i32));
            for (near, is) in [(part[n].wrapping_sub(1), x > 0), (part[n] + 1, x + 1 < width), (part[n].wrapping_sub(width), y > 0), (part[n] + width, part[n] + width < pixels.len())] {
                if is && solid[near] && !seen[near] {
                    seen[near] = true;
                    part.push(near);
                }
            }
            n += 1;
        }
        if (r - l).max(b - t) >= small {
            part.iter().for_each(|i| large[*i] = true);
        }
    }
    let there = |i: usize| large.get(i).is_some_and(|l| *l);
    let mut out = vec![i32::MAX; width];
    // Row by row, as it lies in memory.
    let mut left = width;
    for i in 0..pixels.len() {
        let x = i % width;
        if out[x] == i32::MAX && there(i) && there(i + width) {
            out[x] = (i / width) as i32;
            left -= 1;
            if left == 0 {
                break;
            }
        }
    }
    out
}

/// One of them on one screen.
struct Shown {
    window: HWND,
    at: (i32, i32),
    /// The buttons, in pixels of the window.
    spots: Vec<(Spot, [f32; 4])>,
    /// Pixels of the window for one of its picture.
    zk: f32,
    /// Everything it was drawn from.
    of: u64,
    /// Its `outline`, for the snow; only the clock has one.
    top: Vec<i32>,
}

impl Shown {
    /// Snow lies on the clock, wherever that is now.
    fn snows(&self, screen: &Screen) {
        if !self.top.is_empty() {
            let there = self.top.iter().map(|y| if *y == i32::MAX { *y } else { *y + self.at.1 }).collect();
            snow::clock(&screen.name, Some((self.at.0, there)));
        }
    }
}

/// What the glass clock was cut from.
struct Ground {
    of: String,
    land: Option<numbers::Land>,
    back: numbers::Back,
}

struct Side {
    screen: Screen,
    /// Pixels of the screen for one of a page.
    k: f32,
    wall: super::Wall,
    softs: Vec<(u32, Soft)>,
    ground: Option<Ground>,
    items: HashMap<&'static str, Shown>,
    /// How far the pill is open, and moved to the side, from 0 to 1.
    open: f32,
    shift: f32,
}

/// A thing before it has its place. All in pixels of a page.
struct Put {
    name: &'static str,
    face: Option<Face>,
    z: f32,
    w: f32,
    h: f32,
    x: f32,
    y: f32,
    free: bool,
}

#[derive(PartialEq, Clone, Copy)]
enum Recited {
    Verse(usize),
    Adhkar,
}

struct Sound {
    what: Recited,
    id: u32,
    _playing: Playing,
}

pub struct Widgets {
    shared: Arc<Shared>,
    sides: HashMap<String, Side>,
    desk: settings::Desk,
    english: bool,
    taste: Taste,
    dock: Value,
    kept: Value,
    verse: Option<Verse>,
    hadith: Option<Hadith>,
    /// The thing under the pointer, and its button.
    over: Option<(String, &'static str, Option<Spot>)>,
    down: Option<Spot>,
    sound: Option<Sound>,
    sounds: u32,
    loud: Arc<AtomicU32>,
    goes_on: Arc<AtomicBool>,
    unkept: Option<Instant>,
    moved: Option<Instant>,
    toast: Option<(HWND, Instant)>,
    tip: Option<HWND>,
    tip_at: Option<Instant>,
    /// Everything is as it should be but not drawn yet.
    pub stale: bool,
    pub hidden: bool,
    minute: i64,
    asked: Option<Instant>,
}

/// The time as clocks here show it, counted from 1970.
fn local(now: f64) -> f64 {
    now + calendar::ahead(None, now)
}

fn random(n: usize) -> usize {
    std::hash::RandomState::new().hash_one(0) as usize % n.max(1)
}

impl Widgets {
    pub fn new(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            sides: HashMap::new(),
            desk: settings::Settings::defaults().desk,
            english: false,
            taste: Taste::default(),
            dock: Value::Null,
            kept: json!({}),
            verse: None,
            hadith: None,
            over: None,
            down: None,
            sound: None,
            sounds: 0,
            loud: Arc::new(AtomicU32::new(80)),
            goes_on: Arc::default(),
            unkept: None,
            moved: None,
            toast: None,
            tip: None,
            tip_at: None,
            stale: true,
            hidden: false,
            minute: 0,
            asked: None,
        }
    }

    pub fn windows(&self) -> Vec<HWND> {
        self.sides.values().flat_map(|s| s.items.values().map(|i| i.window)).collect()
    }

    fn reads(&self) -> impl Fn(&str) -> Option<String> {
        let app = self.shared.app.clone();
        move |name: &str| String::from_utf8(app.asset_resolver().get(name.into())?.bytes).ok()
    }

    /// The settings, the screens or the wallpapers may be new.
    pub fn set(&mut self, screens: &HashMap<String, Screen>) {
        let (desk, lang, dock, text) = self.shared.settings.lock().unwrap().clone();
        (self.english, self.dock) = (lang == "en", dock);
        self.taste = Taste { font: text.font, weight: text.weight };
        self.goes_on.store(desk.continuous, Ordering::Relaxed);
        // Another city or another method: its times are asked for at once.
        if (&self.desk.place, &self.desk.prayer_method, &self.desk.prayer_source) != (&desk.place, &desk.prayer_method, &desk.prayer_source) {
            self.asked = None;
        }
        self.desk = desk;
        if self.sound.as_ref().is_some_and(|s| if s.what == Recited::Adhkar { !self.desk.reminders.on || !self.desk.adhkar } else { !self.desk.verse.on }) {
            self.sound = None;
        }
        self.sides.retain(|label, side| {
            let keep = screens.contains_key(label);
            if !keep {
                snow::clock(&side.screen.name, None);
                side.items.drain().for_each(|(_, i)| destroy(i.window));
            }
            keep
        });
        // All the old names before any new one: two screens may have swapped.
        for side in screens.iter().filter_map(|(label, s)| self.sides.get(label).filter(|side| side.screen.name != s.name)) {
            snow::clock(&side.screen.name, None);
        }
        for (label, screen) in screens {
            let wall = self.shared.walls.lock().unwrap().get(label).cloned().unwrap_or_default();
            let k = crate::over::scale(screen) as f32;
            match self.sides.get_mut(label) {
                Some(side) if side.wall == wall && side.screen == *screen && side.k == k => {}
                Some(side) => {
                    if side.screen.name != screen.name {
                        side.items.values().filter(|_| !self.hidden).for_each(|i| i.snows(screen));
                    }
                    (side.wall, side.screen, side.k) = (wall, screen.clone(), k);
                    side.softs.clear();
                    side.ground = None;
                }
                None => drop(self.sides.insert(label.clone(), Side { screen: screen.clone(), k, wall, softs: Vec::new(), ground: None, items: HashMap::new(), open: 0.0, shift: 0.0 })),
            }
        }
        self.kept_changed();
        self.stale = true;
    }

    pub fn kept_changed(&mut self) {
        let volume = self.unkept.map(|_| (self.kept["volume"].clone(), self.kept["muted"].clone()));
        self.kept = self.shared.kept.lock().unwrap().clone();
        if let Some((volume, muted)) = volume {
            (self.kept["volume"], self.kept["muted"]) = (volume, muted);
        }
        self.loud.store(self.volume(), Ordering::Relaxed);
        // Somebody turned the page.
        if let Some(Sound { what: Recited::Verse(i), .. }) = self.sound {
            if self.kept["verse"] != i {
                self.sound = None;
            }
        }
        self.stale = true;
    }

    fn keep(&mut self, patch: Value) {
        if let Value::Object(patch) = patch {
            let _ = self.shared.keep(patch);
        }
        self.kept_changed();
    }

    fn volume(&self) -> u32 {
        if self.kept["muted"] == true { 0 } else { self.kept["volume"].as_f64().unwrap_or(80.0) as u32 }
    }

    fn set_volume(&mut self, v: i32, muted: bool) {
        let v = v.clamp(0, 100);
        // Silence keeps the last level, so that the sound can come back.
        self.kept["muted"] = (muted || v == 0).into();
        if !muted && v > 0 {
            self.kept["volume"] = v.into();
        }
        self.loud.store(self.volume(), Ordering::Relaxed);
        self.unkept = Some(Instant::now() + Duration::from_millis(250));
        self.stale = true;
    }

    // ================= what is shown =================
    /// Once a minute, and when a setting changed.
    pub fn turn(&mut self) {
        let now = calendar::now();
        self.minute = (now / MINUTE) as i64;
        self.stale = true;
        if self.sides.is_empty() {
            return;
        }
        if self.desk.verse.on && !matches!(self.sound, Some(Sound { what: Recited::Verse(_), .. })) {
            let mode = self.desk.verse_mode.clone();
            let every = if mode == "daily" { 1440 } else { self.desk.verse_every.max(1) };
            let slot = format!("{mode} {every} {}", (local(now) / MINUTE / every as f64).floor());
            if self.kept["slot"] != slot.as_str() || self.kept["verse"].is_null() {
                let next = match mode.as_str() {
                    "khatma" => self.kept["khatma"].as_u64().unwrap_or(0) as usize,
                    "daily" => self.one(Some((local(now) / DAY).floor() as i64)),
                    _ => self.one(None),
                };
                self.keep(json!({ "slot": slot, "verse": next }));
                self.read_to(next);
            }
        }
        if self.desk.hadith.on {
            let mode = self.desk.hadith_mode.clone();
            let every = if mode == "daily" { 1440 } else { self.desk.hadith_every.max(1) };
            let turn = (local(now) / MINUTE / every as f64).floor() as i64;
            let slot = format!("{mode} {every} {turn}");
            if self.kept["hadithSlot"] != slot.as_str() || self.kept["hadith"].is_null() {
                let was = self.kept["hadith"].as_i64().unwrap_or(0);
                if let Some(now) = texts::hadith(&self.reads(), was, 0, false) {
                    let mut k = if mode == "daily" { texts::of_day(turn, now.of) } else { random(now.of) };
                    if k == now.index && !self.kept["hadith"].is_null() {
                        k = (k + 1) % now.of;
                    }
                    if let Some(new) = texts::hadith(&self.reads(), was, k as i64 - now.index as i64, false) {
                        self.keep(json!({ "hadith": new.id, "hadithSlot": slot }));
                    }
                }
            }
        }
        self.announce(now);
        self.times(now);
    }

    /// Every second: is it another minute?
    pub fn tick(&mut self) {
        if (calendar::now() / MINUTE) as i64 != self.minute {
            self.turn();
        }
    }

    /// A verse for a day, or any other than the one that is shown.
    fn one(&self, day: Option<i64>) -> usize {
        let pool = if self.desk.verse_short { texts::short_ones(&self.reads()) } else { Vec::new() };
        let n = if pool.is_empty() { VERSES } else { pool.len() };
        let of = |k: usize| pool.get(k).copied().unwrap_or(k);
        match day {
            Some(day) => of(texts::of_day(day, n)),
            None => (0..20).map(|_| of(random(n))).find(|i| self.kept["verse"] != *i).unwrap_or(0),
        }
    }

    /// Reading on in a khatma moves it forward.
    fn read_to(&mut self, i: usize) {
        if self.desk.verse_mode != "khatma" || i as u64 + 1 <= self.kept["khatma"].as_u64().unwrap_or(0) {
            return;
        }
        if i + 1 < VERSES {
            return self.keep(json!({ "khatma": i + 1 }));
        }
        let count = self.kept["khatmaCount"].as_u64().unwrap_or(0) + 1;
        self.keep(json!({ "khatma": 0, "khatmaCount": count }));
        self.say(if self.english { "You have completed the Quran, may Allah accept it from you. A new khatma begins now." } else { "أتممت ختم القرآن، تقبّل الله منك. تبدأ الآن ختمة جديدة." }, 5000);
    }

    /// A notification of Windows when a prayer's time comes.
    fn announce(&mut self, now: f64) {
        let Some(r) = Some(&self.desk).filter(|d| d.prayer_notify).and_then(Reckoning::new) else { return };
        let today = r.today(&self.kept, now);
        let Some(i) = [5, 4, 3, 2, 0].into_iter().find(|i| today.times[*i] <= now && now < today.times[*i] + 5.0 * MINUTE) else { return };
        let at = today.times[i];
        if self.kept["announced"].as_f64() == Some(at) {
            return;
        }
        self.keep(json!({ "announced": at }));
        let name = r.name(i, at, self.english);
        let (title, text) = if self.english { (format!("Time for {name} prayer"), format!("Prayer times for {}", r.place.en)) } else { (format!("حان الآن وقت صلاة {name}"), format!("حسب توقيت {}", r.place.ar)) };
        crate::tell(&self.shared.app, title, text, true);
    }

    /// The official times, when a month of them is missing.
    fn times(&mut self, now: f64) {
        let patience = Duration::from_secs(600);
        if !(self.desk.prayers.on || self.desk.prayer_notify) || self.asked.is_some_and(|a| a.elapsed() < patience) {
            return;
        }
        let Some(r) = Reckoning::new(&self.desk) else { return };
        self.asked = Some(Instant::now());
        let (shared, kept) = (self.shared.clone(), self.kept.clone());
        std::thread::spawn(move || {
            if let (Some(table), _) = r.fetch(&kept, now) {
                let _ = shared.keep([("prayerTable".to_owned(), table)].into_iter().collect());
            }
        });
    }

    // ================= where it is =================
    /// Draws what is new. Nothing else does.
    pub fn refresh(&mut self) {
        self.stale = false;
        if self.hidden {
            return;
        }
        let english = self.desk.translation || self.english;
        if self.desk.verse.on {
            let i = self.kept["verse"].as_u64().unwrap_or(0) as usize;
            if self.verse.as_ref().is_none_or(|v| v.index != i || self.desk.translation && v.english.is_empty()) {
                self.verse = texts::verse(&self.reads(), i, self.desk.translation);
            }
        }
        if self.desk.hadith.on {
            let id = self.kept["hadith"].as_i64().unwrap_or(0);
            if self.hadith.as_ref().is_none_or(|h| h.id != id || english && h.english.is_empty() && h.english_from.is_empty()) {
                self.hadith = texts::hadith(&self.reads(), id, 0, english);
            }
        }
        let now = calendar::now();
        let prayers = Reckoning::new(&self.desk).map(|r| {
            let today = r.today(&self.kept, now);
            (r, today)
        });
        let mut sides = std::mem::take(&mut self.sides);
        for (label, side) in &mut sides {
            if self.side(label, side, now, prayers.as_ref()).is_err() {
                eprintln!("widgets: a screen could not be drawn");
            }
        }
        self.sides = sides;
    }

    fn hand(&self, label: &str, name: &str, open: f32) -> Hand {
        let mine = self.over.as_ref().filter(|(l, n, _)| l == label && *n == name);
        Hand {
            over: mine.and_then(|m| m.2),
            near: mine.is_some(),
            playing: matches!(self.sound, Some(Sound { what: Recited::Verse(_), .. })),
            reciting: self.sound.as_ref().is_some_and(|s| s.what == Recited::Adhkar),
            open: if name == "reminders" { open } else { 0.0 },
            volume: self.volume(),
        }
    }

    /// How far down things may go: the dock keeps its place free.
    fn floor(&self, screen: &Screen, tall: f32) -> f32 {
        let d = &self.dock;
        let on = d["monitor"].as_str().unwrap_or("primary");
        if d["on"] == false || !(on == "all" || on == screen.name || on == "primary" && screen.primary) {
            return tall - 40.0;
        }
        let place = d["places"][&screen.name][1].as_f64();
        let edge = d["sides"][&screen.name].as_str().unwrap_or(if place.is_some() { "" } else { d["edge"].as_str().unwrap_or("bottom") });
        let of = |k: &str| d[k].as_f64().unwrap_or(0.0) as f32;
        match place {
            // Dragged somewhere else it is only in the way in the lower part.
            Some(y) if edge.is_empty() && of("height") > 0.0 && y > 0.6 => (tall - 40.0).min(y as f32 * tall - of("thick") / 2.0 - 16.0),
            _ if edge == "bottom" => tall - (of("height") + 16.0).max(40.0),
            _ => tall - 40.0,
        }
    }

    fn side(&self, label: &str, side: &mut Side, now: f64, prayers: Option<&(Reckoning, Today)>) -> Result<()> {
        let (k, r) = (side.k, side.screen.work);
        let (wide, tall) = ((r.right - r.left) as f32 / k, (r.bottom - r.top).min(side.screen.height - 1) as f32 / k);
        let fit = (tall / 940.0).clamp(0.55, 1.0);
        let places = self.desk.places.get(&side.screen.name);
        let hands: Vec<Hand> = ITEMS.iter().map(|name| self.hand(label, name, side.open)).collect();
        let scene = |hand| Scene { desk: &self.desk, english: self.english, taste: &self.taste, now, prayers, kept: &self.kept, verse: self.verse.as_ref(), hadith: self.hadith.as_ref(), hand, room: (wide - 48.0) / fit + 48.0 };
        let cut = scene(&hands[0]).numbers();
        let mut puts = Vec::new();
        for (name, hand) in ITEMS.into_iter().zip(&hands) {
            let scene = scene(hand);
            let item = scene.item(name);
            if !item.on {
                continue;
            }
            let z = item.scale as f32 / 100.0 * fit;
            let face = if name == "clock" && cut { None } else { scene.draw(name)? };
            let (w, h) = face.as_ref().map_or((0.0, 0.0), |f| (f.picture.w * z, f.picture.h * z));
            puts.push(Put { name, face, z, w, h, x: (wide - w) / 2.0, y: 0.0, free: places.is_some_and(|p| p.contains_key(name)) });
        }
        // The date stands above the glass numbers: below them is the land.
        if let Some(d) = puts.iter().position(|p| p.name == "date" && !p.free).filter(|_| cut && puts[0].name == "clock") {
            let date = puts.remove(d);
            puts.insert(0, date);
        }
        flow(&mut puts, tall, cut);
        for p in puts.iter_mut().filter(|p| p.free) {
            let [x, y] = places.unwrap()[p.name].map(|v| v as f32);
            (p.x, p.y) = ((x * wide - p.w / 2.0).max(40.0 - p.w).min(wide - 40.0), (y * tall).max(0.0).min(tall - 40.0));
        }
        let mut numbers = None;
        if let Some(c) = puts.iter().position(|p| p.name == "clock").filter(|_| cut) {
            numbers = Some(self.cut(side, &mut puts, c, (wide, tall), scene(&hands[0]).time())?);
        }
        if let Some(p) = puts.iter_mut().find(|p| p.name == "reminders") {
            // Under the pointer it opens to the right and nothing else moves.
            let more = 184.0 * side.open * p.z;
            p.x += (side.shift * more / 2.0).min((wide - p.x - p.w - 8.0).max(0.0));
        }
        self.show(side, &puts, numbers, (r.left, r.top), &hands)
    }

    /// The glass clock goes down to the land of the wallpaper. What was put
    /// below it makes room for it.
    #[allow(clippy::type_complexity)]
    fn cut(&self, side: &mut Side, puts: &mut [Put], c: usize, (wide, tall): (f32, f32), (hours, minutes): (String, String)) -> Result<(numbers::Size, f32, String)> {
        const GAP: f32 = 14.0;
        let text = format!("{hours}:{minutes}");
        let long = numbers::row(&text).1;
        let (k, free) = (side.k, puts[c].free);
        let mut unit = 84.0 * puts[c].z;
        let mut w = long * unit;
        let mut x = if free { (self.desk.places[&side.screen.name]["clock"][0] as f32 * wide - w / 2.0).max(40.0 - w).min(wide - 40.0) } else { (wide - w) / 2.0 };
        let (mut y, mut room, mut below) = (puts[c].y, self.floor(&side.screen, tall), Vec::new());
        for i in (0..puts.len()).filter(|i| *i != c) {
            let b = &puts[i];
            if b.h == 0.0 {
                continue;
            }
            let beside = b.x + b.w < x || b.x > x + w;
            if !b.free {
                if !free {
                    if b.name != "date" {
                        room -= b.h + 16.0;
                    }
                } else if !beside && b.y > y + 20.0 {
                    room = room.min(b.y - 16.0);
                }
            } else if !beside && b.name == "date" && b.y + b.h > y && b.y < y + unit * numbers::LEAST + 90.0 && free {
                let high = b.h;
                puts[i].y = y;
                y += high + GAP;
            } else if !beside && b.y >= y {
                below.push(i);
            }
        }
        // The highest column is what the numbers have to leave room for.
        below.sort_by(|a, b| puts[*a].y.total_cmp(&puts[*b].y));
        room -= stacked(puts, &below, GAP) + y;
        // Without the room for numbers this wide they are smaller.
        if room < unit * numbers::LEAST {
            unit = (unit * 0.45).max(room / numbers::LEAST);
            x += (w - long * unit) / 2.0;
            w = long * unit;
        }
        let lies = Lies { path: side.wall.path.clone(), position: side.wall.position, color: side.wall.color, screen: (side.screen.width, side.screen.height), offset: (side.screen.offset[0], side.screen.offset[1]) };
        let (mid, top, unit_k) = (((x + w / 2.0) * k).round(), (y * k).round(), unit * k);
        let most = (room * k).min(unit_k * 5.4).max(unit_k);
        let of = format!("{} {unit_k} {mid} {top} {}", self.desk.clock_style, most.round());
        if side.ground.as_ref().is_none_or(|g| g.of != of) {
            let paper = Paper::open(&lies);
            side.ground = Some(Ground { of, land: numbers::land(&paper, unit_k, mid, top, tall * k), back: numbers::Back::new(&paper, &self.desk.clock_style, unit_k, mid, top, most) });
        }
        let land = side.ground.as_ref().unwrap().land.as_ref();
        let left = mid - long * unit_k / 2.0;
        let size = numbers::size(&self.desk.clock_style, &text, unit_k, left, room * k, land);
        (puts[c].w, puts[c].h) = (w, size.h / k);
        if !free {
            flow(puts, tall, true);
        }
        (puts[c].x, puts[c].y) = (left / k, y);
        make_room(puts, &below, y + size.h / k + GAP, GAP);
        Ok((size, unit_k, text))
    }

    fn show(&self, side: &mut Side, puts: &[Put], numbers: Option<(numbers::Size, f32, String)>, (left, top): (i32, i32), hands: &[Hand]) -> Result<()> {
        let k = side.k;
        // The wallpaper is opened once for all that need it, if one does.
        let mut blurs: Vec<u32> = puts.iter().filter(|p| p.face.as_ref().is_some_and(|f| !f.picture.glass.is_empty())).map(|p| self.item(p.name).blur).filter(|b| *b > 0).collect();
        blurs.sort_unstable();
        blurs.dedup();
        side.softs.retain(|(b, _)| blurs.contains(b));
        blurs.retain(|b| !side.softs.iter().any(|s| s.0 == *b));
        if !blurs.is_empty() {
            let lies = Lies { path: side.wall.path.clone(), position: side.wall.position, color: side.wall.color, screen: (side.screen.width, side.screen.height), offset: (side.screen.offset[0], side.screen.offset[1]) };
            let paper = Paper::open(&lies);
            let r = side.screen.work;
            side.softs.extend(blurs.into_iter().map(|b| (b, paper.soft(r.right - r.left, r.bottom - r.top, b as f32 * k))));
        }
        let icons = self.shared.icons.lock().unwrap().clone();
        let settings = serde_json::to_string(&settings::Desk { places: HashMap::new(), ..self.desk.clone() }).unwrap_or_default();
        let now = calendar::now();
        let mut there = Vec::new();
        for p in puts {
            let mut hash = std::hash::DefaultHasher::new();
            (&settings, self.english, &self.taste.font, self.taste.weight, (p.z * k).to_bits(), side.wall.version).hash(&mut hash);
            let hand = &hands[ITEMS.iter().position(|n| *n == p.name).unwrap()];
            if let (Some((size, unit, text)), "clock") = (&numbers, p.name) {
                let of = |c: &str| { let c = Color::read(c).0; [c & 255, c >> 8 & 255, c >> 16 & 255].map(|v| v as f32) };
                let clock = numbers::Clock { style: &self.desk.clock_style, text, unit: *unit, left: p.x * k, top: (p.y * k).round(), scale: k, ink: of(&self.desk.color), other: of(&self.desk.accent), alpha: self.desk.clock.opacity as f32 / 100.0 };
                (text, clock.left.to_bits(), clock.top.to_bits(), size.h.to_bits(), unit.to_bits()).hash(&mut hash);
                size.each.iter().for_each(|v| v.to_bits().hash(&mut hash));
                there.push("clock");
                let of = hash.finish();
                if side.items.get("clock").is_some_and(|s| s.of == of) {
                    continue;
                }
                let ground = side.ground.as_ref().unwrap();
                if let Some((plate, x, y)) = numbers::draw(&clock, size, &ground.back, ground.land.as_ref()) {
                    self.put(side, "clock", plate, (left + x, top + y), Vec::new(), k, of);
                }
                continue;
            }
            let Some(face) = &p.face else { continue };
            there.push(p.name);
            let zk = p.z * k;
            let o = face.picture.pad * zk;
            let (x, y) = ((p.x * k - o).round() as i32, (p.y * k - o).round() as i32);
            // The icons that its glass lies over, in pixels of the window.
            let size = face.picture.size(zk);
            let glass = !face.picture.glass.is_empty() && self.item(p.name).blur > 0;
            let holes: Vec<[f32; 4]> = icons.iter().map(|i| [i[0] - left - x, i[1] - top - y, i[2] - left - x, i[3] - top - y]).filter(|i| glass && i[0] < size.0 && i[2] > 0 && i[1] < size.1 && i[3] > 0).map(|i| [i[0] as f32 + 3.0 * k, i[1] as f32 + k, i[2] as f32 - 3.0 * k, i[3] as f32 - 5.0 * k]).collect();
            format!("{hand:?} {holes:?}").hash(&mut hash);
            if glass {
                (x, y).hash(&mut hash);
            }
            match p.name {
                "clock" | "prayers" | "reminders" => (now / MINUTE) as i64,
                "date" => (local(now) / DAY) as i64,
                "verse" => self.kept["verse"].as_i64().unwrap_or(0),
                _ => self.kept["hadith"].as_i64().unwrap_or(0),
            }
            .hash(&mut hash);
            match p.name {
                "prayers" => self.kept["prayerTable"]["months"].to_string().hash(&mut hash),
                "reminders" => self.kept["adhkar"].to_string().hash(&mut hash),
                "verse" => (self.kept["favorites"].to_string(), self.kept["khatma"].as_i64()).hash(&mut hash),
                "hadith" => self.kept["hadiths"].to_string().hash(&mut hash),
                _ => {}
            }
            let of = hash.finish();
            if let Some(s) = side.items.get_mut(p.name).filter(|s| s.of == of) {
                let at = (left + x, top + y);
                if s.at != at {
                    s.at = at;
                    s.snows(&side.screen);
                    unsafe { SetWindowPos(s.window, std::ptr::null_mut(), at.0, at.1, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
                }
                continue;
            }
            let soft = side.softs.iter().find(|s| s.0 == self.item(p.name).blur).map(|s| &s.1);
            let behind = |px: f32, py: f32, _: f32| soft.map_or([0.0; 3], |s| s.at(x as f32 + px, y as f32 + py));
            let here = |px: f32, py: f32| {
                holes.iter().fold(1.0, |all: f32, [l, t, r, b]| {
                    // As if the hole were blurred a little.
                    let round = 12.0 * k;
                    let (dx, dy) = ((px - (l + r) / 2.0).abs() - (r - l) / 2.0 + round, (py - (t + b) / 2.0).abs() - (b - t) / 2.0 + round);
                    let out = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - round;
                    let v = (out / (18.0 * k) + 0.5).clamp(0.0, 1.0);
                    all * v * v * (3.0 - 2.0 * v)
                })
            };
            let Some(plate) = face.picture.draw(zk, &behind, &here) else { continue };
            let spots = face.spots.iter().map(|(s, at)| (*s, at.map(|v| v * zk + o))).collect();
            self.put(side, p.name, plate, (left + x, top + y), spots, zk, of);
        }
        side.items.retain(|name, i| {
            let keep = there.contains(name);
            if !keep {
                if !i.top.is_empty() {
                    snow::clock(&side.screen.name, None);
                }
                destroy(i.window);
            }
            keep
        });
        Ok(())
    }

    fn item(&self, name: &str) -> &settings::Item {
        match name {
            "clock" => &self.desk.clock,
            "date" => &self.desk.date,
            "prayers" => &self.desk.prayers,
            "reminders" => &self.desk.reminders,
            "verse" => &self.desk.verse,
            _ => &self.desk.hadith,
        }
    }

    fn put(&self, side: &mut Side, name: &'static str, mut plate: plate::Plate, at: (i32, i32), spots: Vec<(Spot, [f32; 4])>, zk: f32, of: u64) {
        let own = side.items.entry(name).or_insert_with(|| Shown { window: window(&self.shared), at, spots: Vec::new(), zk, of, top: Vec::new() });
        (own.at, own.spots, own.zk, own.of) = (at, spots, zk, of);
        if name == "clock" {
            let wide = plate.width as usize;
            own.top = outline(plate.pixels(), wide);
            own.snows(&side.screen);
        }
        #[cfg(test)]
        if std::env::var_os("GB_REAL").is_none() {
            return tests::DRAWN.with_borrow_mut(|d| d.push((name, at, (plate.width, plate.height), plate.bytes())));
        }
        plate.show(own.window, at, 1.0);
        if unsafe { IsWindowVisible(own.window) } == 0 {
            unsafe { ShowWindow(own.window, SW_SHOWNOACTIVATE) };
            self.shared.post(FRONT);
        }
    }

    /// The page is there instead, to arrange them, or is gone again.
    pub fn hide(&mut self, on: bool) {
        if self.hidden == on {
            return;
        }
        self.hidden = on;
        if on {
            self.over = None;
            self.untip();
            for w in self.windows() {
                unsafe { ShowWindow(w, SW_HIDE) };
            }
            for side in self.sides.values() {
                snow::clock(&side.screen.name, None);
            }
        } else {
            self.refresh();
            // One that is as it was isn't drawn again.
            for side in self.sides.values() {
                side.items.values().for_each(|i| i.snows(&side.screen));
            }
            for w in self.windows() {
                unsafe { ShowWindow(w, SW_SHOWNOACTIVATE) };
            }
        }
    }

    // ================= the mouse =================
    /// Everything that the mouse did since the last time.
    pub fn mouse(&mut self) {
        loop {
            let all = MOUSE.with_borrow_mut(std::mem::take);
            if all.is_empty() {
                return;
            }
            for (window, message, w, l) in all {
                self.heard(window, message, w, l);
            }
        }
    }

    fn whose(&self, window: HWND) -> Option<(String, &'static str)> {
        self.sides.iter().find_map(|(label, s)| s.items.iter().find(|(_, i)| i.window == window).map(|(name, _)| (label.clone(), *name)))
    }

    fn heard(&mut self, window: HWND, message: u32, w: WPARAM, l: LPARAM) {
        let Some((label, name)) = self.whose(window) else { return };
        let (mut x, mut y) = ((l & 0xFFFF) as i16 as i32, (l >> 16 & 0xFFFF) as i16 as i32);
        if message == WM_MOUSEWHEEL {
            let mut p = POINT { x, y };
            unsafe { ScreenToClient(window, &mut p) };
            (x, y) = (p.x, p.y);
        }
        let shown = &self.sides[&label].items[name];
        let on = |x: i32, y: i32| shown.spots.iter().find(|(_, [l, t, r, b])| (x as f32) >= *l && (x as f32) < *r && (y as f32) >= *t && (y as f32) < *b);
        let spot = on(x, y).map(|s| s.0);
        let level = shown.spots.iter().find(|s| s.0 == Spot::Volume).map(|(_, [l, _, r, _])| {
            // The bar is a little shorter than where it can be taken.
            let zk = shown.zk;
            ((x as f32 - l - 4.0 * zk) / (r - l - 34.0 * zk) * 100.0).round() as i32
        });
        match message {
            WM_MOUSEMOVE => {
                let near = !matches!(&self.over, Some((l, n, _)) if *l == label && *n == name);
                if near {
                    let mut track = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 };
                    unsafe { TrackMouseEvent(&mut track) };
                }
                let held = unsafe { [VK_LBUTTON, VK_RBUTTON].iter().any(|k| GetAsyncKeyState(*k as i32) < 0) };
                if spot.is_none_or(|s| s == Spot::Virtue) && !held && !self.shared.icons.lock().unwrap().is_empty() {
                    let (sx, sy) = (shown.at.0 + x, shown.at.1 + y);
                    if self.shared.icons.lock().unwrap().iter().any(|i| icons::holds(i, sx, sy)) {
                        // The icon below has the mouse, except on the buttons.
                        let buttons = shown.spots.iter().filter(|s| s.0 != Spot::Virtue).map(|(_, r)| [shown.at.0 + r[0] as i32, shown.at.1 + r[1] as i32, shown.at.0 + r[2] as i32, shown.at.1 + r[3] as i32]).collect();
                        return pass(&self.shared, window, buttons);
                    }
                }
                if self.down == Some(Spot::Volume) {
                    return self.set_volume(level.unwrap_or(80), false);
                }
                let hand = spot.is_some_and(|s| s != Spot::Virtue);
                unsafe { SetCursor(LoadCursorW(std::ptr::null_mut(), if hand { IDC_HAND } else { IDC_ARROW })) };
                let new = Some((label, name, spot));
                if self.over != new {
                    self.untip();
                    self.tip_at = spot.map(|_| Instant::now() + Duration::from_millis(600));
                    self.over = new;
                    self.stale = true;
                    self.moved.get_or_insert_with(Instant::now);
                }
            }
            WM_MOUSELEAVE => {
                if self.over.as_ref().is_some_and(|(l, n, _)| *l == label && *n == name) && self.down != Some(Spot::Volume) {
                    self.over = None;
                    self.untip();
                    self.stale = true;
                    self.moved.get_or_insert_with(Instant::now);
                }
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                self.untip();
                self.down = spot;
                match spot {
                    Some(Spot::Volume) => {
                        unsafe { SetCapture(window) };
                        self.set_volume(level.unwrap_or(80), false);
                    }
                    None | Some(Spot::Virtue) if message == WM_LBUTTONDBLCLK => crate::show(&self.shared.app, "desk"),
                    _ => {}
                }
            }
            WM_LBUTTONUP => {
                let down = self.down.take();
                if down == Some(Spot::Volume) {
                    unsafe { ReleaseCapture() };
                } else if down.is_some() && down == spot {
                    self.press(&label, down.unwrap());
                }
            }
            WM_CAPTURECHANGED => self.down = None,
            WM_MOUSEWHEEL if matches!(spot, Some(Spot::Volume | Spot::Mute)) => {
                let up = (w >> 16) as i16 > 0;
                self.set_volume(self.volume() as i32 + if up { 5 } else { -5 }, false);
            }
            _ => {}
        }
    }

    fn press(&mut self, label: &str, spot: Spot) {
        let en = self.english;
        let t = |ar: &'static str, other: &'static str| if en { other } else { ar };
        let hadith = matches!(&self.over, Some((_, "hadith", _)));
        let verse = self.kept["verse"].as_u64().unwrap_or(0) as usize;
        match spot {
            Spot::City => crate::show(&self.shared.app, "desk"),
            Spot::Adhkar => self.shared.open_sheet(label, "adhkar"),
            Spot::Tafsir => self.shared.open_sheet(label, if hadith { "meaning" } else { "tafsir" }),
            Spot::Read => self.shared.open_sheet(label, "read"),
            Spot::Listen => {
                if self.sound.take().is_none_or(|s| s.what != Recited::Adhkar) {
                    self.recite_adhkar();
                }
            }
            Spot::Play => {
                if self.sound.take().is_none_or(|s| s.what == Recited::Adhkar) {
                    self.recite(verse);
                }
            }
            Spot::Mute => {
                let kept = self.kept["volume"].as_f64().unwrap_or(80.0) as i32;
                if self.kept["muted"] == true { self.set_volume(if kept > 0 { kept } else { 60 }, false) } else { self.set_volume(kept, true) }
            }
            Spot::Prev | Spot::Next | Spot::Shuffle if hadith => {
                let Some(h) = &self.hadith else { return };
                let by = match spot {
                    Spot::Prev => -1,
                    Spot::Next => 1,
                    _ => 1 + random(h.of - 1) as i64,
                };
                if let Some(new) = texts::hadith(&self.reads(), h.id, by, false) {
                    self.keep(json!({ "hadith": new.id }));
                }
            }
            Spot::Prev if verse > 0 => self.keep(json!({ "verse": verse - 1 })),
            Spot::Next if verse + 1 < VERSES => {
                self.keep(json!({ "verse": verse + 1 }));
                self.read_to(verse + 1);
            }
            Spot::Shuffle => {
                let i = self.one(None);
                self.keep(json!({ "verse": i }));
            }
            Spot::Like => {
                let (key, id) = if hadith { ("hadiths", json!(self.hadith.as_ref().map_or(0, |h| h.id))) } else { ("favorites", json!(verse)) };
                let mut list = self.kept[key].as_array().cloned().unwrap_or_default();
                let was = list.len();
                list.retain(|i| *i != id);
                let removed = list.len() < was;
                if !removed {
                    list.insert(0, id);
                }
                self.keep(json!({ key: list }));
                self.say(if removed { t("أُزيلت من المفضلة", "Removed from favorites") } else { t("أُضيفت إلى المفضلة", "Added to favorites") }, 1800);
            }
            Spot::Copy => {
                let text = if hadith {
                    let Some(h) = &self.hadith else { return };
                    let more = if self.desk.translation && !h.english.is_empty() { format!("\n\n{}\n— {}", h.english, h.english_from) } else { String::new() };
                    format!("{}\n— {}{more}", h.text, h.from)
                } else {
                    let Some(v) = &self.verse else { return };
                    let from = if en { format!("{} {}:{}", v.names[1], v.surah + 1, v.ayah) } else { format!("سورة {}، الآية {}", v.names[0], v.ayah) };
                    let more = if self.desk.translation && !v.english.is_empty() { format!("\n\n{}", v.english) } else { String::new() };
                    format!("{} ﴿{}﴾\n— {from}{more}", v.text, arabic(&v.ayah.to_string()))
                };
                let done = crate::process::copy(&text).is_ok();
                self.say(if !done { t("تعذّر النسخ", "Couldn't copy") } else if hadith { t("نُسخ الحديث", "Hadith copied") } else { t("نُسخت الآية", "Verse copied") }, 1800);
            }
            Spot::Open => {
                if hadith {
                    crate::open_hadith(self.hadith.as_ref().map_or(0, |h| h.id as u32), en);
                } else if let Some(v) = &self.verse {
                    crate::open_verse(v.surah as u32 + 1, v.ayah as u32, en);
                }
            }
            _ => {}
        }
        self.stale = true;
        self.moved.get_or_insert_with(Instant::now);
    }

    // ================= the sound =================
    fn start(&mut self, what: Recited, how: What) {
        // The one before stops at once.
        self.sound = None;
        self.sounds += 1;
        let (id, shared) = (self.sounds, self.shared.clone());
        let playing = voice::play(how, self.loud.clone(), move |h| {
            shared.heard.lock().unwrap().push((id, h));
            shared.post(SOUND);
        });
        self.sound = Some(Sound { what, id, _playing: playing });
    }

    fn recite(&mut self, from: usize) {
        let reads = self.reads();
        let Some((starts, (id, folder))) = texts::starts(&reads).zip(texts::reciter(&reads, &self.desk.reciter)) else { return };
        let get = move |i: usize| {
            let surah = starts.partition_point(|s| *s <= i);
            let url = match folder.as_str() {
                Some(folder) => format!("https://everyayah.com/data/{folder}/{surah:03}{:03}.mp3", i - starts[surah - 1] + 1),
                None => format!("https://cdn.islamic.network/quran/audio/{folder}/{id}/{}.mp3", i + 1),
            };
            recitation(&setup::dir(), &url).ok()
        };
        let on = self.goes_on.clone();
        self.start(Recited::Verse(from), What::Verses(from, Box::new(move |i| (on.load(Ordering::Relaxed) && i + 1 < VERSES).then_some(i + 1)), Arc::new(get)));
    }

    fn recite_adhkar(&mut self) {
        let now = calendar::now();
        let prayers = Reckoning::new(&self.desk).map(|r| {
            let today = r.today(&self.kept, now);
            (r, today)
        });
        let evening = Scene { desk: &self.desk, english: false, taste: &self.taste, now, prayers: prayers.as_ref(), kept: &self.kept, verse: None, hadith: None, hand: &Hand::default(), room: 0.0 }.evening();
        let chosen = if evening { &self.desk.adhkar_evening } else { &self.desk.adhkar_morning };
        // With more than one they take turns by day.
        let can: Vec<&str> = chosen.iter().map(String::as_str).filter(|v| crate::recording::has(v, evening)).collect();
        let who = can.get(((local(now) / DAY) as usize).checked_rem(can.len()).unwrap_or(0)).copied().unwrap_or("alafasy");
        let name = format!("{}-{who}", if evening { "evening" } else { "morning" });
        let kind = name.clone();
        let reads = move |at: u64| crate::recording::part(&setup::dir(), &kind, Some(&format!("bytes={at}-"))).map(|(bytes, _, size)| (bytes, size));
        self.start(Recited::Adhkar, What::Long(name, Box::new(reads)));
    }

    pub fn sounded(&mut self) {
        let all = std::mem::take(&mut *self.shared.heard.lock().unwrap());
        for (id, h) in all {
            let Some(what) = self.sound.as_ref().filter(|s| s.id == id).map(|s| s.what) else { continue };
            match h {
                Heard::Began(i) => {
                    if let Recited::Verse(was) = what {
                        if was != i {
                            self.sound.as_mut().unwrap().what = Recited::Verse(i);
                            self.keep(json!({ "verse": i }));
                            self.read_to(i);
                        }
                    }
                }
                Heard::Over => self.sound = None,
                Heard::Failed => {
                    self.sound = None;
                    self.say(if self.english { "Couldn't play the sound. Check your internet connection" } else { "تعذّر تشغيل الصوت، تحقّق من اتصالك بالإنترنت" }, 3500);
                }
            }
            self.stale = true;
            self.moved.get_or_insert_with(Instant::now);
        }
    }

    // ================= what comes and goes =================
    /// When something is to be done next, if it isn't the mouse.
    pub fn due(&self) -> Option<Instant> {
        let moves = self.moved.map(|m| m + Duration::from_millis(15));
        [moves, self.unkept, self.tip_at, self.toast.map(|t| t.1)].into_iter().flatten().min()
    }

    pub fn on_time(&mut self) {
        let now = Instant::now();
        let past = |at: Option<Instant>| at.is_some_and(|a| a <= now);
        if past(self.moved.map(|m| m + Duration::from_millis(15))) {
            let step = now.duration_since(self.moved.unwrap()).as_secs_f32().min(0.05) / GROWS;
            let reciting = self.sound.as_ref().is_some_and(|s| s.what == Recited::Adhkar);
            let near = self.over.as_ref().filter(|o| o.1 == "reminders").map(|o| o.0.clone());
            let mut on = false;
            for (label, side) in &mut self.sides {
                let near = near.as_ref() == Some(label);
                let was = (side.open, side.shift);
                let go = |v: f32, on: bool| if on { (v + step).min(1.0) } else { (v - step).max(0.0) };
                side.open = go(side.open, near || reciting);
                // Closed it has nowhere to go.
                side.shift = if was.0 == 0.0 && near { 1.0 } else if near || side.open > 0.0 && !reciting { side.shift } else { go(side.shift, false) };
                on |= was != (side.open, side.shift);
            }
            self.moved = on.then_some(now);
            self.stale |= on;
        }
        if past(self.unkept) {
            self.unkept = None;
            let (volume, muted) = (self.kept["volume"].clone(), self.kept["muted"].clone());
            let mut patch = json!({ "muted": muted });
            if !volume.is_null() {
                patch["volume"] = volume;
            }
            self.keep(patch);
        }
        if past(self.toast.map(|t| t.1)) {
            unsafe { DestroyWindow(self.toast.take().unwrap().0) };
        }
        if past(self.tip_at) {
            self.tip_at = None;
            self.show_tip();
        }
    }

    fn untip(&mut self) {
        self.tip_at = None;
        if let Some(w) = self.tip.take() {
            unsafe { DestroyWindow(w) };
        }
    }

    /// A small dark box with words, for a moment.
    fn label(&self, text: &str, size: f32, k: f32, place: impl Fn(i32, i32) -> (i32, i32)) -> Option<HWND> {
        crate::ink::label(text, size, k, &self.taste, place)
    }

    fn say(&mut self, text: &str, ms: u64) {
        let on = self.over.as_ref().map(|o| &o.0).or(self.sides.keys().min());
        let Some((r, k)) = on.and_then(|l| self.sides.get(l)).map(|s| (s.screen.work, s.k)) else { return };
        let new = self.label(text, 14.0, k, |w, h| ((r.left + r.right - w) / 2, r.bottom - h - (40.0 * k) as i32));
        if let Some((old, _)) = std::mem::replace(&mut self.toast, new.map(|w| (w, Instant::now() + Duration::from_millis(ms)))) {
            unsafe { DestroyWindow(old) };
        }
    }

    fn show_tip(&mut self) {
        let Some((label, name, Some(spot))) = self.over.clone() else { return };
        let on = self.sound.as_ref().map(|s| s.what);
        let liked = |key: &str, id: Value| self.kept[key].as_array().is_some_and(|l| l.contains(&id));
        let hadith = name == "hadith";
        let (ar, en) = match spot {
            Spot::City | Spot::Adhkar | Spot::Volume => return,
            Spot::Virtue => ("حسب تقويم أم القرى، وقد يختلف يومًا عن رؤية الهلال في بلدك.", "By the Umm al-Qura calendar; it may differ by a day from the moon sighting where you are."),
            Spot::Listen if on == Some(Recited::Adhkar) => ("إيقاف", "Pause"),
            Spot::Listen => ("استمع إلى الأذكار", "Listen to the adhkar"),
            Spot::Mute if self.volume() == 0 => ("إلغاء الكتم", "Unmute"),
            Spot::Mute => ("كتم الصوت", "Mute"),
            Spot::Prev if hadith => ("الحديث السابق", "Previous hadith"),
            Spot::Next if hadith => ("الحديث التالي", "Next hadith"),
            Spot::Copy if hadith => ("نسخ الحديث", "Copy the hadith"),
            Spot::Tafsir if hadith => ("شرح الحديث", "What it means"),
            Spot::Shuffle if hadith => ("حديث آخر", "Another hadith"),
            Spot::Open if hadith => ("فتح الحديث في HadeethEnc.com", "Open the hadith on HadeethEnc.com"),
            Spot::Prev => ("الآية السابقة", "Previous verse"),
            Spot::Next => ("الآية التالية", "Next verse"),
            Spot::Play if matches!(on, Some(Recited::Verse(_))) => ("إيقاف التلاوة", "Stop the recitation"),
            Spot::Play => ("تشغيل التلاوة", "Play the recitation"),
            Spot::Copy => ("نسخ الآية", "Copy the verse"),
            Spot::Like if if hadith { liked("hadiths", self.kept["hadith"].clone()) } else { liked("favorites", self.kept["verse"].clone()) } => ("إزالة من المفضلة", "Remove from favorites"),
            Spot::Like => ("إضافة إلى المفضلة", "Add to favorites"),
            Spot::Tafsir => ("التفسير", "Tafsir"),
            Spot::Read => ("قراءة السورة كاملة", "Read the whole surah"),
            Spot::Shuffle => ("آية أخرى", "Another verse"),
            Spot::Open => ("فتح الآية في Quran.com", "Open the verse on Quran.com"),
        };
        let Some(side) = self.sides.get(&label) else { return };
        let Some(shown) = side.items.get(name) else { return };
        let Some((_, at)) = shown.spots.iter().find(|s| s.0 == spot) else { return };
        let (k, r) = (side.k, side.screen.work);
        let (middle, low, high) = (shown.at.0 + ((at[0] + at[2]) / 2.0) as i32, shown.at.1 + at[3] as i32, shown.at.1 + at[1] as i32);
        let gap = (8.0 * k) as i32;
        self.tip = self.label(if self.english { en } else { ar }, 12.0, k, |w, h| ((middle - w / 2).clamp(r.left + gap, (r.right - w - gap).max(r.left + gap)), if low + gap + h < r.bottom { low + gap } else { high - gap - h }));
    }
}

/// One under the other, and the verse and the hadith in the middle of what is left.
fn flow(puts: &mut [Put], tall: f32, cut: bool) {
    let mut y = tall * 0.045 + 20.0;
    let mut rest = Vec::new();
    for (i, p) in puts.iter_mut().enumerate() {
        if p.free {
            continue;
        }
        let first = i == 0;
        let before = match p.name {
            "date" if cut && first => 0.0,
            "date" => 6.0,
            "prayers" => 16.0,
            "reminders" => 10.0,
            "verse" | "hadith" => {
                rest.push(i);
                continue;
            }
            _ => 0.0,
        };
        p.y = y + before;
        y = p.y + p.h + if p.name == "date" && cut && first { 12.0 } else { 0.0 };
    }
    y += 20.0;
    let all: f32 = rest.iter().map(|i| puts[*i].h).sum();
    let more = ((tall - 20.0 - y - all) / rest.len().max(1) as f32).max(0.0);
    for i in rest {
        puts[i].y = y + more / 2.0;
        y += puts[i].h + more;
    }
}

/// Whether two things are over one another, and not side by side.
fn column(a: &Put, b: &Put) -> bool {
    a.x <= b.x + b.w && a.x + a.w >= b.x
}

/// How high the highest column of `below` is; `below` goes from the top down.
fn stacked(puts: &[Put], below: &[usize], gap: f32) -> f32 {
    let mut deep: Vec<f32> = Vec::new();
    for (n, &i) in below.iter().enumerate() {
        let over = (0..n).filter(|&m| column(&puts[below[m]], &puts[i])).map(|m| deep[m]).fold(0.0, f32::max);
        deep.push(puts[i].h + gap + over);
    }
    deep.into_iter().fold(0.0, f32::max)
}

/// Each of `below` goes down to under `top` and under what is in its own column.
fn make_room(puts: &mut [Put], below: &[usize], top: f32, gap: f32) {
    for (n, &i) in below.iter().enumerate() {
        let under = below[..n].iter().filter(|&&j| column(&puts[j], &puts[i])).map(|&j| puts[j].y + puts[j].h + gap).fold(top, f32::max);
        puts[i].y = puts[i].y.max(under);
    }
}

/// The mouse goes through a widget to the icon below it.
fn pass(shared: &Arc<Shared>, window: HWND, buttons: Vec<Place>) {
    if shared.through.swap(true, Ordering::AcqRel) {
        return;
    }
    let (shared, window) = (shared.clone(), window as usize);
    std::thread::spawn(move || {
        let on = |places: &[Place], x, y| places.iter().any(|p| icons::holds(p, x, y));
        let dragged = icons::let_through(window as HWND, |x, y| on(&shared.icons.lock().unwrap(), x, y) && !on(&buttons, x, y));
        shared.through.store(false, Ordering::Release);
        settled(&shared, dragged);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(name: &'static str, h: f32) -> Put {
        Put { name, face: None, z: 1.0, w: 100.0, h, x: 0.0, y: 0.0, free: false }
    }

    type Drawn = (&'static str, (i32, i32), (i32, i32), Vec<u8>);
    thread_local! {
        pub static DRAWN: RefCell<Vec<Drawn>> = const { RefCell::new(Vec::new()) };
    }

    /// A whole screen as it would be, without showing it. GB_WALL is a
    /// picture, GB_OUT where it goes, GB_DESK the settings that are other ones.
    #[test]
    #[ignore]
    fn a_whole_screen() {
        unsafe { OleInitialize(std::ptr::null()) };
        let app = tauri::Builder::default().any_thread().build(tauri::generate_context!()).unwrap();
        let mut all = serde_json::to_value(settings::Settings::defaults()).unwrap();
        let other: Value = std::env::var("GB_DESK").ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        for (k, v) in other["desk"].as_object().into_iter().flatten() {
            all["desk"][k] = v.clone();
        }
        all["lang"] = other["lang"].as_str().unwrap_or("ar").into();
        let all: settings::Settings = serde_json::from_value(all).unwrap();
        let dir = std::env::temp_dir().join("flix-desk-widgets");
        std::fs::create_dir_all(&dir).unwrap();
        let kept = json!({ "verse": 1524, "hadith": 2935, "volume": 80, "slot": "" });
        let shared = Arc::new(Shared { app: app.handle().clone(), settings: Mutex::new(part(&all)), kept: Mutex::new(kept), file: dir.join("desk.json"), shown: Mutex::default(), walls: Mutex::default(), icons: Mutex::new(vec![[540, 700, 616, 800]]), through: AtomicBool::new(false), thread: AtomicU32::new(0), arranging: AtomicBool::new(false), sheet: Mutex::default(), ready: Mutex::default(), heard: Mutex::default() });
        let r = |l, t, r, b| windows_sys::Win32::Foundation::RECT { left: l, top: t, right: r, bottom: b };
        let screen = Screen { offset: [0, 0], name: "1".into(), width: 1920, height: 1081, primary: true, rect: r(0, 0, 1920, 1080), work: r(0, 0, 1920, 1080) };
        shared.walls.lock().unwrap().insert("a".into(), Wall { path: std::env::var("GB_WALL").unwrap_or_default(), position: 4, color: 0x40_2010, version: 1 });
        let mut widgets = Widgets::new(shared);
        let screens: HashMap<String, Screen> = [("a".to_owned(), screen)].into();
        widgets.set(&screens);
        println!("scale {}", widgets.sides["a"].k);
        let time = |what: &str, widgets: &mut Widgets| {
            let begun = Instant::now();
            widgets.refresh();
            let new = DRAWN.with_borrow_mut(std::mem::take);
            println!("{what}: {:?} {:?}", begun.elapsed(), new.iter().map(|n| (n.0, n.1, n.2)).collect::<Vec<_>>());
            new
        };
        let mut drawn = time("first", &mut widgets);
        assert!(time("again", &mut widgets).is_empty());
        widgets.over = Some(("a".into(), "verse", Some(Spot::Mute)));
        drawn.extend(time("near", &mut widgets));
        widgets.over = Some(("a".into(), "reminders", Some(Spot::Listen)));
        widgets.moved = Some(Instant::now());
        for _ in 0..40 {
            std::thread::sleep(Duration::from_millis(16));
            widgets.on_time();
        }
        assert!(widgets.moved.is_none());
        drawn.extend(time("open", &mut widgets));
        // And snow on the clock.
        if let (Ok(to), Some((_, _, (w, h), bytes))) = (std::env::var("GB_OUT"), drawn.iter().find(|d| d.0 == "clock")) {
            let pixels: Vec<[u8; 4]> = bytes.chunks(4).map(|p| [p[0], p[1], p[2], p[3]]).collect();
            let (mut snow, heights) = snow::tests::on_a_clock(&outline(&pixels, *w as usize), *h, 240);
            for (i, p) in pixels.iter().enumerate() {
                let own = &mut snow[(i + 40 * *w as usize) * 4..][..4];
                let rest = 255 - own[3] as u32;
                (0..4).for_each(|n| own[n] = (own[n] as u32 + p[n] as u32 * rest / 255).min(255) as u8);
            }
            println!("snow on the clock: {w} {} {:?}", h + 60, heights.iter().map(|h| h.round() as i32).collect::<Vec<_>>());
            std::fs::write(format!("{to}/clock-snow.bin"), snow).unwrap();
        }
        if let Ok(to) = std::env::var("GB_OUT") {
            let paper = Paper::open(&Lies { path: std::env::var("GB_WALL").unwrap_or_default(), position: 4, color: 0x40_2010, screen: (1920, 1080), offset: (0, 0) });
            let mut all: Vec<u8> = paper.view([0.0, 0.0, 1920.0, 1080.0], 1920, 1080).pixels.iter().flat_map(|c| [c[0] as u8, c[1] as u8, c[2] as u8, 255]).collect();
            for name in ITEMS {
                let Some((_, (x, y), (w, h), bytes)) = drawn.iter().rfind(|d| d.0 == name) else { continue };
                for i in 0..(w * h) as usize {
                    let (px, py) = (x + i as i32 % w, y + i as i32 / w);
                    if (0..1920).contains(&px) && (0..1080).contains(&py) {
                        let (from, to) = (&bytes[i * 4..][..4], &mut all[((py * 1920 + px) * 4) as usize..][..4]);
                        for c in 0..3 {
                            to[c] = (from[c] as u32 + to[c] as u32 * (255 - from[3] as u32) / 255).min(255) as u8;
                        }
                    }
                }
            }
            std::fs::write(format!("{to}/desk-whole.bin"), all).unwrap();
        }
    }

    #[test]
    fn the_outline_is_that_of_what_is_seen() {
        let mut all = [[0u8; 4]; 6 * 8];
        let mut set = |x: usize, from: usize, to: usize, a: u8| (from..to).for_each(|y| all[y * 6 + x][3] = a);
        // A tall one with a shadow above, a low one, a speck over another, and
        // one that reaches the lower end.
        (set(0, 0, 2, 60), set(0, 2, 8, 200), set(1, 5, 7, 255));
        (set(2, 1, 2, 255), set(2, 4, 8, 255), set(3, 0, 8, 90), set(4, 7, 8, 255));
        assert_eq!(outline(&all, 6), [2, 5, 4, i32::MAX, i32::MAX, i32::MAX]);
        assert_eq!(outline(&[[0; 4]; 6], 3), [i32::MAX; 3]);
        // A digit of 20 by 50 in a picture of 64 rows, and a drop above it.
        let mut all = vec![[0u8; 4]; 40 * 64];
        (10..60).for_each(|y| (10..30).for_each(|x| all[y * 40 + x][3] = 200));
        (2..7).for_each(|y| (15..20).for_each(|x| all[y * 40 + x][3] = 255));
        let top = outline(&all, 40);
        assert!(top[10..30].iter().all(|y| *y == 10) && top[9] == i32::MAX && top[30] == i32::MAX);
    }

    #[test]
    fn what_is_side_by_side_stays_side_by_side() {
        let at = |name, x, y, h| Put { x, y, ..put(name, h) };
        // Two cards beside each other, and a third under the first one.
        let mut all = [at("verse", 0.0, 300.0, 200.0), at("hadith", 150.0, 300.0, 100.0), at("prayers", 20.0, 320.0, 50.0)];
        assert_eq!(stacked(&all, &[0, 1, 2], 14.0), 200.0 + 14.0 + 50.0 + 14.0);
        make_room(&mut all, &[0, 1, 2], 400.0, 14.0);
        assert_eq!(all.map(|p| p.y), [400.0, 400.0, 614.0]);
    }

    #[test]
    fn things_stand_one_under_the_other() {
        let mut all = [put("clock", 100.0), put("date", 20.0), put("prayers", 80.0), put("reminders", 36.0), put("verse", 300.0)];
        flow(&mut all, 1000.0, false);
        assert_eq!(all.iter().map(|p| p.y).collect::<Vec<_>>(), [65.0, 171.0, 207.0, 297.0, 353.0 + (1000.0 - 20.0 - 353.0 - 300.0) / 2.0]);
        // The date over the numbers, and two cards that share the rest.
        let mut all = [put("date", 20.0), put("clock", 100.0), put("verse", 200.0), put("hadith", 200.0)];
        flow(&mut all, 1000.0, true);
        assert_eq!(all.iter().map(|p| p.y).collect::<Vec<_>>(), [65.0, 97.0, 217.0 + 181.5 / 2.0, 217.0 + 181.5 * 1.5 + 200.0]);
    }
}
