//! Boxes in rows and columns that find their own places, as those of a page
//! do, and say what is under the pointer. A window draws them anew when
//! something is different, and at no other time.
use crate::ink::{font, words, Color, Ink, Layer, Taste, Words};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Where {
    Start,
    Middle,
    End,
    /// The first at the start, the last at the end.
    Apart,
    /// Each as large as there is room.
    Whole,
}

/// Draws itself in its place, so solid.
pub type Own = Rc<dyn Fn(&mut Layer, [f32; 4], f32)>;

#[derive(Clone)]
enum What {
    Nothing,
    Text { text: String, size: f32, weight: u32, name: &'static str, line: f32, ink: Ink, struck: bool, rows: bool },
    Sign { name: &'static str, size: f32, wide: f32, color: Color },
    Own(Own),
}

/// `A` is what happens when it is pressed.
#[derive(Clone)]
pub struct Node<A> {
    what: What,
    kids: Vec<Node<A>>,
    row: bool,
    /// Always from the left, or always from the right.
    ltr: Option<bool>,
    gap: f32,
    /// Left, top, right, bottom.
    pad: [f32; 4],
    grow: f32,
    w: Option<f32>,
    h: Option<f32>,
    main: Where,
    cross: Where,
    fill: Option<Ink>,
    near: Option<Ink>,
    round: f32,
    edge: Option<Color>,
    faint: f32,
    cut: bool,
    push: bool,
    only_near: bool,
    act: Option<A>,
    tip: Option<String>,
    roll: Option<f32>,
    stacked: bool,
}

fn node<A>(what: What) -> Node<A> {
    Node { what, kids: Vec::new(), row: false, ltr: None, gap: 0.0, pad: [0.0; 4], grow: 0.0, w: None, h: None, main: Where::Start, cross: Where::Whole, fill: None, near: None, round: 0.0, edge: None, faint: 1.0, cut: false, push: false, only_near: false, act: None, tip: None, roll: None, stacked: false }
}

pub fn col<A>(gap: f32, kids: Vec<Node<A>>) -> Node<A> {
    Node { gap, kids, ..node(What::Nothing) }
}

pub fn row<A>(gap: f32, kids: Vec<Node<A>>) -> Node<A> {
    Node { gap, kids, row: true, cross: Where::Middle, ..node(What::Nothing) }
}

/// In the middle of it, both ways.
pub fn mid<A>(gap: f32, kids: Vec<Node<A>>) -> Node<A> {
    Node { gap, kids, main: Where::Middle, cross: Where::Middle, ..node(What::Nothing) }
}

pub fn text<A>(text: impl Into<String>, size: f32, weight: u32, ink: impl Into<Ink>) -> Node<A> {
    node(What::Text { text: text.into(), size, weight, name: crate::ink::TEXT, line: 1.35, ink: ink.into(), struck: false, rows: false })
}

/// One of the drawings in ui/control/icons.js.
pub fn sign<A>(name: &'static str, size: f32, color: Color) -> Node<A> {
    Node { w: Some(size), h: Some(size), ..node(What::Sign { name, size, wide: 0.0, color }) }
}

pub fn own<A>(draw: impl Fn(&mut Layer, [f32; 4], f32) + 'static) -> Node<A> {
    node(What::Own(Rc::new(draw)))
}

impl<A: Clone + PartialEq> Node<A> {
    pub fn pad(mut self, x: f32, y: f32) -> Self {
        self.pad = [x, y, x, y];
        self
    }

    pub fn pads(mut self, pad: [f32; 4]) -> Self {
        self.pad = pad;
        self
    }

    pub fn grow(mut self) -> Self {
        self.grow = 1.0;
        self
    }

    pub fn wide(mut self, w: f32) -> Self {
        self.w = Some(w);
        self
    }

    pub fn high(mut self, h: f32) -> Self {
        self.h = Some(h);
        self
    }

    pub fn main(mut self, main: Where) -> Self {
        self.main = main;
        self
    }

    pub fn cross(mut self, cross: Where) -> Self {
        self.cross = cross;
        self
    }

    pub fn fill(mut self, ink: impl Into<Ink>) -> Self {
        self.fill = Some(ink.into());
        self
    }

    /// Under the pointer it is filled with this instead.
    pub fn near(mut self, ink: impl Into<Ink>) -> Self {
        self.near = Some(ink.into());
        self
    }

    pub fn round(mut self, round: f32) -> Self {
        self.round = round;
        self
    }

    pub fn edge(mut self, color: Color) -> Self {
        self.edge = Some(color);
        self
    }

    pub fn faint(mut self, by: f32) -> Self {
        self.faint = by;
        self
    }

    /// Words that end in three dots where there is no more room.
    pub fn cut(mut self) -> Self {
        self.cut = true;
        self
    }

    /// All the room that is left is before it.
    pub fn push(mut self) -> Self {
        self.push = true;
        self
    }

    /// There only while the pointer is on what it is in.
    pub fn only_near(mut self) -> Self {
        self.only_near = true;
        self
    }

    pub fn act(mut self, act: A) -> Self {
        self.act = Some(act);
        self
    }

    pub fn tip(mut self, tip: impl Into<String>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    pub fn ltr(mut self) -> Self {
        self.ltr = Some(true);
        self
    }

    /// A list that is rolled so far up.
    pub fn roll(mut self, by: f32) -> Self {
        self.roll = Some(by);
        self
    }

    /// What is in it lies one over the other, each as large as the box.
    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }

    pub fn font(mut self, new: &'static str, high: f32) -> Self {
        if let What::Text { name, line, .. } = &mut self.what {
            (*name, *line) = (new, high);
        }
        self
    }

    pub fn struck(mut self) -> Self {
        if let What::Text { struck, .. } = &mut self.what {
            *struck = true;
        }
        self
    }

    /// In as many lines as it needs, in the middle.
    pub fn rows(mut self) -> Self {
        if let What::Text { rows, .. } = &mut self.what {
            *rows = true;
        }
        self
    }

    pub fn thick(mut self, by: f32) -> Self {
        if let What::Sign { wide, .. } = &mut self.what {
            *wide = by;
        }
        self
    }
}

/// Something that can be pressed or has a name, and where.
pub struct Spot<A> {
    pub at: [f32; 4],
    pub act: Option<A>,
    pub tip: Option<String>,
}

pub struct Laid<A> {
    pub layer: Layer,
    pub spots: Vec<Spot<A>>,
    /// The list: its place, and how far it can be rolled.
    pub roll: Option<([f32; 4], f32)>,
    /// All places that look different under the pointer.
    pub warm: Vec<[f32; 4]>,
    taste: Taste,
    pointer: Option<(f32, f32)>,
}

pub fn within([l, t, r, b]: [f32; 4], (x, y): (f32, f32)) -> bool {
    x >= l && x < r && y >= t && y < b
}

impl<A> Laid<A> {
    pub fn at(&self, p: (f32, f32)) -> Option<&Spot<A>> {
        self.spots.iter().rev().find(|s| within(s.at, p))
    }

    /// Which of the warm places the pointer is on: is that new, it is drawn anew.
    pub fn warmth(&self, p: Option<(f32, f32)>) -> Vec<bool> {
        self.warm.iter().map(|w| p.is_some_and(|p| within(*w, p))).collect()
    }
}

/// Places it in this box and draws it.
pub fn lay<A: Clone + PartialEq>(root: &Node<A>, at: [f32; 4], rtl: bool, taste: &Taste, pointer: Option<(f32, f32)>) -> Laid<A> {
    let mut to = Laid { layer: Layer::new(&[]), spots: Vec::new(), roll: None, warm: Vec::new(), taste: taste.clone(), pointer };
    root.put(&mut to, at, rtl, 1.0, false, [-1e9, -1e9, 1e9, 1e9]);
    to
}

/// How wide and high it wants to be.
pub fn size<A: Clone + PartialEq>(node: &Node<A>, taste: &Taste) -> (f32, f32) {
    node.size(taste, None)
}

fn cross_box([a, b]: [f32; 2], long: f32, how: Where, rtl: bool) -> [f32; 2] {
    let room = b - a;
    let long = long.min(room.max(0.0));
    match how {
        Where::Whole | Where::Apart => [a, b],
        Where::Middle => [a + (room - long) / 2.0, a + (room + long) / 2.0],
        how if (how == Where::End) != rtl => [b - long, b],
        _ => [a, a + long],
    }
}

fn inside(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

impl<A: Clone + PartialEq> Node<A> {
    fn words(&self, taste: &Taste, width: Option<f32>) -> Option<Words> {
        let What::Text { text, size, weight, name, line, rows, .. } = &self.what else { return None };
        let space = if *name == crate::ink::DISPLAY { -0.03 * size } else { 0.0 };
        words(text, &font(name, *size, *weight).line(*line).space(space), taste, width.filter(|_| *rows)).ok()
    }

    /// Can it do with less than it wants?
    fn yields(&self) -> bool {
        self.w.is_none() && (self.cut || self.grow > 0.0 || self.kids.iter().any(|k| k.yields()))
    }

    fn size(&self, taste: &Taste, width: Option<f32>) -> (f32, f32) {
        let (mut w, mut h) = (0f32, 0f32);
        match &self.what {
            What::Text { .. } => {
                if let Some(words) = self.words(taste, width) {
                    (w, h) = (words.w, words.h);
                }
            }
            _ => {
                let gaps = self.gap * self.kids.len().saturating_sub(1) as f32;
                let inner = self.w.or(width).map(|w| w - self.pad[0] - self.pad[2]);
                for kid in &self.kids {
                    let (kw, kh) = kid.size(taste, inner.filter(|_| !self.row));
                    (w, h) = if self.row { (w + kw, h.max(kh)) } else { (w.max(kw), h + kh) };
                }
                if self.row { w += gaps } else { h += gaps }
            }
        }
        (self.w.unwrap_or(w + self.pad[0] + self.pad[2]), self.h.unwrap_or(h + self.pad[1] + self.pad[3]))
    }

    fn put(&self, to: &mut Laid<A>, at: [f32; 4], rtl: bool, faint: f32, near: bool, seen: [f32; 4]) {
        let visible = inside(at, seen);
        // What is rolled out of sight costs nothing.
        if visible[0] >= visible[2] || visible[1] >= visible[3] {
            return;
        }
        let over = to.pointer.is_some_and(|p| within(visible, p));
        if self.only_near && !near && !over {
            // The place is known, so that it comes with the pointer.
            return;
        }
        let faint = faint * self.faint;
        let rtl = self.ltr.map_or(rtl, |l| !l);
        if self.near.is_some() || self.kids.iter().any(|k| k.only_near) {
            to.warm.push(visible);
        }
        if let Some(ink) = self.near.as_ref().filter(|_| over).or(self.fill.as_ref()) {
            to.layer.area(at, self.round, ink.fade(faint));
        }
        if let Some(edge) = self.edge {
            to.layer.frame(at, self.round, 1.0, edge.fade(faint));
        }
        if self.act.is_some() || self.tip.is_some() {
            to.spots.push(Spot { at: visible, act: self.act.clone(), tip: self.tip.clone() });
        }
        let [l, t, r, b] = [at[0] + self.pad[0], at[1] + self.pad[1], at[2] - self.pad[2], at[3] - self.pad[3]];
        match &self.what {
            What::Nothing => {}
            What::Own(draw) => draw(&mut to.layer, at, faint),
            What::Sign { name, size, wide, color } => signs(&mut to.layer, name, [(l + r - size) / 2.0, (t + b - size) / 2.0, *size], *wide, color.fade(faint)),
            What::Text { ink, struck, size, .. } => {
                let Some(mut words) = self.words(&to.taste, Some(r - l)) else { return };
                if self.cut {
                    words = words.cut(r - l);
                }
                let y = (t + b - words.h) / 2.0;
                // In a box that is wider it stands where lines begin.
                let x = if rtl { r - words.w } else { l };
                if *struck {
                    let middle = y + words.base - size * 0.28;
                    let Ink::Plain(c) = ink else { return };
                    to.layer.line((x, middle), (x + words.w, middle), 1.2, c.fade(faint));
                }
                to.layer.words(words, x, y, ink.fade(faint));
            }
        }
        if self.kids.is_empty() {
            return;
        }
        if self.stacked {
            return self.kids.iter().for_each(|k| k.put(to, [l, t, r, b], rtl, faint, over, seen));
        }
        let sizes: Vec<(f32, f32)> = self.kids.iter().map(|k| k.size(&to.taste, Some(r - l).filter(|_| !self.row))).collect();
        let room = if self.row { r - l } else { b - t };
        let long = |i: usize| if self.row { sizes[i].0 } else { sizes[i].1 };
        let gaps = self.gap * (self.kids.len() - 1) as f32;
        let fixed: f32 = (0..self.kids.len()).filter(|i| self.kids[*i].grow == 0.0).map(long).sum();
        let grows: f32 = self.kids.iter().map(|k| k.grow).sum();
        let mut free = room - gaps - fixed;
        let mut longs: Vec<f32> = (0..self.kids.len()).map(long).collect();
        if self.roll.is_none() {
            if grows > 0.0 {
                for (i, kid) in self.kids.iter().enumerate().filter(|(_, k)| k.grow > 0.0) {
                    longs[i] = free.max(0.0) * kid.grow / grows;
                }
                free = free.min(0.0);
            }
            if free < 0.0 && self.row {
                // Those that can be cut give what is missing.
                let give: f32 = (0..self.kids.len()).filter(|i| self.kids[*i].yields() && self.kids[*i].grow == 0.0).map(|i| longs[i]).sum();
                if give > 0.0 {
                    let by = ((give + free) / give).max(0.0);
                    (0..self.kids.len()).filter(|i| self.kids[*i].yields() && self.kids[*i].grow == 0.0).for_each(|i| longs[i] *= by);
                }
                free = 0.0;
            }
        }
        let pushes = self.kids.iter().filter(|k| k.push).count();
        let (mut before, mut between) = (0.0, self.gap);
        let mut rolled = 0.0;
        if let Some(by) = self.roll {
            let most = (fixed + gaps - room).max(0.0);
            rolled = by.clamp(0.0, most);
            to.roll = Some((at, most));
            to.layer.clip(at);
        } else if pushes == 0 && free != 0.0 {
            match self.main {
                Where::Middle => before = free / 2.0,
                Where::End => before = free,
                Where::Apart if self.kids.len() > 1 => between += free / (self.kids.len() - 1) as f32,
                _ => {}
            }
        }
        let seen = if self.roll.is_some() { inside(seen, at) } else { seen };
        let mut along = before - rolled;
        for (i, kid) in self.kids.iter().enumerate() {
            if kid.push {
                along += free.max(0.0) / pushes as f32;
            }
            let long = longs[i];
            let place = if self.row {
                let how = if kid.h.is_some() && self.cross == Where::Whole { Where::Middle } else { self.cross };
                let [a, b] = cross_box([t, b], sizes[i].1, how, false);
                let x = if rtl { r - along - long } else { l + along };
                [x, a, x + long, b]
            } else {
                let how = if kid.w.is_some() && self.cross == Where::Whole { Where::Start } else { self.cross };
                let [a, b] = cross_box([l, r], sizes[i].0, how, rtl);
                [a, t + along, b, t + along + long]
            };
            kid.put(to, place, rtl, faint, over, seen);
            along += long + between;
        }
        if self.roll.is_some() {
            to.layer.unclip();
        }
    }
}

// ================= the drawings =================
/// A part of a drawing: its path, how it is filled, and how wide its line is.
struct Part {
    path: String,
    fill: Option<Option<u32>>,
    line: Option<u32>,
    wide: Option<f32>,
    alpha: f32,
    /// Which of its waves it is, from 1; 0 is always there.
    wave: u8,
}

fn drawings() -> &'static HashMap<&'static str, Vec<Part>> {
    static ALL: OnceLock<HashMap<&'static str, Vec<Part>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut rest = include_str!("../ui/control/icons.js");
        let mut all = HashMap::new();
        // name: '<…>',
        while let Some(at) = rest.find(": '<") {
            let name = rest[..at].rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or("");
            let from = &rest[at + 3..];
            let end = from.find('\'').unwrap_or(from.len());
            all.insert(name, parts(&from[..end]));
            rest = &from[end..];
        }
        all
    })
}

fn parts(text: &str) -> Vec<Part> {
    let value = |tag: &str, key: &str| {
        let at = tag.find(&format!(" {key}=\""))? + key.len() + 3;
        Some(tag[at..at + tag[at..].find('"')?].to_owned())
    };
    let mut out = Vec::new();
    let mut group = String::new();
    for tag in text.split('<').skip(1) {
        let kind = tag.split([' ', '/', '>']).next().unwrap_or("");
        if tag.starts_with("/g") {
            group.clear();
        }
        if kind == "g" {
            group = tag.to_owned();
        }
        let n = |key: &str| value(tag, key).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        let path = match kind {
            "path" => value(tag, "d").unwrap_or_default(),
            "circle" => {
                let (x, y, r) = (n("cx"), n("cy"), n("r"));
                format!("M{} {y}A{r} {r} 0 1 1 {} {y}A{r} {r} 0 1 1 {} {y}z", x - r, x + r, x - r)
            }
            "rect" => {
                let (x, y, w, h, r) = (n("x"), n("y"), n("width"), n("height"), n("rx"));
                format!("M{} {y}H{}A{r} {r} 0 0 1 {} {}V{}A{r} {r} 0 0 1 {} {}H{}A{r} {r} 0 0 1 {x} {}V{}A{r} {r} 0 0 1 {} {y}z", x + r, x + w - r, x + w, y + r, y + h - r, x + w - r, y + h, x + r, y + h - r, y + r, x + r)
            }
            _ => continue,
        };
        let either = |key: &str| value(tag, key).or_else(|| value(&group, key));
        let color = |v: String| (v != "currentColor").then(|| crate::paint::color(&full(&v)).unwrap_or(0) & 0xFF_FFFF);
        out.push(Part { path, fill: either("fill").map(color), line: either("stroke").and_then(color), wide: either("stroke-width").and_then(|v| v.parse().ok()), alpha: either("opacity").and_then(|v| v.parse().ok()).unwrap_or(1.0), wave: value(tag, "class").and_then(|v| v[1..].parse().ok()).unwrap_or(0) });
    }
    out
}

/// `#fff` is short for `#ffffff`.
fn full(color: &str) -> String {
    if color.len() == 4 { color.chars().flat_map(|c| std::iter::repeat_n(c, if c == '#' { 1 } else { 2 })).collect() } else { color.into() }
}

/// Draws one of them; of `wifi:2` all but two waves are faint. `wide` is that of its lines, or 0 for the usual.
pub fn signs(to: &mut Layer, name: &str, at: [f32; 3], wide: f32, color: Color) {
    let (name, waves) = name.split_once(':').map_or((name, 9), |(n, w)| (n, w.parse().unwrap_or(9)));
    for part in drawings().get(name).into_iter().flatten() {
        let of = |own: &Option<u32>| own.map_or(color, |c| Color(c, color.1)).fade(part.alpha * if part.wave > waves { 0.3 } else { 1.0 });
        let wide = if wide > 0.0 { wide } else { part.wide.unwrap_or(1.8) };
        to.sign(&part.path, 24.0, at, Some((of(&part.line), wide)), part.fill.as_ref().map(of));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(root: Node<u8>, at: [f32; 4], rtl: bool) -> Vec<(u8, [f32; 4])> {
        lay(&root, at, rtl, &Taste::default(), None).spots.into_iter().map(|s| (s.act.unwrap(), s.at)).collect()
    }

    fn block(id: u8, w: f32) -> Node<u8> {
        col(0.0, vec![]).wide(w).high(10.0).act(id)
    }

    #[test]
    fn rows_begin_where_the_language_does() {
        let line = || row(5.0, vec![block(1, 20.0), col(0.0, vec![]).grow().high(10.0).act(2), block(3, 30.0)]);
        assert_eq!(places(line(), [0.0, 0.0, 100.0, 20.0], false), [(1, [0.0, 5.0, 20.0, 15.0]), (2, [25.0, 5.0, 65.0, 15.0]), (3, [70.0, 5.0, 100.0, 15.0])]);
        assert_eq!(places(line(), [0.0, 0.0, 100.0, 20.0], true)[0], (1, [80.0, 5.0, 100.0, 15.0]));
        assert_eq!(places(line().ltr(), [0.0, 0.0, 100.0, 20.0], true)[0].1[0], 0.0);
        let pushed = row(0.0, vec![block(1, 20.0), block(2, 20.0).push()]);
        assert_eq!(places(pushed, [0.0, 0.0, 100.0, 10.0], false)[1].1[0], 80.0);
    }

    #[test]
    fn long_words_leave_room() {
        let long = row(5.0, vec![text::<u8>("A very long name of a song that nobody could ever fit in here", 13.0, 600, Color(0, 1.0)).cut().act(1), block(2, 20.0)]);
        let at = places(long, [0.0, 0.0, 120.0, 20.0], false);
        assert!((at[0].1[2] - 95.0).abs() < 0.1 && at[1].1 == [100.0, 5.0, 120.0, 15.0], "{at:?}");
    }

    #[test]
    fn a_list_rolls() {
        let list = |by| col(5.0, (0..10).map(|i| block(i, 50.0)).collect()).roll(by);
        let l = lay(&list(1000.0), [0.0, 0.0, 50.0, 40.0], false, &Taste::default(), None);
        // Ten of ten with nine gaps are 145 high.
        assert_eq!(l.roll.unwrap().1, 105.0);
        assert_eq!(l.spots.last().unwrap().at, [0.0, 30.0, 50.0, 40.0]);
        assert_eq!(l.spots.len(), 3);
    }

    #[test]
    fn every_drawing_is_read() {
        let all = drawings();
        assert!(all.len() > 45, "{}", all.len());
        let plate = crate::plate::Plate::new(8, 8).unwrap();
        plate
            .draw(|d| {
                for (name, parts) in all {
                    assert!(!parts.is_empty(), "{name}");
                    for p in parts {
                        crate::ink::path(d, &p.path).unwrap_or_else(|e| panic!("{name}: {e} {}", p.path));
                    }
                }
                Ok(())
            })
            .unwrap();
        assert_eq!(all["sunny"][0].fill, Some(Some(0xffc53d)));
        assert_eq!(all["wifi"].len(), 3);
        assert_eq!(all["snow"][1].line, Some(0xffffff));
    }
}
