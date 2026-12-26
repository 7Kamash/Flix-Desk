//! What the person chose, and the form each module reads it in.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// What a file that is there already leaves out. This stays as it is: whoever
/// has Flix Desk must not get another look by an update.
const DEFAULTS: &str = include_str!("../defaults.json");
/// The look of a new installation, as far as it differs from that.
const FRESH: &str = include_str!("../fresh.json");

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub lang: String,
    /// The color of the panel: a name that ui/style.css knows.
    pub accent: String,
    /// "dark" or "light": the panel alone.
    pub theme: String,
    /// Looks for new versions by itself.
    pub updates: bool,
    /// The version whose news were read.
    pub seen: String,
    /// The size of the words in the panel, in percent of what suits the screen.
    pub window_size: u32,
    /// The size of the panel itself, in its page's pixels.
    pub window_wide: u32,
    pub window_tall: u32,
    pub text: Text,
    pub taskbar: Taskbar,
    pub glass: Glass,
    pub logo: Logo,
    pub start: Style,
    pub menu: Menu,
    pub volume: Volume,
    pub notify: Style,
    pub settings_app: Style,
    pub explorer: Explorer,
    pub battery: Battery,
    pub desk: Desk,
    pub dock: Dock,
    pub control: Control,
    pub notch: Notch,
    pub mishmish: Friend,
}

/// The creature on the desktop: whether it is there, and what its own part of
/// the program (the folder mishmish) lets one choose. Without a name it has
/// the one everybody knows.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Friend {
    pub on: bool,
    #[serde(flatten)]
    pub own: mishmish::Settings,
}

/// The words on the desktop, in the control center and in Notchi.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Text {
    /// Empty leaves each its own.
    pub font: String,
    /// 100 to 900; 0 leaves each its own.
    pub weight: u32,
}

/// The small shape at the upper edge of the screen. Only what is asked for
/// here has a name of its own; the rest is for its pages.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Notch {
    pub on: bool,
    /// "primary", or the name of one screen
    pub monitor: String,
    /// "hover" or "click"
    pub open: String,
    /// In percent.
    pub scale: u32,
    pub eyes: bool,
    /// Shows a new song, a prayer and the like for a moment.
    pub tell: bool,
    /// The pages that the person took off.
    pub hidden: Vec<String>,
    #[serde(flatten)]
    rest: serde_json::Map<String, Value>,
}

impl Notch {
    fn get(&self, part: &str, name: &str) -> &Value {
        self.rest.get(part).and_then(|p| p.get(name)).unwrap_or(&Value::Null)
    }

    pub fn flag(&self, part: &str, name: &str) -> bool {
        self.get(part, name).as_bool().unwrap_or(false)
    }

    pub fn number(&self, part: &str, name: &str) -> f64 {
        self.get(part, name).as_f64().unwrap_or(0.0)
    }

    pub fn word(&self, part: &str, name: &str) -> &str {
        self.get(part, name).as_str().unwrap_or("")
    }
}

/// What the numbers in Notchi's settings can be.
const NOTCH_RANGES: &[(&str, f64, f64)] = &[
    ("/scale", 60.0, 180.0), ("/look/fill", 30.0, 100.0), ("/look/thick", 24.0, 60.0), ("/border/speed", 1.0, 3.0), ("/place/x", 0.0, 1.0), ("/small/peek", 0.0, 120.0),
    ("/notice/seconds", 2.0, 15.0), ("/notice/volume", 0.0, 100.0), ("/music/shift", -50.0, 50.0),
    ("/timer/focus", 1.0, 180.0), ("/timer/short", 1.0, 60.0), ("/timer/long", 1.0, 120.0), ("/timer/rounds", 2.0, 10.0),
    ("/water/goal", 500.0, 6000.0), ("/water/glass", 50.0, 1000.0), ("/water/every", 0.0, 480.0), ("/water/from", 0.0, 24.0), ("/water/to", 0.0, 24.0),
    ("/shelf/most", 5.0, 100.0), ("/calendar/shift", -2.0, 2.0), ("/prayer/before", 0.0, 60.0), ("/prayer/count", 0.0, 60.0), ("/prayer/volume", 0.0, 100.0), ("/remind/every", 1.0, 1440.0), ("/remind/least", 1.0, 1440.0), ("/remind/most", 1.0, 1440.0),
    ("/dhikr/gap", 10.0, 86400.0), ("/dhikr/seconds", 3.0, 120.0), ("/weather/every", 0.0, 1440.0),
];

/// Our own panel in the place of Windows' quick settings.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Control {
    pub on: bool,
    /// Of the tiles, as `#RRGGBB`.
    pub color: String,
    /// How much of what is behind the tiles they cover, in percent.
    pub fill: u32,
    pub blur: u32,
    /// One box behind all the tiles, and how much it covers, in percent.
    pub panel: bool,
    pub cover: u32,
    /// In percent.
    pub scale: u32,
    /// The controls that the person took off.
    pub hidden: Vec<String>,
    /// Their order and size, when the person changed them.
    pub tiles: Vec<Tile>,
}

/// How many places a control takes, in a row of four and below each other.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Tile {
    pub name: String,
    pub w: u32,
    pub h: u32,
}

/// `#RRGGBB`, or what it says instead.
fn color(text: &mut String, or: &str) {
    let digits = text.strip_prefix('#').unwrap_or_default();
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        *text = or.into();
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Taskbar {
    pub on: bool,
    pub height: u32,
    pub icon: u32,
    pub button: u32,
    pub icon_small: u32,
    pub button_small: u32,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Glass {
    pub on: bool,
    pub mode: String,
    pub tint: String,
    pub line: bool,
    pub task_view_normal: bool,
}

/// The colors of the Start button and the search button, as `#RRGGBB`. An
/// empty one is Windows' own.
#[derive(Serialize, Deserialize, Clone)]
pub struct Logo {
    pub start: String,
    pub search: String,
    /// The programs in the middle, these two in the corner.
    pub center: bool,
    /// The clock, the date and the icons next to them in one line.
    pub tidy: bool,
    /// Wi-Fi and sound as drawings of our own.
    pub icons: bool,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Style {
    pub on: bool,
    pub theme: String,
    pub use_rules: bool,
    pub rules: Vec<Rule>,
    pub constants: Vec<String>,
    pub variables: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Rule {
    pub target: String,
    pub styles: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Explorer {
    pub on: bool,
    pub effect: u32,
    pub clear_address: bool,
    pub clear_bar_bg: bool,
    #[serde(rename = "clearWinUIBg")]
    pub clear_winui_bg: bool,
    pub show_line: bool,
    pub light: Color,
    pub dark: Color,
    pub glass: FolderGlass,
}

/// The background of folder windows that is a look of its own.
pub const GLASS: u32 = 5;

/// The Start menu in plain words; how it is done is in looks/mod.rs. Nothing is
/// changed until it is asked for: a theme and one's own rules stay below it.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Menu {
    pub own_back: bool,
    pub color: String,
    pub fill: u32,
    pub blur: u32,
    pub own_edge: bool,
    pub radius: u32,
    pub border: u32,
    pub border_color: String,
    pub border_fill: u32,
    pub own_size: bool,
    pub width: u32,
    pub height: u32,
    /// In the middle of the screen.
    pub middle: bool,
    /// The pinned ones beside all programs: left, right, or empty for as it is.
    pub side: String,
    /// Where they are in the last row: left, middle, right, or empty for as it is.
    pub account_place: String,
    pub power_place: String,
    /// How far they are from its ends.
    pub foot_edge: u32,
    /// Moved from there, in pixels: to the right, and up.
    pub account_x: i32,
    pub account_y: i32,
    pub power_x: i32,
    pub power_y: i32,
    pub hide_search: bool,
    pub hide_pinned: bool,
    pub hide_recommended: bool,
    pub hide_names: bool,
    pub hide_account: bool,
    pub hide_power: bool,
    pub hide_phone: bool,
}

/// The volume of one program, by the wheel over its button on the taskbar.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    pub on: bool,
    pub step: u32,
    /// Only while Ctrl is held.
    pub ctrl: bool,
    pub ctrl_mute: bool,
    pub middle_mute: bool,
}

/// The glass look of folder windows.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FolderGlass {
    /// acrylic, acrylicblur or mica
    pub back: String,
    pub color: String,
    pub fill: u32,
    pub blur: u32,
    pub radius: u32,
    pub border: u32,
    pub border_color: String,
    pub border_fill: u32,
    pub commands: bool,
    pub search: bool,
    pub labels: bool,
    pub icons: bool,
}

/// Colors are `#RRGGBB`; an empty one follows `color`.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Battery {
    pub on: bool,
    pub refresh_seconds: u32,
    pub alerts: bool,
    pub alert_level: u32,
    pub show_laptop: bool,
    /// Windows' own battery by the clock goes, while the laptop's is in the row.
    pub hide_windows: bool,
    pub show_mouse: bool,
    pub show_keyboard: bool,
    pub show_headset: bool,
    pub show_controller: bool,
    pub show_other: bool,
    pub icons: bool,
    pub percent: bool,
    /// pill, inside or line
    pub look: String,
    pub bar: bool,
    pub glow: bool,
    pub scale: u32,
    pub spacing: u32,
    pub font: String,
    pub color: String,
    pub laptop_color: String,
    pub mouse_color: String,
    pub keyboard_color: String,
    pub headset_color: String,
    pub controller_color: String,
    pub other_color: String,
    pub low_color: String,
    pub low_level: u32,
    pub text_color: String,
    /// primary, all or selected
    pub monitors: String,
    pub selected: Vec<String>,
    /// tray, left or center
    pub anchor: String,
    pub offset_x: i32,
    pub offset_y: i32,
    /// The three for each screen where they were changed; the others have the
    /// ones above.
    #[serde(default)]
    pub seats: BTreeMap<String, Seat>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Seat {
    pub anchor: String,
    pub offset_x: i32,
    pub offset_y: i32,
}

impl Battery {
    /// Where they are on this screen's taskbar.
    pub fn seat(&self, screen: &str) -> Seat {
        self.seats.get(screen).cloned().unwrap_or(Seat { anchor: self.anchor.clone(), offset_x: self.offset_x, offset_y: self.offset_y })
    }

    /// They were dragged along it.
    pub fn shift(&mut self, screen: &str, x: i32) {
        let seat = Seat { offset_x: x, ..self.seat(screen) };
        self.seats.insert(screen.into(), seat);
    }
}

/// How a thing on the desktop looks, in percent; `blur` is in pixels.
#[derive(Serialize, Deserialize, Clone)]
pub struct Item {
    pub on: bool,
    pub scale: u32,
    /// The words and the drawing.
    pub opacity: u32,
    /// The box behind them.
    #[serde(rename = "box")]
    pub fill: u32,
    pub blur: u32,
}

/// The things on the desktop. What their choices mean is in ui/desk/desk.js.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Desk {
    pub on: bool,
    /// "all", or the name of one screen
    pub monitor: String,
    pub color: String,
    pub accent: String,
    /// Of the boxes; "" is dark, as it was made.
    pub tint: String,
    pub clock: Item,
    pub date: Item,
    pub prayers: Item,
    pub reminders: Item,
    pub verse: Item,
    pub hadith: Item,
    pub clock_style: String,
    pub hour24: bool,
    pub date_style: String,
    pub date_kind: String,
    pub prayer_view: String,
    pub prayer_method: String,
    pub prayer_source: String,
    pub prayer_notify: bool,
    /// The person's own minutes for each prayer, to match their mosque.
    pub prayer_tune: HashMap<String, i32>,
    /// The city: a guess from the time zone until one is chosen.
    pub place: serde_json::Value,
    pub adhkar: bool,
    /// Whose voices recite them; with more than one they take turns by day.
    pub adhkar_morning: Vec<String>,
    pub adhkar_evening: Vec<String>,
    pub virtue: bool,
    pub verse_mode: String,
    /// in minutes
    pub verse_every: u32,
    pub verse_short: bool,
    /// "random" or "daily"
    pub hadith_mode: String,
    /// in minutes
    pub hadith_every: u32,
    pub verse_font: String,
    pub verse_info: bool,
    pub verse_buttons: String,
    pub translation: bool,
    pub reciter: String,
    pub continuous: bool,
    /// Where the person dragged each one to, by screen: the middle and the
    /// top, as a share of the screen.
    pub places: HashMap<String, HashMap<String, [f64; 2]>>,
}

/// The row of icons at the edge of the screen. Lengths are in pixels at 100 %.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Dock {
    pub on: bool,
    /// "primary", "all", or the name of one screen
    pub monitor: String,
    /// bottom, top, left or right
    pub edge: String,
    /// From the edge, or from the taskbar at that edge.
    pub offset: i32,
    /// The same where it stands, at the left or the right.
    pub side_offset: i32,
    /// Where it was dragged to on each screen: its middle, as parts of the
    /// width and the height. Then edge and offset say nothing.
    pub places: HashMap<String, [f64; 2]>,
    /// The edge it was dragged to on each screen. Its place says only how far
    /// along then; "" is somewhere in the open.
    pub sides: HashMap<String, String>,
    pub size: u32,
    /// Between two icons.
    pub gap: u32,
    /// How large an icon gets under the pointer, in percent.
    pub grow: u32,
    /// How many icons on each side grow along; they make room then.
    pub spread: u32,
    pub labels: bool,
    pub font: String,
    pub font_size: u32,
    pub label_color: String,
    pub back: String,
    /// The box behind the icons, in percent.
    pub fill: u32,
    /// How soft what is behind the box gets.
    pub blur: u32,
    pub radius: u32,
    /// More room around the icons.
    pub pad: u32,
    /// A thin line around the box, in percent.
    pub border: u32,
    pub border_color: String,
    /// The lines between the icons: double, line, fade, dots, dot or space
    pub line_style: String,
    pub line_color: String,
    /// All in percent, but the width: the length is one of the icon's size.
    pub line_fill: u32,
    pub line_length: u32,
    pub line_width: u32,
    /// Marks the programs that run.
    pub dots: bool,
    pub dot_color: String,
    pub bounce: bool,
    /// never, max (for maximised windows), cover (when a window needs the
    /// place) or always; "behind" leaves it where it is, below the windows
    pub hide: String,
    /// What dragging an icon off the dock does: "remove" it, or leave a
    /// "shortcut" to it where it was let go
    pub off: String,
    /// Nothing can be dragged.
    pub locked: bool,
    pub items: Vec<DockItem>,
}

/// Something in the dock. The path is a file, a folder, an address or a
/// `shell:` name; "-" is a line between the icons.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct DockItem {
    pub name: String,
    pub path: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub args: String,
    /// Where it starts, if that isn't its own folder.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub dir: String,
    /// "file" or "file,number"; its own one if empty.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub icon: String,
}

pub const EDGES: [&str; 4] = ["bottom", "top", "left", "right"];

impl Dock {
    /// The edge it is at on this screen, or None in the open.
    pub fn side(&self, screen: &str) -> Option<&str> {
        match self.sides.get(screen) {
            Some(side) => EDGES.into_iter().find(|e| e == side),
            None if self.places.contains_key(screen) => None,
            None => Some(&self.edge),
        }
    }

    /// What it takes of its edge of a screen, in pixels at 100 %.
    pub fn height(&self) -> u32 {
        if !self.on || self.hide == "always" {
            return 0;
        }
        self.offset.max(0) as u32 + self.thick()
    }

    /// How high the row is with the box behind it.
    pub fn thick(&self) -> u32 {
        self.size + (self.size + self.gap) * 45 / 100 + self.pad * 2
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// Over both comes my-look.json next to the settings, if someone put one there.
fn base() -> Value {
    look(false)
}

/// `fresh`: as a new installation has it. "Back to the original look" gives
/// that too.
fn look(fresh: bool) -> Value {
    static OWN: std::sync::OnceLock<Option<Value>> = std::sync::OnceLock::new();
    let mut all: Value = serde_json::from_str(DEFAULTS).expect("defaults.json");
    let own = OWN.get_or_init(|| {
        let mut own: Value = serde_json::from_str(&std::fs::read_to_string(crate::setup::dir().join("my-look.json")).ok()?).ok()?;
        new_batteries(&mut own);
        let mut all = all.clone();
        merge(&mut all, own.clone());
        serde_json::from_value::<Settings>(all).ok().map(|_| own)
    });
    if fresh {
        merge(&mut all, serde_json::from_str(FRESH).expect("fresh.json"));
    }
    if let (Some(own), false) = (own, cfg!(test)) {
        merge(&mut all, own.clone());
    }
    if fresh && !cfg!(test) {
        use windows_sys::Win32::UI::{HiDpi::GetDpiForSystem, WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN}};
        let (wide, tall, dpi) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN), GetDpiForSystem().max(96) as i32) };
        fit_menu(&mut all, (wide * 96 / dpi, tall * 96 / dpi));
    }
    all
}

/// The Start menu of a new installation is no larger than the screen has room
/// for, above the taskbar.
fn fit_menu(all: &mut Value, (wide, tall): (i32, i32)) {
    for (key, room) in [("width", wide - 24), ("height", tall - 70)] {
        if let Some(now) = all["menu"][key].as_i64().filter(|now| room > 0 && *now > room as i64) {
            all["menu"][key] = now.min(room as i64).into();
        }
    }
}

/// The batteries got another look in 2.0.0. What a file from before has as it
/// was at first, and not because someone chose it, goes along.
fn new_batteries(own: &mut Value) {
    let Some(b) = own.get_mut("battery").and_then(Value::as_object_mut).filter(|b| !b.contains_key("look")) else { return };
    if b.get("font").is_some_and(|f| f == "Tahoma") {
        b.insert("font".into(), "Segoe UI Semibold".into());
    }
    if b.contains_key("glow") {
        b.insert("glow".into(), false.into());
    }
}

/// `over` wins; what it leaves out comes from `base`.
pub fn merge(base: &mut Value, over: Value) {
    match (base, over) {
        (Value::Object(base), Value::Object(over)) => {
            for (key, value) in over {
                match base.get_mut(&key) {
                    Some(old) => merge(old, value),
                    None => {
                        base.insert(key, value);
                    }
                }
            }
        }
        (base, over) => *base = over,
    }
}

/// What is of another kind than in the defaults gets their value, so that a
/// page never meets something it can't use.
fn same_kind(base: &Value, value: &mut Value) {
    match (base, &mut *value) {
        (Value::Object(base), Value::Object(value)) => value.iter_mut().for_each(|(key, v)| if let Some(b) = base.get(key) { same_kind(b, v) }),
        (a, b) if std::mem::discriminant(a) != std::mem::discriminant(b) => *value = base.clone(),
        _ => {}
    }
}

impl Settings {
    pub fn defaults() -> Self {
        serde_json::from_value(look(true)).expect("fresh.json")
    }

    /// The setup leaves a file with the language and this mark. The whole look
    /// is written down at once, so that no later version changes it.
    fn first(text: &[u8]) -> Option<Self> {
        let given: Value = serde_json::from_slice(text).ok()?;
        given.get("first")?.as_bool().filter(|first| *first)?;
        let mut all = look(true);
        merge(&mut all, given);
        Self::from_value(all).ok()
    }

    pub fn from_value(mut value: Value) -> Result<Self, String> {
        new_batteries(&mut value);
        // Who has had the corner by the clock in our hand gets the icons with it.
        if let Some(logo) = value.get_mut("logo").and_then(Value::as_object_mut).filter(|logo| !logo.contains_key("icons")) {
            if let Some(tidy) = logo.get("tidy").cloned() {
                logo.insert("icons".into(), tidy);
            }
        }
        // Until 2.3.0 the window and its words grew together: it stays as large as it was.
        if let Some(size) = value.get("windowSize").and_then(Value::as_u64).filter(|_| value.get("windowWide").is_none()) {
            let size = size.clamp(50, 300) as u32;
            value["windowWide"] = (crate::panel::PANEL.0 * size / 100).into();
            value["windowTall"] = (crate::panel::PANEL.1 * size / 100).into();
        }
        let mut all = base();
        merge(&mut all, value);
        same_kind(&base()["notch"], &mut all["notch"]);
        for (path, least, most) in NOTCH_RANGES {
            if let Some((v, now)) = all["notch"].pointer_mut(path).and_then(|v| v.as_f64().map(|now| (v, now))) {
                let fits = now.clamp(*least, *most);
                if fits != now {
                    *v = if fits.fract() == 0.0 { (fits as i64).into() } else { fits.into() };
                }
            }
        }
        // Value by value, so that one that can't be read takes no other along.
        let friend: Friend = serde_json::from_value(base()["mishmish"].take()).map_err(|e| e.to_string())?;
        all["mishmish"] = serde_json::to_value(mishmish::settings::read_over(&friend, &all["mishmish"].to_string())).map_err(|e| e.to_string())?;
        let mut s: Settings = serde_json::from_value(all).map_err(|e| e.to_string())?;
        let f = &mut s.mishmish.own;
        (f.size, f.activity, f.volume) = (f.size.clamp(60, 300), f.activity.min(100), f.volume.min(100));
        f.name = f.name.chars().filter(|c| !c.is_control()).take(24).collect();
        s.window_size = s.window_size.clamp(crate::panel::SIZES.0, crate::panel::SIZES.1);
        s.window_wide = s.window_wide.clamp(crate::panel::LEAST.0, 20000);
        s.window_tall = s.window_tall.clamp(crate::panel::LEAST.1, 20000);
        if s.theme != "light" {
            s.theme = "dark".into();
        }
        if !["orange", "blue", "yellow", "green", "purple", "red"].contains(&s.accent.as_str()) {
            color(&mut s.accent, "orange");
        }
        s.text.font = s.text.font.chars().filter(|c| !c.is_control()).take(64).collect::<String>().trim().into();
        if s.text.weight != 0 {
            s.text.weight = s.text.weight.clamp(100, 900);
        }
        let t = &mut s.taskbar;
        t.height = t.height.clamp(24, 120);
        t.icon = t.icon.clamp(8, 96);
        t.button = t.button.clamp(16, 200);
        t.icon_small = t.icon_small.clamp(8, 96);
        t.button_small = t.button_small.clamp(16, 200);
        for c in [&mut s.logo.start, &mut s.logo.search] {
            color(c, "");
        }
        let c = &mut s.control;
        color(&mut c.color, "#223044");
        color(&mut s.desk.tint, "");
        (c.fill, c.blur, c.cover, c.scale) = (c.fill.min(100), c.blur.min(100), c.cover.min(100), c.scale.clamp(60, 180));
        let e = &mut s.explorer;
        // Until 2.6.1 there was Mica Alt, 4; the glass took its place.
        e.effect = match e.effect {
            4 => 2,
            n => n.min(GLASS),
        };
        let g = &mut e.glass;
        color(&mut g.color, "#ffffff");
        color(&mut g.border_color, "#ffffff");
        (g.fill, g.blur, g.radius, g.border, g.border_fill) = (g.fill.min(100), g.blur.min(60), g.radius.min(24), g.border.min(4), g.border_fill.min(100));
        if !["acrylic", "acrylicblur", "mica"].contains(&g.back.as_str()) {
            g.back = "acrylic".into();
        }
        let m = &mut s.menu;
        color(&mut m.color, "#16181d");
        color(&mut m.border_color, "#ffffff");
        (m.fill, m.blur, m.radius, m.border, m.border_fill) = (m.fill.min(100), m.blur.min(100), m.radius.min(60), m.border.min(6), m.border_fill.min(100));
        (m.width, m.height) = (m.width.clamp(400, 1600), m.height.clamp(360, 1300));
        if !["left", "right"].contains(&m.side.as_str()) {
            m.side.clear();
        }
        m.foot_edge = m.foot_edge.min(200);
        for (x, y) in [(&mut m.account_x, &mut m.account_y), (&mut m.power_x, &mut m.power_y)] {
            (*x, *y) = ((*x).clamp(-1600, 1600), (*y).clamp(-60, 1300));
        }
        for place in [&mut m.account_place, &mut m.power_place] {
            if !["left", "middle", "right"].contains(&place.as_str()) {
                place.clear();
            }
        }
        s.volume.step = s.volume.step.clamp(1, 25);
        let b = &mut s.battery;
        b.refresh_seconds = b.refresh_seconds.clamp(10, 3600);
        if !["pill", "inside", "line"].contains(&b.look.as_str()) {
            b.look = "pill".into();
        }
        b.scale = b.scale.clamp(50, 250);
        b.spacing = b.spacing.min(100);
        b.offset_x = b.offset_x.clamp(-5000, 5000);
        b.offset_y = b.offset_y.clamp(-100, 100);
        b.seats.values_mut().for_each(|s| (s.offset_x, s.offset_y) = (s.offset_x.clamp(-5000, 5000), s.offset_y.clamp(-100, 100)));
        let d = &mut s.desk;
        for i in [&mut d.clock, &mut d.date, &mut d.prayers, &mut d.reminders, &mut d.verse, &mut d.hadith] {
            (i.scale, i.opacity, i.fill, i.blur) = (i.scale.clamp(30, 400), i.opacity.min(100), i.fill.min(100), i.blur.min(100));
        }
        // The clock in words made room for the glass one.
        if d.clock_style == "words" {
            d.clock_style = "glass".into();
        }
        d.verse_every = d.verse_every.clamp(1, 1440);
        d.hadith_every = d.hadith_every.clamp(1, 1440);
        d.prayer_tune.values_mut().for_each(|m| *m = (*m).clamp(-60, 60));
        let k = &mut s.dock;
        if !EDGES.contains(&k.edge.as_str()) {
            k.edge = "bottom".into();
        }
        (k.offset, k.side_offset) = (k.offset.clamp(0, 600), k.side_offset.clamp(0, 600));
        (k.size, k.gap, k.grow) = (k.size.clamp(16, 128), k.gap.min(80), k.grow.clamp(100, 300));
        (k.spread, k.font_size, k.fill, k.radius) = (k.spread.min(5), k.font_size.clamp(8, 40), k.fill.min(100), k.radius.min(80));
        k.items.retain(|i| !i.path.trim().is_empty());
        Ok(s)
    }

    /// What can't be read is never written over: it stays in
    /// settings.broken.json, and the last good copy takes its place.
    pub fn load(path: &Path) -> Self {
        if !path.exists() {
            // The first start. There is nothing new to tell.
            let new = Self { seen: env!("CARGO_PKG_VERSION").into(), ..Self::defaults() };
            let _ = new.save(path);
            return new;
        }
        // Another program, such as a virus scanner, may hold it for a moment.
        let text = (0..20).find_map(|_| std::fs::read(path).inspect_err(|_| std::thread::sleep(std::time::Duration::from_millis(100))).ok()).unwrap_or_default();
        if let Some(new) = Self::first(&text) {
            let _ = new.save(path);
            return new;
        }
        let (good, broken) = (path.with_extension("good.json"), path.with_extension("broken.json"));
        match Self::read(&text) {
            Some((settings, whole)) => {
                let _ = std::fs::write(if whole { good } else { broken }, text);
                settings
            }
            None => {
                let _ = std::fs::write(broken, text);
                std::fs::read(good).ok().and_then(|t| Self::read(&t)).map_or_else(Self::defaults, |(settings, _)| settings)
            }
        }
    }

    /// Also says if all of it could be used. A part that couldn't, because
    /// another version wrote it, gets its defaults, and only that part.
    fn read(text: &[u8]) -> Option<(Self, bool)> {
        let Ok(Value::Object(all)) = serde_json::from_slice(text) else { return None };
        if let Ok(settings) = Self::from_value(Value::Object(all.clone())) {
            return Some((settings, true));
        }
        let mut rest = serde_json::Map::new();
        for (key, value) in all {
            let one = serde_json::Map::from_iter([(key.clone(), value.clone())]);
            if Self::from_value(Value::Object(one)).is_ok() {
                rest.insert(key, value);
            }
        }
        Some((Self::from_value(Value::Object(rest)).ok()?, false))
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let part = path.with_extension("part");
        std::fs::write(&part, text).and_then(|_| std::fs::rename(&part, path)).map_err(|e| e.to_string())
    }

    pub fn taskbar_cfg(&self) -> String {
        // The size alone or the glass alone may be on: the other one then
        // gets Windows' own values.
        let t = &self.taskbar;
        let (height, icon, button, icon_small, button_small) =
            if t.on { (t.height, t.icon, t.button, t.icon_small, t.button_small) } else { (48, 24, 44, 16, 32) };
        let g = &self.glass;
        let mode = if g.on { line(&g.mode) } else { "normal".into() };
        format!(
            "TaskbarHeight={height}\nIconSize={icon}\nTaskbarButtonWidth={button}\nIconSizeSmall={icon_small}\n\
             TaskbarButtonWidthSmall={button_small}\nglassMode={mode}\nglassTint={}\nglassLine={}\nglassTaskViewNormal={}\n",
            line(&g.tint),
            (!g.on || g.line) as u8,
            g.task_view_normal as u8
        )
    }

    pub fn start_cfg(&self) -> String {
        self.start.cfg_with(crate::looks::menu(&self.menu), crate::looks::menu_layout(&self.menu))
    }

    pub fn explorer_ini(&self) -> String {
        let e = &self.explorer;
        let color = |c: &Color| format!("r = {}\r\ng = {}\r\nb = {}\r\na = {}\r\n", c.r, c.g, c.b, c.a);
        format!(
            "[config]\r\neffect = {}\r\nclearAddress = {}\r\nclearBarBg = {}\r\nclearWinUIBg = {}\r\nshowLine = {}\r\n[light]\r\n{}[dark]\r\n{}",
            e.effect, e.clear_address, e.clear_bar_bg, e.clear_winui_bg, e.show_line, color(&e.light), color(&e.dark)
        )
    }
}

/// Rules as the modules read them.
pub fn listed(rules: &[Rule]) -> String {
    let mut out = String::new();
    // The modules stop at the first empty target or style.
    for (i, rule) in rules.iter().filter(|r| !r.target.trim().is_empty()).enumerate() {
        out += &format!("controlStyles[{i}].target={}\n", line(&rule.target));
        for (n, style) in rule.styles.iter().filter(|s| !s.trim().is_empty()).enumerate() {
            out += &format!("controlStyles[{i}].styles[{n}]={}\n", line(style));
        }
    }
    out
}

impl Style {
    pub fn cfg(&self) -> String {
        self.cfg_with(Vec::new(), None)
    }

    /// With more rules after its own, and another layout.
    pub fn cfg_with(&self, more: Vec<Rule>, layout: Option<&str>) -> String {
        let mut out = format!("theme={}\n", line(&self.theme));
        if let Some(own) = &self.layout {
            out += &format!("disableNewStartMenuLayout={}\n", line(layout.unwrap_or(own)));
        }
        let mut rules = if self.use_rules { self.rules.clone() } else { Vec::new() };
        rules.extend(more);
        out += &listed(&rules);
        for (key, list) in [("styleConstants", &self.constants), ("themeResourceVariables", &self.variables)] {
            for (i, v) in list.iter().filter(|v| !v.trim().is_empty()).enumerate() {
                out += &format!("{key}[{i}]={}\n", line(v));
            }
        }
        out
    }
}

/// A value takes one line in the file.
fn line(text: &str) -> String {
    text.replace(['\r', '\n'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_screen_has_its_batteries_where_they_were_dragged() {
        let mut b = Settings::defaults().battery;
        (b.anchor, b.offset_x, b.offset_y) = ("tray".into(), -11, 2);
        b.shift("B", 40);
        let at = |b: &Battery, s| { let s = b.seat(s); (s.anchor, s.offset_x, s.offset_y) };
        assert_eq!(at(&b, "A"), ("tray".into(), -11, 2));
        assert_eq!(at(&b, "B"), ("tray".into(), 40, 2));
        // What was saved before there were seats is read as it is.
        let mut old = serde_json::to_value(&b).unwrap();
        old.as_object_mut().unwrap().remove("seats");
        assert_eq!(at(&serde_json::from_value(old).unwrap(), "B"), ("tray".into(), -11, 2));
    }

    #[test]
    fn defaults_are_whole() {
        let s = Settings::defaults();
        assert_eq!(s.start.rules.len(), 60);
        assert_eq!(s.start.rules.iter().map(|r| r.styles.len()).sum::<usize>(), 115);
        assert!(s.taskbar_cfg().starts_with("TaskbarHeight=46\nIconSize=18\nTaskbarButtonWidth=44\n"));
        assert!(s.notify.cfg().starts_with("theme=FrostyGlass\n") && !s.notify.cfg().contains("controlStyles"));
        assert!(s.settings_app.cfg().starts_with("theme=Translucent_Settings11\n"));
        let before: Settings = serde_json::from_value(base()).unwrap();
        assert!(before.taskbar_cfg().starts_with("TaskbarHeight=36\n"));
        assert!(before.notify.cfg().contains("controlStyles[5].styles[0]=CornerRadius=25\n"));
        assert!(s.dock == before.dock);
    }

    /// Nothing in it is of one computer only, and all of it means something.
    #[test]
    fn the_fresh_look_suits_every_computer() {
        fn known(base: &Value, over: &Value, at: &str) {
            for (key, value) in over.as_object().into_iter().flatten() {
                let old = base.get(key).unwrap_or_else(|| panic!("{at}/{key}"));
                assert_eq!(std::mem::discriminant(old), std::mem::discriminant(value), "{at}/{key}");
                known(old, value, &format!("{at}/{key}"));
            }
        }
        let fresh: Value = serde_json::from_str(FRESH).unwrap();
        known(&serde_json::from_str(DEFAULTS).unwrap(), &fresh, "");
        for word in ["DISPLAY", ":\\", "seats", "places", "\"place\": {\"", "\"dock\"", "\"lang\"", "\"seen\""] {
            assert!(!FRESH.contains(word), "{word}");
        }
        // Checking it changes nothing.
        let whole = serde_json::to_value(Settings::defaults()).unwrap();
        assert_eq!(serde_json::to_value(Settings::from_value(whole.clone()).unwrap()).unwrap(), whole);
    }

    #[test]
    fn the_first_menu_fits_the_screen() {
        let size = |screen| {
            let mut all = look(true);
            fit_menu(&mut all, screen);
            (all["menu"]["width"].as_i64().unwrap(), all["menu"]["height"].as_i64().unwrap())
        };
        assert_eq!((size((2560, 1440)), size((1366, 768)), size((1280, 720)), size((0, 0))), ((700, 701), (700, 698), (700, 650), (700, 701)));
    }

    #[test]
    fn only_a_new_installation_gets_the_fresh_look() {
        let dir = std::env::temp_dir().join("flix-desk-test-first");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        let look = |s: &Settings| (s.taskbar.height, s.logo.center, s.control.on, s.notch.on);
        // As the setup writes it.
        std::fs::write(&file, r#"{"lang":"en","seen":"9.9.9","first":true}"#).unwrap();
        let s = Settings::load(&file);
        assert_eq!((look(&s), s.lang.as_str(), s.seen.as_str()), ((46, true, true, true), "en", "9.9.9"));
        // From then on it is the person's own, whatever later versions bring.
        let kept: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert!(kept.get("first").is_none() && kept["taskbar"]["height"] == 46 && kept["notch"]["look"]["shape"] == "float");
        assert_eq!(look(&Settings::load(&file)), (46, true, true, true));
        // Someone who had it before and never changed anything, or only one thing.
        for old in [r#"{"lang":"ar","seen":"1.3.0"}"#, r#"{"lang":"ar","seen":"2.0.0"}"#, r#"{"lang":"ar","taskbar":{"icon":20}}"#] {
            std::fs::write(&file, old).unwrap();
            assert_eq!(look(&Settings::load(&file)), (36, false, false, false), "{old}");
        }
        std::fs::remove_file(&file).unwrap();
        assert_eq!(look(&Settings::load(&file)), (46, true, true, true));
        assert!(file.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn partial_file_keeps_the_rest() {
        let s = Settings::from_value(serde_json::json!({"taskbar": {"height": 9000}, "explorer": {"dark": {"a": 5}}, "desk": {"clockStyle": "words"}})).unwrap();
        assert_eq!((s.taskbar.height, s.taskbar.icon, s.explorer.dark.a, s.explorer.light.a), (120, 18, 5, 200));
        assert_eq!(s.desk.clock_style, "glass");
    }

    #[test]
    fn the_new_icons_come_with_the_corner_by_the_clock() {
        let icons = |v| Settings::from_value(v).unwrap().logo.icons;
        assert!(icons(serde_json::json!({"logo": {"tidy": true}})));
        assert!(!icons(serde_json::json!({"logo": {"tidy": true, "icons": false}})));
        assert!(!icons(serde_json::json!({"logo": {"tidy": false}})));
        assert!(!icons(serde_json::json!({"logo": {"center": true}})));
        assert!(!icons(serde_json::json!({})));
    }

    #[test]
    fn mishmish_keeps_what_can_be_read() {
        let s = Settings::from_value(serde_json::json!({"mishmish": {"on": true, "size": 9000, "activity": "wild", "look": {"tail": "square", "fur": {"color": "#112233"}}}})).unwrap().mishmish;
        assert!(s.on && s.own.size == 300 && s.own.activity == Settings::defaults().mishmish.own.activity);
        assert_eq!((s.own.look.fur.color.as_str(), s.own.look.tail), ("#112233", mishmish::look::Tail::None));
        // What is written down there is what the library has by itself, but for the name.
        assert!(Settings::defaults().mishmish.own == mishmish::Settings { name: String::new(), ..Default::default() });
    }

    #[test]
    fn a_font_of_ones_own() {
        let read = |v| Settings::from_value(v).unwrap();
        let s = read(serde_json::json!({"accent": "#D9d9d9", "text": {"font": " Bahnschrift\n", "weight": 5000}}));
        assert_eq!((s.accent.as_str(), s.text.font.as_str(), s.text.weight), ("#D9d9d9", "Bahnschrift", 900));
        let s = read(serde_json::json!({"accent": "#12345"}));
        assert_eq!((s.accent.as_str(), s.text.font.as_str(), s.text.weight), ("orange", "", 0));
    }

    #[test]
    fn notchi_keeps_what_fits() {
        // As 1.3.0 wrote it, with a few things that no version writes.
        let s = Settings::from_value(serde_json::json!({"notch": {"on": true, "scale": 130, "hidden": ["water"], "look": {"thick": 900, "color": 7}, "place": "left", "water": {"goal": 2500}}})).unwrap();
        let n = &s.notch;
        assert_eq!((n.on, n.scale, n.hidden.len(), n.number("look", "thick"), n.word("look", "color")), (true, 130, 1, 60.0, "#000000"));
        assert_eq!((n.number("place", "x"), n.number("water", "goal"), n.number("water", "glass"), n.flag("small", "music")), (0.5, 2500.0, 250.0, true));
        let again = Settings::from_value(serde_json::to_value(&s).unwrap()).unwrap();
        assert!(again.notch == s.notch);
    }

    #[test]
    fn a_broken_file_is_kept_and_the_last_good_one_used() {
        let dir = std::env::temp_dir().join("flix-desk-test-settings");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_default();
        assert_eq!(Settings::load(&file).seen, env!("CARGO_PKG_VERSION"));
        // From an older version: nothing about updates yet, and news to read.
        std::fs::write(&file, r#"{"taskbar":{"height":50},"battery":{"scale":130}}"#).unwrap();
        let s = Settings::load(&file);
        assert_eq!((s.taskbar.height, s.battery.scale, s.updates, s.seen.as_str()), (50, 130, true, ""));
        // From a newer one, with something else in one part.
        let odd = r#"{"taskbar":{"height":51},"battery":{"scale":"large"},"later":[1]}"#;
        std::fs::write(&file, odd).unwrap();
        let s = Settings::load(&file);
        assert_eq!((s.taskbar.height, s.battery.scale, read("settings.broken.json").as_str()), (51, 100, odd));
        // Cut off, empty, or no settings at all.
        for text in ["{\"taskbar\":{\"hei", "", "[]"] {
            std::fs::write(&file, text).unwrap();
            let s = Settings::load(&file);
            assert_eq!((s.taskbar.height, s.battery.scale, read("settings.broken.json").as_str()), (50, 130, text));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_window_from_before_keeps_its_size() {
        let read = |v| Settings::from_value(v).map(|s| (s.window_size, s.window_wide, s.window_tall)).unwrap();
        assert_eq!(read(serde_json::json!({"windowSize": 130})), (130, 1586, 1092));
        assert_eq!(read(serde_json::json!({"windowSize": 60})), (80, 980, 640));
        assert_eq!(read(serde_json::json!({})), (100, 1220, 840));
        assert_eq!(read(serde_json::json!({"windowSize": 125, "windowWide": 1220, "windowTall": 840})), (125, 1220, 840));
    }

    #[test]
    fn parts_switch_off_alone() {
        let mut s = Settings::defaults();
        s.taskbar.on = false;
        assert!(s.taskbar_cfg().starts_with("TaskbarHeight=48\nIconSize=24\n"));
        assert!(s.taskbar_cfg().contains("glassMode=clear\n"));
        s.glass.on = false;
        assert!(s.taskbar_cfg().contains("glassMode=normal\n") && s.taskbar_cfg().contains("glassLine=1\n"));
    }
}
