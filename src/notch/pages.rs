//! What stands on each of Notchi's pages. Lengths are pixels at 100 %.
use super::mind::{Act, Mind, Slide, DAY, HOUR, MINUTE};
use crate::calendar::{self, Kind};
use crate::ink::{Color, Ink, Layer, DISPLAY, WHITE};
use crate::lay::{col, mid, own, row, sign, signs, text, Node, Where};
use serde_json::Value;

type N = Node<Act>;

pub const PAGES: [(&str, &str); 12] = [("home", "home"), ("music", "note"), ("timer", "timer"), ("water", "water"), ("shelf", "shelf"), ("tasks", "tasks"), ("calendar", "calendar"), ("prayers", "prayer"), ("control", "sliders"), ("remind", "alarm"), ("weather", "sky"), ("notes", "remind")];

/// The colors of all of it.
#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    pub back: Color,
    pub ink: Color,
    pub a: Color,
    pub a2: Color,
    pub light: bool,
}

impl Look {
    pub fn soft(&self) -> Color {
        self.ink.fade(0.58)
    }

    pub fn key(&self) -> Color {
        self.ink.fade(0.14)
    }

    fn key2(&self) -> Color {
        self.ink.fade(0.21)
    }

    pub fn line(&self) -> Color {
        self.ink.fade(0.07)
    }

    fn card(&self) -> Ink {
        Ink::Down(vec![(0.0, self.ink.fade(0.105)), (1.0, self.ink.fade(0.05))])
    }

    fn main(&self) -> Ink {
        Ink::Down(vec![(0.0, self.a2), (1.0, self.a)])
    }

    /// The color of the program for words on the shape itself.
    fn word(&self) -> Color {
        if self.light { self.a.mix(0.72, Color(0, 1.0)) } else { self.a2 }
    }
}

/// `sunny`, `rain` and so on, for the codes of the weather service.
pub fn sky(code: i64, day: bool) -> &'static str {
    match code {
        0 | 1 | 2 if !day => "moon",
        0 => "sunny",
        1 | 2 => "partly",
        3 => "cloud",
        4..=48 => "fog",
        95.. => "storm",
        71..=77 | 85 | 86 => "snow",
        _ => "rain",
    }
}

/// `65:04`, or with hours.
pub fn span(ms: f64) -> String {
    let s = (ms / 1000.0).round().max(0.0) as i64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

impl Mind {
    fn words(&self, t: impl Into<String>, size: f32, weight: u32) -> N {
        text(t, size, weight, self.look.ink)
    }

    fn bold(&self, t: impl Into<String>) -> N {
        self.words(t, 13.0, 700)
    }

    fn soft(&self, t: impl Into<String>) -> N {
        text(t, 11.5, 500, self.look.soft()).cut()
    }

    fn huge(&self, t: impl Into<String>, size: f32) -> N {
        text(t, size, 600, Ink::Down(vec![(0.35, self.look.ink), (1.0, self.look.ink.fade(0.62))])).font(DISPLAY, 1.0)
    }

    fn round(&self, name: &'static str, tip: &str, on: bool, act: Act) -> N {
        let l = &self.look;
        let node = mid(0.0, vec![sign(name, 18.0, if on { l.back } else { l.ink })]).wide(34.0).high(34.0).round(17.0).tip(tip).act(act);
        if on { node.fill(l.ink) } else { node.fill(l.key()).near(l.key2()) }
    }

    fn pill(&self, t: impl Into<String>, main: bool, act: Act) -> N {
        let l = &self.look;
        let node = row(0.0, vec![text(t, 13.0, 600, if main { WHITE } else { l.ink })]).main(Where::Middle).pad(15.0, 0.0).high(29.0).round(14.5).act(act);
        if main { node.fill(l.main()) } else { node.fill(l.key()).near(l.key2()) }
    }

    fn tiny(&self, t: impl Into<String>, act: Act) -> N {
        let l = &self.look;
        row(0.0, vec![text(t, 11.0, 600, l.ink)]).main(Where::Middle).pad(10.0, 0.0).high(23.0).round(11.5).fill(l.key()).near(l.key2()).act(act)
    }

    /// Choices beside each other are one thing.
    fn seg(&self, list: Vec<(bool, String, Act)>) -> N {
        let l = &self.look;
        let one = |(on, t, act): (bool, String, Act)| {
            let node = row(0.0, vec![text(t, 11.0, 600, if on { WHITE } else { l.soft() })]).main(Where::Middle).pad(10.0, 0.0).high(23.0).round(11.5).act(act);
            if on { node.fill(l.main()) } else { node.near(l.ink.fade(0.07)) }
        };
        row(1.0, list.into_iter().map(one).collect()).pad(2.5, 2.5).round(14.0).fill(l.ink.fade(0.07)).edge(l.line())
    }

    /// A ring that says how much of something is done.
    fn ring(&self, part: f32, color: Color, inner: Vec<N>) -> N {
        let bed = self.look.ink.fade(0.1);
        let ring = own(move |to: &mut Layer, at, faint| {
            let (x, y) = ((at[0] + at[2]) / 2.0, (at[1] + at[3]) / 2.0);
            arc(to, (x, y), 54.0, 1.0, 7.0, bed.fade(faint));
            if part > 0.001 {
                arc(to, (x, y), 54.0, part.min(1.0), 7.0, color.fade(faint));
            }
        });
        // Its words lie over it.
        over(120.0, 120.0, ring, mid(2.0, inner))
    }

    fn slide(&self, part: f32, act: Slide) -> N {
        let (a, a2, bed) = (self.look.a, self.look.a2, self.look.ink.fade(0.15));
        let part = part.clamp(0.0, 1.0);
        own(move |to: &mut Layer, at, faint| {
            let y = (at[1] + at[3]) / 2.0;
            to.area([at[0], y - 2.5, at[2], y + 2.5], 2.5, bed.fade(faint));
            to.area([at[0], y - 2.5, at[0] + ((at[2] - at[0]) * part).max(5.0), y + 2.5], 2.5, Ink::Along(vec![(0.0, a.fade(faint)), (1.0, a2.fade(faint))]));
        })
        .grow()
        .high(18.0)
        .act(Act::Slide(act))
    }

    fn list(&self, items: Vec<N>, empty: &str, pic: &'static str) -> N {
        if items.is_empty() { mid(0.0, vec![self.nothing(pic, empty)]).grow() } else { col(5.0, items).grow().roll(self.rolled) }
    }

    fn nothing(&self, pic: &'static str, t: &str) -> N {
        let l = &self.look;
        let disc = mid(0.0, vec![sign(pic, 20.0, l.soft())]).wide(44.0).high(44.0).round(22.0).fill(Ink::Down(vec![(0.0, l.ink.fade(0.12)), (1.0, l.ink.fade(0.04))])).edge(l.line());
        mid(8.0, vec![disc, self.soft(t)])
    }

    fn item(&self, kids: Vec<N>) -> N {
        row(9.0, kids).pad(11.0, 7.5).round(13.0).fill(Ink::Down(vec![(0.0, self.look.ink.fade(0.1)), (1.0, self.look.ink.fade(0.055))])).near(self.look.key())
    }

    fn cross(&self, act: Act) -> N {
        sign("cross", 14.0, self.look.soft()).only_near().act(act)
    }

    fn card(&self, node: N) -> N {
        node.pad(13.0, 12.0).round(18.0).fill(self.look.card()).edge(self.look.line())
    }

    fn cover(&self, size: f32, round: f32, icon: f32) -> N {
        let (photo, back, soft) = (self.photo.clone(), self.look.key(), self.look.soft());
        own(move |to: &mut Layer, at, faint| {
            to.area(at, round, back.fade(faint));
            match &photo {
                Some((photo, _)) => to.photo(photo, at, round, faint),
                None => signs(to, "note", [(at[0] + at[2] - icon) / 2.0, (at[1] + at[3] - icon) / 2.0, icon], 0.0, soft.fade(faint)),
            }
        })
        .wide(size)
        .high(size)
    }

    /// What is about the song has its picture behind it.
    fn covered(&self, node: N, round: f32) -> N {
        let Some((_, soft)) = self.photo.clone() else { return node };
        let back = self.look.back;
        under(own(move |to: &mut Layer, at, faint| {
            to.photo(&soft, at, round, faint);
            to.area(at, round, Ink::Down(vec![(0.0, back.fade(0.3 * faint)), (1.0, back.fade(0.62 * faint))]));
        }), node)
    }

    fn keys(&self, large: bool) -> N {
        let (l, m) = (&self.look, self.now("media"));
        let key = |name: &'static str| {
            let node = mid(0.0, vec![sign(name, 18.0, l.ink)]).wide(34.0).high(34.0).round(17.0).tip(self.t(name));
            if m[name] == true { node.near(l.key()).act(Act::Media(name)) } else { node.faint(0.3) }
        };
        let size = if large { 40.0 } else { 34.0 };
        let play = mid(0.0, vec![sign(if m["playing"] == true { "pause" } else { "play" }, 18.0, l.back)]).wide(size).high(size).round(size / 2.0).fill(l.ink).tip(self.t("play"));
        let play = if m.is_null() { play.faint(0.3) } else { play.act(Act::Media("play")) };
        row(8.0, vec![key("prev"), play, key("next")]).main(Where::Middle).ltr()
    }

    pub fn page(&self) -> N {
        match self.page {
            "music" => self.music(),
            "timer" => self.timer(),
            "water" => self.water_page(),
            "shelf" => self.shelf_page(),
            "tasks" => self.tasks(),
            "calendar" => self.month(),
            "prayers" => self.prayers(),
            "control" => self.control(),
            "remind" => self.remind(),
            "weather" => self.weather_page(),
            "notes" => self.notes_page(),
            "room" => {
                let room = self.room();
                own(move |to: &mut Layer, at, faint| room.draw(to, at, faint)).grow()
            }
            _ => self.home(),
        }
    }

    fn home(&self) -> N {
        let (l, m) = (&self.look, self.now("media"));
        let has = !m.is_null();
        let title = m["title"].as_str().filter(|t| !t.is_empty()).unwrap_or(self.t("music"));
        let about = if has { self.artist(&m) } else { self.t("idle").to_owned() };
        let mut left = vec![row(8.0, vec![self.cover(48.0, 12.0, 18.0), col(1.0, vec![self.words(title, 14.5, 700).cut(), self.soft(about)]).grow()])];
        if let Some(part) = self.heard_part() {
            let (fg, bed) = (l.ink, l.ink.fade(0.16));
            left.push(own(move |to: &mut Layer, at, faint| {
                to.area(at, 2.0, bed.fade(faint));
                to.area([at[0], at[1], at[0] + (at[2] - at[0]) * part, at[3]], 2.0, fg.fade(faint));
            }).high(3.5).push());
            left.push(self.keys(false));
        } else {
            left.push(self.keys(false).push());
        }
        let left = self.covered(col(8.0, left).pad(13.0, 12.0), 18.0).round(18.0).fill(l.card()).edge(l.line()).grow();
        let mut clock = vec![self.huge(self.bare(calendar::now()), 44.0).ltr()];
        if let Some((r, today)) = self.today() {
            let next = format!("{} {}", r.name(today.next, today.at, self.english), self.until(today.at));
            clock.push(row(5.0, vec![sign("prayer", 14.0, l.word()), text(next, 11.2, 600, l.word()).cut()]).pad(10.0, 0.0).high(23.0).round(11.5).fill(l.a.fade(0.17)));
        }
        let strip = |name: &'static str, tip: &'static str, on: bool, act: Act| {
            let node = mid(0.0, vec![sign(name, 18.0, if on { l.back } else { l.ink })]).wide(34.0).high(34.0).round(17.0).tip(self.t(tip)).act(act);
            if on { node.fill(l.ink) } else { node.near(l.key()) }
        };
        let mut row_ = vec![strip("settings", "settings", false, Act::Settings), strip("quiet", "quiet", self.now("quiet")["on"] == true, Act::Flip("quiet")), strip("lock", "lock", false, Act::Do("lock")), strip("capture", "capture", false, Act::Leave("capture"))];
        if let Some(to) = ["timer", "tasks"].into_iter().find(|p| !self.is_hidden(p)) {
            row_.push(strip(to, to, false, Act::Go(to)));
        }
        let right = col(8.0, vec![self.card(mid(9.0, clock)).grow(), row(0.0, row_).main(Where::Apart).pad(4.5, 4.5).round(22.0).fill(l.card()).edge(l.line())]).grow();
        row(10.0, vec![left, right]).cross(Where::Whole)
    }

    fn music(&self) -> N {
        let (l, m) = (&self.look, self.now("media"));
        if m.is_null() {
            return mid(0.0, vec![self.nothing("note", self.t("idle"))]);
        }
        let mut all = vec![self.words(m["title"].as_str().unwrap_or(""), 18.0, 600).font(crate::ink::TEXT, 1.25).cut(), self.soft(self.artist(&m))];
        if let Some([_, now, next]) = self.verse() {
            all.push(col(0.0, vec![text(if now.is_empty() { "♪".into() } else { now }, 13.5, 700, l.word()).cut(), text(next, 11.0, 600, l.soft()).cut()]));
        }
        if let Some(part) = self.heard_part() {
            let (at, long) = (self.heard(), m["length"].as_f64().unwrap_or(0.0));
            let line = self.slide(self.dragged(Slide::Seek).unwrap_or(part), if m["seek"] == true { Slide::Seek } else { Slide::Nothing });
            all.push(row(8.0, vec![self.soft(span(at)), line, self.soft(span(long))]).ltr());
        }
        all.push(self.keys(true));
        let sound = self.now("sound");
        if !sound.is_null() {
            all.push(row(8.0, vec![sign(if sound["muted"] == true { "mute" } else { "loud" }, 18.0, l.ink), self.slide(self.level("sound"), Slide::Sound)]).ltr());
        }
        row(10.0, vec![self.cover(124.0, 18.0, 40.0), col(6.0, all).main(Where::Middle).grow()]).cross(Where::Middle)
    }

    fn timer(&self) -> N {
        let t = &self.timers;
        let (kind, running) = (t.kind, t.runs(t.kind));
        let (left, part) = match kind {
            "watch" => (t.passed(), (t.passed() % MINUTE / MINUTE) as f32),
            _ => (t.of(kind).rest(), (t.of(kind).rest() / t.of(kind).all) as f32),
        };
        let color = if kind == "focus" && t.phase != "focus" { Color(0x34c759, 1.0) } else { self.look.a };
        let mut all = vec![row(0.0, vec![self.seg(["focus", "count", "watch"].map(|k| (kind == k, self.t(k).into(), Act::Kind(k))).into())])];
        if kind == "focus" {
            all.push(row(0.0, vec![self.seg(["focus", "short", "long"].map(|k| (t.phase == k, self.t(&format!("p.{k}")).into(), Act::Phase(k))).into())]));
        }
        if kind != "watch" && !running {
            all.push(row(8.0, vec![self.round("minus", "−", false, Act::More(-1)), self.bold(format!("{} {}", (t.of(kind).all / MINUTE).round(), self.t("min"))), self.round("plus", "+", false, Act::More(1))]));
        }
        all.push(row(8.0, vec![self.pill(self.t(if running { "pause" } else { "start" }), true, Act::Start), self.pill(self.t("reset"), false, Act::Again)]));
        row(10.0, vec![self.ring(part, color, vec![self.huge(span(left), 29.0).ltr()]), col(5.0, all).main(Where::Middle).grow()]).cross(Where::Middle)
    }

    fn water_page(&self) -> N {
        let (ml, goal, glass, every) = (self.drunk(), self.num("water", "goal") as i64, self.num("water", "glass") as i64, self.num("water", "every") as i64);
        let much = |n: i64| format!("+{n} {}", self.t("ml"));
        let mut first = vec![self.pill(much(glass), true, Act::Drink(glass)), self.pill(much(glass * 2), false, Act::Drink(glass * 2))];
        if ml > 0 {
            first.push(self.pill(self.t("undo"), false, Act::Drink(-glass)));
        }
        let min = self.t("min");
        let choice = [0, 30, 60, 120].map(|n| (every == n, if n == 0 { self.t("off").into() } else { format!("{n} {min}") }, Act::Every(n)));
        let all = vec![
            row(8.0, first),
            row(8.0, vec![self.soft(self.t("goal")), self.round("minus", "−", false, Act::Goal(-250)), self.bold(format!("{} L", goal as f64 / 1000.0)).ltr(), self.round("plus", "+", false, Act::Goal(250))]),
            row(8.0, vec![self.soft(self.t("every")), self.seg(choice.into())]),
        ];
        let of = self.t("of").replace("{n}", &(goal as f64 / 1000.0).to_string());
        row(10.0, vec![self.ring(ml as f32 / goal.max(1) as f32, Color(0x4aa8ff, 1.0), vec![self.huge(format!("{:.2}", ml as f64 / 1000.0), 28.0), self.soft(of)]), col(8.0, all).main(Where::Middle).grow()]).cross(Where::Middle)
    }

    fn shelf_page(&self) -> N {
        let (l, texts) = (&self.look, self.shelf.side == "texts");
        let all = if texts { &self.shelf.texts } else { &self.shelf.files };
        let mut head = vec![self.seg(vec![(texts, self.t("texts").into(), Act::Side("texts")), (!texts, self.t("files").into(), Act::Side("files"))])];
        if !all.is_empty() {
            head.push(self.tiny(self.t("clear"), Act::ClearShelf).push());
        }
        let items = all.iter().map(|x| {
            if texts {
                let shown = if self.copied.as_ref() == Some(x) { format!("{} ✓", self.t("copied")) } else { x.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect() };
                return self.item(vec![self.words(shown, 13.0, 600).cut().grow(), self.cross(Act::Out(x.clone()))]).act(Act::Copy(x.clone()));
            }
            let name = x.rsplit('\\').next().unwrap_or(x);
            let kind: String = name.rsplit_once('.').map(|(_, k)| k).filter(|k| k.len() <= 4).unwrap_or("·").chars().take(3).collect();
            let logo = mid(0.0, vec![self.words(kind, 9.0, 600)]).wide(24.0).high(24.0).round(6.0).fill(l.key2());
            self.item(vec![logo, self.words(name, 13.0, 600).cut().grow(), sign("folder", 14.0, l.soft()).only_near().act(Act::File(x.clone(), true)), self.cross(Act::Out(x.clone()))]).act(Act::File(x.clone(), false)).tip(x.clone())
        });
        col(8.0, vec![row(8.0, head), self.list(items.collect(), self.t(if texts { "noTexts" } else { "noFiles" }), "shelf")])
    }

    fn field(&self, which: &'static str, hint: &str) -> N {
        let l = &self.look;
        let typing = self.typing == Some(which);
        row(0.0, vec![text(if typing { "" } else { hint }, 13.0, 600, l.ink.fade(0.4)).cut().grow()]).pad(12.0, 0.0).high(32.0).round(11.0).fill(l.ink.fade(0.09)).edge(if typing { l.a } else { l.line() }).act(Act::Field(which))
    }

    fn tasks(&self) -> N {
        let l = &self.look;
        let none = Vec::new();
        let all = self.n["tasks"].as_array().unwrap_or(&none);
        let items = all.iter().enumerate().map(|(i, x)| {
            let done = x["done"] == true;
            let round = mid(0.0, if done { vec![sign("check", 12.0, WHITE).thick(3.0)] } else { Vec::new() }).wide(19.0).high(19.0).round(9.5);
            let round = if done { round.fill(l.a) } else { round.edge(l.ink.fade(0.45)) };
            let words = text(x["text"].as_str().unwrap_or(""), 13.0, 600, if done { l.soft() } else { l.ink }).cut().grow();
            self.item(vec![round, if done { words.struck() } else { words }, self.cross(Act::Forget("tasks", i))]).act(Act::Tick(i))
        });
        let mut kids = vec![self.field("task", self.t("addTask")), self.list(items.collect(), self.t("noTasks"), "tasks")];
        if !all.is_empty() {
            let left = all.iter().filter(|x| x["done"] != true).count();
            kids.push(self.soft(if left > 0 { self.t("left").replace("{n}", &left.to_string()) } else { self.t("all").into() }));
        }
        col(6.0, kids)
    }

    fn month(&self) -> N {
        let l = &self.look;
        let now = calendar::now();
        let today = calendar::day(None, Kind::Common, now);
        // The middle of the first day, counted in months from this one.
        let months = today.year * 12 + today.month - 1 + self.month;
        let first = crate::prayer::utc(months.div_euclid(12), months.rem_euclid(12) + 1, 1) + DAY / 2.0;
        let day = |at: f64| calendar::day(Some("UTC"), Kind::Common, at);
        let from = match self.word("calendar", "week") { "sat" => 6, "sun" => 0, "mon" => 1, _ if self.english => 0, _ => 6 };
        let lead = (day(first).weekday - from + 7) % 7;
        let cell = |t: String, size: f32, ink: Color| mid(0.0, vec![text(t, size, 500, ink)]).wide(20.5).high(20.5).round(10.25);
        let line = |cells: Vec<N>| row(0.0, cells.into_iter().map(|c| mid(0.0, vec![c]).grow()).collect());
        // The first of 2023 was a Sunday.
        let sunday = crate::prayer::utc(2023, 1, 1) + DAY / 2.0;
        let names = (0..7).map(|i| cell(calendar::say(self.english, Kind::Common, if self.english { "EEE" } else { "EEEEE" }, Some("UTC"), sunday + (from + i) as f64 * DAY), 9.5, l.soft()));
        let mut rows = vec![line(names.collect())];
        for week in 0..6 {
            let days: Vec<_> = (0..7).map(|i| day(first + (week * 7 + i - lead) as f64 * DAY)).collect();
            let of = day(first).month;
            if week == 5 && days[0].month != of {
                break;
            }
            rows.push(line(days.into_iter().map(|d| {
                let here = (d.year, d.month, d.day) == (today.year, today.month, today.day);
                let c = cell(d.day.to_string(), 11.2, if here { WHITE } else { l.ink });
                if here { c.fill(l.main()) } else if d.month != of { c.faint(0.28) } else { c }
            }).collect()));
        }
        let turn = |t: &str, by: i32| self.tiny(t, Act::Month(by)).wide(23.0).pad(0.0, 0.0);
        let side = if self.english { 1 } else { -1 };
        let mut about = vec![self.huge(today.day.to_string(), 36.0), self.bold(calendar::say(self.english, Kind::Common, "EEEE", None, now))];
        if self.flag("calendar", "hijri") {
            about.push(self.soft(calendar::say(self.english, Kind::Hijri, "dMMMMy", None, now + self.num("calendar", "shift") * DAY)));
        }
        about.push(row(8.0, vec![turn("‹", -side), self.words(calendar::say(self.english, Kind::Common, "MMMy", Some("UTC"), first), 11.0, 700), turn("›", side)]).ltr());
        row(10.0, vec![col(1.0, rows).main(Where::Middle).grow(), self.card(mid(4.0, about)).pad(8.0, 12.0).wide(170.0)]).cross(Where::Whole)
    }

    fn prayers(&self) -> N {
        let l = &self.look;
        let Some((r, today)) = self.today() else { return self.no_city(false) };
        let now = calendar::now();
        let head = vec![
            self.words(r.name(today.next, today.at, self.english), 16.0, 700),
            text(self.until(today.at), 11.5, 700, l.soft()),
            if self.prayer_sounds() { self.pill(self.t("hush"), true, Act::Hush).push() } else { self.soft(if self.english { &r.place.en } else { &r.place.ar }.as_str()).push() },
        ];
        let arched = self.word("prayer", "view") == "sky";
        let cells = (0..6).map(|i| {
            let next = i == today.next;
            let when = if next { today.at } else { today.times[i] };
            let color = if next && arched { l.word() } else if next { WHITE } else { l.ink };
            let one = mid(if arched { 1.0 } else { 5.0 }, vec![text(r.name(i, when, self.english), 11.0, 500, color), text(self.clock(when, Some(&r.place.tz)), if arched { 11.0 } else { 13.0 }, 700, color)]).pad(0.0, 5.0).round(if arched { 12.0 } else { 14.0 }).grow();
            let one = if next && arched { one.fill(l.a.fade(0.17)) } else if next { one.fill(l.main()) } else if arched { one } else { one.fill(l.card()) };
            if !next && when < now { one.faint(0.45) } else { one }
        });
        let times = row(if arched { 4.0 } else { 6.0 }, cells.collect()).cross(Where::Whole);
        let mut all = vec![row(8.0, head)];
        if arched {
            let u = ((now - today.times[1]) / (today.times[4] - today.times[1])).clamp(0.0, 1.0) as f32;
            let look = *l;
            all.push(own(move |to: &mut Layer, at, faint| arch(to, at, u, &look, faint)).high(54.0));
            all.push(times);
        } else {
            all.push(times.pads([0.0, 8.0, 0.0, 0.0]).grow());
        }
        col(0.0, all).main(Where::Apart)
    }

    fn no_city(&self, words: bool) -> N {
        let first = if words { self.soft(self.t("city")) } else { sign("prayer", 18.0, self.look.ink) };
        mid(8.0, vec![first, self.pill(self.t("cityDo"), true, Act::City)])
    }

    fn control(&self) -> N {
        let l = &self.look;
        let off = &self.c["control"]["hidden"];
        let hides = |k: &str| off.as_array().is_some_and(|o| o.iter().any(|x| x == k));
        // What this computer hasn't got is null; what isn't known yet is missing.
        let has = |k: &str| !hides(k) && self.pc.get(k).is_none_or(|v| !v.is_null());
        let bar = |name: &'static str, pic: &'static str, act: Slide| {
            let (part, fg, key, line) = (self.level(name), l.ink, l.key(), l.line());
            own(move |to: &mut Layer, at, faint| {
                to.area(at, 16.0, key.fade(faint));
                let top = at[3] - (at[3] - at[1]) * part;
                to.clip([at[0], top, at[2], at[3]]);
                to.area(at, 16.0, fg.fade(faint));
                to.unclip();
                to.frame(at, 16.0, 1.0, line.fade(faint));
                signs(to, pic, [(at[0] + at[2]) / 2.0 - 10.5, at[3] - 31.0, 21.0], 0.0, Color(0x8b909c, faint));
            })
            .wide(46.0)
            .act(Act::Slide(act))
        };
        let tile = |k: &'static str| {
            let x = self.now(k);
            let on = x["on"] == true;
            let short = self.t(&format!("{k}_"));
            let state = if on { x["name"].as_str().filter(|n| !n.is_empty()).unwrap_or(self.t("on")) } else { self.t("off") };
            let (c, c2) = if on { (WHITE, WHITE.fade(0.85)) } else { (l.ink, l.soft()) };
            let disc = mid(0.0, vec![sign(k, 15.0, c)]).wide(25.0).high(25.0).round(12.5).fill(if on { WHITE.fade(0.24) } else { l.key() });
            let node = col(0.0, vec![disc, text(if short.is_empty() { self.t(k) } else { short }, 12.0, 600, c).font(crate::ink::TEXT, 1.25).cut().push(), text(state, 10.5, 600, c2).font(crate::ink::TEXT, 1.25).cut()]).pads([9.0, 7.0, 9.0, 6.0]).round(16.0).tip(self.t(k)).act(Act::Flip(k)).grow();
            if on { node.fill(l.main()) } else { node.fill(l.card()).near(l.key()).edge(l.line()) }
        };
        let mut all = Vec::new();
        if has("light") {
            all.push(bar("light", "sun", Slide::Light));
        }
        if has("sound") {
            all.push(bar("sound", if self.now("sound")["muted"] == true { "mute" } else { "loud" }, Slide::Sound));
        }
        let deck = if self.asking {
            let one = |(k, pic): (&'static str, &'static str)| mid(6.0, vec![mid(0.0, vec![sign(pic, 15.0, l.ink)]).wide(25.0).high(25.0).round(12.5).fill(l.key()), text(self.t(k), 12.0, 600, l.ink).cut()]).round(16.0).fill(l.card()).near(l.key()).edge(l.line()).act(Act::Leave(k)).grow();
            vec![row(8.0, [("sleep", "sleep"), ("restart", "restart"), ("shutdown", "power")].map(one).into()).cross(Where::Whole).grow(), mid(0.0, vec![self.pill(self.t("cancel"), false, Act::Ask(false))]).grow()]
        } else {
            let flips: Vec<N> = ["airplane", "wifi", "bluetooth", "hotspot", "quiet"].into_iter().filter(|k| has(k)).map(tile).collect();
            let above = 3.max(flips.len().saturating_sub(1)).min(flips.len());
            let mut second: Vec<N> = flips[above..].to_vec();
            if has("media") {
                let m = self.now("media");
                let play = mid(0.0, vec![sign(if m["playing"] == true { "pause" } else { "play" }, 14.0, l.ink)]).wide(24.0).high(24.0).round(12.0).fill(l.key()).near(l.key2()).tip(self.t("play")).push();
                let play = if m.is_null() { play.faint(0.3) } else { play.act(Act::Media("play")) };
                let title = m["title"].as_str().filter(|t| !t.is_empty()).unwrap_or(self.t("music"));
                let about = if m.is_null() { self.t("idle").into() } else { self.artist(&m) };
                let song = col(0.0, vec![row(0.0, vec![self.cover(24.0, 7.0, 15.0), play]), text(title, 12.0, 600, l.ink).font(crate::ink::TEXT, 1.25).cut().push(), text(about, 10.5, 600, l.soft()).font(crate::ink::TEXT, 1.25).cut()]).pads([8.0, 6.0, 8.0, 5.0]);
                second.push(self.covered(song, 16.0).round(16.0).fill(l.card()).edge(l.line()).grow());
            }
            let slim = |(k, act): (&'static str, Act)| mid(0.0, vec![sign(k, 17.0, l.ink)]).wide(30.0).round(14.0).fill(l.ink.fade(0.09)).near(l.key2()).edge(l.line()).tip(self.t(if k == "settings" { "windows" } else { k })).act(act);
            let slims: Vec<N> = [("lock", Act::Do("lock")), ("capture", Act::Leave("capture")), ("power", Act::Ask(true)), ("settings", Act::Do("settings"))].into_iter().filter(|(k, _)| !hides(k)).map(slim).collect();
            if !slims.is_empty() {
                second.push(row(6.0, slims).cross(Where::Whole));
            }
            let mut rows = Vec::new();
            if above > 0 {
                rows.push(row(8.0, flips[..above].to_vec()).cross(Where::Whole).grow());
            }
            if !second.is_empty() {
                rows.push(row(8.0, second).cross(Where::Whole).grow());
            }
            rows
        };
        all.push(col(8.0, deck).grow());
        row(10.0, all).cross(Where::Whole)
    }

    fn remind(&self) -> N {
        let l = &self.look;
        let none = Vec::new();
        let items = self.n["remind"].as_array().unwrap_or(&none).iter().enumerate().map(|(i, r)| {
            self.item(vec![sign("remind", 18.0, l.ink), self.words(r["text"].as_str().unwrap_or(""), 13.0, 600).cut().grow(), text(self.until(r["next"].as_f64().unwrap_or(0.0)), 11.5, 500, l.soft()), self.cross(Act::Forget("remind", i))])
        });
        // Those that have just come are above the others.
        let rang = self.rang.iter().enumerate().map(|(i, (t, _))| {
            let later = |n: i64| self.tiny(self.t("in").replace("{t}", &format!("{n} {}", self.t("m"))), Act::Later(i, n)).tip(self.t("later"));
            self.item(vec![sign("remind", 18.0, l.a), self.words(t.as_str(), 13.0, 600).cut().grow(), later(5), later(15), sign("check", 15.0, l.a).tip(self.t("heard")).act(Act::Heard(i))]).fill(l.a.fade(0.14)).edge(l.a.fade(0.3))
        });
        let items = rang.chain(items);
        let (every, again) = (self.num("remind", "every") as i64, self.flag("remind", "again"));
        let min = self.t("min");
        let how = row(8.0, vec![self.seg([10, 30, 60, 120].map(|n| (every == n, format!("{n} {min}"), Act::RemindEvery(n))).into()), self.seg(vec![(!again, self.t("once").into(), Act::RemindAgain(false)), (again, self.t("again").into(), Act::RemindAgain(true))]).push()]);
        col(6.0, vec![self.field("remind", self.t("addRemind")), how, self.list(items.collect(), self.t("noRemind"), "alarm")])
    }

    pub fn degrees(&self, c: &Value) -> String {
        let c = c.as_f64().unwrap_or(0.0);
        format!("\u{200e}{}°", (if self.flag("weather", "fahrenheit") { c * 1.8 + 32.0 } else { c }).round() as i64)
    }

    fn weather_page(&self) -> N {
        let l = &self.look;
        let Some((r, _)) = self.today() else { return self.no_city(true) };
        let w = &self.sky.all;
        if w.is_null() {
            return mid(0.0, vec![self.soft(self.t(if self.sky.busy { "wait" } else { "noNet" }))]);
        }
        let (now, hours, days) = (&w["current"], &w["hourly"], &w["daily"]);
        let code = |v: &Value, day: &Value| sky(v.as_i64().unwrap_or(0), day.as_i64() != Some(0));
        let wind = now["wind_speed_10m"].as_f64().unwrap_or(0.0);
        let wind = match self.word("weather", "wind") { "ms" => format!("{:.1} m/s", wind / 3.6), "mph" => format!("{} mph", (wind / 1.609).round()), _ => format!("{} km/h", wind.round()) };
        let first = hours["time"].as_array().and_then(|t| t.iter().position(|t| t.as_f64().unwrap_or(0.0) * 1000.0 > calendar::now())).unwrap_or(0);
        let six = |cells: Vec<N>| row(3.0, cells);
        let next = (first..first + 6).map(|i| {
            let at = hours["time"][i].as_f64().unwrap_or(0.0) * 1000.0;
            let one = mid(3.0, vec![self.soft(self.hour(at, &r.place.tz)), sign(code(&hours["weather_code"][i], &hours["is_day"][i]), 22.0, l.ink), text(self.degrees(&hours["temperature_2m"][i]), 11.0, 700, l.ink)]).pad(0.0, 4.0).round(12.0).grow();
            if i == first { one.fill(l.ink.fade(0.08)) } else { one }
        });
        let ahead = (0..6).map(|i| {
            let at = days["time"][i].as_f64().unwrap_or(0.0) * 1000.0 + 12.0 * HOUR;
            let name = if i == 0 { self.t("today").to_owned() } else { calendar::say(self.english, Kind::Common, "EEE", None, at) };
            mid(3.0, vec![self.soft(name), row(3.0, vec![text(self.degrees(&days["temperature_2m_max"][i]), 11.0, 700, l.ink), text(self.degrees(&days["temperature_2m_min"][i]), 11.0, 500, l.soft())]).ltr()]).pad(0.0, 4.0).grow()
        });
        let left = self.card(mid(5.0, vec![sign(code(&now["weather_code"], &now["is_day"]), 40.0, l.ink), self.huge(self.degrees(&now["temperature_2m"]), 36.0), self.soft(if self.english { r.place.en.clone() } else { r.place.ar.clone() })])).wide(120.0);
        let about = row(14.0, vec![self.soft(self.t("feels").replace("{t}", &self.degrees(&now["apparent_temperature"]))), self.soft(format!("{} {}%", self.t("humid"), now["relative_humidity_2m"].as_f64().unwrap_or(0.0).round())), self.soft(format!("{} \u{200e}{wind}", self.t("wind")))]);
        row(10.0, vec![left, col(0.0, vec![about, six(next.collect()), six(ahead.collect())]).main(Where::Apart).grow()]).cross(Where::Whole)
    }

    fn notes_page(&self) -> N {
        let l = &self.look;
        let Some(notes) = &self.notes else { return mid(0.0, vec![self.soft(self.t("wait"))]) };
        let access = notes["access"].as_str().unwrap_or("none");
        if access != "allowed" {
            let mut all = vec![self.soft(self.t(match access { "denied" => "denied", "ask" => "allow", _ => "none" }))];
            match access {
                "denied" => all.push(self.pill(self.t("openSet"), true, Act::Privacy)),
                "ask" => all.push(self.pill(self.t("allowDo"), true, Act::Allow)),
                _ => {}
            }
            return mid(8.0, all);
        }
        let none = Vec::new();
        let all = notes["all"].as_array().unwrap_or(&none);
        let quiet = self.now("quiet")["on"] == true;
        let mut head = vec![self.round("quiet", self.t("quiet"), quiet, Act::Flip("quiet")).wide(24.0).high(24.0)];
        if !all.is_empty() {
            head.push(self.soft(all.len().to_string()));
            head.push(self.tiny(self.t("clear"), Act::Gone(None)).push());
        }
        let items = all.iter().map(|n| {
            let id = n["id"].as_u64().map(|i| i as u32);
            let app = n["app"].as_str().unwrap_or("");
            let title = n["title"].as_str().filter(|t| !t.is_empty()).unwrap_or(app);
            let mut words = vec![self.words(title, 13.0, 700).cut()];
            let more = n["text"].as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
            if !more.is_empty() {
                words.push(self.soft(more));
            }
            self.item(vec![self.logo(n, 24.0), col(0.0, words).grow(), text(self.ago(n["at"].as_f64().unwrap_or(0.0)), 11.5, 500, l.soft()), self.cross(Act::Gone(id))])
        });
        col(8.0, vec![row(8.0, head), self.list(items.collect(), self.t("noNotes"), "remind")])
    }

    pub fn logo(&self, note: &Value, size: f32) -> N {
        let key = self.look.key2();
        let ink = self.look.ink;
        let first: String = note["app"].as_str().unwrap_or("·").chars().take(1).collect();
        match note["logo"].as_str().and_then(|l| self.logos.borrow_mut().entry(l.to_owned()).or_insert_with(|| super::mind::logo(l)).clone()) {
            Some(photo) => own(move |to: &mut Layer, at, faint| to.photo(&photo, at, 6.0, faint)).wide(size).high(size),
            None => mid(0.0, vec![text(first, 12.0, 600, ink)]).wide(size).high(size).round(6.0).fill(key),
        }
    }
}

/// Two in the same place: what is behind takes the size of what is before it.
fn under(back: N, front: N) -> N {
    col(0.0, vec![back.high(0.0), front]).stacked()
}

fn over(w: f32, h: f32, back: N, front: N) -> N {
    col(0.0, vec![back, front]).stacked().wide(w).high(h)
}

/// A part of a circle from its top on, clockwise.
pub fn arc(to: &mut Layer, (x, y): (f32, f32), r: f32, part: f32, wide: f32, color: Color) {
    let end = part.min(0.9999) * std::f32::consts::TAU;
    let path = format!("M{x} {}A{r} {r} 0 {} 1 {} {}{}", y - r, (part > 0.5) as i32, x + r * end.sin(), y - r * end.cos(), if part >= 1.0 { "z" } else { "" });
    to.sign(&path, 1.0, [0.0, 0.0, 1.0], Some((color, wide)), None);
}

/// The way of the sun over the day, and how far it is.
fn arch(to: &mut Layer, at: [f32; 4], u: f32, look: &Look, faint: f32) {
    let (w, h) = ((at[2] - at[0]) / 400.0, (at[3] - at[1]) / 56.0);
    let p = |x: f32, y: f32| (at[0] + x * w, at[1] + y * h);
    let mix = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
    let (p0, p1, p2) = (p(10.0, 50.0), p(200.0, -26.0), p(390.0, 50.0));
    let curve = |a: (f32, f32), q: (f32, f32), b: (f32, f32)| {
        let c = |p: (f32, f32)| (p.0 + (q.0 - p.0) * 2.0 / 3.0, p.1 + (q.1 - p.1) * 2.0 / 3.0);
        let (c1, c2) = (c(a), c(b));
        format!("M{} {}C{} {} {} {} {} {}", a.0, a.1, c1.0, c1.1, c2.0, c2.1, b.0, b.1)
    };
    let one = [0.0, 0.0, 1.0];
    to.sign(&(curve(p0, p1, p2) + "z"), 1.0, one, None, Some(look.a.fade(0.14 * faint)));
    to.sign(&curve(p0, p1, p2), 1.0, one, Some((look.ink.fade(0.16 * faint), 2.0)), None);
    let (a, b) = (mix(p0, p1), mix(p1, p2));
    let s = mix(a, b);
    if u > 0.0 {
        to.sign(&curve(p0, a, s), 1.0, one, Some((look.a.fade(faint), 2.6)), None);
    }
    if u > 0.0 && u < 1.0 {
        to.dot(s.0, s.1, 9.0, look.a2.fade(0.3 * faint));
        to.dot(s.0, s.1, 5.5, look.a2.fade(faint));
    }
}
