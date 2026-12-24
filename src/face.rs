//! What each thing on the desktop looks like: the clock, the date, the prayer
//! times, the adhkar, the verse and the hadith. The measures are those of
//! ui/desk/desk.css and looks.css, which the settings and the arranging show.
use crate::calendar::{self, arabic, say, Kind, Moment};
use crate::ink::*;
use crate::prayer::{Reckoning, Today};
use crate::settings::Desk;
use crate::texts::{Hadith, Verse};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows_numerics::Vector2;

pub const ITEMS: [&str; 6] = ["clock", "date", "prayers", "reminders", "verse", "hadith"];

/// Everything that is shown, from one moment.
pub struct Scene<'a> {
    pub desk: &'a Desk,
    pub english: bool,
    pub taste: &'a Taste,
    pub now: Moment,
    pub prayers: Option<&'a (Reckoning, Today)>,
    pub kept: &'a serde_json::Value,
    pub verse: Option<&'a Verse>,
    pub hadith: Option<&'a Hadith>,
    pub hand: &'a Hand,
    /// The room on the screen, in pixels at 100 %.
    pub room: f32,
}

/// What the person does with it at the moment.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Hand {
    /// The button under the pointer.
    pub over: Option<Spot>,
    /// The pointer is somewhere on it.
    pub near: bool,
    pub playing: bool,
    /// The adhkar are being recited.
    pub reciting: bool,
    /// How far the adhkar's pill is open, from 0 to 1.
    pub open: f32,
    pub volume: u32,
}

/// What can be clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    City,
    Adhkar,
    Listen,
    /// What is good about the day: only to be read.
    Virtue,
    /// The bar of the volume, and the button beside it.
    Volume,
    Mute,
    Prev,
    Next,
    Play,
    Copy,
    Like,
    Tafsir,
    Read,
    Shuffle,
    Open,
}

/// A picture, and where its buttons are: left, top, right, bottom.
#[derive(Default)]
pub struct Face {
    pub picture: Picture,
    pub spots: Vec<(Spot, [f32; 4])>,
}

pub const SUN: &str = "M8 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4";
pub const MOON: &str = "M21 13A9 9 0 1 1 11 3a7 7 0 0 0 10 10z";
const STAR: &str = "M12 3l2.2 3.6 4.1-1-1 4.1L21 12l-3.7 2.3 1 4.1-4.1-1L12 21l-2.2-3.6-4.1 1 1-4.1L3 12l3.7-2.3-1-4.1 4.1 1z";
const MOSQUE: &str = "M12 3c2.5 2 4 3.8 4 5.6A4 4 0 0 1 12 12.5 4 4 0 0 1 8 8.600C8 6.800 9.500 5 12 3zM5 21v-6.500a7 7 0 0 1 14 0V21M3 21h18M10 21v-3a2 2 0 0 1 4 0v3";
const ROSE: &str = "M12 2l2.600 4.200L19 4.900l-1.300 4.500L22 12l-4.300 2.600 1.300 4.500-4.400-1.300L12 22l-2.600-4.200L5 19.100l1.300-4.500L2 12l4.300-2.600L5 4.900l4.400 1.300zM9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0";
const PLAY: &str = "M8 5.500v13l10.500-6.500z";
const PAUSE: &str = "M9 6v12M15 6v12";
const ARROW: &str = "M9 6l6 6-6 6";
const COPY: &str = "M10.500 8h7a2.500 2.500 0 0 1 2.500 2.500v7a2.500 2.500 0 0 1-2.500 2.500h-7a2.500 2.500 0 0 1-2.500-2.500v-7a2.500 2.500 0 0 1 2.500-2.500zM16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2";
const HEART: &str = "M12 20s-7-4.400-7-10a4 4 0 0 1 7-2.600A4 4 0 0 1 19 10c0 5.600-7 10-7 10z";
const BOOK: &str = "M12 6.500C10 5 7 4.500 4 5v13c3-.5 6 0 8 1.500 2-1.500 5-2 8-1.500V5c-3-.5-6 0-8 1.500zM12 6.500v13";
const SHEET: &str = "M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM9 8h6M9 12h6M9 16h4";
const SHUFFLE: &str = "M4 7h3c4 0 6 10 10 10h3M4 17h3c1.600 0 2.800-1.600 3.900-3.600M13.100 9.600C14.200 8.100 15.400 7 17 7h3M18 4l3 3-3 3M18 14l3 3-3 3";
const OUT: &str = "M14 4h6v6M20 4l-9 9M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4";
const SPEAKER: &str = "M4 9.500v5h3.500L12 18.500v-13L7.500 9.500z";
const WAVES: [&str; 3] = ["M16 9.500l5 5M21 9.500l-5 5", "M15 9.500a3.500 3.500 0 0 1 0 5", "M15 9.500a3.500 3.500 0 0 1 0 5M17.500 7a7 7 0 0 1 0 10"];

const LIFT: [Shadow; 2] = [shade(4.0, 24.0, 0.35), shade(1.0, 2.0, 0.25)];
const ON_GLASS: [Shadow; 1] = [shade(1.0, 8.0, 0.3)];
const SOFT: [Shadow; 1] = [shade(1.0, 16.0, 0.3)];
const NEAR: [Shadow; 1] = [shade(1.0, 10.0, 0.35)];
const QUIET: [Shadow; 1] = [shade(2.0, 26.0, 0.4)];

/// Which prayers' names, words and numbers: the texts of the desktop.
fn text(english: bool, ar: &'static str, en: &'static str) -> &'static str {
    if english { en } else { ar }
}

impl Scene<'_> {
    fn ink(&self) -> Color {
        Color::read(&self.desk.color)
    }

    fn soft(&self) -> Color {
        Color::read(&self.desk.accent)
    }

    fn words(&self, text: &str, font: &Font) -> Result<Words> {
        words(text, font, self.taste, None)
    }

    pub fn item(&self, name: &str) -> &crate::settings::Item {
        match name {
            "clock" => &self.desk.clock,
            "date" => &self.desk.date,
            "prayers" => &self.desk.prayers,
            "reminders" => &self.desk.reminders,
            "verse" => &self.desk.verse,
            _ => &self.desk.hadith,
        }
    }

    /// The glass of an item, without a place yet.
    fn glass(&self, name: &str, at: [f32; 4], round: f32) -> Glass {
        let item = self.item(name);
        let dark = if name == "verse" || name == "hadith" { 0x18_1818 } else { 0 };
        let film = if self.desk.tint.is_empty() { Color(dark, 1.0) } else { Color::read(&self.desk.tint) };
        let bare = item.fill == 0 && item.blur == 0;
        Glass { at, round, film: film.fade(item.fill as f32 / 100.0), edge: WHITE.fade(if bare { 0.0 } else { 0.14 }), blur: item.blur as f32 }
    }

    /// Whether it is one of the clocks that are cut from the wallpaper.
    pub fn numbers(&self) -> bool {
        !matches!(self.desk.clock_style.as_str(), "minimal" | "glow" | "ring" | "card" | "line" | "analog" | "flip" | "stack" | "neon" | "dots" | "arabic")
    }

    /// Hours and minutes, two digits each.
    pub fn time(&self) -> (String, String) {
        let d = calendar::day(None, Kind::Common, self.now);
        let hour = if self.desk.hour24 { d.hour } else { (d.hour + 11) % 12 + 1 };
        (format!("{hour:02}"), format!("{:02}", d.minute))
    }

    pub fn draw(&self, name: &str) -> Result<Option<Face>> {
        let mut face = match name {
            "clock" => self.clock()?,
            "date" => self.date()?,
            "prayers" => self.prayers()?,
            "reminders" => match self.reminders()? {
                Some(face) => face,
                None => return Ok(None),
            },
            "verse" => match self.verse {
                Some(v) => self.verse(v)?,
                None => return Ok(None),
            },
            _ => match self.hadith {
                Some(h) => self.hadith(h)?,
                None => return Ok(None),
            },
        };
        face.picture.alpha = self.item(name).opacity as f32 / 100.0;
        Ok(Some(face))
    }

    // ================= the clock and the date =================
    /// The time in one size: from its left edge, on its upper edge.
    fn hm(&self, to: &mut Layer, (x, y): (f32, f32), f: &Font) -> Result<(f32, f32)> {
        let (h, m) = self.time();
        let ink = || Ink::Down(vec![(0.3, self.ink()), (1.0, self.ink().fade(0.74))]);
        let (h, dot, m) = (self.words(&h, f)?, self.words(":", f)?, self.words(&m, f)?);
        let (base, by) = (h.base, f.size * 0.04);
        let w = h.w + dot.w + m.w + 2.0 * by;
        let (x1, x2) = (x + h.w + by, x + h.w + dot.w + 2.0 * by);
        to.words(h, x, y, ink());
        to.words(dot, x1, y - f.size * 0.07, ink());
        to.words(m, x2, y, ink());
        Ok((w, base))
    }

    fn period(&self) -> &'static str {
        let morning = calendar::day(None, Kind::Common, self.now).hour < 12;
        match (self.desk.hour24, morning) {
            (true, _) => "",
            (_, true) => text(self.english, "صباحًا", "AM"),
            _ => text(self.english, "مساءً", "PM"),
        }
    }

    /// A look without a box of its own gets one when it is asked for.
    fn boxed(&self, name: &str, mut face: Face) -> Face {
        let item = self.item(name);
        if face.picture.glass.is_empty() && (item.fill > 0 || item.blur > 0) {
            // The words stay where they are; the glass goes around them.
            let p = &mut face.picture;
            p.glass.push(self.glass(name, [-31.0, -15.0, p.w + 31.0, p.h + 15.0], 30.0));
            p.pad = p.pad.max(32.0);
        }
        face
    }

    fn clock(&self) -> Result<Face> {
        let hour = calendar::day(None, Kind::Common, self.now);
        let (ink, soft) = (self.ink(), self.soft());
        let mut p = Picture { pad: 28.0, ..Default::default() };
        let mut to = Layer::new(&LIFT);
        let small = |size: f32| font(TEXT, size, 400);
        match self.desk.clock_style.as_str() {
            "minimal" => {
                let f = font(DISPLAY, 136.0, 100).line(1.0).space(-3.0);
                (p.w, p.h) = (self.hm(&mut to, (0.0, 0.0), &f)?.0, 136.0);
            }
            "neon" => {
                let f = font(DISPLAY, 124.0, 600).line(1.0).space(2.0);
                let (h, m) = self.time();
                let line = soft.mix(0.35, WHITE);
                to.shadows = vec![Shadow(0.0, 0.0, 5.0, soft), Shadow(0.0, 0.0, 18.0, soft)];
                let (h, dot, m) = (self.words(&h, &f)?, self.words(":", &f)?, self.words(&m, &f)?);
                let by = f.size * 0.04;
                let (x1, x2) = (h.w + by, h.w + dot.w + 2.0 * by);
                (p.w, p.h) = (x2 + m.w, 124.0);
                h.outline(&mut to, 0.0, 0.0, 2.0, line);
                dot.outline(&mut to, x1, -f.size * 0.07, 2.0, line);
                m.outline(&mut to, x2, 0.0, 2.0, line);
            }
            "glow" => {
                let greet = match hour.hour {
                    4..12 => text(self.english, "صباح الخير", "Good morning"),
                    12..17 if self.english => "Good afternoon",
                    _ => text(self.english, "مساء الخير", "Good evening"),
                };
                let greet = self.words(greet, &font(TEXT, 17.0, 300))?;
                let period = Some(self.period()).filter(|p| !p.is_empty()).map(|p| self.words(p, &small(15.0))).transpose()?;
                let mut other = Layer::new(&SOFT);
                let y = greet.h + 6.0;
                let mut row = Layer::new(&LIFT);
                let (w, _) = self.hm(&mut row, (0.0, 0.0), &font(DISPLAY, 112.0, 200).line(1.0).space(-2.0))?;
                let all = w + period.as_ref().map_or(0.0, |p| 14.0 + p.w + 24.0);
                p.w = all.max(greet.w);
                p.h = y + 112.0;
                let x = (p.w - all) / 2.0;
                self.hm(&mut to, (x, y), &font(DISPLAY, 112.0, 200).line(1.0).space(-2.0))?;
                let from = (p.w - greet.w) / 2.0;
                other.words(greet, from, 0.0, ink.fade(0.85));
                if let Some(period) = period {
                    let (l, t) = (x + w + 14.0, y + 56.0 - period.h / 2.0 - 5.0);
                    other.frame([l, t, l + period.w + 24.0, t + period.h + 10.0], 99.0, 1.0, ink.fade(0.3 * 0.8));
                    other.words(period, l + 12.0, t + 5.0, ink.fade(0.8));
                }
                p.layers.push(other);
            }
            "ring" => {
                (p.w, p.h) = (236.0, 236.0);
                p.glass.push(self.glass("clock", [17.9, 17.9, 218.1, 218.1], 200.0));
                let mut plain = Layer::default();
                for k in 0..24 {
                    spoke(&mut plain, 118.0, k as f32 / 24.0, if k % 6 > 0 { 108.0 } else { 106.0 }, 112.0, 1.4, ink.fade(0.4));
                }
                arc(&mut plain, 118.0, 100.0, 0.9999, 2.0, ink.fade(0.18));
                p.layers.push(plain);
                let day = (hour.hour * 60 + hour.minute) as f32 / 1440.0;
                let mut light = Layer::new(&[Shadow(0.0, 0.0, 6.0, soft.fade(0.6))]);
                arc(&mut light, 118.0, 100.0, day.max(0.0005), 3.0, soft);
                p.layers.push(light);
                let mut knob = Layer::new(&[Shadow(0.0, 0.0, 6.0, soft)]);
                let (sin, cos) = (day * std::f32::consts::TAU).sin_cos();
                knob.dot(118.0 + 100.0 * sin, 118.0 - 100.0 * cos, 5.0, ink);
                p.layers.push(knob);
                self.under(&mut to, &mut p, 62.0, 15.0, 4.0, 118.0, None)?;
            }
            "card" => {
                self.under(&mut to, &mut p, 72.0, 13.0, 2.0, 0.0, Some((35.0, 19.0)))?;
                p.glass.push(self.glass("clock", [0.0, 0.0, p.w, p.h], 28.0));
            }
            "line" => {
                let f = font(DISPLAY, 40.0, 300).line(1.0);
                let (w, base) = self.hm(&mut to, (0.0, 0.0), &f)?;
                (p.w, p.h) = (w, 44.0);
                if !self.period().is_empty() {
                    let period = self.words(self.period(), &small(15.0))?;
                    p.w += 8.0 + period.w;
                    let y = base - period.base;
                    to.words(period, w + 8.0, y, ink.fade(0.8));
                }
            }
            "analog" => {
                (p.w, p.h) = (240.0, 240.0);
                p.glass.push(self.glass("clock", [0.0, 0.0, 240.0, 240.0], 200.0));
                let mut plain = Layer::default();
                for k in 0..60 {
                    let (from, wide, much) = if k % 5 > 0 { (108.0, 1.4, 0.4) } else { (if k % 15 > 0 { 101.0 } else { 95.0 }, 2.6, 0.85) };
                    spoke(&mut plain, 120.0, k as f32 / 60.0, from, 111.0, wide, ink.fade(much));
                }
                p.layers.push(plain);
                to.shadows = vec![shade(2.0, 4.0, 0.35)];
                let minute = hour.minute as f32 / 60.0;
                spoke(&mut to, 120.0, ((hour.hour % 12) as f32 + minute) / 12.0, -10.0, 54.0, 7.0, ink);
                spoke(&mut to, 120.0, minute, -14.0, 82.0, 4.5, ink);
                to.dot(120.0, 120.0, 6.5, ink);
                to.dot(120.0, 120.0, 4.5, soft);
            }
            "flip" => {
                let (h, m) = self.time();
                to.shadows = ON_GLASS.to_vec();
                let f = font(DISPLAY, 104.0, 600).line(1.0).space(-3.0);
                let mut lines = Layer::default();
                for part in [h, m] {
                    let part = self.words(&part, &f)?;
                    let x = if p.w > 0.0 { p.w + 12.0 } else { 0.0 };
                    let w = (part.w + 30.0).max(148.0);
                    p.glass.push(self.glass("clock", [x, 0.0, x + w, 150.0], 26.0));
                    let l = x + (w - part.w) / 2.0;
                    to.words(part, l, 23.0, ink);
                    lines.area([x + 1.0, 74.0, x + w - 1.0, 76.0], 0.0, Color(0, 0.35));
                    lines.area([x + 1.0, 76.0, x + w - 1.0, 77.0], 0.0, WHITE.fade(0.1));
                    (p.w, p.h) = (x + w, 150.0);
                }
                p.layers.push(std::mem::take(&mut to));
                to = lines;
            }
            "stack" => {
                let (h, m) = self.time();
                let f = font(DISPLAY, 128.0, 800).line(0.86).space(-5.0);
                let (h, m) = (self.words(&h, &f)?, self.words(&m, &f)?);
                (p.w, p.h) = (h.w.max(m.w), h.h * 2.0);
                let (x1, x2, y) = ((p.w - h.w) / 2.0, (p.w - m.w) / 2.0, h.h);
                to.words(h, x1, 0.0, ink);
                to.words(m, x2, y, soft);
            }
            "dots" => {
                const DOTS: [[u8; 7]; 10] = [[14, 17, 19, 21, 25, 17, 14], [4, 12, 4, 4, 4, 4, 14], [14, 17, 1, 2, 4, 8, 31], [31, 2, 4, 2, 1, 17, 14], [2, 6, 10, 18, 31, 2, 2], [31, 16, 30, 1, 1, 17, 14], [6, 8, 16, 30, 17, 17, 14], [31, 1, 2, 4, 8, 8, 8], [14, 17, 17, 14, 17, 17, 14], [14, 17, 17, 15, 1, 2, 12]];
                to.shadows = vec![shade(2.0, 10.0, 0.35)];
                let (h, m) = self.time();
                let mut x = 0.0;
                for c in format!("{h}:{m}").chars() {
                    let (rows, wide) = c.to_digit(10).map_or(([0, 0, 1, 0, 1, 0, 0], 1), |d| (DOTS[d as usize], 5));
                    for (row, bits) in rows.iter().enumerate() {
                        for column in 0..wide {
                            let lit = bits >> (wide - 1 - column) & 1 == 1;
                            to.dot(x + column as f32 * 10.0 + 5.0, row as f32 * 10.0 + 5.0, 3.7, ink.fade(if lit { 1.0 } else { 0.14 }));
                        }
                    }
                    x += wide as f32 * 10.0 + 16.0;
                }
                (p.w, p.h) = (x - 16.0, 70.0);
            }
            _ => {
                let (h, m) = self.time();
                let f = font(QURAN, 118.0, 400).line(1.15);
                let (h, m) = (self.words(&arabic(&h), &f)?, self.words(&arabic(&m), &f)?);
                let dot = self.words(":", &Font { size: 82.6, ..f })?;
                let (up, by) = (118.0 * 0.13, 82.6 * 0.12);
                p.h = h.h;
                let (x1, x2, y) = (h.w + by, h.w + dot.w + 2.0 * by, (h.h - dot.h) / 2.0);
                p.w = x2 + m.w;
                to.words(h, 0.0, -up, ink);
                to.words(dot, x1, y, soft);
                to.words(m, x2, -up, ink);
            }
        }
        p.layers.push(to);
        Ok(self.boxed("clock", Face { picture: p, spots: Vec::new() }))
    }

    /// The time, and below it whether it is morning. In a box with that much
    /// room around it, or around a middle.
    fn under(&self, to: &mut Layer, p: &mut Picture, size: f32, small: f32, gap: f32, middle: f32, room: Option<(f32, f32)>) -> Result<()> {
        let f = font(DISPLAY, size, 200).line(1.0).space(-1.0);
        let w = self.hm(&mut Layer::default(), (0.0, 0.0), &f)?.0;
        let period = Some(self.period()).filter(|p| !p.is_empty()).map(|t| self.words(t, &font(TEXT, small, 400))).transpose()?;
        let h = size + period.as_ref().map_or(0.0, |t| gap + t.h);
        let (cx, y) = match room {
            Some((x, y)) => {
                p.w = w.max(period.as_ref().map_or(0.0, |t| t.w)) + 2.0 * x;
                p.h = h + 2.0 * y;
                (p.w / 2.0, y)
            }
            None => (middle, middle - h / 2.0),
        };
        self.hm(to, (cx - w / 2.0, y), &f)?;
        if let Some(t) = period {
            let x = cx - t.w / 2.0;
            to.words(t, x, y + size + gap, self.ink().fade(0.8));
        }
        Ok(())
    }

    fn date(&self) -> Result<Face> {
        let (ink, soft) = (self.ink(), self.soft());
        let (greg, hijri) = (self.desk.date_kind != "hijri", self.desk.date_kind != "greg");
        let say = |kind, parts: &str| say(self.english, kind, parts, None, self.now);
        let full = |size: f32, weight| -> Result<[Option<Words>; 2]> {
            let f = font(TEXT, size, weight);
            Ok([greg.then(|| self.words(&say(Kind::Common, "EEEEdMMMMy"), &f)).transpose()?, hijri.then(|| self.words(&say(Kind::Hijri, "dMMMMy"), &f)).transpose()?])
        };
        let mut p = Picture { pad: 26.0, ..Default::default() };
        let mut to = Layer::new(&NEAR);
        match self.desk.date_style.as_str() {
            "pill" => {
                let [g, h] = full(14.0, 400)?;
                to.shadows = ON_GLASS.to_vec();
                p.h = 40.0;
                p.w = 46.0 + self.beside(&mut to, [h, g], 23.0, 20.0, 16.0, |to, x| to.area([x, 12.0, x + 1.0, 28.0], 0.0, ink.fade(0.35)), 1.0, ink);
                p.glass.push(self.glass("date", [0.0, 0.0, p.w, 40.0], 99.0));
            }
            "stack" | "hero" => {
                let hero = self.desk.date_style == "hero";
                let [g, _] = full(if hero { 15.0 } else { 14.5 }, 400)?;
                let h = hijri.then(|| self.words(&say(Kind::Hijri, "dMMMMy"), &if hero { font(DISPLAY, 54.0, 200).line(1.25) } else { font(TEXT, 14.5, 400) })).transpose()?;
                let divided = hero && greg && hijri;
                p.w = [&g, &h].iter().filter_map(|w| Some(w.as_ref()?.w)).fold(if divided { 360.0 } else { 0.0 }, f32::max);
                let middle = p.w / 2.0;
                if let Some(h) = h {
                    let (x, high) = (middle - h.w / 2.0, h.h);
                    to.words(h, x, 0.0, ink);
                    p.h = high + if hero || !greg { 0.0 } else { 4.0 };
                }
                if divided {
                    let y = p.h + 6.0 + 5.5;
                    to.area([middle - 180.0, y - 0.5, middle - 17.5, y + 0.5], 0.0, Ink::Along(vec![(0.0, ink.fade(0.0)), (1.0, ink.fade(0.6))]));
                    to.area([middle + 17.5, y - 0.5, middle + 180.0, y + 0.5], 0.0, Ink::Along(vec![(0.0, ink.fade(0.6)), (1.0, ink.fade(0.0))]));
                    to.sign(STAR, 24.0, [middle - 5.5, y - 5.5, 11.0], None, Some(ink.fade(0.6)));
                    p.h += 27.0;
                }
                if let Some(g) = g {
                    let (x, high) = (middle - g.w / 2.0, g.h);
                    to.words(g, x, p.h, ink);
                    p.h += high;
                }
            }
            "tile" => {
                to.shadows = ON_GLASS.to_vec();
                let big = font(DISPLAY, 58.0, 300).line(1.1);
                let mut columns = Vec::new();
                for (kind, on) in [(Kind::Common, greg), (Kind::Hijri, hijri)] {
                    if on {
                        let day = calendar::day(None, kind, self.now).day.to_string();
                        columns.push((self.words(&day, &big)?, self.words(&say(kind, "MMMMy"), &font(TEXT, 13.0, 400))?));
                    }
                }
                let week = self.words(&say(Kind::Common, "EEEE"), &font(TEXT, 14.0, 600))?;
                let widths: Vec<f32> = columns.iter().map(|c| c.0.w.max(c.1.w)).collect();
                let all = (widths.iter().sum::<f32>() + 28.0 * (widths.len() - 1) as f32).max(week.w);
                p.w = all + 50.0;
                let (x, mut y) = ((p.w - week.w) / 2.0, 15.0);
                let high = week.h;
                to.words(week, x, y, soft);
                y += high;
                // The first is at the side where reading begins.
                let mut x = if self.english { 25.0 } else { p.w - 25.0 };
                for ((day, month), w) in columns.into_iter().zip(widths) {
                    let middle = if self.english { x + w / 2.0 } else { x - w / 2.0 };
                    x += if self.english { w + 28.0 } else { -w - 28.0 };
                    let (dx, mx, high) = (middle - day.w / 2.0, middle - month.w / 2.0, day.h);
                    p.h = y + high + month.h + 17.0;
                    to.words(day, dx, y, ink);
                    to.words(month, mx, y + high, ink);
                }
                p.glass.push(self.glass("date", [0.0, 0.0, p.w, p.h], 26.0));
            }
            _ => {
                let both = full(14.0, 400)?;
                to.shadows = SOFT.to_vec();
                p.h = 19.6;
                p.w = self.beside(&mut to, both, 0.0, 9.8, 10.0, |to, x| to.dot(x + 2.0, 9.8, 2.0, ink.fade(0.55 * 0.85)), 4.0, ink.fade(0.85));
            }
        }
        p.layers.push(to);
        Ok(self.boxed("date", Face { picture: p, spots: Vec::new() }))
    }

    /// One or two beside each other, in the order of the language, with
    /// something between them. Says how wide that is.
    #[allow(clippy::too_many_arguments)]
    fn beside(&self, to: &mut Layer, both: [Option<Words>; 2], left: f32, middle: f32, gap: f32, between: impl FnOnce(&mut Layer, f32), wide: f32, ink: Color) -> f32 {
        let mut list: Vec<Words> = both.into_iter().flatten().collect();
        if !self.english {
            list.reverse();
        }
        let (mut x, mut between) = (left, Some(between));
        let n = list.len();
        for (i, w) in list.into_iter().enumerate() {
            let (long, y) = (w.w, middle - w.h / 2.0);
            to.words(w, x, y, ink);
            x += long;
            if i + 1 < n {
                if let Some(between) = between.take() {
                    between(to, x + gap);
                }
                x += 2.0 * gap + wide;
            }
        }
        x - left
    }

    // ================= the prayer times =================
    fn left(&self, at: Moment) -> String {
        let all = (((at - self.now) / 60e3).ceil() as i64).max(1);
        let (h, m) = (all / 60, all % 60);
        match (self.english, h > 0) {
            (true, true) => format!("in {h}h {m}m"),
            (true, false) => format!("in {m}m"),
            (false, true) => format!("بعد {h} س {m} د"),
            (false, false) => format!("بعد {m} د"),
        }
    }

    fn prayers(&self) -> Result<Face> {
        let ink = self.ink();
        let mut to = Layer::new(&ON_GLASS);
        let mut p = Picture::default();
        let Some((reckoning, today)) = self.prayers else {
            let words = self.words(text(self.english, "اختر مدينتك لعرض مواقيت الصلاة", "Choose your city to see the prayer times"), &font(TEXT, 14.0, 400))?;
            (p.w, p.h) = (words.w + 27.0 + 38.0, 38.0);
            let (sign, x) = if self.english { (19.0, 46.0) } else { (p.w - 36.0, 19.0) };
            to.sign(MOSQUE, 24.0, [sign, 10.5, 17.0], Some((ink.fade(0.85), 1.6)), None);
            to.words(words, x, 9.2, ink);
            p.glass.push(self.glass("prayers", [0.0, 0.0, p.w, 38.0], 99.0));
            let spots = vec![(Spot::City, [0.0, 0.0, p.w, 38.0])];
            p.layers.push(to);
            return Ok(Face { picture: p, spots });
        };
        let hour = if self.desk.hour24 { "HHmm" } else { "hhmm" };
        let clock = |at| say(self.english, Kind::Common, hour, Some(&reckoning.place.tz), at);
        let name = |i, at| reckoning.name(i, at, self.english);
        if self.desk.prayer_view == "next" {
            let row = [self.words(name(today.next, today.at), &font(TEXT, 14.0, 600))?, self.words(&clock(today.at), &font(TEXT, 14.0, 400))?, self.words(&self.left(today.at), &font(TEXT, 13.0, 400))?];
            // The sign, the name, the time, a thin line, and how long it is.
            p.w = 38.0 + 17.0 + row.iter().map(|w| w.w).sum::<f32>() + 1.0 + 40.0;
            p.h = 38.0;
            let mut x = 19.0;
            let mut place = |w: f32| {
                let l = if self.english { x } else { p.w - x - w };
                x += w + 10.0;
                l
            };
            to.sign(MOSQUE, 24.0, [place(17.0), 10.5, 17.0], Some((ink.fade(0.85), 1.6)), None);
            for (i, w) in row.into_iter().enumerate() {
                if i == 2 {
                    let l = place(1.0);
                    to.area([l, 11.0, l + 1.0, 27.0], 0.0, ink.fade(0.35));
                }
                let (l, y) = (place(w.w), 19.0 - w.h / 2.0);
                to.words(w, l, y, ink.fade(if i == 2 { 0.75 } else { 1.0 }));
            }
            p.glass.push(self.glass("prayers", [0.0, 0.0, p.w, 38.0], 99.0));
            p.layers.push(to);
            return Ok(Face { picture: p, spots: Vec::new() });
        }
        let tall = self.desk.prayer_view == "tall";
        let mut cells = Vec::new();
        for (i, of_day) in today.times.iter().enumerate() {
            // After isha the next prayer is tomorrow's fajr.
            let next = i == today.next;
            let at = if next { today.at } else { *of_day };
            let much = if next || at >= self.now { 1.0 } else { 0.5 };
            let left = next.then(|| self.words(&self.left(at), &font(TEXT, 10.5, 400))).transpose()?;
            cells.push((self.words(name(i, at), &font(TEXT, 12.0, 500))?, self.words(&clock(at), &font(TEXT, 16.0, 500))?, left, much, next));
        }
        let mut back = Layer::default();
        let lit = |back: &mut Layer, at: [f32; 4]| {
            back.area(at, 15.0, WHITE.fade(0.14));
            back.frame(at, 15.0, 1.0, WHITE.fade(0.22));
        };
        let words = |to: &mut Layer, w: Words, x: f32, y: f32, much: f32| to.words(w, x, y, ink.fade(much));
        if tall {
            let w = cells.iter().map(|c| c.0.w + c.1.w + 54.0 + c.2.as_ref().map_or(0.0, |l| l.w + 22.0)).fold(210.0, f32::max);
            p.w = w + 12.0;
            let mut y = 6.0;
            for (name, time, left, much, next) in cells {
                let h = 40.4;
                if next {
                    lit(&mut back, [6.0, y, 6.0 + w, y + h]);
                }
                let mirror = |x: f32, wide: f32| if self.english { 6.0 + x } else { 6.0 + w - x - wide };
                let (l, ny, ty) = (mirror(16.0, name.w), y + (h - name.h) / 2.0, y + (h - time.h) / 2.0);
                let t = if left.is_some() { mirror(38.0 + name.w, time.w) } else { mirror(w - 16.0 - time.w, time.w) };
                words(&mut to, name, l, ny, much * if next { 1.0 } else { 0.75 });
                words(&mut to, time, t, ty, much);
                if let Some(left) = left {
                    let (l, ly) = (mirror(w - 16.0 - left.w, left.w), y + (h - left.h) / 2.0);
                    words(&mut to, left, l, ly, 0.85);
                }
                y += h + 2.0;
            }
            p.h = y + 4.0;
        } else {
            let widths: Vec<f32> = cells.iter().map(|c| (c.0.w.max(c.1.w).max(c.2.as_ref().map_or(0.0, |l| l.w)) + 20.0).max(80.0)).collect();
            p.w = widths.iter().sum::<f32>() + 10.0 + 12.0;
            // The next one has a line more, and all are as high.
            let h = 14.0 + 16.8 + 2.0 + 22.4 + 2.0 + 14.7;
            p.h = h + 12.0;
            let mut x = 6.0;
            for ((name, time, left, much, next), w) in cells.into_iter().zip(widths) {
                let l = if self.english { x } else { p.w - x - w };
                x += w + 2.0;
                if next {
                    lit(&mut back, [l, 6.0, l + w, 6.0 + h]);
                }
                let middle = l + w / 2.0;
                let (a, b) = (middle - name.w / 2.0, middle - time.w / 2.0);
                words(&mut to, name, a, 13.0, much * if next { 1.0 } else { 0.75 });
                words(&mut to, time, b, 31.8, much);
                if let Some(left) = left {
                    let c = middle - left.w / 2.0;
                    words(&mut to, left, c, 56.2, 0.85);
                }
            }
        }
        p.glass.push(self.glass("prayers", [0.0, 0.0, p.w, p.h], 20.0));
        p.layers.push(back);
        p.layers.push(to);
        Ok(Face { picture: p, spots: Vec::new() })
    }

    // ================= the adhkar, and what is good about the day =================
    /// The evening from asr, or 3 pm without a place, until fajr.
    pub fn evening(&self) -> bool {
        match self.prayers {
            Some((_, today)) => self.now >= today.times[3] || self.now < today.times[0],
            None => {
                let hour = calendar::day(None, Kind::Common, self.now).hour;
                !(4..15).contains(&hour)
            }
        }
    }

    fn reminders(&self) -> Result<Option<Face>> {
        let kind = if self.evening() { "evening" } else { "morning" };
        let day = calendar::day(None, Kind::Common, self.now);
        let said = &self.kept["adhkar"];
        let done = said["day"] == format!("{}-{:02}-{:02}", day.year, day.month, day.day).as_str() && said[format!("{kind}Done")] == true;
        let due = self.desk.adhkar && (self.hand.reciting || !done);
        let virtue = if self.desk.virtue { virtue(self.now, self.english) } else { String::new() };
        if !due && virtue.is_empty() {
            return Ok(None);
        }
        let (ink, soft) = (self.ink(), self.soft());
        let mut p = Picture { h: 36.0, ..Default::default() };
        let mut to = Layer::new(&ON_GLASS);
        let mut plain = Layer::default();
        let mut spots = Vec::new();
        let f = font(TEXT, 12.5, 400);
        let virtue = Some(virtue).filter(|v| !v.is_empty()).map(|v| self.words(&v, &f)).transpose()?;
        let long = virtue.as_ref().map_or(0.0, |v| v.w + 20.0 + 30.0);
        let name = self.words(text(self.english, if kind == "evening" { "أذكار المساء" } else { "أذكار الصباح" }, if kind == "evening" { "Evening adhkar" } else { "Morning adhkar" }), &f)?;
        let closed = name.w + 23.0 + 30.0;
        let more = 184.0 * self.hand.open;
        // What is said now comes first: at the side where reading begins.
        let gap = if due && virtue.is_some() { 8.0 } else { 0.0 };
        let pill = if self.english { 0.0 } else { long + gap };
        if let Some(v) = virtue {
            let l = if self.english && due { closed + more + gap } else { 0.0 };
            p.glass.push(self.glass("reminders", [l, 0.0, l + long, 36.0], 99.0));
            let (sign, x) = if self.english { (l + 15.0, l + 35.0) } else { (l + long - 27.0, l + 15.0) };
            to.sign(STAR, 24.0, [sign, 12.0, 12.0], None, Some(ink));
            let y = 18.0 - v.h / 2.0;
            to.words(v, x, y, ink);
            spots.push((Spot::Virtue, [l, 0.0, l + long, 36.0]));
        }
        p.w = long + if due { closed + gap } else { 0.0 };
        if due {
            p.w += more;
            let mut glass = self.glass("reminders", [pill, 0.0, pill + closed + more, 36.0], 99.0);
            if self.hand.near && glass.edge.1 > 0.0 {
                glass.edge = soft;
            }
            p.glass.push(glass);
            let (sign, x) = if self.english { (pill + 15.0, pill + 38.0) } else { (pill + closed - 30.0, pill + 15.0) };
            to.sign(if kind == "evening" { MOON } else { SUN }, 24.0, [sign, 10.5, 15.0], Some((ink, 1.7)), None);
            let y = 18.0 - name.h / 2.0;
            to.words(name, x, y, ink);
            spots.push((Spot::Adhkar, [pill, 0.0, pill + closed, 36.0]));
            if self.hand.open > 0.6 {
                let much = (self.hand.open - 0.6) / 0.4;
                let l = pill + closed - 1.0;
                let over = self.hand.over == Some(Spot::Listen);
                plain.dot(l + 14.0, 18.0, 14.0, if over { soft.mix(0.82, WHITE) } else { soft }.fade(much));
                let dark = Color(0x1B_0F0A, much);
                if self.hand.reciting {
                    plain.sign(PAUSE, 24.0, [l + 6.5, 10.5, 15.0], Some((dark, 2.6)), None);
                } else {
                    plain.sign(PLAY, 24.0, [l + 7.5, 10.5, 15.0], Some((dark, 1.7)), Some(dark));
                }
                spots.push((Spot::Listen, [l, 4.0, l + 28.0, 32.0]));
                self.volume(&mut plain, &mut spots, [l + 32.0, 18.0], 28.0, 16.0, l + 146.0, much);
            }
        }
        p.layers.push(to);
        p.layers.push(plain);
        Ok(Some(Face { picture: p, spots }))
    }

    /// The sound's button from `x`, and its bar up to `end`.
    #[allow(clippy::too_many_arguments)]
    fn volume(&self, to: &mut Layer, spots: &mut Vec<(Spot, [f32; 4])>, [x, y]: [f32; 2], size: f32, sign: f32, end: f32, much: f32) {
        let ink = self.ink();
        let v = self.hand.volume.min(100);
        let line = ink.fade(if self.hand.over == Some(Spot::Mute) { 1.0 } else { 0.75 } * much);
        let at = [x + (size - sign) / 2.0, y - sign / 2.0, sign];
        to.sign(SPEAKER, 24.0, at, Some((line, 1.7)), Some(line.fade(0.12)));
        to.sign(WAVES[if v == 0 { 0 } else if v < 50 { 1 } else { 2 }], 24.0, at, Some((line, 1.7)), None);
        spots.push((Spot::Mute, [x, y - size / 2.0, x + size, y + size / 2.0]));
        let (from, now) = (x + size + 2.0, x + size + 2.0 + (end - x - size - 2.0) * v as f32 / 100.0);
        if end <= from {
            return;
        }
        to.area([from, y - 1.5, end, y + 1.5], 2.0, WHITE.fade(0.22 * much));
        to.area([from, y - 1.5, now, y + 1.5], 2.0, self.soft().fade(much));
        to.dot(now.clamp(from + 6.0, end - 6.0), y, 6.0, WHITE.fade(much));
        if let Ok(number) = self.words(&v.to_string(), &font(TEXT, 11.0, 400)) {
            let (l, t) = (end + 6.0 + (24.0 - number.w) / 2.0, y - number.h / 2.0);
            to.words(number, l, t, ink.fade(0.7 * much));
        }
        spots.push((Spot::Volume, [from - 4.0, y - 14.0, end + 30.0, y + 14.0]));
    }

    // ================= the verse and the hadith =================
    /// How wide a card of that width is on this screen.
    fn wide(&self, most: f32, scale: f32) -> f32 {
        most.min((self.room - 48.0) / scale)
    }

    fn verse(&self, v: &Verse) -> Result<Face> {
        let (ink, soft, desk) = (self.ink(), self.soft(), self.desk);
        let w = self.wide(920.0, self.item("verse").scale as f32 / 100.0);
        let mut p = Picture { w, ..Default::default() };
        let mut to = Layer::new(&ON_GLASS);
        let mut y = 27.0;
        if desk.verse_info {
            let name = if self.english { format!("{} · {}", v.names[1], v.names[2]) } else { format!("سورة {}", v.names[0]) };
            let place = match (self.english, v.medinan) {
                (true, true) => format!("Verse {} of {} · Medinan", v.ayah, v.of),
                (true, false) => format!("Verse {} of {} · Meccan", v.ayah, v.of),
                (false, true) => format!("الآية {} من {} · مدنية", v.ayah, v.of),
                (false, false) => format!("الآية {} من {} · مكية", v.ayah, v.of),
            };
            let (name, place) = (self.words(&name, &font(TEXT, 13.5, 600).space(0.3))?, self.words(&place, &font(TEXT, 12.5, 400))?);
            let all = name.w + 10.0 + 13.0 + place.w;
            let (l, high) = ((w - all) / 2.0, name.h);
            let mirror = |x: f32, wide: f32| if self.english { l + x } else { l + all - x - wide };
            let (nx, dot, px) = (mirror(0.0, name.w), mirror(name.w + 10.0, 3.0), mirror(name.w + 23.0, place.w));
            let py = y + (high - place.h) / 2.0;
            to.words(name, nx, y, soft);
            to.dot(dot + 1.5, y + high / 2.0, 1.5, ink.fade(0.7));
            to.words(place, px, py, ink.fade(0.7));
            y += high + 12.0;
            let (middle, faint) = (w / 2.0, soft.fade(0.5));
            to.area([middle - 110.0, y + 6.5, middle - 19.0, y + 7.5], 0.0, Ink::Along(vec![(0.0, faint.fade(0.0)), (1.0, faint)]));
            to.area([middle + 19.0, y + 6.5, middle + 110.0, y + 7.5], 0.0, Ink::Along(vec![(0.0, faint), (1.0, faint.fade(0.0))]));
            to.sign(ROSE, 24.0, [middle - 7.0, y, 14.0], Some((faint, 1.2)), None);
            y += 14.0;
        }
        y += 16.0;
        let (family, by, line) = match desk.verse_font.as_str() {
            "scheherazade" => (HADITH, 1.12, 2.05),
            "naskh" => (NASKH, 0.84, 2.4),
            _ => (QURAN, 1.0, 2.15),
        };
        let long = v.text.encode_utf16().count();
        let size = by * if long > 420 { 25.6 } else if long > 200 { 32.0 } else { 40.0 };
        let number = format!("\u{a0}﴿{}﴾", arabic(&v.ayah.to_string()));
        let verse = words(&format!("{}{number}", v.text), &font(family, size, 400).line(line), self.taste, Some(w - 90.0))?.part(long, number.encode_utf16().count(), soft.fade(0.85));
        let mut quran = Layer::new(&QUIET);
        let (x, high) = ((w - verse.w) / 2.0, verse.h);
        quran.words(verse, x, y, ink);
        y += high + 6.0;
        if desk.translation && !v.english.is_empty() {
            let t = words(&v.english, &font(TEXT, 15.5, 400).line(1.75), self.taste, Some((w - 90.0).min(720.0)))?;
            let (x, high) = ((w - t.w) / 2.0, t.h);
            to.words(t, x, y, ink.fade(0.75));
            y += high + 4.0;
        }
        let liked = self.kept["favorites"].as_array().is_some_and(|l| l.iter().any(|i| *i == v.index));
        let buttons = [(Spot::Copy, COPY), (Spot::Like, HEART), (Spot::Tafsir, BOOK), (Spot::Read, SHEET), (Spot::Shuffle, SHUFFLE), (Spot::Open, OUT)];
        let mut spots = Vec::new();
        let mut actions = Layer::default();
        y = self.actions(&mut actions, &mut spots, w, y, true, &buttons, liked, (v.index == 0, v.index + 1 == crate::texts::VERSES))?;
        if desk.verse_mode == "khatma" {
            let read = self.kept["khatma"].as_f64().unwrap_or(0.0) / crate::texts::VERSES as f64;
            let shown = (read * 1000.0).floor() / 10.0;
            let t = self.words(&if self.english { format!("Khatma {shown}%") } else { format!("الختمة {shown}٪") }, &font(TEXT, 11.0, 400))?;
            y += 10.0;
            let (from, to_x, x) = if self.english { (45.0, w - 55.0 - t.w, w - 45.0 - t.w) } else { (55.0 + t.w, w - 45.0, 45.0) };
            let middle = y + t.h / 2.0;
            to.area([from, middle - 1.0, to_x, middle + 1.0], 1.0, WHITE.fade(0.14 * 0.8));
            let part = (to_x - from) * read as f32;
            let at = if self.english { [from, middle - 1.0, from + part, middle + 1.0] } else { [to_x - part, middle - 1.0, to_x, middle + 1.0] };
            to.area(at, 1.0, soft.fade(0.8));
            let high = t.h;
            to.words(t, x, y, ink.fade(0.8));
            y += high;
        }
        self.card("verse", p.w, y, &mut p);
        p.layers.extend([to, quran, actions]);
        Ok(Face { picture: p, spots })
    }

    fn hadith(&self, x: &Hadith) -> Result<Face> {
        let (ink, soft) = (self.ink(), self.soft());
        let w = self.wide(760.0, self.item("hadith").scale as f32 / 100.0);
        let mut p = Picture { w, ..Default::default() };
        let (mut to, mut own) = (Layer::new(&ON_GLASS), Layer::new(&QUIET));
        let mut y = 31.0;
        let long = x.text.encode_utf16().count();
        let size = if long > 330 { 20.5 } else if long > 200 { 23.0 } else { 27.0 };
        let t = words(&x.text, &font(HADITH, size, 400).line(1.95), self.taste, Some(w - 90.0))?;
        let (l, high) = ((w - t.w) / 2.0, t.h);
        own.words(t, l, y, ink);
        y += high + 8.0;
        if self.desk.translation && !x.english.is_empty() {
            let t = words(&x.english, &font(TEXT, 15.5, 400).line(1.75), self.taste, Some((w - 90.0).min(720.0)))?;
            let (l, high) = ((w - t.w) / 2.0, t.h);
            to.words(t, l, y, ink.fade(0.75));
            y += high + 4.0;
        }
        let from = if self.english && !x.english_from.is_empty() { &x.english_from } else { &x.from };
        let t = self.words(from, &font(TEXT, 13.5, 600))?;
        let (l, high) = ((w - t.w) / 2.0, t.h);
        to.words(t, l, y, soft);
        y += high;
        let liked = self.kept["hadiths"].as_array().is_some_and(|l| l.iter().any(|i| *i == x.id));
        let buttons = [(Spot::Copy, COPY), (Spot::Like, HEART), (Spot::Tafsir, BOOK), (Spot::Shuffle, SHUFFLE), (Spot::Open, OUT)];
        let (mut spots, mut actions) = (Vec::new(), Layer::default());
        y = self.actions(&mut actions, &mut spots, w, y, false, &buttons, liked, (false, false))?;
        self.card("hadith", p.w, y, &mut p);
        p.layers.extend([to, own, actions]);
        Ok(Face { picture: p, spots })
    }

    /// The glass of a card that ends below `y`.
    fn card(&self, name: &str, w: f32, y: f32, p: &mut Picture) {
        p.h = y + if self.desk.verse_buttons == "none" { 31.0 } else { 17.0 };
        p.glass.push(self.glass(name, [0.0, 0.0, w, p.h], 32.0));
        // A thin light on its upper edge.
        if p.glass[0].edge.1 > 0.0 {
            let mut light = Layer::default();
            light.area([32.0, 1.0, w - 32.0, 2.0], 0.0, WHITE.fade(0.08));
            p.layers.push(light);
        }
    }

    /// The row of buttons below `y`; says where it ends.
    #[allow(clippy::too_many_arguments)]
    fn actions(&self, to: &mut Layer, spots: &mut Vec<(Spot, [f32; 4])>, w: f32, y: f32, sound: bool, list: &[(Spot, &'static str)], liked: bool, end: (bool, bool)) -> Result<f32> {
        if self.desk.verse_buttons == "none" {
            return Ok(y);
        }
        let hand = self.hand;
        let much = if hand.near || hand.playing || self.desk.verse_buttons == "always" { 1.0 } else { 0.4 };
        let ink = self.ink();
        let high = if sound { 52.0 } else { 40.0 };
        let middle = y + 18.0 + high / 2.0;
        // Everything is laid out from the side where reading begins.
        let mirror = |x: f32, wide: f32| if self.english { x } else { w - x - wide };
        let mut put = |to: &mut Layer, spot: Spot, sign: &'static str, x: f32, turn: f32, off: bool| {
            let l = mirror(x, 40.0);
            let over = hand.over == Some(spot) && !off;
            if over {
                to.dot(l + 20.0, middle, 20.0, WHITE.fade(0.1 * much));
            }
            let on = spot == Spot::Like && liked;
            let color = if on { Color(0xFB_7185, 1.0) } else { ink.fade(if over { 1.0 } else { 0.75 }) }.fade(much * if off { 0.25 } else { 1.0 });
            to.turned(sign, 24.0, [l + 10.5, middle - 9.5, 19.0], turn, Some((color, 1.7)), on.then_some(color));
            if !off {
                spots.push((spot, [l, middle - 20.0, l + 40.0, middle + 20.0]));
            }
        };
        let turn = if self.english { 180.0 } else { 0.0 };
        put(to, Spot::Prev, ARROW, 45.0, turn, end.0);
        put(to, Spot::Next, ARROW, w - 85.0, 180.0 - turn, end.1);
        // The bar of the volume opens under the pointer.
        let open = sound && matches!(hand.over, Some(Spot::Mute | Spot::Volume));
        let bar = if open { 176.0 } else { 40.0 };
        let all = if sound { 72.0 + 4.0 + bar + 4.0 } else { 0.0 } + list.len() as f32 * 44.0 - 4.0;
        let mut x = (w - all) / 2.0;
        if sound {
            x += 72.0 + 4.0 + bar + 4.0;
        }
        for (spot, sign) in list {
            put(to, *spot, sign, x, 0.0, false);
            x += 44.0;
        }
        if sound {
            let x = (w - all) / 2.0;
            let l = mirror(x + 10.0, 52.0);
            let over = hand.over == Some(Spot::Play);
            to.dot(l + 26.0, middle, 26.0, WHITE.fade(if over { 0.18 } else { 0.1 } * much));
            to.frame([l, middle - 26.0, l + 52.0, middle + 26.0], 26.0, 1.0, WHITE.fade(0.32 * much));
            let color = ink.fade(much);
            if hand.playing {
                to.sign(PAUSE, 24.0, [l + 16.0, middle - 10.0, 20.0], Some((color, 2.6)), None);
            } else {
                to.sign(PLAY, 24.0, [l + 17.0, middle - 10.0, 20.0], Some((color, 1.7)), Some(color));
            }
            spots.push((Spot::Play, [l, middle - 26.0, l + 52.0, middle + 26.0]));
            // From its left to its right in every language.
            let l = mirror(x + 76.0, bar);
            if open {
                to.area([l, middle - 20.0, l + bar, middle + 20.0], 20.0, WHITE.fade(0.08));
            }
            self.volume(to, spots, [l, middle], 40.0, 19.0, if open { l + 136.0 } else { 0.0 }, much);
        }
        Ok(y + 18.0 + high)
    }
}

/// A line that goes out from the middle, at a share of the whole round.
fn spoke(to: &mut Layer, c: f32, share: f32, from: f32, long: f32, wide: f32, color: Color) {
    let (sin, cos) = (share * std::f32::consts::TAU).sin_cos();
    to.line((c + from * sin, c - from * cos), (c + long * sin, c - long * cos), wide, color);
}

/// A part of a circle, from its top.
fn arc(to: &mut Layer, c: f32, r: f32, share: f32, wide: f32, color: Color) {
    to.push(move |d, _| unsafe {
        let shape = d.GetFactory()?.CreatePathGeometry()?;
        let line = shape.Open()?;
        let (sin, cos) = (share * std::f32::consts::TAU).sin_cos();
        line.BeginFigure(Vector2 { X: c, Y: c - r }, D2D1_FIGURE_BEGIN_HOLLOW);
        line.AddArc(&D2D1_ARC_SEGMENT { point: Vector2 { X: c + r * sin, Y: c - r * cos }, size: D2D_SIZE_F { width: r, height: r }, rotationAngle: 0.0, sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE, arcSize: if share > 0.5 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL } });
        line.EndFigure(D2D1_FIGURE_END_OPEN);
        line.Close()?;
        let brush = d.CreateSolidColorBrush(&crate::plate::tint(color.0, color.1), None)?;
        d.DrawGeometry(&shape, &brush, wide, &round_ends(d)?);
        Ok(())
    });
}

/// What is good to do on this day, by the calendar of Umm al-Qura.
pub fn virtue(now: Moment, english: bool) -> String {
    let (h, next) = (calendar::day(None, Kind::Hijri, now), calendar::day(None, Kind::Hijri, now + 864e5));
    let week = calendar::day(None, Kind::Common, now).weekday;
    let eid = |m, d| m == 10 && d == 1 || m == 12 && d == 10;
    let t = |ar: &'static str, en: &'static str| text(english, ar, en).to_owned();
    match (h.month, h.day) {
        (10, 1) => t("عيد الفطر مبارك، تقبّل الله منا ومنكم", "Eid al-Fitr Mubarak"),
        (12, 10) => t("عيد الأضحى مبارك، تقبّل الله منا ومنكم", "Eid al-Adha Mubarak"),
        (12, 11..=13) => t("أيام التشريق: أيام أكل وشرب وذكر لله", "The days of Tashreeq: days of eating, drinking and remembering Allah"),
        (12, 9) => t("يوم عرفة: يُستحب صيامه لغير الحاج", "The day of Arafah: fasting it is recommended for those not on Hajj"),
        (12, 8) => t("غدًا يوم عرفة، يُستحب صيامه لغير الحاج", "Tomorrow is the day of Arafah: fasting it is recommended for those not on Hajj"),
        (12, 1..=7) => t("العشر الأوائل من ذي الحجة: أفضل أيام الدنيا", "The first ten days of Dhul-Hijjah: the best days of the world"),
        (9, 21..) => t("العشر الأواخر من رمضان: تحرَّوا ليلة القدر", "The last ten nights of Ramadan: seek Laylat al-Qadr"),
        (9, d) => if english { format!("Ramadan Mubarak, day {d} of Ramadan") } else { format!("رمضان مبارك، اليوم {d} من رمضان") },
        (8, 29..) => t("رمضان على الأبواب، اللهم بلّغنا رمضان", "Ramadan is near"),
        (1, 10) => t("يوم عاشوراء: يُستحب صيامه", "Ashura: fasting it is recommended"),
        (1, 9) => t("تاسوعاء: يُستحب صيامه مع عاشوراء", "Tasu'a: fasting it with Ashura is recommended"),
        (1, 1) => if english { format!("The Hijri year {} begins", h.year) } else { format!("بداية العام الهجري {}", h.year) },
        (10, 2..) => t("يُستحب صيام ستة أيام من شوال", "Fasting six days of Shawwal is recommended"),
        (_, 13..=15) => t("من الأيام البيض: يُستحب صيامها", "One of the white days: fasting them is recommended"),
        (_, 12) => t("غدًا أول الأيام البيض", "The white days begin tomorrow"),
        _ => match week {
            5 => t("يوم الجمعة: سورة الكهف، والإكثار من الصلاة على النبي ﷺ", "Friday: Surat al-Kahf, and many prayers upon the Prophet ﷺ"),
            1 => t("يُسنّ صيام يوم الاثنين", "Fasting on Monday is a Sunnah"),
            4 => t("يُسنّ صيام يوم الخميس", "Fasting on Thursday is a Sunnah"),
            0 if !eid(next.month, next.day) => t("غدًا الاثنين، يُسنّ صيامه", "Tomorrow is Monday: fasting it is a Sunnah"),
            3 if !eid(next.month, next.day) => t("غدًا الخميس، يُسنّ صيامه", "Tomorrow is Thursday: fasting it is a Sunnah"),
            _ => String::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    use crate::texts::from_folder;

    #[test]
    fn days_have_their_virtue() {
        // 24 December 2026 is the 15th of Rajab, a white day.
        let day = 1798113600000.0;
        assert_eq!(virtue(day, false), "من الأيام البيض: يُستحب صيامها");
        assert!((0..355).any(|n| virtue(day + n as f64 * 864e5, true) == "Eid al-Fitr Mubarak"));
        assert!((0..355).any(|n| virtue(day + n as f64 * 864e5, true).starts_with("Friday")));
    }

    /// Every look, on a dark ground. GB_OUT is where the pictures go.
    #[test]
    fn every_look_can_be_drawn() {
        let taste = Taste::default();
        let kept = serde_json::json!({});
        for english in [false, true] {
            let base = Settings::defaults().desk;
            let place = serde_json::json!({ "ar": "مكة", "en": "Makkah", "lat": 21.4225, "lng": 39.8262, "tz": "Asia/Riyadh", "method": "makkah" });
            let mut looks = Vec::new();
            for style in ["minimal", "glow", "ring", "card", "line", "analog", "flip", "stack", "neon", "dots", "arabic"] {
                let mut d = Desk { clock_style: style.into(), ..base.clone() };
                if matches!(style, "ring" | "card" | "analog" | "flip") {
                    (d.clock.fill, d.clock.blur) = (35, 20);
                }
                looks.push(("clock", style, d));
            }
            for style in ["plain", "pill", "stack", "hero", "tile"] {
                looks.push(("date", style, Desk { date_style: style.into(), ..base.clone() }));
            }
            for view in ["next", "all", "tall"] {
                looks.push(("prayers", view, Desk { prayer_view: view.into(), ..base.clone() }));
            }
            looks.push(("reminders", "closed", base.clone()));
            looks.push(("reminders", "open", base.clone()));
            looks.push(("verse", "soft", Desk { translation: english, ..base.clone() }));
            looks.push(("verse", "khatma", Desk { verse_mode: "khatma".into(), verse_buttons: "always".into(), ..base.clone() }));
            looks.push(("hadith", "soft", base.clone()));
            let verse = crate::texts::verse(&from_folder, 1524, true).unwrap();
            let hadith = crate::texts::hadith(&from_folder, 0, 3, true).unwrap();
            for (item, style, desk) in looks {
                let desk = Desk { place: place.clone(), prayer_source: "own".into(), ..desk };
                let r = Reckoning::new(&desk).unwrap();
                let now = 1798135440000.0;
                let today = r.today(&kept, now);
                let prayers = (r, today);
                let hand = if style == "open" { Hand { open: 1.0, near: true, volume: 80, ..Default::default() } } else if style == "khatma" { Hand { near: true, over: Some(Spot::Mute), volume: 40, playing: true, ..Default::default() } } else { Hand { volume: 80, ..Default::default() } };
                let scene = Scene { desk: &desk, english, taste: &taste, now, prayers: Some(&prayers), kept: &kept, verse: Some(&verse), hadith: Some(&hadith), hand: &hand, room: 1920.0 };
                let face = scene.draw(item).unwrap().unwrap();
                assert!(face.picture.w > 20.0 && face.picture.h > 15.0, "{item} {style}");
                assert!(face.spots.iter().all(|(_, [l, t, r, b])| *l >= -1.0 && *t >= -1.0 && r <= &(face.picture.w + 1.0) && b <= &(face.picture.h + 1.0)), "{item} {style} {:?}", face.spots);
                let mut plate = face.picture.draw(1.0, &|_, _, _| [120.0, 90.0, 60.0], &|_, _| 1.0).unwrap();
                assert!(plate.pixels().iter().any(|p| p[3] > 100), "{item} {style}");
                if let Ok(to) = std::env::var("GB_OUT") {
                    let name = format!("face-{item}-{style}-{}", if english { "en" } else { "ar" });
                    std::fs::write(format!("{to}/{name}.bin"), plate.bytes()).unwrap();
                    println!("face {name} {} {}", plate.width, plate.height);
                }
            }
        }
    }
}
