//! What Notchi knows and thinks: the settings, the computer, the timers and
//! the lists, what it says and when, and what a press does. How it looks is
//! in pages.rs and shape.rs.
use super::pages::{sky, span, Look, PAGES};
use super::room::{self, Hour, Room};
use super::Shared;
use crate::calendar::{self, Kind};
use crate::ink::{Color, Photo, Taste};
use crate::prayer::{Reckoning, Today};
use crate::settings;
use crate::sky::Sky;
use crate::voice::{self, Playing};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::AtomicU32;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

pub const MINUTE: f64 = 60e3;
pub const HOUR: f64 = 3600e3;
pub const DAY: f64 = 864e5;

/// What something on a page does.
#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    Go(&'static str),
    Turn(i32),
    Settings,
    Pin,
    /// Something of the computer; the same and Notchi closes; and a switch.
    Do(&'static str),
    Leave(&'static str),
    Flip(&'static str),
    Media(&'static str),
    Slide(Slide),
    Kind(&'static str),
    Phase(&'static str),
    More(i32),
    Start,
    Again,
    Drink(i64),
    Goal(i64),
    Every(i64),
    Side(&'static str),
    ClearShelf,
    Copy(String),
    File(String, bool),
    Out(String),
    Field(&'static str),
    Tick(usize),
    /// A task or a reminder, by its place in the list.
    Forget(&'static str, usize),
    Month(i32),
    Hush,
    City,
    Ask(bool),
    RemindEvery(i64),
    /// At any moment between the two from the settings.
    RemindRandom,
    RemindAgain(bool),
    Allow,
    Privacy,
    Gone(Option<u32>),
    /// In the room: his bed, the lamp and the ball.
    Bed,
    Lamp,
    Curtains,
    Ball,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slide {
    Sound,
    Light,
    Seek,
    /// It only shows something.
    Nothing,
}

/// What others tell it, on whatever thread they are.
pub enum News {
    Pc(Map<String, Value>),
    Kept(Map<String, Value>),
    Key(String),
    Prayer,
    Weather((f64, f64), Option<Value>),
    Lyrics(String, Vec<(f64, String)>),
    Notes(Value),
    Devices(Value),
    /// He sleeps: one breath in pictures, each with its width and height.
    Asleep(Vec<(u32, u32, Vec<u8>)>),
    /// The sound of a prayer is over, or could not be played.
    Quiet(u32, bool),
}

/// Something that is said for a moment.
#[derive(Clone, Default)]
pub struct Said {
    pub icon: &'static str,
    pub logo: Value,
    pub title: String,
    pub text: String,
    pub art: bool,
    /// A volume or a brightness.
    pub level: Option<f64>,
    /// The newest of these is the only one that counts.
    pub key: &'static str,
    pub dhikr: bool,
    page: &'static str,
    /// What the person asked for, which is said always.
    own: bool,
    ring: bool,
    quiet: bool,
    ms: f64,
}

impl Said {
    /// Only the newest with this key counts.
    pub fn of(key: &'static str, icon: &'static str, title: &str, text: String) -> Self {
        Said { key, icon, title: title.into(), text, ms: 1600.0, ..Default::default() }
    }
}

pub struct Count {
    pub all: f64,
    left: f64,
    end: f64,
}

impl Count {
    fn new(minutes: f64) -> Self {
        Count { all: minutes * MINUTE, left: minutes * MINUTE, end: 0.0 }
    }

    pub fn rest(&self) -> f64 {
        if self.end > 0.0 { (self.end - calendar::now()).max(0.0) } else { self.left }
    }
}

pub struct Timers {
    pub kind: &'static str,
    pub phase: &'static str,
    round: i64,
    focus: Count,
    count: Count,
    sum: f64,
    from: f64,
}

impl Timers {
    pub fn of(&self, kind: &str) -> &Count {
        if kind == "count" { &self.count } else { &self.focus }
    }

    pub fn runs(&self, kind: &str) -> bool {
        if kind == "watch" { self.from > 0.0 } else { self.of(kind).end > 0.0 }
    }

    pub fn passed(&self) -> f64 {
        self.sum + if self.from > 0.0 { calendar::now() - self.from } else { 0.0 }
    }

    /// The one that runs, as a text for the small shape.
    pub fn running(&self) -> Option<String> {
        let first = [&self.focus, &self.count].into_iter().filter(|c| c.end > 0.0).min_by(|a, b| a.end.total_cmp(&b.end));
        first.map(|c| span(c.rest())).or_else(|| (self.from > 0.0).then(|| span(self.passed())))
    }
}

pub struct Shelf {
    pub side: &'static str,
    pub texts: Vec<String>,
    pub files: Vec<String>,
}

#[derive(Default)]
pub struct Outside {
    of: Option<(f64, f64)>,
    asked: Option<Instant>,
    pub busy: bool,
    pub all: Value,
}

#[cfg(test)]
impl Outside {
    pub fn at(&mut self, of: (f64, f64)) {
        (self.of, self.asked) = (Some(of), Some(Instant::now()));
    }
}

/// The words of a song with their times.
#[derive(Default)]
struct Sung {
    of: String,
    lines: Vec<(f64, String)>,
}

/// What is kept of the room while it is open.
#[derive(Default)]
pub struct Lives {
    /// He is on this computer; he is in his bed; he is held over it.
    pub there: bool,
    pub in_bed: bool,
    pub waits: bool,
    pub breath: Vec<Photo>,
    /// When he was first seen in it.
    pub lay_down: Option<Instant>,
    lamp: Option<bool>,
    /// Where the curtains were, whether they were pulled shut, and when.
    curtains: Option<(f32, bool, Instant)>,
    pushed: Option<Instant>,
}

pub struct Mind {
    pub lives: Lives,
    born: Instant,
    pub shared: Arc<Shared>,
    /// Notchi's settings, and what it needs of the others.
    pub c: Value,
    pub a: Value,
    desk: settings::Desk,
    pub english: bool,
    pub taste: Taste,
    pub look: Look,
    pub pc: Map<String, Value>,
    held: HashMap<&'static str, (Instant, Value)>,
    prayers: Value,
    /// What is kept: tasks, reminders, water and the shelf.
    pub n: Value,
    pub page: &'static str,
    pub open: bool,
    /// The pointer is on it.
    pub inside: bool,
    pub hidden: bool,
    pub gaming: bool,
    pub filled: bool,
    closed: Option<Instant>,
    /// It closes then, if nobody comes back.
    pub leaves: Option<Instant>,
    pub said: Option<Said>,
    waiting: VecDeque<Said>,
    pub says: Option<Instant>,
    /// Awake all of a sudden, until then.
    pub wide: Option<Instant>,
    pub timers: Timers,
    pub shelf: Shelf,
    pub copied: Option<String>,
    pub typing: Option<&'static str>,
    pub rolled: f32,
    pub month: i32,
    pub asking: bool,
    /// What is held of a slide, and where.
    pub drags: Option<(Slide, f32)>,
    pub photo: Option<(Photo, Photo)>,
    photo_of: i64,
    pub logos: RefCell<HashMap<String, Option<Photo>>>,
    pub sky: Outside,
    pub notes: Option<Value>,
    noted: Option<Instant>,
    newest: Option<f64>,
    devices: Value,
    devices_at: Option<Instant>,
    sung: Sung,
    song: String,
    pub song_at: Option<Instant>,
    /// Shows the moving edge that was changed just now, until then.
    pub tries: Option<Instant>,
    switched: Option<Instant>,
    told: f64,
    started: f64,
    glanced: Instant,
    glance: usize,
    dhikr_at: Option<Instant>,
    dhikr_gap: f64,
    last_dhikr: String,
    done: Vec<(Instant, Value)>,
    sound: Option<(u32, Playing)>,
    sounds: u32,
    ring: Option<Playing>,
    /// It has to be drawn anew: the page, or the small shape.
    pub fresh: bool,
    /// It asks the window for something: to be typed in, or to be left.
    pub wish: Vec<Wish>,
}

#[derive(PartialEq, Debug)]
pub enum Wish {
    Type(&'static str),
    /// The page came from this side.
    Paged(i32),
}

fn table() -> &'static Value {
    static ALL: OnceLock<Value> = OnceLock::new();
    ALL.get_or_init(|| serde_json::from_str(include_str!("text.json")).unwrap())
}

/// The picture of a program, which is kept as an address for pages.
pub fn logo(address: &str) -> Option<Photo> {
    Photo::read(&unbase64(address.split_once("base64,")?.1), 96)
}

fn unbase64(text: &str) -> Vec<u8> {
    let (mut out, mut sum, mut bits) = (Vec::new(), 0u32, 0);
    for c in text.bytes() {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => break };
        sum = sum << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((sum >> bits) as u8);
        }
    }
    out
}

/// The program's color and its lighter one, as in ui/accent.js and notch.css.
pub fn accents(accent: &str) -> (Color, Color) {
    let c = |a, b| (Color(a, 1.0), Color(b, 1.0));
    match accent {
        "blue" => c(0x2f7df6, 0x7dbcff),
        "yellow" => c(0xf5b800, 0xffd45c),
        "green" => c(0x20b254, 0x74e6a0),
        "purple" => c(0x8b5cf6, 0xc4a8ff),
        "red" => c(0xee3344, 0xff8088),
        own if own.starts_with('#') => {
            let rgb = Color::read(own).0;
            let [r, g, b] = [rgb >> 16 & 255, rgb >> 8 & 255, rgb & 255].map(|v| v as f64 / 255.0);
            let (top, low) = (r.max(g).max(b), r.min(g).min(b));
            let (d, mut l) = (top - low, (top + low) / 2.0);
            let h = if d == 0.0 { 0.0 } else if top == r { (g - b) / d % 6.0 } else if top == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
            let (h, s) = ((h * 60.0 + 360.0) % 360.0, if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) });
            let rgb = |l: f64| [0.0, 8.0, 4.0].map(|n: f64| { let k = (n + h / 30.0) % 12.0; l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).min(1.0).max(-1.0) });
            let bright = |l: f64| rgb(l).iter().zip([0.2126, 0.7152, 0.0722]).map(|(v, by)| by * if *v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }).sum::<f64>();
            while bright(l) < 0.13 && l < 0.95 {
                l += 0.01;
            }
            while bright(l) > 0.55 && l > 0.05 {
                l -= 0.01;
            }
            let mut light = (l + 0.15).min(0.9);
            while bright(light) > 0.72 && light > l {
                light -= 0.01;
            }
            let hex = |l: f64| rgb(l).iter().fold(0, |sum, v| sum << 8 | (v * 255.0).round().clamp(0.0, 255.0) as u32);
            c(hex(l), hex(light))
        }
        _ => c(0xff7a00, 0xffa040),
    }
}

#[cfg(test)]
impl Timers {
    /// As if its time was over.
    pub fn hurry(&mut self) {
        self.focus.end = 1.0;
    }
}

impl Mind {
    #[cfg(test)]
    pub fn dhikr_now(&mut self) {
        self.dhikr_at = None;
    }

    pub fn new(shared: Arc<Shared>) -> Self {
        let (a, _) = accents("");
        Self {
            lives: Lives::default(), born: Instant::now(),
            shared, c: Value::Null, a: Value::Null, desk: settings::Settings::defaults().desk, english: false, taste: Taste::default(),
            look: Look { back: Color(0, 1.0), ink: crate::ink::WHITE, a, a2: a, light: false },
            pc: Map::new(), held: HashMap::new(), prayers: json!({}), n: json!({}), page: "home", open: false, inside: false, hidden: false, gaming: false, filled: false,
            closed: None, leaves: None, said: None, waiting: VecDeque::new(), says: None, wide: None,
            timers: Timers { kind: "focus", phase: "focus", round: 0, focus: Count::new(25.0), count: Count::new(10.0), sum: 0.0, from: 0.0 },
            shelf: Shelf { side: "texts", texts: Vec::new(), files: Vec::new() }, copied: None, typing: None, rolled: 0.0, month: 0, asking: false, drags: None, photo: None, photo_of: 0,
            logos: RefCell::default(), sky: Outside::default(), notes: None, noted: None, newest: None, devices: Value::Null, devices_at: None, sung: Sung::default(), song: String::new(), song_at: None, tries: None, switched: None,
            told: calendar::now(), started: calendar::now(), glanced: Instant::now(), glance: 0, dhikr_at: None, dhikr_gap: 0.0, last_dhikr: String::new(), done: Vec::new(), sound: None, sounds: 0, ring: None, fresh: true, wish: Vec::new(),
        }
    }

    /// The settings are new, or it begins.
    pub fn set(&mut self, notch: Value, others: Value, desk: settings::Desk) {
        let first = self.c.is_null();
        if !first && self.c["border"] != notch["border"] {
            self.tries = Some(Instant::now() + Duration::from_secs(6));
        }
        (self.c, self.a, self.desk) = (notch, others, desk);
        self.english = self.a["lang"] == "en";
        self.taste = Taste { font: self.a["text"]["font"].as_str().unwrap_or("").into(), weight: self.a["text"]["weight"].as_u64().unwrap_or(0) as u32 };
        let back = Color::read(self.word("look", "color"));
        let [r, g, b] = [back.0 >> 16 & 255, back.0 >> 8 & 255, back.0 & 255].map(|v| v as f32);
        let light = 0.299 * r + 0.587 * g + 0.114 * b > 150.0;
        let (a, a2) = accents(self.a["accent"].as_str().unwrap_or(""));
        self.look = Look { back, ink: Color(if light { 0x12141a } else { 0xffffff }, 1.0), a, a2, light };
        let t = &self.timers;
        if t.focus.end == 0.0 && t.focus.left == t.focus.all {
            self.phase(t.phase);
        }
        self.fresh = true;
        self.lyrics();
    }

    /// What was kept, and how the computer is, once at the start.
    pub fn begin(&mut self, kept: &Value, pc: Map<String, Value>) {
        self.prayers = json!({ "prayerTable": kept["prayerTable"] });
        self.n = kept["notch"].clone();
        if !self.n.is_object() {
            self.n = json!({});
        }
        self.pc = pc;
        let m = self.now("media");
        self.song = song(&m);
        self.see_cover();
        if self.flag("shelf", "keep") {
            self.shelf.files = strings(&self.n["shelf"]);
        }
        // What an older version kept with the rest is a setting now.
        let old = self.n["water"].clone();
        if !old["goal"].is_null() {
            self.save_set(json!({ "water": { "goal": old["goal"], "every": old["every"] } }));
            self.n["water"].as_object_mut().unwrap().retain(|k, _| k != "goal" && k != "every");
            self.save();
        }
        if let Some(how) = self.n.as_object_mut().unwrap().remove("how") {
            self.save_set(json!({ "remind": how }));
            self.save();
        }
        self.lyrics();
        if self.flag("place", "hello") {
            let hour = calendar::day(None, Kind::Common, calendar::now()).hour;
            let when = match hour { 0..=4 | 21.. => "night", 5..=11 => "morning", 12..=16 => "day", _ => "evening" };
            let hello = Said { icon: "home", title: self.t(&format!("hello.{when}")).into(), text: self.t("hello").into(), own: true, ms: 3200.0, quiet: true, ..Default::default() };
            self.tell(hello);
        }
    }

    // ================= words =================
    pub fn t(&self, key: &str) -> &'static str {
        table()[if self.english { "en" } else { "ar" }][key].as_str().unwrap_or("")
    }

    pub fn flag(&self, part: &str, name: &str) -> bool {
        self.c[part][name] == true
    }

    pub fn num(&self, part: &str, name: &str) -> f64 {
        self.c[part][name].as_f64().unwrap_or(0.0)
    }

    pub fn word(&self, part: &str, name: &str) -> &str {
        self.c[part][name].as_str().unwrap_or("")
    }

    pub fn is_hidden(&self, page: &str) -> bool {
        self.c["hidden"].as_array().is_some_and(|h| h.iter().any(|p| p == page))
    }

    /// The pages in the person's order, and those that were never put in one.
    fn order(&self) -> Vec<&'static str> {
        let mut all: Vec<&'static str> = Vec::new();
        for name in strings(&self.c["order"]).iter().map(String::as_str).chain(PAGES.map(|p| p.0)) {
            if let Some((page, _)) = PAGES.iter().find(|p| p.0 == name).filter(|p| !all.contains(&p.0)) {
                all.push(page);
            }
        }
        all
    }

    pub fn shown(&self) -> Vec<&'static str> {
        let all: Vec<_> = self.order().into_iter().filter(|p| !self.is_hidden(p)).collect();
        if all.is_empty() { vec!["home"] } else { all }
    }

    /// The icons were dragged to this order. Pages that were taken off keep
    /// their place between the others.
    pub fn sorted(&mut self, new: Vec<&'static str>) {
        let mut left = new.clone().into_iter();
        let order: Vec<_> = self.order().into_iter().map(|p| if new.contains(&p) { left.next().unwrap() } else { p }).collect();
        self.set_(json!({ "order": order }));
    }

    fn parts(&self, at: f64, tz: Option<&str>) -> (i32, i32) {
        let d = calendar::day(tz, Kind::Common, at);
        (d.hour, d.minute)
    }

    fn hour24(&self) -> bool {
        self.a["hour24"] == true
    }

    /// Without "AM" and "PM": beside the eyes there is no room for them.
    pub fn bare_in(&self, at: f64, tz: Option<&str>) -> String {
        let (h, m) = self.parts(at, tz);
        format!("{:02}:{m:02}", if self.hour24() { h } else { (h + 11) % 12 + 1 })
    }

    pub fn bare(&self, at: f64) -> String {
        self.bare_in(at, None)
    }

    fn half(&self, at: f64, tz: Option<&str>) -> &'static str {
        match (self.hour24(), self.parts(at, tz).0 < 12, self.english) {
            (true, ..) => "",
            (_, true, true) => " AM",
            (_, false, true) => " PM",
            (_, true, false) => " ص",
            _ => " م",
        }
    }

    pub fn clock(&self, at: f64, tz: Option<&str>) -> String {
        self.bare_in(at, tz) + self.half(at, tz)
    }

    pub fn hour(&self, at: f64, tz: &str) -> String {
        let (h, _) = self.parts(at, Some(tz));
        if self.hour24() { format!("{h:02}") } else { format!("{:02}{}", (h + 11) % 12 + 1, self.half(at, Some(tz))) }
    }

    pub fn until(&self, at: f64) -> String {
        let all = ((at - calendar::now()) / MINUTE).ceil().max(1.0) as i64;
        let (h, m) = (self.t("h"), self.t("m"));
        self.t("in").replace("{t}", &if all >= 60 { format!("{} {h} {} {m}", all / 60, all % 60) } else { format!("{all} {m}") })
    }

    pub fn ago(&self, at: f64) -> String {
        let m = ((calendar::now() - at) / MINUTE).floor() as i64;
        match m {
            ..1 => self.t("now").into(),
            1..60 => format!("{m} {}", self.t("m")),
            60..1440 => format!("{} {}", m / 60, self.t("h")),
            _ => calendar::say(self.english, Kind::Common, "dMMM", None, at),
        }
    }

    pub fn artist(&self, m: &Value) -> String {
        m["artist"].as_str().filter(|a| !a.is_empty()).or(m["app"].as_str()).unwrap_or("").to_owned()
    }

    // ================= what is kept =================
    fn save(&self) {
        self.shared.keep(json!({ "notch": self.n }));
    }

    /// Changes Notchi's settings from one of its own pages.
    pub fn set_(&mut self, patch: Value) {
        settings::merge(&mut self.c, patch.clone());
        self.save_set(patch);
        self.fresh = true;
    }

    fn save_set(&self, patch: Value) {
        self.shared.set(patch);
    }

    // ================= the computer =================
    /// What the person just did counts until Windows has followed.
    pub fn now(&self, name: &str) -> Value {
        match self.held.get(name) {
            Some((until, value)) if *until > Instant::now() => value.clone(),
            _ => self.pc.get(name).cloned().unwrap_or(Value::Null),
        }
    }

    fn mine(&mut self, name: &'static str, change: Value, ms: u64) {
        let mut value = self.now(name);
        if !value.is_object() {
            value = json!({});
        }
        settings::merge(&mut value, change);
        self.held.insert(name, (Instant::now() + Duration::from_millis(ms), value));
        self.fresh = true;
    }

    fn send(&self, what: &str, value: Value) {
        self.shared.act(what, value);
    }

    pub fn dragged(&self, which: Slide) -> Option<f32> {
        self.drags.filter(|d| d.0 == which).map(|d| d.1)
    }

    pub fn level(&self, name: &str) -> f32 {
        let which = if name == "light" { Slide::Light } else { Slide::Sound };
        self.dragged(which).unwrap_or(self.now(name)["level"].as_f64().unwrap_or(0.0) as f32 / 100.0)
    }

    /// A slide is somewhere else now; `over` when it was let go.
    pub fn slid(&mut self, which: Slide, part: f32, over: bool) {
        let part = part.clamp(0.0, 1.0);
        self.drags = (!over).then_some((which, part));
        self.fresh = true;
        let level = (part * 100.0).round() as i64;
        match which {
            Slide::Sound => {
                self.mine("sound", if level > 0 { json!({ "level": level, "muted": false }) } else { json!({ "level": level }) }, 1600);
                self.send("sound", json!(level));
            }
            Slide::Light => {
                self.mine("light", json!({ "level": level }), 1600);
                self.send("light", json!(level));
            }
            Slide::Seek if over => {
                let m = self.now("media");
                let to = (part as f64 * m["length"].as_f64().unwrap_or(0.0)).round();
                self.mine("media", json!({ "position": to, "at": calendar::now() }), 1200);
                self.send("seek", json!(to as i64));
            }
            _ => {}
        }
    }

    /// The wheel over a slide.
    pub fn wheel(&mut self, which: Slide, by: f32) {
        let name = match which { Slide::Sound => "sound", Slide::Light => "light", _ => return };
        self.slid(which, self.level(name) + by, true);
    }

    /// The computer's own battery, or the emptiest of the mouse, the keyboard…
    fn battery(&mut self) -> Value {
        let own = self.now("power");
        if !own.is_null() {
            return own;
        }
        if self.devices_at.is_none_or(|a| a.elapsed().as_secs() > 20) {
            self.devices_at = Some(Instant::now());
            self.shared.devices();
        }
        let all = self.devices.as_array().cloned().unwrap_or_default();
        all.into_iter().filter(|d| d["percent"].as_f64().is_some_and(|p| p >= 0.0)).min_by(|a, b| a["percent"].as_f64().unwrap().total_cmp(&b["percent"].as_f64().unwrap())).unwrap_or(Value::Null)
    }

    /// Something of the computer is different.
    fn computer(&mut self, new: Map<String, Value>) {
        let had = self.pc.clone();
        self.pc.extend(new.clone());
        self.fresh = true;
        let was = |k: &str| had.get(k).cloned().unwrap_or(Value::Null);
        let held = |k: &str| self.held.get(k).is_some_and(|h| h.0 > Instant::now());
        let (sound_held, light_held) = (held("sound"), held("light"));
        if let Some(m) = new.get("media") {
            self.see_cover();
            let name = song(m);
            if m["playing"] == true && name != self.song {
                let first = self.song.is_empty() && !had.contains_key("media");
                if self.flag("notice", "songs") && !first {
                    self.tell(Said { art: true, title: m["title"].as_str().unwrap_or("").into(), text: self.artist(m), page: "music", ..Default::default() });
                }
                self.song = name;
                self.song_at = Some(Instant::now());
            }
            self.lyrics();
        }
        if let Some(s) = new.get("sound").filter(|s| !s.is_null()) {
            if !was("sound").is_null() && self.flag("notice", "sound") && self.switched.is_none_or(|a| a.elapsed().as_millis() > 1500) && !sound_held {
                let level = if s["muted"] == true { 0.0 } else { s["level"].as_f64().unwrap_or(0.0) };
                self.tell(Said { key: "sound", icon: if level == 0.0 { "mute" } else if level < 50.0 { "soft" } else { "loud" }, level: Some(level), ..Default::default() });
            }
        }
        if let Some(l) = new.get("light").filter(|l| !l.is_null()) {
            if !was("light").is_null() && self.flag("notice", "light") && !light_held {
                self.tell(Said { key: "light", icon: "sun", level: l["level"].as_f64(), ..Default::default() });
            }
        }
        if let Some(o) = new.get("output") {
            self.switched = Some(Instant::now());
            let old = was("output");
            if !o.is_null() && !old.is_null() {
                let (now, before) = (o["head"] == true, old["head"] == true);
                if before && !now && self.flag("music", "pause") && self.now("media")["playing"] == true {
                    self.send("pause", Value::Null);
                }
                if self.flag("notice", "headset") && (now || before) {
                    let of = if now { o } else { &old };
                    self.tell(Said { icon: "headset", title: of["name"].as_str().unwrap_or("").into(), text: self.t(if now { "joined" } else { "gone" }).into(), ..Default::default() });
                }
            }
        }
        if let Some(n) = new.get("net").filter(|n| !n.is_null()) {
            let old = was("net");
            if !old.is_null() && n["on"] != old["on"] && self.flag("notice", "net") {
                let on = n["on"] == true;
                self.tell(Said { icon: if on { "wifi" } else { "offline" }, title: self.t(if on { "online" } else { "offline" }).into(), text: n["name"].as_str().unwrap_or("").into(), ..Default::default() });
            }
        }
        if let Some(p) = new.get("power").filter(|p| !p.is_null()) {
            let old = was("power");
            if !old.is_null() && self.flag("notice", "power") {
                let (now, before) = (p["percent"].as_f64().unwrap_or(0.0), old["percent"].as_f64().unwrap_or(0.0));
                let text = format!("{now}%");
                let on = p["charging"] == true;
                if p["charging"] != old["charging"] {
                    self.tell(Said { icon: if on { "charge" } else { "battery" }, title: self.t(if on { "charging" } else { "unplugged" }).into(), text, ..Default::default() });
                } else if !on && [20.0, 10.0, 5.0].iter().any(|n| now <= *n && before > *n) {
                    self.tell(Said { icon: "battery", title: self.t("low").into(), text, own: true, ring: true, ..Default::default() });
                }
            }
        }
    }

    /// The picture of the song, small enough, and a soft one.
    fn see_cover(&mut self) {
        let of = self.pc.get("media").and_then(|m| m["cover"].as_i64()).unwrap_or(0);
        if of != self.photo_of {
            self.photo_of = of;
            self.photo = if of == 0 { None } else { Photo::read(&self.shared.pc.cover(), 360).map(|p| (p.clone(), Photo::read(&self.shared.pc.cover(), 48).unwrap_or(p).soft(5.0))) };
        }
    }

    pub fn heard(&self) -> f64 {
        let m = self.now("media");
        let n = |k: &str| m[k].as_f64().unwrap_or(0.0);
        let since = if m["playing"] == true && n("at") > 0.0 { calendar::now() - n("at") } else { 0.0 };
        (n("position") + since).clamp(0.0, n("length").max(0.0))
    }

    pub fn heard_part(&self) -> Option<f32> {
        self.now("media")["length"].as_f64().filter(|l| *l > 0.0).map(|l| (self.heard() / l) as f32)
    }

    /// The line that is sung now, and those around it.
    pub fn verse(&self) -> Option<[String; 3]> {
        if !self.flag("music", "lyrics") || self.sung.lines.is_empty() || self.now("media").is_null() {
            return None;
        }
        let at = self.heard() + self.num("music", "shift") * 100.0;
        let i = self.sung.lines.partition_point(|l| l.0 <= at) as i64 - 1;
        let line = |i: i64| usize::try_from(i).ok().and_then(|i| self.sung.lines.get(i)).map_or(String::new(), |l| l.1.clone());
        Some([line(i - 1), line(i), line(i + 1)])
    }

    pub fn singing(&self) -> Option<String> {
        if !self.flag("music", "line") || self.now("media")["playing"] != true { return None }
        self.verse().map(|v| v[1].clone()).filter(|v| !v.is_empty())
    }

    /// From LRCLIB: only if the person wants them, because the name of the
    /// song goes there.
    fn lyrics(&mut self) {
        let m = self.now("media");
        let title = m["title"].as_str().unwrap_or("");
        let of = if self.flag("music", "lyrics") && !title.is_empty() { song(&m) } else { String::new() };
        if of != self.sung.of {
            self.sung = Sung { of: of.clone(), lines: Vec::new() };
            if !of.is_empty() {
                self.shared.lyrics(of, title.into(), m["artist"].as_str().unwrap_or("").into(), m["length"].as_f64().unwrap_or(0.0) / 1000.0);
            }
        }
    }

    // ================= the prayers =================
    pub fn today(&self) -> Option<(Reckoning, Today)> {
        let r = Reckoning::new(&self.desk)?;
        let today = r.today(&self.prayers, calendar::now());
        Some((r, today))
    }

    /// In the last minutes before a prayer, and in the first after it.
    fn countdown(&self) -> Option<String> {
        let count = self.num("prayer", "count");
        if count == 0.0 {
            return None;
        }
        let (r, today) = self.today()?;
        let now = calendar::now();
        if let Some(i) = [5, 4, 3, 2, 0].into_iter().find(|i| today.times[*i] <= now && now < today.times[*i] + 10.0 * MINUTE) {
            return Some(self.t("time").replace("{p}", r.name(i, today.times[i], self.english)));
        }
        let left = ((today.at - now) / MINUTE).ceil();
        (left <= count).then(|| format!("{} {left} {}", r.name(today.next, today.at, self.english), self.t("m")))
    }

    pub fn announce(&mut self, now: f64) {
        let Some(r) = Reckoning::new(&self.desk) else { return };
        let today = r.today(&self.prayers, now);
        let told = self.told;
        self.told = now;
        let crossed = |i: usize, before: f64| { let at = today.times[i] - before * MINUTE; at > told && at <= now && now - at < 2.0 * MINUTE };
        let before = self.num("prayer", "before");
        let find = |by: f64| [0, 2, 3, 4, 5].into_iter().find(|i| crossed(*i, by));
        let of = |i: usize| Said { icon: "prayer", text: format!("{} · {}", self.clock(today.times[i], Some(&r.place.tz)), if self.english { &r.place.en } else { &r.place.ar }), page: "prayers", own: true, ..Default::default() };
        let name = |i: usize| r.name(i, today.times[i], self.english);
        let soon = Some(before).filter(|b| *b > 0.0).and_then(find).map(|i| Said { title: self.t("soon").replace("{p}", name(i)).replace("{n}", &before.to_string()), ms: 20e3, ..of(i) });
        let came = find(0.0).map(|i| Said { title: self.t("time").replace("{p}", name(i)), ..of(i) });
        if let Some(soon) = soon {
            self.tell(soon);
        }
        if let Some(came) = came {
            if self.flag("prayer", "pause") && self.now("media")["playing"] == true {
                self.send("pause", Value::Null);
            }
            self.prayed(came);
        }
    }

    /// Said and heard. Windows' own notice comes from the desktop, if it is on.
    fn prayed(&mut self, what: Said) {
        if !self.flag("notice", "calm") {
            self.prayer_sound();
        }
        if self.c["tell"] == true || self.a["notify"] == true {
            self.tell(Said { quiet: true, ms: 60e3, ..what });
        }
    }

    pub fn prayer_sounds(&self) -> bool {
        self.sound.is_some()
    }

    fn prayer_sound(&mut self) {
        let (kind, loud) = (self.word("prayer", "sound").to_owned(), self.num("prayer", "volume") as u32);
        self.sound = None;
        let reads: Box<dyn Fn(u64) -> Option<(Vec<u8>, u64)> + Send + Sync> = match kind.as_str() {
            "none" => return,
            "falah" => Box::new(|from| crate::recording::falah(Some(&format!("bytes={from}-"))).map(|(b, _, size)| (b, size))),
            "file" => {
                let file = std::path::PathBuf::from(self.word("prayer", "file"));
                Box::new(move |from| crate::recording::own(&file, Some(&format!("bytes={from}-"))).map(|(b, _, size)| (b, size)))
            }
            _ => return self.chime(&kind, loud),
        };
        self.sounds += 1;
        let (id, shared) = (self.sounds, self.shared.clone());
        // Without a name it always begins at its beginning.
        let what = voice::What::Long(String::new(), reads);
        self.sound = Some((id, voice::play(what, Arc::new(AtomicU32::new(loud)), move |heard| match heard {
            voice::Heard::Over => shared.news(News::Quiet(id, true)),
            voice::Heard::Failed => shared.news(News::Quiet(id, false)),
            _ => {}
        })));
        self.fresh = true;
    }

    fn chime(&mut self, name: &str, loud: u32) {
        if loud > 0 {
            if let Some(all) = notes(name) {
                self.ring = Some(voice::play(voice::What::Samples(all), Arc::new(AtomicU32::new(loud)), |_| {}));
            }
        }
    }

    // ================= the timers =================
    fn phase(&mut self, name: &'static str) {
        self.timers.phase = name;
        self.timers.focus = Count::new(self.num("timer", name).max(1.0));
        self.fresh = true;
    }

    fn timers(&mut self) {
        let now = calendar::now();
        if self.timers.focus.end > 0.0 && now >= self.timers.focus.end {
            let focus = self.timers.phase == "focus";
            if focus {
                self.timers.round += 1;
            }
            let long = self.timers.round % (self.num("timer", "rounds") as i64).max(1) == 0;
            self.phase(if !focus { "focus" } else if long { "long" } else { "short" });
            if self.flag("timer", "chain") {
                self.timers.focus.end = now + self.timers.focus.left;
            }
            self.tell(Said { icon: "timer", title: self.t("done").into(), text: self.t(if focus { "rest" } else { "back" }).into(), page: "timer", ring: true, own: true, ..Default::default() });
        }
        let c = &mut self.timers.count;
        if c.end > 0.0 && now >= c.end {
            (c.left, c.end) = (c.all, 0.0);
            let text = format!("{} {}", (self.timers.count.all / MINUTE).round(), self.t("min"));
            self.tell(Said { icon: "timer", title: self.t("done").into(), text, page: "timer", ring: true, own: true, ..Default::default() });
        }
    }

    // ================= water and the reminders =================
    fn date(&self) -> String {
        let d = calendar::day(None, Kind::Common, calendar::now());
        format!("{}-{:02}-{:02}", d.year, d.month, d.day)
    }

    pub fn drunk(&self) -> i64 {
        let w = &self.n["water"];
        if w["day"] == self.date().as_str() { w["ml"].as_i64().unwrap_or(0) } else { 0 }
    }

    fn drink(&mut self, ml: i64) {
        let new = (self.drunk() + ml).clamp(0, 20_000);
        self.n["water"] = json!({ "day": self.date(), "ml": new, "last": calendar::now() });
        self.save();
    }

    /// The least and the most minutes until a reminder without a fixed time,
    /// whichever of the two is which.
    pub fn span(&self) -> (f64, f64) {
        let (a, b) = (self.num("remind", "least").max(1.0), self.num("remind", "most").max(1.0));
        (a.min(b), a.max(b))
    }

    fn reminders(&mut self) {
        let now = calendar::now();
        let span = self.span();
        // The most is less than it was: no such reminder waits longer than that.
        let far = now + span.1 * MINUTE;
        let mut nearer = false;
        for r in self.n["remind"].as_array_mut().into_iter().flatten().filter(|r| r["random"] == true && r["next"].as_f64().is_some_and(|next| next > far)) {
            r["next"] = json!(now + sometime(span) * MINUTE);
            nearer = true;
        }
        if nearer {
            self.save();
        }
        let (goal, every, from, to) = (self.num("water", "goal"), self.num("water", "every"), self.num("water", "from"), self.num("water", "to"));
        let hour = calendar::day(None, Kind::Common, now).hour as f64;
        // From ten in the evening to six is fine too.
        let awake = from == to || if from < to { hour >= from && hour < to } else { hour >= from || hour < to };
        let ml = self.drunk();
        let last = self.n["water"]["last"].as_f64().unwrap_or(0.0).max(self.started);
        if every > 0.0 && awake && (ml as f64) < goal && now - last >= every * MINUTE {
            self.drink(0);
            let text = format!("{:.2} {}", ml as f64 / 1000.0, self.t("of").replace("{n}", &(goal / 1000.0).to_string()));
            self.tell(Said { icon: "water", title: self.t("drink").into(), text, page: "water", own: true, ring: true, ..Default::default() });
        }
        let today = self.date();
        // What was done on another day goes with it.
        if self.word("tasks", "done") == "day" {
            self.keep_only("tasks", |x| !(x["done"] == true && x["on"].as_str().is_some_and(|on| on != today)));
        }
        let due: Vec<Value> = self.n["remind"].as_array().into_iter().flatten().filter(|r| r["next"].as_f64().unwrap_or(0.0) <= now).cloned().collect();
        if due.is_empty() {
            return;
        }
        if let Some(all) = self.n["remind"].as_array_mut() {
            all.retain_mut(|r| {
                let late = r["next"].as_f64().unwrap_or(0.0) <= now;
                if late && r["again"] == true {
                    let wait = if r["random"] == true { sometime(span) } else { r["every"].as_f64().unwrap_or(30.0).max(1.0) };
                    r["next"] = json!(now + wait * MINUTE);
                }
                !late || r["again"] == true
            });
        }
        self.save();
        for r in due {
            self.tell(Said { icon: "remind", title: r["text"].as_str().unwrap_or("").into(), page: "remind", ring: true, own: true, ..Default::default() });
        }
    }

    fn keep_only(&mut self, list: &str, good: impl Fn(&Value) -> bool) {
        let Some(all) = self.n.get_mut(list).and_then(Value::as_array_mut) else { return };
        let before = all.len();
        all.retain(|x| good(x));
        if all.len() != before {
            self.fresh = true;
            self.save();
        }
    }

    // ================= the weather =================
    fn weather(&mut self) {
        let Some((r, _)) = self.today() else { return };
        let of = (r.place.lat, r.place.lng);
        let patience = if self.sky.all.is_null() { 60 } else { 20 * 60 };
        if self.sky.busy || self.sky.of == Some(of) && self.sky.asked.is_some_and(|a| a.elapsed().as_secs() < patience) {
            return;
        }
        let all = if self.sky.of == Some(of) { std::mem::take(&mut self.sky.all) } else { Value::Null };
        self.sky = Outside { of: Some(of), asked: Some(Instant::now()), busy: true, all };
        self.shared.weather(of);
    }

    // ================= the room =================
    /// The pictures of him asleep, only while someone looks.
    pub fn rest(&mut self) {
        if self.lives.in_bed && self.lives.breath.is_empty() {
            self.shared.asleep();
        }
    }

    /// The room as it is now: with the hour and the weather of the city, and
    /// not with what was chosen to fall from Notchi.
    pub fn room(&self) -> Room {
        let now = calendar::now();
        let hour = match self.today() {
            Some((_, today)) => room::hour(now, today.times[1], today.times[4]),
            None => {
                let d = calendar::day(None, Kind::Common, now);
                let midnight = now - (d.hour as f64 * 60.0 + d.minute as f64) * MINUTE;
                room::hour(now, midnight + 6.5 * HOUR, midnight + 18.0 * HOUR)
            }
        };
        let w = &self.sky.all["current"];
        let code = w["weather_code"].as_i64().unwrap_or(0);
        let warm = w["temperature_2m"].as_f64();
        let at = |i: Instant| i.duration_since(self.born).as_secs_f32();
        let t = self.born.elapsed().as_secs_f32();
        let breath = &self.lives.breath;
        let him = breath.get((t / 4.8 * breath.len() as f32) as usize % breath.len().max(1)).cloned();
        Room {
            hour,
            sky: Sky::of(code, hour != Hour::Night),
            clouds: code >= 2,
            cold: warm.is_some_and(|w| w <= room::COLD),
            hot: warm.is_some_and(|w| w >= room::HOT),
            lamp: self.lives.lamp,
            drawn: self.lives.curtains.map_or(0.0, |(from, shut, i)| room::drawn(from, shut, i.elapsed().as_secs_f32())),
            slides: self.lives.curtains.is_some_and(|(_, _, i)| i.elapsed().as_secs_f32() < 1.0),
            him: him.filter(|_| self.lives.in_bed),
            pulled: self.lives.lay_down.map_or(1.0, |i| room::pulled(i.elapsed().as_secs_f32())),
            t,
            waits: self.lives.waits,
            pushed: self.lives.pushed.map(at),
        }
    }

    pub fn title(&self) -> String {
        self.t(self.page).replace("{n}", self.a["friend"].as_str().unwrap_or(""))
    }

    pub fn tip(&self, key: &str) -> String {
        self.t(key).replace("{n}", self.a["friend"].as_str().unwrap_or(""))
    }

    // ================= the shelf =================
    pub fn put(&mut self, kind: &str, new: Vec<String>) {
        let most = self.num("shelf", "most") as usize;
        let list = if kind == "texts" { &mut self.shelf.texts } else { &mut self.shelf.files };
        let mut all = Vec::new();
        for x in new.into_iter().chain(std::mem::take(list)) {
            if !all.contains(&x) {
                all.push(x);
            }
        }
        all.truncate(most);
        *list = all;
        self.fresh = true;
        self.stay();
    }

    /// Files can stay for the next time; texts never leave the memory.
    fn stay(&mut self) {
        let new = if self.flag("shelf", "keep") && !self.shelf.files.is_empty() { json!(self.shelf.files) } else { Value::Null };
        if self.n["shelf"] != new {
            self.n["shelf"] = new;
            self.save();
        }
    }

    pub fn copied(&mut self, new: &Value) {
        if let Some(text) = new["text"].as_str().filter(|_| self.flag("shelf", "texts")) {
            self.put("texts", vec![text.into()]);
        }
        if !new["files"].is_null() && self.flag("shelf", "files") {
            self.put("files", strings(&new["files"]));
        }
    }

    // ================= saying something =================
    /// What the person asked for (`own`) is said always, and by Windows when
    /// a game or a film hides Notchi.
    pub fn tell(&mut self, what: Said) {
        if self.flag("notice", "calm") || !what.own && self.c["tell"] != true {
            return;
        }
        if what.ring {
            let (name, loud) = (self.word("notice", "ring").to_owned(), self.num("notice", "volume") as u32);
            self.chime(&name, loud);
        }
        if self.hidden {
            if what.own && !what.quiet {
                self.shared.notify(what.title, what.text, false);
            }
            return;
        }
        if !what.key.is_empty() {
            if self.open || self.said.as_ref().is_some_and(|s| s.key.is_empty()) {
                return;
            }
            self.waiting.clear();
            self.said = None;
        }
        if what.art && (self.said.is_some() || self.open) {
            return;
        }
        self.waiting.push_back(what);
        if self.said.is_none() {
            self.say();
        }
    }

    /// The next one, or nothing more.
    pub fn say(&mut self) {
        self.said = self.waiting.pop_front();
        self.says = self.said.as_ref().map(|s| {
            let ms = if s.ms > 0.0 { s.ms } else if s.level.is_some() { 1600.0 } else { self.num("notice", "seconds") * if s.own { 2000.0 } else { 1000.0 } };
            Instant::now() + Duration::from_millis(ms as u64)
        });
        if self.said.as_ref().is_some_and(|s| !s.art && s.level.is_none()) {
            self.wide = Some(Instant::now() + Duration::from_millis(1200));
        }
        self.fresh = true;
    }

    /// Now and then one of the things that aren't on the small shape.
    fn peek(&mut self) {
        let every = self.num("small", "peek");
        if every == 0.0 || self.glanced.elapsed().as_secs_f64() < every * 60.0 || self.said.is_some() || self.open {
            return;
        }
        self.glanced = Instant::now();
        self.weather();
        let now = calendar::now();
        let mut all = vec![Said { icon: "calendar", title: calendar::say(self.english, Kind::Common, "EEEEdMMMM", None, now), page: "calendar", ..Default::default() }];
        if let Some((r, today)) = self.today() {
            all.push(Said { icon: "prayer", title: format!("{} {}", r.name(today.next, today.at, self.english), self.clock(today.at, Some(&r.place.tz))), text: self.until(today.at), page: "prayers", ..Default::default() });
            let w = &self.sky.all["current"];
            if !w.is_null() {
                all.push(Said { icon: sky(w["weather_code"].as_i64().unwrap_or(0), w["is_day"].as_i64() == Some(1)), title: self.degrees(&w["temperature_2m"]), text: if self.english { r.place.en } else { r.place.ar }, page: "weather", ..Default::default() });
            }
        }
        let left = self.n["tasks"].as_array().map_or(0, |t| t.iter().filter(|x| x["done"] != true).count());
        if left > 0 {
            all.push(Said { icon: "tasks", title: self.t("left").replace("{n}", &left.to_string()), page: "tasks", ..Default::default() });
        }
        if self.drunk() > 0 {
            all.push(Said { icon: "water", title: format!("{:.2} {}", self.drunk() as f64 / 1000.0, self.t("of").replace("{n}", &(self.num("water", "goal") / 1000.0).to_string())), page: "water", ..Default::default() });
        }
        let b = self.battery();
        if !b.is_null() {
            all.push(Said { icon: "battery", title: format!("{}%", b["percent"]), text: b["name"].as_str().unwrap_or("").into(), ..Default::default() });
        }
        let one = all.swap_remove(self.glance % all.len());
        self.glance += 1;
        self.tell(one);
    }

    /// A few words of remembrance now and then, for as long as was chosen.
    /// They wait for what is being said, and never come over a game or an open
    /// Notchi.
    fn dhikr(&mut self) {
        if !self.flag("dhikr", "on") {
            self.dhikr_gap = 0.0;
            return;
        }
        let (gap, seconds) = (self.num("dhikr", "gap"), self.num("dhikr", "seconds"));
        if gap != self.dhikr_gap {
            // The first soon, so that one sees how it is.
            (self.dhikr_gap, self.dhikr_at) = (gap, Some(Instant::now() + Duration::from_secs(5)));
        }
        if self.dhikr_at.is_some_and(|a| a > Instant::now()) || self.said.is_some() || self.open || self.hidden {
            return;
        }
        self.dhikr_at = Some(Instant::now() + Duration::from_secs_f64(seconds + gap));
        let own = self.word("dhikr", "own").to_owned();
        let mut all: Vec<&str> = DHIKR.iter().filter(|(kind, _)| self.flag("dhikr", kind)).flat_map(|(_, all)| all.iter().copied()).collect();
        all.extend(own.lines().map(str::trim).filter(|l| !l.is_empty()));
        if all.len() > 1 {
            all.retain(|x| *x != self.last_dhikr);
        }
        if all.is_empty() {
            return;
        }
        use std::hash::BuildHasher;
        let title = all[std::hash::RandomState::new().hash_one(0) as usize % all.len()].to_owned();
        self.last_dhikr = title.clone();
        self.tell(Said { icon: "moon", title, dhikr: true, own: true, quiet: true, ms: seconds * 1000.0, ..Default::default() });
    }

    /// The notices of other programs, as they come in.
    fn noted(&mut self, new: Value) {
        if self.notes.as_ref() != Some(&new) {
            self.fresh |= self.open && self.page == "notes";
            self.notes = Some(new);
        }
        let Some(notes) = self.notes.as_ref().filter(|n| n["access"] == "allowed") else { return };
        let last = self.newest;
        let at = |n: &Value| n["at"].as_f64().unwrap_or(0.0);
        let all = notes["all"].as_array().cloned().unwrap_or_default();
        self.newest = Some(all.iter().map(at).fold(last.unwrap_or(0.0), f64::max));
        if !self.flag("notice", "news") || self.page == "notes" && self.open {
            return;
        }
        let Some(last) = last else { return };
        let mut new: Vec<_> = all.into_iter().filter(|n| at(n) > last).take(3).collect();
        new.reverse();
        for n in new {
            let app = n["app"].as_str().unwrap_or("").to_owned();
            let text = if self.flag("notice", "newsText") { n["text"].as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ") } else { app.clone() };
            self.tell(Said { icon: "remind", title: n["title"].as_str().filter(|t| !t.is_empty()).map_or(app, str::to_owned), text, page: "notes", logo: n, ..Default::default() });
        }
    }

    // ================= every second =================
    pub fn second(&mut self) {
        self.timers();
        self.reminders();
        self.announce(calendar::now());
        self.peek();
        self.dhikr();
        let slow = |at: &Option<Instant>, s: u64| at.is_none_or(|a| a.elapsed().as_secs() >= s);
        if (self.flag("notice", "news") || self.open && self.page == "notes") && slow(&self.noted, 5) {
            self.noted = Some(Instant::now());
            self.shared.notes(false);
        }
        if self.open && matches!(self.page, "weather" | "room") {
            self.weather();
        }
        let now = Instant::now();
        let gone: Vec<Value> = self.done.extract_if(.., |d| d.0 <= now).map(|d| d.1).collect();
        for x in gone {
            self.keep_only("tasks", |y| *y != x);
        }
        if self.open {
            // The hour in the corner, and what counts on the page.
            self.fresh = true;
        }
    }

    pub fn hear(&mut self, news: News) {
        match news {
            News::Pc(new) => self.computer(new),
            News::Kept(new) => {
                if let Some(table) = new.get("prayerTable") {
                    self.prayers = json!({ "prayerTable": table });
                    self.fresh = true;
                }
            }
            News::Weather(of, all) => {
                if self.sky.of == Some(of) {
                    self.sky.busy = false;
                    if let Some(all) = all {
                        self.sky.all = all;
                    }
                    self.fresh = true;
                }
            }
            News::Lyrics(of, lines) => {
                if self.sung.of == of {
                    self.sung.lines = lines;
                    self.fresh = true;
                }
            }
            News::Notes(new) => self.noted(new),
            News::Asleep(all) => {
                // He is seen from now on, and covers himself.
                self.lives.lay_down = self.lives.lay_down.or(Some(Instant::now()));
                self.lives.breath = all.into_iter().filter_map(|(w, h, p)| Photo::new(w, h, p)).collect();
                self.fresh = true;
            }
            News::Devices(all) => (self.devices, self.fresh) = (all, true),
            News::Quiet(id, over) => {
                if self.sound.as_ref().is_some_and(|s| s.0 == id) {
                    self.sound = None;
                    self.fresh = true;
                    if !over {
                        self.chime("bells", self.num("prayer", "volume") as u32);
                    }
                }
            }
            News::Prayer => {
                let Some((r, today)) = self.today() else { return };
                let title = self.t("time").replace("{p}", r.name(today.next, today.at, self.english));
                let text = format!("{} · {}", self.clock(today.at, Some(&r.place.tz)), if self.english { &r.place.en } else { &r.place.ar });
                self.waiting.clear();
                self.said = None;
                self.prayed(Said { icon: "prayer", title: title.clone(), text: text.clone(), page: "prayers", own: true, ..Default::default() });
                self.shared.notify(title, text, true);
            }
            News::Key(to) => self.key(&to),
        }
    }

    /// By a combination of keys, or from the settings: nobody is there with
    /// the pointer, so it stays for a while.
    fn key(&mut self, to: &str) {
        if self.hidden {
            return;
        }
        if to == "stay" {
            let stay = !self.flag("place", "stay");
            self.set_(json!({ "place": { "stay": stay } }));
            if stay {
                self.show(None);
            }
            return;
        }
        if self.open && (to == "open" || to == self.page) {
            return self.close(true);
        }
        self.show(PAGES.iter().map(|p| p.0).find(|p| *p == to).or((to == "room" && self.lives.there).then_some("room")));
        if !self.inside {
            self.leaves = Some(Instant::now() + Duration::from_secs(8));
        }
    }

    // ================= opening it =================
    pub fn show(&mut self, to: Option<&'static str>) {
        self.leaves = None;
        let all = self.shown();
        if let Some(to) = to {
            if self.open && to != self.page {
                self.go(to);
            }
            self.page = to;
        } else if self.open {
            return;
        } else if let Some(page) = self.said.as_ref().map(|s| s.page).filter(|p| all.contains(p)) {
            self.page = page;
        } else if !self.flag("place", "last") && self.closed.is_none_or(|c| c.elapsed().as_secs() > 60) || !all.contains(&self.page) {
            self.page = all[0];
        }
        if self.said.is_some() {
            self.waiting.clear();
            (self.said, self.says) = (None, None);
        }
        if !self.open {
            (self.open, self.asking, self.rolled, self.month) = (true, false, 0.0, 0);
        }
        self.came();
    }

    /// A page is there now.
    fn came(&mut self) {
        self.fresh = true;
        match self.page {
            "weather" => self.weather(),
            "room" => {
                self.weather();
                self.rest();
            }
            "notes" => {
                self.noted = Some(Instant::now());
                self.shared.notes(false);
            }
            _ => {}
        }
    }

    pub fn close(&mut self, sure: bool) {
        self.leaves = None;
        if !self.open || self.flag("place", "stay") && !sure {
            return;
        }
        (self.open, self.closed, self.fresh) = (false, Some(Instant::now()), true);
        (self.typing, self.drags, self.copied) = (None, None, None);
        self.lives.breath = Vec::new();
    }

    /// The pointer is gone: a moment later so is the page.
    pub fn left(&mut self) {
        if self.open && !self.inside && self.typing.is_none() {
            self.leaves = Some(Instant::now() + Duration::from_millis(650));
        }
    }

    pub fn go(&mut self, to: &'static str) {
        let all = self.shown();
        let at = |p: &str| all.iter().position(|x| *x == p).unwrap_or(0) as i32;
        let by = at(to) - at(self.page);
        (self.page, self.asking, self.rolled, self.copied, self.typing) = (to, false, 0.0, None, None);
        self.wish.push(Wish::Paged(by.signum() * if self.english { 1 } else { -1 }));
        self.came();
    }

    // ================= what a press does =================
    pub fn act(&mut self, act: Act) {
        self.fresh = true;
        match act {
            Act::Go(to) => self.go(to),
            Act::Turn(by) => {
                let all = self.shown();
                let at = all.iter().position(|p| *p == self.page).unwrap_or(0) as i32;
                self.go(all[(at + by).rem_euclid(all.len() as i32) as usize]);
            }
            Act::Settings => {
                self.close(true);
                self.shared.settings(&format!("notch:{}", self.page));
            }
            Act::City => {
                self.close(true);
                self.shared.settings("desk");
            }
            Act::Pin => {
                let stay = !self.flag("place", "stay");
                self.set_(json!({ "place": { "stay": stay } }));
            }
            Act::Do(what) => self.send(what, Value::Null),
            Act::Leave(what) => {
                self.asking = false;
                self.close(true);
                self.send(what, Value::Null);
            }
            Act::Privacy => self.send("open", json!("privacy-notifications")),
            Act::Flip(name) => {
                let on = self.now(name)["on"] != true;
                self.mine(name, json!({ "on": on }), 3000);
                self.send(name, json!(on));
            }
            Act::Media(what) => {
                if what == "play" {
                    let playing = self.now("media")["playing"] != true;
                    let at = self.heard();
                    self.mine("media", json!({ "playing": playing, "position": at, "at": calendar::now() }), 700);
                }
                self.send(what, Value::Null);
            }
            Act::Slide(_) => {}
            Act::Kind(kind) => self.timers.kind = kind,
            Act::Phase(name) => self.phase(name),
            Act::More(way) => {
                let focus = self.timers.kind == "focus";
                let c = if focus { &mut self.timers.focus } else { &mut self.timers.count };
                let step = if way < 0 && c.all <= 5.0 * MINUTE || way > 0 && c.all < 5.0 * MINUTE { 1.0 } else { 5.0 };
                c.all = (c.all + way as f64 * step * MINUTE).clamp(MINUTE, 600.0 * MINUTE);
                c.left = c.all;
                let minutes = c.all / MINUTE;
                if focus {
                    self.set_(json!({ "timer": { self.timers.phase: minutes as i64 } }));
                }
            }
            Act::Start => {
                let now = calendar::now();
                let t = &mut self.timers;
                if t.kind == "watch" {
                    if t.from > 0.0 { (t.sum, t.from) = (t.passed(), 0.0) } else { t.from = now }
                } else {
                    let c = if t.kind == "count" { &mut t.count } else { &mut t.focus };
                    if c.end > 0.0 { (c.left, c.end) = (c.rest(), 0.0) } else { c.end = now + c.left }
                }
            }
            Act::Again => {
                let t = &mut self.timers;
                match t.kind {
                    "watch" => (t.sum, t.from) = (0.0, 0.0),
                    "count" => (t.count.left, t.count.end) = (t.count.all, 0.0),
                    _ => (t.focus.left, t.focus.end) = (t.focus.all, 0.0),
                }
            }
            Act::Drink(ml) => self.drink(ml),
            Act::Goal(by) => {
                let goal = (self.num("water", "goal") as i64 + by).clamp(500, 6000);
                self.set_(json!({ "water": { "goal": goal } }));
            }
            Act::Every(minutes) => {
                self.drink(0);
                self.set_(json!({ "water": { "every": minutes } }));
            }
            Act::Side(side) => (self.shelf.side, self.rolled) = (side, 0.0),
            Act::ClearShelf => {
                if self.shelf.side == "texts" { self.shelf.texts.clear() } else { self.shelf.files.clear() }
                self.stay();
            }
            Act::Copy(text) => {
                let _ = crate::process::copy(&text);
                self.copied = Some(text);
            }
            Act::File(path, folder) => super::file(&path, folder),
            Act::Out(x) => {
                let side = if self.shelf.side == "texts" { &mut self.shelf.texts } else { &mut self.shelf.files };
                side.retain(|y| *y != x);
                self.stay();
            }
            Act::Field(which) => self.wish.push(Wish::Type(which)),
            Act::Tick(i) => {
                let today = self.date();
                if let Some(x) = self.n["tasks"].get_mut(i) {
                    x["done"] = json!(x["done"] != true);
                    x["on"] = json!(today);
                    let x = x.clone();
                    if x["done"] == true && self.word("tasks", "done") == "now" {
                        self.done.push((Instant::now() + Duration::from_millis(700), x));
                    }
                    self.save();
                }
            }
            Act::Forget(list, i) => {
                if let Some(all) = self.n[list].as_array_mut().filter(|a| i < a.len()) {
                    all.remove(i);
                    self.save();
                }
            }
            // He is taken out by dragging him.
            Act::Bed => {}
            Act::Lamp => self.lives.lamp = Some(!self.room().lit()),
            Act::Curtains => {
                let shut = self.lives.curtains.is_some_and(|c| c.1);
                self.lives.curtains = Some((self.room().drawn, !shut, Instant::now()));
            }
            Act::Ball => self.lives.pushed = Some(Instant::now()),
            Act::Month(by) => self.month += by,
            Act::Hush => self.sound = None,
            Act::Ask(on) => self.asking = on,
            Act::RemindEvery(n) => self.set_(json!({ "remind": { "every": n, "random": false } })),
            Act::RemindRandom => self.set_(json!({ "remind": { "random": true } })),
            Act::RemindAgain(on) => self.set_(json!({ "remind": { "again": on } })),
            Act::Allow => self.shared.notes(true),
            Act::Gone(id) => {
                if let Some(all) = self.notes.as_mut().and_then(|n| n["all"].as_array_mut()) {
                    all.retain(|n| id.is_some() && n["id"].as_u64() != id.map(|i| i as u64));
                }
                std::thread::spawn(move || crate::notes::remove(id));
            }
        }
    }

    /// What was typed into a field, with Enter.
    pub fn entered(&mut self, which: &str, text: &str) {
        let text: String = text.trim().chars().take(200).collect();
        if text.is_empty() {
            return;
        }
        let (list, one, most, top) = if which == "task" {
            ("tasks", json!({ "text": text, "done": false }), 200, self.flag("tasks", "top"))
        } else {
            let (every, random) = (self.num("remind", "every"), self.flag("remind", "random"));
            let wait = if random { sometime(self.span()) } else { every };
            let mut one = json!({ "text": text, "every": every, "again": self.flag("remind", "again"), "next": calendar::now() + wait * MINUTE });
            if random {
                one["random"] = json!(true);
            }
            ("remind", one, 50, true)
        };
        if !self.n[list].is_array() {
            self.n[list] = json!([]);
        }
        let all = self.n[list].as_array_mut().unwrap();
        all.insert(if top { 0 } else { all.len() }, one);
        all.truncate(most);
        self.save();
        self.fresh = true;
    }

    /// When a reminder comes; of one without a fixed time only about when.
    pub fn when(&self, r: &Value) -> String {
        if r["random"] != true {
            return self.until(r["next"].as_f64().unwrap_or(0.0));
        }
        let (least, most) = self.span();
        if least == most { self.t("in").replace("{t}", &format!("{most} {}", self.t("m"))) } else { self.t("between").replace("{a}", &least.to_string()).replace("{b}", &most.to_string()) }
    }

    // ================= small =================
    /// What can stand in one of the three places: a word before it, a drawing,
    /// how full a ring is and its color, and a text.
    pub fn slot(&mut self, what: &str) -> Option<Slot> {
        let now = calendar::now();
        let blue = Color(0x4aa8ff, 1.0);
        Some(match what {
            "eyes" => Slot { eyes: true, ..Default::default() },
            "clock" => Slot { text: self.bare(now), ..Default::default() },
            "date" => Slot { text: calendar::say(self.english, Kind::Common, "EEEdMMM", None, now), ..Default::default() },
            "weather" => {
                self.weather();
                let w = self.sky.all["current"].clone();
                if w.is_null() { Slot { pic: "sky", text: "–".into(), ..Default::default() } } else { Slot { pic: sky(w["weather_code"].as_i64().unwrap_or(0), w["is_day"].as_i64() == Some(1)), text: self.degrees(&w["temperature_2m"]), ..Default::default() } }
            }
            "prayer" => {
                let text = self.today().map_or("–".into(), |(r, t)| format!("{} {}", r.name(t.next, t.at, self.english), self.bare_in(t.at, Some(&r.place.tz))));
                Slot { pic: "prayer", text, ..Default::default() }
            }
            "battery" => {
                let b = self.battery();
                match b["percent"].as_f64() {
                    None => Slot { pic: "battery", text: "–".into(), ..Default::default() },
                    Some(p) => {
                        let color = if b["charging"] == true || p > 40.0 { 0x34c759 } else if p > 20.0 { 0xffb340 } else { 0xff453a };
                        Slot { ring: Some((p as f32 / 100.0, Color(color, 1.0))), text: format!("{p}%"), ..Default::default() }
                    }
                }
            }
            "cpu" | "ram" => {
                let v = self.now("load")[what].as_f64().unwrap_or(0.0);
                Slot { word: if what == "cpu" { "CPU" } else { "RAM" }, ring: Some((v as f32 / 100.0, self.look.a)), text: format!("{v}%"), ..Default::default() }
            }
            "tasks" => {
                let all = self.n["tasks"].as_array().cloned().unwrap_or_default();
                let done = all.iter().filter(|x| x["done"] == true).count();
                Slot { ring: Some((done as f32 / all.len().max(1) as f32, self.look.a)), text: format!("{done}/{}", all.len()), ..Default::default() }
            }
            "water" => {
                let ml = self.drunk() as f32;
                Slot { ring: Some(((ml / self.num("water", "goal").max(1.0) as f32).min(1.0), blue)), text: format!("{:.2}", ml / 1000.0), ..Default::default() }
            }
            _ => return None,
        })
    }

    /// What the small shape shows now.
    pub fn small(&mut self) -> Small {
        let m = self.now("media");
        let plays = m["playing"] == true && self.flag("small", "music");
        let run = Some(()).filter(|_| self.flag("small", "timer")).and_then(|_| self.timers.running());
        let sides = ["left", "middle", "right"].map(|s| self.word("small", s).to_owned());
        if let Some(said) = self.said.clone() {
            return Small::Said(said);
        }
        if let Some(line) = self.singing() {
            return Small::Line(line);
        }
        let soon = self.countdown();
        if plays || run.is_some() || soon.is_some() {
            let middle = self.slot(if sides[1] == "none" || sides[1].is_empty() { "eyes" } else { &sides[1] });
            return Small::Busy { icon: if plays { "" } else if run.is_some() { "timer" } else { "prayer" }, middle, words: run.or(soon) };
        }
        Small::Calm(sides.map(|s| self.slot(&s)))
    }
}

/// See `slot`.
#[derive(Clone, Default, PartialEq)]
pub struct Slot {
    pub eyes: bool,
    pub word: &'static str,
    pub pic: &'static str,
    pub ring: Option<(f32, Color)>,
    pub text: String,
}

pub enum Small {
    Said(Said),
    Line(String),
    /// Without an icon it is the cover of the song, and without words waves.
    Busy { icon: &'static str, middle: Option<Slot>, words: Option<String> },
    Calm([Option<Slot>; 3]),
}

fn song(m: &Value) -> String {
    format!("{}{}", m["title"].as_str().unwrap_or(""), m["artist"].as_str().unwrap_or(""))
}

pub fn strings(from: &Value) -> Vec<String> {
    from.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_owned)).collect()
}

const DHIKR: [(&str, &[&str]); 3] = [
    ("forgive", &["أستغفر الله", "أستغفر الله وأتوب إليه", "رب اغفر لي وتب عليّ إنك أنت التواب الرحيم", "أستغفر الله الذي لا إله إلا هو الحي القيوم وأتوب إليه"]),
    ("praise", &["سبحان الله وبحمده", "سبحان الله العظيم", "سبحان الله وبحمده، سبحان الله العظيم", "الحمد لله", "لا إله إلا الله", "الله أكبر", "سبحان الله والحمد لله ولا إله إلا الله والله أكبر", "لا حول ولا قوة إلا بالله", "حسبنا الله ونعم الوكيل"]),
    ("salat", &["اللهم صلّ وسلّم على نبينا محمد", "اللهم صلّ على محمد وعلى آل محمد"]),
];

/// Minutes between the two, by chance.
fn sometime((least, most): (f64, f64)) -> f64 {
    use std::hash::BuildHasher;
    least + (most - least) * (std::hash::RandomState::new().hash_one(0) as f64 / u64::MAX as f64)
}

/// The same few notes as in ui/control/ring.js, as samples.
use crate::voice::RATE;
fn notes(name: &str) -> Option<Vec<i16>> {
    let (round, long, all): (bool, f32, &[(f32, f32)]) = match name {
        "bells" => (true, 0.7, &[(659.0, 0.0), (880.0, 0.16), (1175.0, 0.32)]),
        "drop" => (true, 0.35, &[(1318.0, 0.0), (988.0, 0.12)]),
        "wood" => (false, 0.22, &[(523.0, 0.0), (659.0, 0.11), (784.0, 0.22), (1046.0, 0.33)]),
        "soft" => (true, 1.4, &[(440.0, 0.0), (554.0, 0.05), (659.0, 0.1)]),
        "alarm" => (false, 0.18, &[(880.0, 0.0), (880.0, 0.22), (1175.0, 0.44), (880.0, 0.9), (880.0, 1.12), (1175.0, 1.34)]),
        _ => return None,
    };
    let end = all.last()?.1 + long + 0.1;
    let mut out = vec![0f32; (end * RATE as f32) as usize];
    const TOP: f32 = 0.24;
    for (pitch, when) in all {
        let from = (when * RATE as f32) as usize;
        for (i, to) in out[from..].iter_mut().enumerate() {
            let t = i as f32 / RATE as f32;
            if t >= long {
                break;
            }
            let loud = if t < 0.02 { TOP * t / 0.02 } else { TOP * (0.001f32 / TOP).powf((t - 0.02) / (long - 0.02)) };
            let turn = (t * pitch).fract();
            *to += loud * if round { (turn * std::f32::consts::TAU).sin() } else { 4.0 * (turn - (turn + 0.5).floor()).abs() - 1.0 };
        }
    }
    Some(out.into_iter().map(|v| (v.clamp(-1.0, 1.0) * 32767.0) as i16).collect())
}
