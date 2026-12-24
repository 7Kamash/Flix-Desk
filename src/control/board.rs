//! What is on the control center: its tiles, the lists behind some of them,
//! and what a press does. It knows nothing of windows: control.rs gives it the
//! mouse and the keys, and shows what it draws.
use crate::ink::{font, words, Color, Ink, Layer, Photo, Taste, Words, TEXT, WHITE};
use crate::lay::{signs, within};
use crate::settings::{self, Tile};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use windows_numerics::Matrix3x2;

/// Where the panel is from the corner of the screen.
pub const EDGE: f32 = 12.0;
const CELL: f32 = 81.0;
const GAP: f32 = 14.0;
const STEP: f32 = CELL + GAP;
const COLUMNS: u32 = 4;
const GRID: f32 = STEP * COLUMNS as f32 - GAP;
/// The least height of a list.
const LEAST: f32 = 460.0;
/// How long a tile glides, or the panel gets longer, in seconds.
pub const GLIDES: f32 = 0.23;
/// How much of what is drawn around a tile belongs to its still picture.
const AROUND: f32 = 30.0;
/// How long a finger stays for the list instead of the switch.
const LONG: Duration = Duration::from_millis(450);
const RESTS: Duration = Duration::from_millis(500);

/// In the order they stand, and the page of Windows' settings for each.
const TILES: [(&str, &str); 12] = [("wifi", "network-wifi"), ("media", ""), ("bluetooth", "bluetooth"), ("hotspot", "network-mobilehotspot"), ("quiet", "notifications"), ("lock", ""), ("airplane", "network-airplanemode"), ("light", "display"), ("sound", "sound"), ("capture", ""), ("power", "powersleep"), ("settings", "")];
const SHADES: [&str; 6] = ["#223044", "#0c0d11", "#2b2140", "#12382f", "#4a1f2b", "#e6eaf2"];
/// What has a list, and what the program calls it (src/near.rs).
pub const LISTS: [(&str, &str); 3] = [("sound", "outputs"), ("bluetooth", "devices"), ("wifi", "networks")];
const FLIPS: [&str; 5] = ["wifi", "bluetooth", "hotspot", "quiet", "airplane"];

fn page(name: &str) -> &'static str {
    TILES.iter().find(|t| t.0 == name).map_or("", |t| t.1)
}

fn list(name: &str) -> Option<&'static str> {
    LISTS.iter().find(|l| l.0 == name).map(|l| l.1)
}

fn strings() -> &'static Value {
    static ALL: OnceLock<Value> = OnceLock::new();
    ALL.get_or_init(|| serde_json::from_str(include_str!("text.json")).unwrap())
}

#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    Flip(&'static str),
    /// Tells the computer to do this.
    Do(&'static str),
    Go(&'static str),
    /// A page of Windows' settings.
    Open(&'static str),
    Play,
    Mute,
    Slide(&'static str, Way),
    /// Asks once more before it does it.
    Sure(&'static str),
    Pick(&'static str, String, bool),
    Itself(String),
    Shade(&'static str),
    Reset,
    Badge(&'static str),
    Grip(&'static str),
    Move(&'static str),
    Nothing,
}

/// How a slider lies: with a knob, standing, or filling its whole place.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Knob,
    Up,
    Side,
}

#[derive(Clone)]
pub struct Spot {
    pub at: [f32; 4],
    pub act: Act,
    tip: &'static str,
    /// The list that a long press opens.
    long: &'static str,
    /// What the other button does.
    right: Option<Act>,
    round: f32,
    /// The tile that gives a little under the finger.
    of: &'static str,
}

/// What the window has to do for it.
pub enum Wish {
    Pc(&'static str, Value),
    /// Changed in the panel itself, for the settings.
    Set(Value),
    /// Holds the mouse until the button is let go.
    Hold,
}

/// One control, and how many places it takes.
#[derive(Clone, PartialEq, Debug)]
struct One {
    name: &'static str,
    w: u32,
    h: u32,
}

struct Press {
    spot: Spot,
    at: (f32, f32),
    since: Instant,
    /// It became a long one, or left its place.
    spent: bool,
}

/// A tile in the hand.
struct Hand {
    name: &'static str,
    sizes: bool,
    from: (f32, f32),
    /// Its corner and size when that began.
    corner: (f32, f32),
    first: (u32, u32),
    begun: bool,
    all: Vec<One>,
}

/// A tile as pixels, for as long as others move or it does.
struct Still {
    one: One,
    off: bool,
    held: bool,
    k: f32,
    photo: Photo,
    /// From the tile's own corner.
    spots: Vec<Spot>,
}

/// A hand that goes to the side also goes up or down a little: that is not
/// meant until it is much of the way.
fn meant((x, y): (f32, f32)) -> (f32, f32) {
    let one = |d: f32, other: f32| {
        let part = ((d.abs() / other.abs().clamp(1.0, STEP * 0.8) - 0.35) / 0.45).clamp(0.0, 1.0);
        d * part * part * (3.0 - 2.0 * part)
    };
    (one(x, y), one(y, x))
}

impl Hand {
    /// Where the tile is seen, and how large: it follows the pointer.
    fn seen(&self, p: (f32, f32)) -> (f32, f32, f32, f32) {
        let (dx, dy) = (p.0 - self.from.0, p.1 - self.from.1);
        let (w, h) = (long(self.first.0), long(self.first.1));
        if !self.sizes {
            return (self.corner.0 + dx, self.corner.1 + dy, w, h);
        }
        let (dx, dy) = meant((dx, dy));
        let ends = |of: fn(&(u32, u32)) -> u32| {
            let all = sizes(self.name).iter().map(of);
            (long(all.clone().min().unwrap()), long(all.max().unwrap()))
        };
        let (wide, tall) = (ends(|s| s.0), ends(|s| s.1));
        let (w, h) = ((w + dx).clamp(wide.0, wide.1), (h + dy).clamp(tall.0, tall.1));
        // At the edge of the panel it grows to the other side.
        (self.corner.0.min(GRID - w), self.corner.1, w, h)
    }
}

struct Busy {
    name: &'static str,
    id: String,
    on: bool,
    until: Instant,
}

struct Look {
    tile: Color,
    fill: f32,
    cover: f32,
    pale: bool,
    ink: Color,
    soft: Color,
    faint: Color,
    edge: Color,
    lit: Color,
    mark: Color,
}

pub struct Board {
    pub c: settings::Control,
    english: bool,
    taste: Taste,
    look: Look,
    pc: Map<String, Value>,
    view: &'static str,
    held: HashMap<&'static str, (Instant, Map<String, Value>)>,
    busy: Option<Busy>,
    sure: Option<(&'static str, Instant)>,
    sends: Option<(&'static str, i32)>,
    sent: Instant,
    pub pointer: Option<(f32, f32)>,
    press: Option<Press>,
    hand: Option<Hand>,
    glides: HashMap<&'static str, (f32, f32, Instant)>,
    /// How much larger a tile still is than its places.
    swells: HashMap<&'static str, (f32, f32, Instant)>,
    /// How much higher the panel still is than what is on it.
    rises: Option<(f32, Instant)>,
    stills: HashMap<&'static str, Still>,
    /// All that lies below the tiles, and its size.
    ground: Option<(f32, f32, f32, Photo, Vec<Spot>)>,
    turned: Option<(Instant, f32)>,
    tip: Option<(&'static str, Instant)>,
    tipped: bool,
    focus: Option<usize>,
    roll: f32,
    most: f32,
    /// How high the tiles were from which a list was opened.
    tall: f32,
    cover: Option<(i64, Option<Photo>)>,
    /// How many times larger it is drawn, for the cover.
    pub k: f32,
    pub spots: Vec<Spot>,
    pub wishes: Vec<Wish>,
    pub fresh: bool,
}

/// It as it is to be seen now.
pub struct Drawn {
    pub layer: Layer,
    pub w: f32,
    pub h: f32,
    /// How much of the height is seen now.
    pub low: f32,
    /// What lies on glass: x, y, width, height and round.
    pub panes: Vec<[f32; 5]>,
}

fn look(c: &settings::Control) -> Look {
    let tile = Color(Color::read(&c.color).0, 1.0);
    let [r, g, b] = [tile.0 >> 16 & 255, tile.0 >> 8 & 255, tile.0 & 255].map(|v| v as f32);
    let pale = r * 0.3 + g * 0.59 + b * 0.11 > 150.0;
    let ink = Color(if pale { 0x131722 } else { 0xffffff }, 1.0);
    let blue = Color(0x2a6be0, 1.0);
    let (soft, faint) = if pale { (Color(0x0f1420, 0.62), Color(0x0f1420, 0.12)) } else { (WHITE.fade(0.62), WHITE.fade(0.14)) };
    Look { tile, fill: c.fill as f32 / 100.0, cover: c.cover as f32 / 100.0, pale, ink, soft, faint, edge: WHITE.fade(if pale { 0.65 } else { 0.2 }), lit: if pale { blue } else { Color(0xe9ebf0, 1.0) }, mark: if pale { WHITE } else { blue } }
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Of the three waves of the loudspeaker.
fn waves(level: i64) -> u8 {
    if level > 66 { 3 } else if level > 33 { 2 } else { (level > 0) as u8 }
}

/// The sizes a control can have.
fn sizes(name: &str) -> &'static [(u32, u32)] {
    if name == "light" || name == "sound" { &[(2, 1), (3, 1), (4, 1), (1, 2), (1, 3)] } else { &[(1, 1), (2, 1), (3, 1), (4, 1), (1, 2), (2, 2), (3, 2), (4, 2)] }
}

/// The nearest of them.
fn fit(name: &str, w: u32, h: u32) -> (u32, u32) {
    let far = |s: &(u32, u32)| (s.0 as f32 - w as f32).hypot(s.1 as f32 - h as f32);
    *sizes(name).iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap()
}

fn usual(name: &str) -> (u32, u32) {
    match name {
        "wifi" | "quiet" => (2, 1),
        "media" => (2, 2),
        "light" | "sound" => (4, 1),
        _ => (1, 1),
    }
}

/// Four in a row, each in the first place where it fits: columns and rows.
fn pack(all: &[One]) -> Vec<(u32, u32)> {
    let mut taken = std::collections::HashSet::new();
    all.iter()
        .map(|one| {
            let cells = |x: u32, y: u32| (0..one.w).flat_map(move |i| (0..one.h).map(move |j| (x + i, y + j)));
            let at = (0..).flat_map(|y| (0..=COLUMNS - one.w.min(COLUMNS)).map(move |x| (x, y))).find(|(x, y)| cells(*x, *y).all(|c| !taken.contains(&c))).unwrap();
            taken.extend(cells(at.0, at.1));
            at
        })
        .collect()
}

fn round_of(w: u32, h: u32) -> f32 {
    if w > 1 && h > 1 || h == 1 && w > 2 { 28.0 } else { CELL / 2.0 }
}

fn long(cells: u32) -> f32 {
    cells as f32 * STEP - GAP
}

/// One tile while it is drawn, from its own corner.
struct Pen {
    to: Layer,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    of: &'static str,
    spots: Vec<Spot>,
}

impl Pen {
    fn spot(&mut self, at: [f32; 4], round: f32, act: Act, tip: &'static str) -> &mut Spot {
        let at = [at[0] + self.x, at[1] + self.y, at[2] + self.x, at[3] + self.y];
        self.spots.push(Spot { at, act, tip, long: "", right: None, round, of: "" });
        self.spots.last_mut().unwrap()
    }

    fn all(&self) -> [f32; 4] {
        [0.0, 0.0, self.w, self.h]
    }
}

impl Board {
    pub fn new() -> Self {
        let c = settings::Control { on: false, color: SHADES[0].into(), fill: 66, blur: 26, panel: true, cover: 34, scale: 100, hidden: Vec::new(), tiles: Vec::new() };
        Self {
            look: look(&c), c, english: false, taste: Taste::default(), pc: Map::new(), view: "", held: HashMap::new(), busy: None, sure: None, sends: None, sent: Instant::now(),
            pointer: None, press: None, hand: None, glides: HashMap::new(), swells: HashMap::new(), rises: None, stills: HashMap::new(), ground: None, turned: None, tip: None, tipped: false, focus: None, roll: 0.0, most: 0.0, tall: 0.0, cover: None, k: 1.0, spots: Vec::new(), wishes: Vec::new(), fresh: true,
        }
    }

    pub fn set(&mut self, c: settings::Control, lang: &str, text: &settings::Text) {
        self.look = look(&c);
        self.c = c;
        self.english = lang == "en";
        self.taste = Taste { font: text.font.clone(), weight: text.weight };
        self.renew();
        self.fresh = true;
    }

    /// Something of the computer is different.
    pub fn told(&mut self, news: Map<String, Value>) {
        // The answers to a slider come while it still moves.
        let own = self.sliding().unwrap_or("");
        if news.iter().any(|(k, v)| k != own && self.pc.get(k) != Some(v)) {
            self.renew();
        }
        self.pc.extend(news);
        self.fresh = true;
    }

    fn renew(&mut self) {
        self.stills.clear();
        self.ground = None;
    }

    /// The slider that is being moved.
    fn sliding(&self) -> Option<&'static str> {
        match self.press.as_ref()?.spot.act {
            Act::Slide(name, _) => Some(name),
            _ => None,
        }
    }

    /// Someone opens it: it begins with its tiles.
    pub fn open(&mut self, pc: Value) {
        if let Value::Object(pc) = pc {
            self.pc = pc;
        }
        (self.view, self.busy, self.sure, self.focus) = ("", None, None, None);
        self.held.clear();
        self.fresh = true;
    }

    /// What nobody looks at is not kept.
    pub fn close(&mut self) {
        (self.press, self.hand, self.tip, self.tipped, self.pointer, self.focus) = (None, None, None, false, None, None);
        (self.rises, _) = (None, (self.glides.clear(), self.swells.clear()));
        self.renew();
        (self.turned, self.cover) = (None, None);
        self.spots.clear();
        if let Some((name, value)) = self.sends.take() {
            self.wishes.push(Wish::Pc(name, value.into()));
        }
    }

    fn t(&self, key: &str) -> &'static str {
        strings()[if self.english { "en" } else { "ar" }][key].as_str().unwrap_or("")
    }

    // ================= what is so now =================
    /// What the person just did counts until Windows has followed.
    fn now(&self, name: &str) -> Value {
        let mut now = self.pc.get(name).cloned().unwrap_or(Value::Null);
        if let Some((_, own)) = self.held.get(name).filter(|(until, _)| *until > Instant::now()) {
            if now.is_null() {
                now = json!({});
            }
            if let Value::Object(now) = &mut now {
                now.extend(own.clone());
            }
        }
        now
    }

    fn mine(&mut self, name: &'static str, change: Value, ms: u64) {
        let until = Instant::now() + Duration::from_millis(ms);
        let of = self.held.entry(name).or_insert_with(|| (until, Map::new()));
        if of.0 < Instant::now() {
            of.1.clear();
        }
        of.0 = until;
        if let Value::Object(change) = change {
            of.1.extend(change);
        }
        self.fresh = true;
    }

    fn on(&self, name: &str) -> bool {
        self.now(name)["on"] == true
    }

    fn level(&self, name: &str) -> i64 {
        self.now(name)["level"].as_i64().unwrap_or(0)
    }

    /// Without the part in the computer there is no tile for it.
    fn there(&self, name: &str) -> bool {
        !(FLIPS.contains(&name) || name == "light" || name == "sound") || self.pc.get(name) != Some(&Value::Null)
    }

    /// All that this computer has, in the person's order.
    fn arranged(&self) -> Vec<One> {
        let known = |x: &Tile| TILES.iter().find(|t| t.0 == x.name).map(|t| t.0);
        let mut all: Vec<One> = Vec::new();
        for x in &self.c.tiles {
            if let Some(name) = known(x).filter(|n| all.iter().all(|a| a.name != *n)) {
                let (w, h) = fit(name, x.w, x.h);
                all.push(One { name, w, h });
            }
        }
        for (name, _) in TILES {
            if all.iter().all(|a| a.name != name) {
                let (w, h) = usual(name);
                all.push(One { name, w, h });
            }
        }
        all.retain(|x| self.there(x.name));
        all
    }

    fn hidden(&self, name: &str) -> bool {
        self.c.hidden.iter().any(|h| h == name)
    }

    /// Those that are shown now; while they are changed the ones that are off
    /// wait at the end, small.
    fn shown(&self) -> Vec<(One, bool)> {
        let all = self.arranged();
        let on: Vec<One> = match &self.hand {
            Some(hand) => hand.all.clone(),
            None => all.iter().filter(|x| !self.hidden(x.name)).cloned().collect(),
        };
        let off = all.into_iter().filter(|x| self.view == "edit" && self.hidden(x.name)).map(|x| (One { w: 1, h: 1, ..x }, true));
        on.into_iter().map(|x| (x, false)).chain(off).collect()
    }

    fn boxed(&self) -> bool {
        self.c.panel || self.view == "edit" || list(self.view).is_some()
    }

    fn rows(&self) -> u32 {
        if self.view == "power" {
            return 2;
        }
        let all: Vec<One> = self.shown().into_iter().map(|x| x.0).collect();
        pack(&all).iter().zip(&all).map(|(at, one)| at.1 + one.h).max().unwrap_or(1)
    }

    /// Its size without anything around it.
    pub fn size(&self) -> (f32, f32) {
        let pad = if self.boxed() { (32.0, 31.0) } else { (0.0, 0.0) };
        let h = if list(self.view).is_some() {
            self.tall.max(LEAST)
        } else {
            let more = match self.view {
                "edit" => 70.0 + GAP + 33.0 + GAP,
                "power" => 0.0,
                _ => 33.0 + GAP,
            };
            long(self.rows()) + more + pad.1
        };
        (GRID + pad.0, h)
    }

    // ================= time =================
    /// Something is on its way to its place.
    pub fn moves(&self) -> bool {
        self.turned.is_some() || self.rises.is_some() || !self.glides.is_empty() || !self.swells.is_empty()
    }

    /// A tile is in the hand: nothing below the pointer may go away.
    pub fn holds(&self) -> bool {
        self.hand.as_ref().is_some_and(|h| h.begun)
    }

    /// The mouse moves something of it.
    pub fn follows(&self) -> bool {
        self.holds() || self.sliding().is_some()
    }

    /// From one height to another, beginning at the one that is seen.
    fn rise(&mut self, before: f32) {
        let more = before - self.size().1;
        if more != 0.0 {
            self.rises = Some((more + self.risen(), Instant::now()));
        }
    }

    fn risen(&self) -> f32 {
        self.rises.map_or(0.0, |(by, since)| by * (1.0 - ease(since.elapsed().as_secs_f32() / GLIDES)))
    }

    /// When something will be different by itself.
    pub fn due(&self) -> Option<Instant> {
        let held = self.held.values().map(|h| h.0);
        let press = self.press.as_ref().filter(|p| !p.spent && !p.spot.long.is_empty()).map(|p| p.since + LONG);
        let sends = self.sends.map(|_| self.sent + Duration::from_millis(40));
        let tip = self.tip.filter(|_| !self.tipped).map(|t| t.1 + RESTS);
        held.chain(press).chain(sends).chain(tip).chain(self.busy.as_ref().map(|b| b.until)).chain(self.sure.map(|s| s.1)).min()
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        let many = self.held.len();
        self.held.retain(|_, h| h.0 > now);
        self.fresh |= many != self.held.len();
        if self.busy.as_ref().is_some_and(|b| b.until <= now) {
            (self.busy, self.fresh) = (None, true);
        }
        if self.sure.is_some_and(|s| s.1 <= now) {
            (self.sure, self.fresh) = (None, true);
        }
        if self.tip.is_some_and(|t| t.1 + RESTS <= now) && !self.tipped {
            (self.tipped, self.fresh) = (true, true);
        }
        if self.sends.is_some() && now >= self.sent + Duration::from_millis(40) {
            let (name, value) = self.sends.take().unwrap();
            self.sent = now;
            self.wishes.push(Wish::Pc(name, value.into()));
        }
        if let Some(press) = self.press.as_mut().filter(|p| !p.spent && !p.spot.long.is_empty() && p.since + LONG <= now) {
            press.spent = true;
            let to = press.spot.long;
            self.go(to);
        }
    }

    // ================= what a press does =================
    fn hush(&mut self) {
        self.fresh |= self.tipped;
        (self.tip, self.tipped) = (None, false);
    }

    fn go(&mut self, to: &'static str) {
        let (is, was) = (list(to), list(self.view).is_some());
        if is.is_some() && !was {
            self.tall = self.size().1;
        }
        self.hush();
        (self.view, self.roll, self.sure, self.focus) = (to, 0.0, None, None);
        if is.is_some() || was {
            // Asked for by its own name; the answer comes under the other one.
            self.wishes.push(Wish::Pc("list", is.map_or(Value::Null, |_| to.into())));
            self.turned = Some((Instant::now(), if is.is_some() { 20.0 } else { -20.0 }));
        }
        self.fresh = true;
    }

    fn change(&mut self, patch: Value) {
        if let Some(c) = patch["color"].as_str() {
            self.c.color = c.into();
        }
        if let Ok(h) = serde_json::from_value(patch["hidden"].clone()) {
            self.c.hidden = h;
        }
        if let Ok(t) = serde_json::from_value(patch["tiles"].clone()) {
            self.c.tiles = t;
        }
        self.look = look(&self.c);
        self.wishes.push(Wish::Set(patch));
        self.fresh = true;
    }

    fn pc(&mut self, what: &'static str, value: impl Into<Value>) {
        self.wishes.push(Wish::Pc(what, value.into()));
        self.fresh = true;
    }

    fn act(&mut self, act: Act) {
        match act {
            Act::Flip(name) => {
                let on = !self.on(name);
                self.mine(name, json!({ "on": on, "name": null }), 3000);
                self.pc(name, on);
            }
            Act::Do(what) => self.pc(what, Value::Null),
            Act::Go(to) => self.go(to),
            Act::Open(page) => self.pc("open", page),
            Act::Play => {
                let on = self.now("media")["playing"] == true;
                self.mine("media", json!({ "playing": !on }), 700);
                self.pc("play", Value::Null);
            }
            Act::Mute => {
                let on = self.now("sound")["muted"] == true;
                self.mine("sound", json!({ "muted": !on }), 1600);
                self.pc("mute", !on);
            }
            Act::Sure(what) => {
                if self.sure.is_some_and(|s| s.0 == what) {
                    self.sure = None;
                    return self.pc(what, Value::Null);
                }
                (self.sure, self.fresh) = (Some((what, Instant::now() + Duration::from_secs(4))), true);
            }
            Act::Pick(name, id, on) => {
                let long = if name == "sound" { 2500 } else { 14000 };
                self.busy = Some(Busy { name, id: id.clone(), on, until: Instant::now() + Duration::from_millis(long) });
                self.pc("pick", json!([name, id]));
            }
            Act::Itself(id) => {
                self.busy = Some(Busy { name: "itself", id, on: false, until: Instant::now() + Duration::from_secs(4) });
                self.fresh = true;
            }
            Act::Shade(color) => self.change(json!({ "color": color })),
            Act::Reset => self.change(json!({ "tiles": [], "hidden": [] })),
            Act::Badge(name) => {
                let mut hidden = self.c.hidden.clone();
                if self.hidden(name) { hidden.retain(|h| h != name) } else { hidden.push(name.into()) }
                let all = as_tiles(&self.arranged());
                self.change(json!({ "hidden": hidden, "tiles": all }));
            }
            Act::Slide(..) | Act::Grip(_) | Act::Move(_) | Act::Nothing => {}
        }
    }

    fn slide(&mut self, name: &'static str, level: f32) {
        let level = level.round().clamp(0.0, 100.0) as i32;
        if level as i64 == self.level(name) && self.held.contains_key(name) {
            return;
        }
        let mut own = json!({ "level": level });
        if name == "sound" && level > 0 {
            own["muted"] = false.into();
        }
        self.mine(name, own, 1600);
        self.sends = Some((name, level));
        self.tick();
    }

    fn slide_to(&mut self, spot: &Spot, (x, y): (f32, f32)) {
        let Act::Slide(name, way) = spot.act else { return };
        let [l, t, r, b] = spot.at;
        self.slide(name, 100.0 * match way {
            Way::Up => (b - y) / (b - t),
            Way::Side => (x - l) / (r - l),
            Way::Knob => (x - l - 21.0) / (r - l - 42.0),
        });
    }

    // ================= the mouse =================
    pub fn at(&self, p: (f32, f32)) -> Option<&Spot> {
        self.spots.iter().rev().find(|s| within(s.at, p))
    }

    pub fn moved(&mut self, p: (f32, f32)) {
        let was = self.pointer.and_then(|w| self.at(w)).map(|s| s.at);
        self.pointer = Some(p);
        if self.hand.is_some() {
            return self.drag(p);
        }
        if let Some(press) = &mut self.press {
            let spot = press.spot.clone();
            if matches!(spot.act, Act::Slide(..)) {
                return self.slide_to(&spot, p);
            }
            if (p.0 - press.at.0).hypot(p.1 - press.at.1) > 8.0 && !spot.long.is_empty() {
                // It is no long press any more, but still one.
                press.since = Instant::now() + Duration::from_secs(3600);
            }
            return;
        }
        let spot = self.at(p).map(|s| (s.at, s.tip));
        self.fresh |= was != spot.map(|s| s.0);
        let tip = spot.map_or("", |s| s.1);
        if tip != self.tip.map_or("", |t| t.0) {
            self.hush();
            self.tip = Some((tip, Instant::now())).filter(|_| !tip.is_empty());
        }
    }

    pub fn left(&mut self) {
        if self.press.is_none() && self.hand.is_none() {
            self.fresh |= self.pointer.take().is_some();
            self.hush();
        }
    }

    pub fn down(&mut self, p: (f32, f32)) {
        self.pointer = Some(p);
        // No tooltip comes to what is being used, until the pointer goes on.
        self.hush();
        self.tip = self.at(p).map(|s| (s.tip, Instant::now() + Duration::from_secs(3600))).filter(|t| !t.0.is_empty());
        let Some(spot) = self.at(p).cloned() else { return };
        self.focus = None;
        self.wishes.push(Wish::Hold);
        if let Act::Move(name) | Act::Grip(name) = spot.act {
            let all: Vec<One> = self.arranged().into_iter().filter(|x| !self.hidden(x.name)).collect();
            let Some(i) = all.iter().position(|x| x.name == name) else { return };
            let at = pack(&all)[i];
            self.hand = Some(Hand { name, sizes: matches!(spot.act, Act::Grip(_)), from: p, corner: (at.0 as f32 * STEP, at.1 as f32 * STEP), first: (all[i].w, all[i].h), begun: false, all });
            return;
        }
        self.slide_to(&spot, p);
        self.press = Some(Press { spot, at: p, since: Instant::now(), spent: false });
        self.fresh = true;
    }

    pub fn up(&mut self, p: (f32, f32)) {
        if let Some(hand) = self.hand.take() {
            if !hand.begun {
                return;
            }
            if let Some(i) = hand.all.iter().position(|x| x.name == hand.name) {
                let (at, one) = (pack(&hand.all)[i], &hand.all[i]);
                let (x, y, w, h) = hand.seen(p);
                if hand.sizes {
                    self.swells.insert(hand.name, (w - long(one.w), h - long(one.h), Instant::now()));
                }
                self.glides.insert(hand.name, (x - at.0 as f32 * STEP, y - at.1 as f32 * STEP, Instant::now()));
            }
            // What is off keeps its place in the order.
            let mut all = hand.all;
            all.extend(self.arranged().into_iter().filter(|x| self.hidden(x.name)));
            return self.change(json!({ "tiles": as_tiles(&all) }));
        }
        let Some(press) = self.press.take() else { return };
        self.fresh = true;
        if !press.spent && within(press.spot.at, p) {
            self.act(press.spot.act);
        }
    }

    /// The mouse was taken away in the middle of it.
    pub fn lost(&mut self) {
        let before = self.size().1;
        self.fresh |= self.press.take().is_some() | self.hand.take().is_some();
        self.rise(before);
    }

    pub fn other(&mut self, p: (f32, f32)) {
        if let Some(act) = self.at(p).and_then(|s| s.right.clone()) {
            self.act(act);
        }
    }

    pub fn wheel(&mut self, p: (f32, f32), by: f32) {
        if let Some(Act::Slide(name, _)) = self.at(p).map(|s| s.act.clone()) {
            return self.slide(name, self.level(name) as f32 + by * 4.0);
        }
        if list(self.view).is_some() {
            let to = (self.roll - by * 60.0).clamp(0.0, self.most);
            self.fresh |= to != self.roll;
            self.roll = to;
        }
    }

    fn drag(&mut self, p: (f32, f32)) {
        let high = self.size().1;
        let Some(mut hand) = self.hand.take() else { return };
        let (dx, dy) = (p.0 - hand.from.0, p.1 - hand.from.1);
        if !hand.begun && dx.hypot(dy) < 5.0 {
            self.hand = Some(hand);
            return;
        }
        hand.begun = true;
        self.fresh = true;
        let was: Vec<_> = hand.all.iter().map(|x| x.name).zip(pack(&hand.all)).collect();
        let i = hand.all.iter().position(|x| x.name == hand.name).unwrap();
        let before = hand.all.clone();
        if hand.sizes {
            // From where the hand began: the tile itself may have to move to
            // another place. A third of the way is enough, as there is no more
            // room beside the last one of a row.
            let (dx, dy) = meant((dx, dy));
            let by = |d: f32| (d.signum() * (d.abs() / STEP + 0.7).floor()) as i32;
            let size = |a: u32, d: f32, most: i32| (a as i32 + by(d)).clamp(1, most) as u32;
            (hand.all[i].w, hand.all[i].h) = fit(hand.name, size(hand.first.0, dx, COLUMNS as i32), size(hand.first.1, dy, 9));
        } else {
            // Of all the places in the order, the one that brings it nearest.
            let to = ((hand.corner.0 + dx) / STEP, (hand.corner.1 + dy) / STEP);
            let one = hand.all.remove(i);
            let (mut best, mut least) = (i, f32::INFINITY);
            for n in 0..=hand.all.len() {
                let mut order = hand.all.clone();
                order.insert(n, one.clone());
                let at = pack(&order)[n];
                let far = (at.0 as f32 - to.0).hypot(at.1 as f32 - to.1) - if n == i { 0.2 } else { 0.0 };
                if far < least - 1e-6 {
                    (least, best) = (far, n);
                }
            }
            hand.all.insert(best, one);
        }
        if hand.all != before {
            // Each one glides to its new place from where it was.
            for (one, at) in hand.all.iter().zip(pack(&hand.all)) {
                let old = was.iter().find(|w| w.0 == one.name).unwrap().1;
                if old != at && one.name != hand.name {
                    let left = self.gliding(one.name);
                    self.glides.insert(one.name, ((old.0 as f32 - at.0 as f32) * STEP + left.0, (old.1 as f32 - at.1 as f32) * STEP + left.1, Instant::now()));
                }
            }
        }
        self.hand = Some(hand);
        self.rise(high);
    }

    fn gliding(&self, name: &str) -> (f32, f32) {
        self.glides.get(name).map_or((0.0, 0.0), |(x, y, since)| {
            let rest = 1.0 - ease(since.elapsed().as_secs_f32() / GLIDES);
            (x * rest, y * rest)
        })
    }

    fn swollen(&self, name: &str) -> (f32, f32) {
        self.swells.get(name).map_or((0.0, 0.0), |(w, h, since)| {
            let rest = 1.0 - ease(since.elapsed().as_secs_f32() / GLIDES);
            (w * rest, h * rest)
        })
    }

    // ================= the keyboard =================
    /// Those that can be reached with it.
    fn stops(&self) -> Vec<usize> {
        let edit = self.view == "edit";
        (0..self.spots.len()).filter(|i| match self.spots[*i].act {
            Act::Move(_) | Act::Grip(_) | Act::Nothing => false,
            Act::Badge(_) | Act::Shade(_) | Act::Reset | Act::Go(_) => true,
            _ => !edit,
        }).collect()
    }

    pub fn key(&mut self, name: &str) {
        let all = self.stops();
        let spot = self.focus.and_then(|f| all.get(f)).map(|i| self.spots[*i].clone());
        self.fresh = true;
        match (name, spot) {
            ("press", Some(spot)) => self.act(spot.act),
            ("press", None) => {}
            ("left" | "right", Some(Spot { act: Act::Slide(of, _), .. })) => self.slide(of, self.level(of) as f32 + if name == "left" { -5.0 } else { 5.0 }),
            _ if all.is_empty() => {}
            _ => {
                let on = matches!(name, "tab" | "right" | "down");
                self.focus = Some(match self.focus {
                    Some(f) => (f + if on { 1 } else { all.len() - 1 }) % all.len(),
                    None => if on { 0 } else { all.len() - 1 },
                });
            }
        }
    }

    // ================= drawing =================
    fn words(&self, text: &str, size: f32, weight: u32, wide: f32) -> Option<Words> {
        words(text, &font(TEXT, size, weight).line(1.35), &self.taste, None).ok().map(|w| w.cut(wide))
    }

    /// Words in this place, at its left or in its middle, and how high they are.
    fn say(&self, to: &mut Layer, text: &str, (size, weight): (f32, u32), [l, t, r]: [f32; 3], middle: bool, ink: Color) -> f32 {
        let Some(words) = self.words(text, size, weight, r - l) else { return 0.0 };
        let h = words.h;
        let x = if middle { (l + r - words.w) / 2.0 } else { l };
        to.words(words, x, t, ink);
        h
    }

    fn over(&self, at: [f32; 4]) -> bool {
        self.pointer.is_some_and(|p| within(at, p)) && self.hand.is_none()
    }

    /// The tile itself: glass with a little light from above.
    fn plate(&self, to: &mut Layer, at: [f32; 4], round: f32, lit: bool, fill: f32) {
        let l = &self.look;
        if lit {
            return to.area(at, round, l.lit);
        }
        to.area(at, round, l.tile.fade(fill));
        to.area(at, round, Ink::Down(vec![(0.0, WHITE.fade(0.09)), (0.6, WHITE.fade(0.015)), (1.0, WHITE.fade(0.015))]));
        to.frame(at, round, 1.0, l.edge);
    }

    /// An icon, and beside or below it what it is and what it does now.
    #[allow(clippy::too_many_arguments)]
    fn face(&self, pen: &mut Pen, (w, h): (u32, u32), name: &str, icon: &str, sub: &str, on: bool, red: bool) {
        let l = &self.look;
        let (ink, soft) = if red { (WHITE, WHITE.fade(0.85)) } else { (l.ink, l.soft) };
        let icons = |to: &mut Layer, x: f32, y: f32, disc: f32, size: f32| {
            to.dot(x, y, disc / 2.0, if on { l.lit } else { l.faint });
            signs(to, icon, [x - size / 2.0, y - size / 2.0, size], 0.0, if on { l.mark } else { ink });
        };
        let (title, to) = (self.t(name), &mut pen.to);
        match (w, h) {
            (1, 1) => signs(to, icon, [(pen.w - 24.0) / 2.0, (pen.h - 24.0) / 2.0, 24.0], 0.0, if on { l.mark } else { ink }),
            (1, _) => {
                icons(to, pen.w / 2.0, 40.0, 42.0, 22.0);
                let lines = if sub.is_empty() { 15.0 } else { 31.0 };
                let y = pen.h - 16.0 - lines;
                let high = self.say(to, title, (11.0, 700), [6.0, y, pen.w - 6.0], true, ink);
                self.say(to, sub, (10.5, 600), [6.0, y + high, pen.w - 6.0], true, soft);
            }
            (_, 1) => {
                icons(to, 38.0, pen.h / 2.0, 42.0, 22.0);
                let y = (pen.h - if sub.is_empty() { 18.2 } else { 34.4 }) / 2.0;
                let high = self.say(to, title, (13.5, 700), [71.0, y, pen.w - 18.0], false, ink);
                self.say(to, sub, (12.0, 600), [71.0, y + high, pen.w - 18.0], false, soft);
            }
            _ => {
                icons(to, 44.0, 43.0, 52.0, 27.0);
                let y = pen.h - 16.0 - if sub.is_empty() { 18.2 } else { 34.4 };
                let high = self.say(to, title, (13.5, 700), [18.0, y, pen.w - 18.0], false, ink);
                self.say(to, sub, (12.0, 600), [18.0, y + high, pen.w - 18.0], false, soft);
            }
        }
    }

    /// A round button without anything behind it, until the pointer is there.
    fn button(&self, pen: &mut Pen, (x, y): (f32, f32), size: f32, (icon, pic): (&'static str, f32), act: Option<Act>, tip: &'static str) {
        let at = [x - size / 2.0, y - size / 2.0, x + size / 2.0, y + size / 2.0];
        let ink = self.look.ink.fade(if act.is_some() { 1.0 } else { 0.35 });
        if let Some(act) = act {
            if self.over([at[0] + pen.x, at[1] + pen.y, at[2] + pen.x, at[3] + pen.y]) {
                pen.to.area(at, 99.0, self.look.faint);
            }
            pen.spot(at, size / 2.0, act, tip);
        }
        signs(&mut pen.to, icon, [x - pic / 2.0, y - pic / 2.0, pic], 0.0, ink);
    }

    fn media(&self, pen: &mut Pen, (w, h): (u32, u32)) {
        let (m, l) = (self.now("media"), &self.look);
        let there = !m.is_null();
        let photo = self.cover.as_ref().and_then(|c| c.1.clone());
        let word = |k: &str| m[k].as_str().filter(|s| !s.is_empty()).map(str::to_owned);
        let title = word("title").unwrap_or_else(|| self.t("media").into());
        let about = if there { word("artist").or(word("app")).unwrap_or_default() } else { self.t("idle").into() };
        let playing = m["playing"] == true;
        let middle = if playing { "pause" } else { "play" };
        let play = there.then_some(Act::Play);
        let cover = |to: &mut Layer, x: f32, y: f32, size: f32, round: f32| {
            let at = [x, y, x + size, y + size];
            match &photo {
                Some(photo) => to.photo(photo, at, round, 1.0),
                None => {
                    to.area(at, round, l.faint);
                    signs(to, "note", [x + size / 2.0 - 12.0, y + size / 2.0 - 12.0, 24.0], 0.0, l.soft);
                }
            }
        };
        let keys = |board: &Board, pen: &mut Pen, xs: [f32; 3], y: f32, size: f32, pic: f32| {
            let can = |k: &str, act| (m[k] == true).then_some(act);
            board.button(pen, (xs[0], y), size, ("prev", pic), can("prev", Act::Do("prev")), "prev");
            board.button(pen, (xs[1], y), size, (middle, pic), play.clone(), middle);
            board.button(pen, (xs[2], y), size, ("next", pic), can("next", Act::Do("next")), "next");
        };
        let (pw, ph) = (pen.w, pen.h);
        match (w, h) {
            (1, 1) => {
                let at = pen.all();
                if let Some(photo) = &photo {
                    pen.to.photo(photo, at, 99.0, 1.0);
                    pen.to.area(at, 99.0, Color(0, 0.38));
                }
                let ink = if photo.is_some() { WHITE } else { l.ink }.fade(if there { 1.0 } else { 0.35 });
                signs(&mut pen.to, middle, [(pw - 24.0) / 2.0, (ph - 24.0) / 2.0, 24.0], 0.0, ink);
                if let Some(act) = play {
                    pen.spot(at, 99.0, act, middle);
                }
            }
            (1, _) => {
                cover(&mut pen.to, 11.0, 11.0, 59.0, 99.0);
                self.button(pen, (pw / 2.0, ph - 30.0), 38.0, (middle, 24.0), play, middle);
            }
            (_, 1) => {
                let size = if w == 3 { 50.0 } else { 59.0 };
                cover(&mut pen.to, 11.0, (ph - size) / 2.0, size, if w == 2 { 99.0 } else { 13.0 });
                let key = if w == 3 { 31.0 } else { 38.0 };
                let end = pw - 14.0 - if w == 2 { key } else { 3.0 * key + 4.0 } - 12.0;
                let (x, y) = (11.0 + size + 12.0, (ph - 34.4) / 2.0);
                let high = self.say(&mut pen.to, &title, (13.5, 700), [x, y, end], false, l.ink);
                self.say(&mut pen.to, &about, (12.0, 600), [x, y + high, end], false, l.soft);
                if w == 2 {
                    self.button(pen, (pw - 14.0 - 19.0, ph / 2.0), key, (middle, 24.0), play, middle);
                } else {
                    let last = pw - 14.0 - key / 2.0;
                    keys(self, pen, [last - 2.0 * key - 4.0, last - key - 2.0, last], ph / 2.0, key, if w == 3 { 20.0 } else { 24.0 });
                }
            }
            (2, _) => {
                cover(&mut pen.to, 16.0, 15.0, 59.0, 13.0);
                let high = self.say(&mut pen.to, &title, (13.5, 700), [16.0, 84.0, pw - 16.0], false, l.ink);
                self.say(&mut pen.to, &about, (12.0, 600), [16.0, 84.0 + high, pw - 16.0], false, l.soft);
                keys(self, pen, [43.0, pw / 2.0, pw - 43.0], ph - 31.0, 38.0, 24.0);
            }
            _ => {
                let size = if w == 3 { 96.0 } else { 144.0 };
                cover(&mut pen.to, 16.0, (ph - size) / 2.0, size, 18.0);
                let (x, end) = (16.0 + size + 16.0, pw - 16.0);
                let y = 16.0 + (ph - 32.0 - 38.0 - 36.4) / 2.0;
                let high = self.say(&mut pen.to, &title, (15.0, 700), [x, y, end], false, l.ink);
                self.say(&mut pen.to, &about, (12.0, 600), [x, y + high, end], false, l.soft);
                let part = (end - x) / 6.0;
                keys(self, pen, [x + part, x + 3.0 * part, x + 5.0 * part], ph - 35.0, 38.0, 24.0);
            }
        }
    }

    fn slider(&self, pen: &mut Pen, name: &'static str, way: Way, at: [f32; 4], round: f32) {
        let (l, n) = (&self.look, self.level(name).clamp(0, 100) as f32 / 100.0);
        let none = l.lit.fade(0.0);
        match way {
            Way::Up => pen.to.area(at, round, Ink::Down(vec![(0.0, none), (1.0 - n, none), (1.0 - n, l.lit), (1.0, l.lit)])),
            Way::Side => pen.to.area(at, round, Ink::Along(vec![(0.0, l.lit), (n, l.lit), (n, none), (1.0, none)])),
            Way::Knob => {
                let (y, x) = ((at[1] + at[3]) / 2.0, at[0] + (at[2] - at[0] - 42.0) * n);
                pen.to.area([at[0], y - 5.0, at[2], y + 5.0], 5.0, l.faint);
                pen.to.area([at[0], y - 5.0, x + 21.0, y + 5.0], 5.0, l.ink.fade(0.92));
                let by = if self.press.as_ref().is_some_and(|p| p.spot.act == Act::Slide(name, way)) { 1.1 } else { 1.0 };
                let knob = |more: f32, down: f32| [x + 21.0 - 21.0 * by - more, y - 13.5 * by - more + down, x + 21.0 + 21.0 * by + more, y + 13.5 * by + more + down];
                for i in 0..4 {
                    pen.to.area(knob(3.0 - i as f32, 1.0), 20.0, Color(0, 0.07));
                }
                pen.to.area(knob(0.0, 0.0), 14.0 * by, if l.pale { WHITE } else { Color(0xeceef2, 1.0) });
            }
        }
        pen.spot(at, round, Act::Slide(name, way), "");
    }

    /// The loudspeaker with as many waves as it is loud.
    fn loud(&self) -> String {
        if self.now("sound")["muted"] == true { "mute".into() } else { format!("loud:{}", waves(self.level("sound"))) }
    }

    fn bar(&self, pen: &mut Pen, w: u32, name: &'static str) {
        let (l, sound) = (&self.look, name == "sound");
        let muted = sound && self.now("sound")["muted"] == true;
        let mute = if muted { "unmute" } else { "mute" };
        if w == 1 {
            let all = pen.all();
            self.slider(pen, name, Way::Up, all, 99.0);
            let (x, y) = (pen.w / 2.0, pen.h - 34.0);
            let ink = if self.level(name) < 24 { l.ink } else { l.mark };
            signs(&mut pen.to, &if sound { self.loud() } else { "sun".into() }, [x - 12.0, y - 12.0, 24.0], 0.0, ink);
            if sound {
                pen.spot([x - 22.0, y - 22.0, x + 22.0, y + 22.0], 22.0, Act::Mute, mute).long = "sound";
            }
            return;
        }
        // Its name leads to more.
        if let Some(words) = self.words(self.t(name), 13.5, 600, pen.w - 60.0) {
            let (wide, high) = (words.w, words.h);
            pen.to.words(words, 22.0, 12.0, l.ink);
            pen.to.turned("M15 5l-7 7 7 7", 24.0, [22.0 + wide + 7.0, 12.0 + (high - 11.0) / 2.0, 11.0], 180.0, Some((l.ink.fade(0.7), 1.8)), None);
            pen.spot([22.0, 12.0, 22.0 + wide + 18.0, 30.0], 6.0, if sound { Act::Go("sound") } else { Act::Open(page(name)) }, "");
        }
        let (t, b) = (29.0, 73.0);
        let y = (t + b) / 2.0;
        let (mut from, mut to) = (20.0, pen.w - 16.0);
        if w > 2 {
            if sound {
                let at = [to - 44.0, t, to, b];
                pen.to.area(at, 22.0, if muted { l.lit } else { l.faint });
                signs(&mut pen.to, &self.loud(), [to - 31.5, y - 9.5, 19.0], 0.0, if muted { l.mark } else { l.ink });
                pen.spot(at, 22.0, Act::Mute, mute).long = "sound";
                to -= 58.0;
            } else {
                signs(&mut pen.to, "dim", [22.0, y - 7.5, 15.0], 0.0, l.soft);
                signs(&mut pen.to, "sun", [to - 21.0, y - 10.5, 21.0], 0.0, l.ink);
                (from, to) = (51.0, to - 35.0);
            }
        }
        self.slider(pen, name, Way::Knob, [from, t, to, b], 22.0);
    }

    /// One tile of the usual view, drawn from its own corner; it may be a little
    /// larger or smaller than its places.
    fn tile(&self, one: &One, (x, y): (f32, f32), (w, h): (f32, f32), off: bool) -> Pen {
        let mut pen = Pen { to: Layer::new(&[]), x, y, w, h, of: one.name, spots: Vec::new() };
        let (name, size) = (one.name, (one.w, one.h));
        let flips = FLIPS.contains(&name);
        let on = flips && self.on(name);
        let whole = pen.all();
        let held = self.hand.as_ref().is_some_and(|f| f.name == name && f.begun);
        let fill = if off { self.look.fill * 0.5 } else if held { 0.92 } else { self.look.fill };
        self.plate(&mut pen.to, whole, round_of(one.w, one.h), on && size == (1, 1) && !off, fill);
        if off {
            let mut faint = Pen { to: Layer::new(&[]), spots: Vec::new(), ..pen };
            self.face(&mut faint, size, name, icon(name), "", false, false);
            let Pen { to, .. } = std::mem::replace(&mut faint, self.empty());
            let mut pen = Pen { to: Layer::new(&[]), x, y, w, h, of: name, spots: Vec::new() };
            self.plate(&mut pen.to, whole, round_of(1, 1), false, fill);
            pen.to.within(to, Matrix3x2::identity(), 0.35);
            return pen;
        }
        match name {
            "media" => self.media(&mut pen, size),
            "light" | "sound" => self.bar(&mut pen, one.w, name),
            _ => {
                let s = self.now(name);
                let sub = if flips { s["name"].as_str().filter(|n| !n.is_empty()).unwrap_or(self.t(if on { "on" } else { "off" })) } else { "" };
                self.face(&mut pen, size, name, icon(name), sub, on, false);
                let act = match name {
                    "power" => Act::Go("power"),
                    _ if flips => Act::Flip(name),
                    _ => Act::Do(name),
                };
                let long = if list(name).is_some() { name } else { "" };
                let spot = pen.spot(whole, round_of(one.w, one.h), act, name);
                (spot.long, spot.of) = (long, name);
            }
        }
        // The other button leads to its list, or to Windows' settings.
        let right = if list(name).is_some() { Some(Act::Go(name)) } else { Some(page(name)).filter(|p| !p.is_empty()).map(Act::Open) };
        let tip = if name == "media" { "" } else { name };
        for spot in &mut pen.spots {
            spot.right = right.clone();
            if spot.tip.is_empty() {
                spot.tip = tip;
            }
        }
        let rest = Spot { at: [x, y, x + w, y + h], act: Act::Nothing, tip, long: "", right, round: 0.0, of: "" };
        pen.spots.insert(0, rest);
        pen
    }

    fn empty(&self) -> Pen {
        Pen { to: Layer::new(&[]), x: 0.0, y: 0.0, w: 0.0, h: 0.0, of: "", spots: Vec::new() }
    }

    /// Puts it on the panel; pressed it gives a little.
    fn put(&self, to: &mut Layer, spots: &mut Vec<Spot>, pen: Pen, by: f32) {
        let sunk = self.press.as_ref().is_some_and(|p| !p.spent && !pen.of.is_empty() && p.spot.of == pen.of);
        let s = by * if sunk { 0.95 } else { 1.0 };
        let (cx, cy) = (pen.w / 2.0, pen.h / 2.0);
        to.within(pen.to, Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: pen.x + cx - cx * s, M32: pen.y + cy - cy * s }, 1.0);
        spots.extend(pen.spots);
    }

    /// A tile with only words in it, at the foot.
    fn word(&self, words: Words, at: [f32; 4], act: Act, of: &'static str) -> Pen {
        let mut pen = Pen { to: Layer::new(&[]), x: at[0], y: at[1], w: at[2] - at[0], h: at[3] - at[1], of, spots: Vec::new() };
        let whole = pen.all();
        self.plate(&mut pen.to, whole, 17.0, false, self.look.fill);
        let (x, y) = ((pen.w - words.w) / 2.0, (pen.h - words.h) / 2.0);
        pen.to.words(words, x, y, self.look.ink);
        pen.spot(whole, 17.0, act, "").of = of;
        pen
    }

    /// With `still` those that don't change are drawn once and then only laid
    /// where they are.
    fn grid(&mut self, to: &mut Layer, spots: &mut Vec<Spot>, x0: f32, y0: f32, still: bool) {
        let mut stills = std::mem::take(&mut self.stills);
        let shown = self.shown();
        let all: Vec<One> = shown.iter().map(|s| s.0.clone()).collect();
        let edit = self.view == "edit";
        let (mut last, mut top) = (None, None);
        for ((one, off), at) in shown.iter().zip(pack(&all)) {
            let hand = self.hand.as_ref().filter(|f| f.name == one.name && f.begun);
            let (glide, more) = (self.gliding(one.name), self.swollen(one.name));
            let mut size = (long(one.w) + more.0, long(one.h) + more.1);
            let (mut x, mut y) = (at.0 as f32 * STEP + glide.0, at.1 as f32 * STEP + glide.1);
            let mut by = 1.0;
            if let Some(hand) = hand {
                let seen = hand.seen(self.pointer.unwrap_or(hand.from));
                (x, y, size) = (seen.0, seen.1, (seen.2, seen.3));
                by = if hand.sizes { 1.0 } else { 1.04 };
            }
            let same = size == (long(one.w), long(one.h)) && self.sliding() != Some(one.name);
            if still && same {
                let (at, held) = ((x0 + x, y0 + y), by > 1.0);
                if stills.get(one.name).is_none_or(|s| s.one != *one || s.off != *off || s.held != held || s.k != self.k) {
                    if let Some(new) = self.still(one, size, *off, edit, by) {
                        stills.insert(one.name, new);
                    }
                }
                if let Some(s) = stills.get(one.name).filter(|s| s.one == *one) {
                    let own = s.spots.iter().cloned().map(|mut s| {
                        s.at = [s.at[0] + at.0, s.at[1] + at.1, s.at[2] + at.0, s.at[3] + at.1];
                        s
                    });
                    if held {
                        top = Some((s.photo.clone(), at, own.collect::<Vec<_>>()));
                    } else {
                        to.lay(&s.photo, at.0 - AROUND, at.1 - AROUND, glide == (0.0, 0.0));
                        spots.extend(own);
                    }
                    continue;
                }
            }
            let mut pen = self.tile(one, (x0 + x, y0 + y), size, *off);
            if edit {
                self.handles(&mut pen, one, *off);
            }
            if hand.is_some() {
                last = Some((pen, by));
            } else {
                self.put(to, spots, pen, 1.0);
            }
        }
        // What is in the hand is over all the others.
        if let Some((pen, by)) = last {
            self.lift(to, &pen, by);
            self.put(to, spots, pen, by);
        }
        if let Some((photo, at, own)) = top {
            to.lay(&photo, at.0 - AROUND, at.1 - AROUND, true);
            spots.extend(own);
        }
        self.stills = stills;
    }

    /// The shadow of what is in the hand.
    fn lift(&self, to: &mut Layer, pen: &Pen, by: f32) {
        if by > 1.0 {
            for i in 0..8 {
                let more = 12.0 - 2.0 * i as f32;
                to.area([pen.x - more, pen.y - more + 12.0, pen.x + pen.w + more, pen.y + pen.h + more + 12.0], 40.0 + more, Color(0, 0.05));
            }
        }
    }

    fn still(&self, one: &One, size: (f32, f32), off: bool, edit: bool, by: f32) -> Option<Still> {
        let mut pen = self.tile(one, (0.0, 0.0), size, off);
        if edit {
            self.handles(&mut pen, one, off);
        }
        let (mut to, mut spots) = (Layer::new(&[]), Vec::new());
        self.lift(&mut to, &pen, by);
        self.put(&mut to, &mut spots, pen, by);
        let photo = to.still(self.k, [-AROUND, -AROUND, size.0 + AROUND, size.1 + AROUND])?;
        Some(Still { one: one.clone(), off, held: by > 1.0, k: self.k, photo, spots })
    }

    /// While the tiles are changed: off and on, and the corner that makes them
    /// larger and smaller.
    fn handles(&self, pen: &mut Pen, one: &One, off: bool) {
        pen.spots.clear();
        let large = round_of(one.w, one.h) < 30.0;
        let whole = pen.all();
        if !off {
            pen.spot(whole, 0.0, Act::Move(one.name), "");
            let d = if large { 3.0 } else { 7.0 };
            let (x, y) = (pen.w - d - 1.9, pen.h - d - 1.9);
            let arc = format!("M{x} {}A13 13 0 0 1 {} {y}", y - 13.0, x - 13.0);
            pen.to.sign(&arc, 1.0, [0.0, 1.0, 1.0], Some((Color(0, 0.35), 4.4)), None);
            pen.to.sign(&arc, 1.0, [0.0, 0.0, 1.0], Some((WHITE, 3.8)), None);
            pen.spot([pen.w - 32.0, pen.h - 32.0, pen.w, pen.h], 0.0, Act::Grip(one.name), "");
        }
        let c = if large { 8.0 } else { 11.0 };
        for i in 0..3 {
            pen.to.dot(c, c + 2.0, 15.0 - i as f32, Color(0, 0.08));
        }
        pen.to.dot(c, c, 12.0, Color(if off { 0x34c759 } else { 0xf2f4f8 }, 1.0));
        let ink = if off { WHITE } else { Color(0x14171f, 1.0) };
        pen.to.line((c - 4.4, c), (c + 4.4, c), 2.2, ink);
        if off {
            pen.to.line((c, c - 4.4), (c, c + 4.4), 2.2, ink);
        }
        pen.spot([c - 13.0, c - 13.0, c + 13.0, c + 13.0], 13.0, Act::Badge(one.name), "");
    }

    fn power(&self, to: &mut Layer, spots: &mut Vec<Spot>, x0: f32, y0: f32) {
        for (i, (name, icon)) in [("back", "back"), ("sleep", "sleep"), ("restart", "restart"), ("shutdown", "power")].into_iter().enumerate() {
            let (x, y) = (x0 + (i % 2) as f32 * 2.0 * STEP, y0 + (i / 2) as f32 * STEP);
            let mut pen = Pen { to: Layer::new(&[]), x, y, w: long(2), h: CELL, of: name, spots: Vec::new() };
            let (whole, red) = (pen.all(), self.sure.is_some_and(|s| s.0 == name));
            if red { pen.to.area(whole, CELL / 2.0, Color(0xe5484d, 1.0)) } else { self.plate(&mut pen.to, whole, CELL / 2.0, false, self.look.fill) }
            self.face(&mut pen, (2, 1), name, icon, if red { self.t("sure") } else { "" }, false, red);
            pen.spot(whole, CELL / 2.0, if i == 0 { Act::Go("") } else { Act::Sure(name) }, "").of = name;
            self.put(to, spots, pen, 1.0);
        }
    }

    // ================= the lists =================
    fn waits(&self, name: &str, id: &str, on: bool) -> bool {
        self.busy.as_ref().is_some_and(|b| b.name == name && b.id == id && b.on == on)
    }

    /// One of a list: its icon, what is below its name, its mark, and what a
    /// press does.
    fn one_of(&self, name: &'static str, x: &Value) -> (String, String, &'static str, Option<Act>, bool) {
        let word = |k: &str| x[k].as_str().unwrap_or("");
        let (id, on, wait) = (word("id"), x["on"] == true, self.waits(name, word("id"), x["on"] == true));
        let icon = match word("kind") {
            "other" => "bluetooth",
            "keyboard" => "keys",
            kind => kind,
        };
        let pick = Act::Pick(name, id.into(), on);
        match name {
            "sound" => {
                // It is where it was put at once.
                let on = self.busy.as_ref().filter(|b| b.name == name).map_or(on, |b| b.id == id);
                (icon.into(), if on { self.t("here").into() } else { word("what").into() }, if on { "ok" } else { "" }, (!on).then_some(pick), on)
            }
            "bluetooth" => {
                let alone = self.busy.as_ref().is_some_and(|b| b.name == "itself" && b.id == id);
                let sub = if wait { if on { "leaving" } else { "joining" } } else if alone { "itself" } else if on { "connected" } else { "apart" };
                let act = if x["calls"] == true { Some(pick) } else { (!on).then(|| Act::Itself(id.into())) };
                (icon.into(), self.t(sub).into(), "", act, on)
            }
            _ => {
                let (known, locked) = (x["known"] == true, x["locked"] == true);
                let sub = if wait { "joining" } else if on { "connected" } else if known { "known" } else if locked { "locked" } else { "free" };
                let end = if on { "ok" } else if !known { "out" } else if locked { "lock" } else { "" };
                // Only Windows itself asks for a password.
                let act = if on { None } else if known { Some(pick) } else { Some(Act::Open(page("wifi"))) };
                (format!("wifi:{}", x["bars"].as_u64().unwrap_or(3)), self.t(sub).into(), end, act, on)
            }
        }
    }

    fn list(&mut self, to: &mut Layer, spots: &mut Vec<Spot>, name: &'static str, [l, t, r, b]: [f32; 4]) {
        let look = &self.look;
        let mut top = Pen { to: Layer::new(&[]), x: l, y: t, w: r - l, h: 42.0, of: "", spots: Vec::new() };
        top.to.dot(21.0, 21.0, 21.0, look.faint);
        self.button(&mut top, (21.0, 21.0), 42.0, ("back", 21.0), Some(Act::Go("")), "back");
        self.say(&mut top.to, self.t(name), (16.0, 700), [54.0, 10.2, top.w - 60.0], false, look.ink);
        if name != "sound" {
            let on = self.on(name);
            let at = [top.w - 48.0, 7.0, top.w, 35.0];
            top.to.area(at, 14.0, if on { look.lit } else { look.faint });
            top.to.dot(top.w - if on { 14.0 } else { 34.0 }, 21.0, 11.0, if on { look.mark } else { WHITE });
            top.spot(at, 14.0, Act::Flip(name), "");
        }
        self.put(to, spots, top, 1.0);
        let mut y = t + 53.0;
        if name == "sound" && !self.now("sound").is_null() {
            let mut level = Pen { to: Layer::new(&[]), x: l, y, w: r - l, h: 44.0, of: "", spots: Vec::new() };
            let whole = level.all();
            level.to.area(whole, 22.0, look.faint);
            self.slider(&mut level, "sound", Way::Side, whole, 22.0);
            let ink = if self.level("sound") < 24 { look.ink } else { look.mark };
            signs(&mut level.to, &self.loud(), [15.0, 11.0, 22.0], 0.0, ink);
            self.put(to, spots, level, 1.0);
            y += 55.0;
        }
        // At the end, more of it in Windows' settings.
        let more = |board: &Board, to: &mut Layer, spots: &mut Vec<Spot>, key: &str, act: Act, y: f32| {
            let Some(words) = board.words(board.t(key), 12.5, 600, r - l - 40.0) else { return };
            let wide = words.w + 36.0;
            let at = [(l + r - wide) / 2.0, y, (l + r + wide) / 2.0, y + 33.0];
            let over = board.over(at);
            if over {
                to.area(at, 17.0, board.look.faint);
            }
            let x = at[0] + 18.0;
            to.words(words, x, y + 8.0, if over { board.look.ink } else { board.look.soft });
            spots.push(Spot { at, act, tip: "", long: "", right: None, round: 17.0, of: "" });
        };
        more(self, to, spots, &format!("more.{name}"), Act::Open(page(name)), b - 33.0);
        let room = [l, y, r, b - 44.0];

        // What is in the list: a caption, a group of rows, or a note.
        enum Part {
            Cap(&'static str),
            Group(Vec<Value>),
            Note(String),
            Allow,
        }
        let mut parts = Vec::new();
        let state = self.pc.get(list(name).unwrap_or("")).cloned().unwrap_or(Value::Null);
        let all = if name == "wifi" { state["list"].as_array().cloned() } else { state.as_array().cloned() };
        match all {
            _ if name != "sound" && !self.on(name) => parts.push(Part::Note(format!("off.{name}"))),
            None => parts.push(Part::Note("looking".into())),
            Some(_) if name == "wifi" && state["seen"] != true => parts.extend([Part::Note("blind".into()), Part::Allow]),
            Some(all) => {
                let none = all.is_empty();
                let (on, off): (Vec<_>, Vec<_>) = all.into_iter().partition(|x| if name == "sound" { self.one_of(name, x).4 } else { x["on"] == true });
                let alone = none || name == "wifi" && off.is_empty();
                if !on.is_empty() {
                    parts.extend([Part::Cap(if name == "sound" { "from" } else { "connected" }), Part::Group(on)]);
                }
                if !off.is_empty() {
                    parts.extend([Part::Cap(match name { "sound" => "to", "wifi" => "around", _ => "yours" }), Part::Group(off)]);
                }
                if alone {
                    parts.push(Part::Note(format!("none.{name}")));
                }
            }
        }
        let note = |board: &Board, key: &str| words(board.t(key), &font(TEXT, 12.5, 600).line(1.35), &board.taste, Some(r - l - 38.0)).ok();
        let high = |board: &Board, part: &Part| match part {
            Part::Cap(_) => 16.2,
            Part::Group(rows) => 14.0 + 57.0 * rows.len() as f32 - 7.0,
            Part::Note(key) => note(board, key).map_or(0.0, |w| w.h) + 42.0,
            Part::Allow => 33.0,
        };
        let whole = parts.iter().map(|p| high(self, p) + 10.0).sum::<f32>() - 10.0;
        self.most = (whole - (room[3] - room[1])).max(0.0);
        self.roll = self.roll.min(self.most);
        let mut y = room[1] - self.roll;
        let all = to;
        let to = &mut Layer::new(&[]);
        let look = &self.look;
        for part in &parts {
            let h = high(self, part);
            if y < room[3] && y + h > room[1] {
                match part {
                    Part::Cap(key) => {
                        if let Some(words) = self.words(self.t(key), 12.0, 600, r - l - 28.0) {
                            let x = if self.english { l + 14.0 } else { r - 14.0 - words.w };
                            to.words(words, x, y, look.soft);
                        }
                    }
                    Part::Allow => more(self, to, spots, "allow", Act::Open("privacy-location"), y),
                    Part::Note(key) => {
                        self.plate(to, [l, y, r, y + h], 27.0, false, look.fill);
                        if let Some(words) = note(self, key) {
                            let x = (l + r - words.w) / 2.0;
                            to.words(words, x, y + 21.0, look.soft);
                        }
                    }
                    Part::Group(rows) => {
                        self.plate(to, [l, y, r, y + h], 27.0, false, look.fill);
                        for (i, x) in rows.iter().enumerate() {
                            let at = [l + 7.0, y + 7.0 + 57.0 * i as f32, r - 7.0, y + 57.0 + 57.0 * i as f32];
                            if at[1] < room[3] && at[3] > room[1] {
                                self.row(to, spots, name, x, at, room);
                            }
                        }
                    }
                }
            }
            y += h + 10.0;
        }
        all.rounded(std::mem::replace(to, Layer::new(&[])), room, 26.0);
    }

    fn row(&self, to: &mut Layer, spots: &mut Vec<Spot>, name: &'static str, x: &Value, at: [f32; 4], room: [f32; 4]) {
        let l = &self.look;
        let (icon, sub, end, act, on) = self.one_of(name, x);
        let seen = [at[0], at[1].max(room[1]), at[2], at[3].min(room[3])];
        let (ink, soft, mark) = match (on, l.pale) {
            (true, false) => (Color(0x131722, 1.0), Color(0x0f1420, 0.6), l.mark),
            (true, true) => (WHITE, WHITE.fade(0.75), l.mark),
            _ => (l.ink, l.soft, l.ink),
        };
        if on {
            to.area(at, 20.0, l.lit);
        } else if self.over(seen) && act.is_some() {
            to.area(at, 20.0, l.faint);
        }
        let middle = (at[1] + at[3]) / 2.0;
        signs(to, &icon, [at[0] + 12.0, middle - 11.0, 22.0], 0.0, mark);
        let mut right = at[2] - 15.0;
        if !end.is_empty() {
            signs(to, end, [right - 17.0, middle - 8.5, 17.0], 0.0, if on { mark } else { soft });
            right -= 29.0;
        }
        if let Some(percent) = x["percent"].as_u64() {
            signs(to, "battery", [right - 17.0, middle - 8.5, 17.0], 0.0, soft);
            right -= 22.0;
            if let Some(words) = self.words(&format!("{percent}%"), 11.5, 600, 60.0) {
                let (w, h) = (words.w, words.h);
                to.words(words, right - w, middle - h / 2.0, soft);
                right -= w + 12.0;
            }
        }
        let y = middle - if sub.is_empty() { 9.1 } else { 16.9 };
        let high = self.say(to, x["name"].as_str().unwrap_or(""), (13.5, 600), [at[0] + 46.0, y, right], false, ink);
        self.say(to, &sub, (11.5, 600), [at[0] + 46.0, y + high, right], false, soft);
        if let Some(act) = act {
            spots.push(Spot { at: seen, act, tip: "", long: "", right: None, round: 20.0, of: "" });
        }
    }

    // ================= all of it =================
    pub fn draw(&mut self, cover: impl FnOnce() -> Vec<u8>) -> Drawn {
        self.fresh = false;
        let song = self.pc.get("media").map_or(0, |m| m["cover"].as_i64().unwrap_or(0));
        if self.cover.as_ref().is_none_or(|c| c.0 != song) {
            let most = (144.0 * self.k).ceil() as u32;
            self.cover = Some((song, (song != 0).then(|| Photo::read(&cover(), most)).flatten()));
        }
        self.glides.retain(|_, g| g.2.elapsed().as_secs_f32() < GLIDES);
        self.swells.retain(|_, g| g.2.elapsed().as_secs_f32() < GLIDES);
        self.rises = self.rises.filter(|r| r.1.elapsed().as_secs_f32() < GLIDES);
        let turned = self.turned.map(|(since, by)| (since.elapsed().as_secs_f32() / 0.2, by)).filter(|t| t.0 < 1.0);
        if turned.is_none() {
            self.turned = None;
        }
        let ((w, whole), boxed) = (self.size(), self.boxed());
        // It gets longer, and shorter, as softly as the tiles move.
        let risen = if self.view == "edit" { self.risen() } else { 0.0 };
        let h = whole + risen;
        let still = turned.is_none() && (self.view.is_empty() || self.view == "edit") && (self.follows() || !self.glides.is_empty() || !self.swells.is_empty() || self.rises.is_some());
        if !still {
            self.renew();
        }
        let (x0, y0) = if boxed { (16.0, 16.0) } else { (0.0, 0.0) };
        let mut layer = Layer::new(&[]);
        let ground = self.ground.take().filter(|g| still && (g.0, g.1, g.2) == (w, h, self.k));
        let look = &self.look;
        if boxed && ground.is_none() {
            let at = [0.0, 0.0, w, h];
            // Never so clear that the mouse would go through it.
            layer.area(at, 42.0, look.tile.fade(look.cover.max(0.02)));
            layer.area(at, 42.0, Ink::Down(vec![(0.0, WHITE.fade(0.06)), (0.45, WHITE.fade(0.004)), (1.0, WHITE.fade(0.004))]));
            layer.frame(at, 42.0, 1.0, WHITE.fade(0.2));
        }
        let (mut to, mut spots) = (Layer::new(&[]), Vec::new());
        let mut panes = Vec::new();
        if let Some(name) = LISTS.iter().map(|l| l.0).find(|l| *l == self.view) {
            self.list(&mut to, &mut spots, name, [x0, y0, x0 + GRID, h - 15.0]);
        } else if self.view == "power" {
            self.power(&mut to, &mut spots, x0, y0);
            panes = (0..4).map(|i| [(i % 2) as f32 * 2.0 * STEP, (i / 2) as f32 * STEP, long(2), CELL, CELL / 2.0]).collect();
        } else {
            let all: Vec<One> = self.shown().into_iter().map(|s| s.0).collect();
            panes = all.iter().zip(pack(&all)).map(|(one, at)| [at.0 as f32 * STEP, at.1 as f32 * STEP, long(one.w), long(one.h), round_of(one.w, one.h)]).collect();
            let mut y = y0 + long(self.rows()) + GAP + risen;
            let edit = self.view == "edit";
            // What stands below the tiles, and the panel, are drawn first.
            let (mut foot_to, mut foot_spots) = (Layer::new(&[]), Vec::new());
            if edit && ground.is_none() {
                self.plate(&mut foot_to, [x0, y, x0 + GRID, y + 70.0], 28.0, false, self.look.fill);
                for (i, shade) in SHADES.into_iter().enumerate() {
                    let x = x0 + 40.0 + i as f32 * (GRID - 80.0) / 5.0;
                    let at = [x - 18.0, y + 17.0, x + 18.0, y + 53.0];
                    let r = if self.over(at) { 19.8 } else { 18.0 };
                    if shade == self.c.color {
                        foot_to.dot(x, y + 35.0, 23.0, self.look.ink);
                        foot_to.dot(x, y + 35.0, 21.0, self.look.tile);
                    }
                    foot_to.dot(x, y + 35.0, r, Color(Color::read(shade).0, 1.0));
                    foot_to.frame([x - r, y + 35.0 - r, x + r, y + 35.0 + r], 99.0, 1.0, WHITE.fade(0.35));
                    foot_spots.push(Spot { at, act: Act::Shade(shade), tip: "", long: "", right: None, round: 18.0, of: "" });
                }
            }
            if edit {
                y += 70.0 + GAP;
            }
            let foot: Vec<_> = if edit { vec![("reset", Act::Reset), ("done", Act::Go(""))] } else { vec![("edit", Act::Go("edit"))] };
            let foot: Vec<_> = foot.into_iter().filter_map(|(key, act)| Some((key, act, self.words(self.t(key), 12.5, 600, 160.0)?))).collect();
            let wide: f32 = foot.iter().map(|f| f.2.w + 52.0).sum::<f32>() + 10.0 * (foot.len() - 1) as f32;
            let mut x = x0 + (GRID - wide) / 2.0;
            for (key, act, words) in foot {
                let one = words.w + 52.0;
                panes.push([x, y, one, 33.0, 17.0]);
                if ground.is_none() {
                    let pen = self.word(words, [x, y, x + one, y + 33.0], act, key);
                    self.put(&mut foot_to, &mut foot_spots, pen, 1.0);
                }
                x += one + 10.0;
            }
            // As pixels, too, while something moves over it.
            let ground = if still && self.rises.is_none() && ground.is_none() {
                let mut all = std::mem::replace(&mut layer, Layer::new(&[]));
                all.within(std::mem::replace(&mut foot_to, Layer::new(&[])), Matrix3x2::identity(), 1.0);
                all.still(self.k, [0.0, 0.0, w, h]).map(|photo| (w, h, self.k, photo, std::mem::take(&mut foot_spots)))
            } else {
                ground
            };
            match &ground {
                Some((.., photo, own)) => {
                    layer.lay(photo, 0.0, 0.0, true);
                    foot_spots = own.clone();
                }
                None => to.within(foot_to, Matrix3x2::identity(), 1.0),
            }
            self.ground = ground;
            self.grid(&mut to, &mut spots, x0, y0, still);
            // The keyboard comes to them last.
            spots.extend(foot_spots);
        }
        if boxed {
            panes = vec![[0.0, 0.0, w, h, 42.0]];
        }
        self.spots = spots;
        let stops = self.stops();
        self.focus = self.focus.filter(|f| *f < stops.len());
        if let Some(spot) = self.focus.map(|f| &self.spots[stops[f]]) {
            let [l, t, r, b] = spot.at;
            to.frame([l + 1.5, t + 1.5, r - 1.5, b - 1.5], spot.round, 2.5, self.look.ink);
        }
        if self.tipped {
            self.tooltip(&mut to, w);
        }
        match turned {
            Some((t, by)) => layer.within(to, Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: by * (1.0 - ease(t)), M32: 0.0 }, ease(t).max(0.02)),
            None => layer.within(to, Matrix3x2::identity(), 1.0),
        }
        // The window is as high as both, so that it changes only once.
        Drawn { layer, w, h: h.max(whole), low: h, panes }
    }

    /// What a button is, for a pointer that rests on it: above it, or below
    /// where there is no room; always within the panel.
    fn tooltip(&self, to: &mut Layer, wide: f32) {
        let Some((name, _)) = self.tip else { return };
        let Some(at) = self.spots.iter().find(|s| s.tip == name).map(|s| s.at) else { return };
        let state = if FLIPS.contains(&name) { format!(" · {}", self.t(if self.on(name) { "on" } else { "off" })) } else { String::new() };
        let title = format!("{}{state}", self.t(name));
        let more = self.t(&format!("tip.{name}"));
        let lines: Vec<_> = [(title.as_str(), 12.5, 600, WHITE), (more, 11.2, 400, WHITE.fade(0.7))]
            .into_iter()
            .filter(|l| !l.0.is_empty())
            .filter_map(|(text, size, weight, ink)| Some((words(text, &font(TEXT, size, weight).line(1.35), &self.taste, Some(226.0)).ok()?, ink)))
            .collect();
        let w = lines.iter().map(|l| l.0.w).fold(0.0, f32::max) + 24.0;
        let h = lines.iter().map(|l| l.0.h).sum::<f32>() + 16.0;
        let x = ((at[0] + at[2] - w) / 2.0).clamp(8.0, (wide - w - 8.0).max(8.0));
        let y = if at[1] - h - 8.0 >= 8.0 { at[1] - h - 8.0 } else { at[3] + 8.0 };
        to.area([x, y, x + w, y + h], 13.0, Color(0x141924, 0.95));
        to.frame([x, y, x + w, y + h], 13.0, 1.0, WHITE.fade(0.14));
        let mut top = y + 7.5;
        for (words, ink) in lines {
            let high = words.h;
            let left = x + (w - words.w) / 2.0;
            to.words(words, left, top, ink);
            top += high;
        }
    }
}

fn icon(name: &'static str) -> &'static str {
    match name {
        "light" => "sun",
        "sound" => "loud",
        "media" => "note",
        name => name,
    }
}

fn as_tiles(all: &[One]) -> Vec<Tile> {
    all.iter().map(|x| Tile { name: x.name.into(), w: x.w, h: x.h }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plate::Plate;

    fn board() -> Board {
        let mut b = Board::new();
        b.set(b.c.clone(), &std::env::var("GB_LANG").unwrap_or("ar".into()), &serde_json::from_value(json!({ "font": "", "weight": 0 })).unwrap());
        b.open(json!({
            "wifi": { "on": true, "name": "Home" }, "bluetooth": { "on": true, "name": null }, "hotspot": { "on": false }, "quiet": { "on": false }, "airplane": { "on": false },
            "light": { "level": 70 }, "sound": { "level": 54, "muted": false }, "media": { "title": "A song with quite a long name", "artist": "Somebody", "playing": true, "prev": true, "next": false, "cover": 0 },
            "outputs": [{ "id": "a", "name": "Arctis 7", "what": "Headset", "kind": "headset", "on": true }, { "id": "b", "name": "Screen", "what": "HDMI", "kind": "screen", "on": false }],
            "devices": [{ "id": "m", "name": "Mouse", "kind": "mouse", "on": true, "percent": 80 }, { "id": "h", "name": "Buds", "kind": "headset", "on": false, "calls": true }],
            "networks": { "seen": true, "list": (0..12).map(|i| json!({ "id": format!("n{i}"), "name": format!("Network {i}"), "known": i < 3, "locked": i % 2 == 0, "bars": 3 - i / 5, "on": i == 0 })).collect::<Vec<_>>() }
        }));
        b
    }

    fn at(b: &Board, act: &Act) -> (f32, f32) {
        let s = b.spots.iter().rfind(|s| s.act == *act).unwrap_or_else(|| panic!("{act:?}"));
        ((s.at[0] + s.at[2]) / 2.0, (s.at[1] + s.at[3]) / 2.0)
    }

    fn click(b: &mut Board, act: Act) {
        let p = at(b, &act);
        b.down(p);
        b.up(p);
        b.draw(Vec::new);
    }

    fn asked(b: &mut Board) -> Vec<(String, Value)> {
        std::mem::take(&mut b.wishes).into_iter().filter_map(|w| match w {
            Wish::Pc(what, v) => Some((what.to_owned(), v)),
            Wish::Set(v) => Some(("set".into(), v)),
            Wish::Hold => None,
        }).collect()
    }

    #[test]
    fn tiles_find_their_places() {
        let one = |name, w, h| One { name, w, h };
        assert_eq!(pack(&[one("wifi", 2, 1), one("media", 2, 2), one("bluetooth", 1, 1), one("light", 4, 1), one("lock", 1, 1)]), [(0, 0), (2, 0), (0, 1), (0, 2), (1, 1)]);
        assert_eq!(fit("sound", 1, 1), (2, 1));
        assert_eq!(fit("wifi", 4, 9), (4, 2));
    }

    #[test]
    fn presses_do_what_they_say() {
        let mut b = board();
        b.draw(Vec::new);
        click(&mut b, Act::Flip("wifi"));
        assert_eq!(asked(&mut b), [("wifi".to_owned(), json!(false))]);
        assert!(!b.on("wifi"));
        // A long press opens the list, and letting go does nothing more.
        let p = at(&b, &Act::Flip("bluetooth"));
        b.down(p);
        b.press.as_mut().unwrap().since -= LONG;
        b.tick();
        b.up(p);
        assert_eq!((b.view, asked(&mut b)), ("bluetooth", vec![("list".to_owned(), json!("bluetooth"))]));
        b.draw(Vec::new);
        click(&mut b, Act::Pick("bluetooth", "h".into(), false));
        assert_eq!(asked(&mut b), [("pick".to_owned(), json!(["bluetooth", "h"]))]);
        click(&mut b, Act::Go(""));
        // The sound follows the mouse, and the last place always counts.
        b.wishes.clear();
        b.sent -= Duration::from_secs(1);
        let slide = b.spots.iter().find(|s| s.act == Act::Slide("sound", Way::Knob)).unwrap().at;
        b.down((slide[0] + 21.0, slide[1] + 5.0));
        b.moved((slide[2] - 21.0, 0.0));
        b.up((slide[2], 0.0));
        assert_eq!(b.level("sound"), 100);
        b.sent -= Duration::from_secs(1);
        b.tick();
        assert_eq!(asked(&mut b), [("sound".to_owned(), json!(0)), ("sound".to_owned(), json!(100))]);
        // The computer is only turned off by a second press.
        click(&mut b, Act::Go("power"));
        click(&mut b, Act::Sure("shutdown"));
        assert!(asked(&mut b).is_empty());
        click(&mut b, Act::Sure("shutdown"));
        assert_eq!(asked(&mut b)[0].0, "shutdown");
    }

    #[test]
    fn tiles_are_moved_and_sized() {
        let mut b = board();
        b.draw(Vec::new);
        click(&mut b, Act::Go("edit"));
        let p = at(&b, &Act::Grip("wifi"));
        b.down(p);
        b.moved((p.0 - STEP, p.1));
        b.draw(Vec::new);
        b.up((p.0 - STEP, p.1));
        assert_eq!(b.arranged()[0], One { name: "wifi", w: 1, h: 1 });
        b.draw(Vec::new);
        asked(&mut b);
        // The last one to the first place.
        let last = b.arranged().last().unwrap().name;
        let p = at(&b, &Act::Move(last));
        let to = (16.0 + CELL / 2.0, 16.0 + CELL / 2.0);
        b.down(p);
        b.moved((p.0 - 9.0, p.1));
        b.moved(to);
        b.draw(Vec::new);
        b.up(to);
        assert_eq!(b.arranged()[0].name, last);
        assert_eq!(asked(&mut b)[0].1["tiles"][0]["name"], last);
        b.draw(Vec::new);
        click(&mut b, Act::Badge("wifi"));
        assert!(b.hidden("wifi") && b.shown().last().unwrap().0.name == "wifi");
        click(&mut b, Act::Reset);
        assert!(!b.hidden("wifi") && b.c.tiles.is_empty());
    }

    /// To the side it gets wide and not high as well, also when the panel gets
    /// another row by it.
    #[test]
    fn a_wide_one_is_not_a_square() {
        for (far, size) in [((60.0, 0.0), (2, 1)), ((70.0, 24.0), (2, 1)), ((180.0, 30.0), (3, 1)), ((0.0, 60.0), (1, 2)), ((20.0, 70.0), (1, 2)), ((60.0, 60.0), (2, 2)), ((190.0, 70.0), (3, 2))] {
            let mut b = board();
            b.draw(Vec::new);
            click(&mut b, Act::Go("edit"));
            let p = at(&b, &Act::Grip("capture"));
            b.down(p);
            for i in 1..=20 {
                b.moved((p.0 + far.0 * i as f32 / 20.0, p.1 + far.1 * i as f32 / 20.0));
                b.draw(Vec::new);
            }
            b.up((p.0 + far.0, p.1 + far.1));
            let one = b.arranged().into_iter().find(|x| x.name == "capture").unwrap();
            assert_eq!((one.w, one.h), size, "{far:?}");
        }
    }

    #[test]
    fn the_keyboard_goes_around() {
        let mut b = board();
        b.draw(Vec::new);
        let many = b.stops().len();
        b.key("back");
        assert_eq!(b.focus, Some(many - 1));
        b.key("tab");
        assert_eq!(b.focus, Some(0));
        b.key("press");
        assert_eq!(asked(&mut b)[0].0, "wifi");
    }

    /// In the middle of being moved and sized, to look at.
    #[test]
    #[ignore]
    fn hands() {
        let mut all = Vec::new();
        for (act, far) in [(Act::Move("lock"), (-120.0, 60.0)), (Act::Grip("lock"), (150.0, 40.0)), (Act::Grip("capture"), (75.0, 18.0)), (Act::Grip("media"), (60.0, -70.0))] {
            let mut b = board();
            b.go("edit");
            b.draw(Vec::new);
            let p = at(&b, &act);
            b.down(p);
            b.moved((p.0 + 6.0, p.1));
            b.draw(Vec::new);
            b.moved((p.0 + far.0, p.1 + far.1));
            std::thread::sleep(Duration::from_millis(60));
            all.push(b.draw(Vec::new));
        }
        let plate = Plate::new(1660, 760).unwrap();
        plate
            .draw(|c| {
                all.iter().enumerate().try_for_each(|(i, d)| {
                    let to = Matrix3x2 { M31: 8.0 + i as f32 * 413.0, M32: 8.0, ..Matrix3x2::identity() };
                    unsafe { c.SetTransform(&to) };
                    d.layer.run(c, &to)
                })
            })
            .unwrap();
        std::fs::write(std::env::var("GB_OUT").unwrap() + "/hands.bin", plate.bytes()).unwrap();
    }

    /// Every view, to look at.
    #[test]
    #[ignore]
    fn boards() {
        let k = std::env::var("GB_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0f32);
        let mut all = Vec::new();
        for i in 0..8 {
            let mut b = board();
            b.k = k;
            match i {
                1 => b.go("edit"),
                2 => b.go("wifi"),
                3 => b.go("sound"),
                4 => b.go("power"),
                5 => {
                    b.c.panel = false;
                    b.c.color = "#e6eaf2".into();
                    b.look = look(&b.c);
                }
                6 => b.go("bluetooth"),
                7 => b.c.tiles = as_tiles(&[("media", 4, 2), ("sound", 1, 3), ("light", 1, 2), ("wifi", 2, 2), ("bluetooth", 1, 2), ("quiet", 3, 1), ("lock", 1, 1)].map(|(name, w, h)| One { name, w, h })),
                _ => {}
            }
            b.turned = None;
            if i == 4 {
                b.act(Act::Sure("restart"));
            }
            if i == 0 {
                b.draw(Vec::new);
                b.key("tab");
                (b.tip, b.tipped) = (Some(("wifi", Instant::now())), true);
            }
            all.push(b.draw(Vec::new));
        }
        let plate = Plate::new((1660.0 * k) as i32, (1330.0 * k) as i32).unwrap();
        let begun = Instant::now();
        plate
            .draw(|c| {
                all.iter().enumerate().try_for_each(|(i, d)| {
                    let to = Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: (8.0 + (i % 4) as f32 * 413.0) * k, M32: (8.0 + (i / 4) as f32 * 670.0) * k };
                    unsafe { c.SetTransform(&to) };
                    d.layer.run(c, &to)
                })
            })
            .unwrap();
        println!("one view {:.2} ms", begun.elapsed().as_secs_f64() * 125.0);
        std::fs::write(std::env::var("GB_OUT").unwrap() + "/boards.bin", plate.bytes()).unwrap();
        println!("boards.bin {} {}", plate.width, plate.height);
    }
}
