//! Where it can be: the screens, their floors, and the upper edges of the
//! windows. Only numbers, all in pixels of the desktop; `desk` looks them up.
use crate::geom::{v, V2};
use crate::wish::Bin;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

pub const fn rect(left: f32, top: f32, right: f32, bottom: f32) -> Rect {
    Rect { left, top, right, bottom }
}

impl Rect {
    pub fn wide(&self) -> f32 {
        self.right - self.left
    }

    pub fn high(&self) -> f32 {
        self.bottom - self.top
    }

    pub fn has(&self, p: V2) -> bool {
        p.x >= self.left && p.x < self.right && p.y >= self.top && p.y < self.bottom
    }

    /// How far a point is outside of it.
    fn away(&self, p: V2) -> f32 {
        v((self.left - p.x).max(p.x - self.right).max(0.0), (self.top - p.y).max(p.y - self.bottom).max(0.0)).len()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    /// As Windows calls it.
    pub name: String,
    pub all: Rect,
    /// The upper edge of the taskbar, or the lower end of the screen.
    pub floor: f32,
    /// 1 is 100%.
    pub scale: f32,
    pub main: bool,
}

/// A window that somebody can see.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pane {
    pub id: isize,
    pub at: Rect,
}

/// What it stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The floor of the screen with this number.
    Floor(usize),
    /// The upper edge of the window with this id.
    Pane(isize),
}

/// A piece of floor or edge that is free from end to end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ledge {
    pub place: Place,
    pub screen: usize,
    pub y: f32,
    pub left: f32,
    pub right: f32,
}

impl Ledge {
    pub fn wide(&self) -> f32 {
        self.right - self.left
    }

    pub fn has(&self, x: f32) -> bool {
        x >= self.left && x <= self.right
    }

    /// The nearest place on it that is not closer to its ends than `off`.
    pub fn within(&self, x: f32, off: f32) -> f32 {
        let off = off.min(self.wide() / 2.0);
        x.clamp(self.left + off, self.right - off)
    }
}

/// Where the pictures on the desktop are that it can look for paper in, as far
/// as somebody has found out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bins {
    /// The recycle bin.
    pub bin: Option<Rect>,
    pub folders: Vec<Rect>,
}

impl Bins {
    pub fn at(&self, which: Bin) -> Option<Rect> {
        match which {
            Bin::There => self.bin,
            Bin::Folder(n) => self.folders.get(n as usize).copied(),
            Bin::Own => None,
        }
    }
}

/// `panes` has the window in front first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct World {
    pub screens: Vec<Screen>,
    pub panes: Vec<Pane>,
    pub bins: Bins,
}

impl World {
    pub fn pane(&self, id: isize) -> Option<&Pane> {
        self.panes.iter().find(|p| p.id == id)
    }

    /// The screen a point is on, or the nearest one.
    pub fn screen_at(&self, p: V2) -> usize {
        let near = |s: &Screen| s.all.away(p);
        (0..self.screens.len()).min_by(|a, b| near(&self.screens[*a]).total_cmp(&near(&self.screens[*b]))).unwrap_or(0)
    }

    /// Whether another window is in front of this place of a window.
    pub fn covered(&self, id: isize, at: V2) -> bool {
        self.panes.iter().take_while(|p| p.id != id).any(|p| p.at.has(at))
    }

    /// Whether there is a screen right beside the end of this one.
    pub fn beside(&self, screen: usize, side: f32, y: f32) -> Option<usize> {
        let s = &self.screens[screen].all;
        let x = if side < 0.0 { s.left - 2.0 } else { s.right + 2.0 };
        self.screens.iter().position(|o| o.all.has(v(x, y)))
    }

    /// The upper edge of a window at `x`, if somebody can see it there and
    /// there are `room` pixels above it.
    pub fn edge(&self, id: isize, x: f32, room: impl Fn(&Screen) -> f32) -> Option<Ledge> {
        self.edges(id, &room).into_iter().find(|l| l.has(x))
    }

    fn edges(&self, id: isize, room: &impl Fn(&Screen) -> f32) -> Vec<Ledge> {
        let Some(n) = self.panes.iter().position(|p| p.id == id) else { return Vec::new() };
        let at = self.panes[n].at;
        let mut out = Vec::new();
        for (i, s) in self.screens.iter().enumerate() {
            if at.top < s.all.top + room(s) || at.top > s.floor - 8.0 {
                continue;
            }
            let mut free = vec![(at.left.max(s.all.left), at.right.min(s.all.right))];
            for over in self.panes[..n].iter().map(|p| p.at).filter(|o| o.top <= at.top && o.bottom > at.top) {
                free = free.into_iter().flat_map(|(a, b)| [(a, b.min(over.left)), (a.max(over.right), b)]).filter(|(a, b)| b > a).collect();
            }
            out.extend(free.into_iter().filter(|(a, b)| b > a).map(|(left, right)| Ledge { place: Place::Pane(id), screen: i, y: at.top, left, right }));
        }
        out
    }

    pub fn floor(&self, screen: usize) -> Option<Ledge> {
        self.screens.get(screen).map(|s| Ledge { place: Place::Floor(screen), screen, y: s.floor, left: s.all.left, right: s.all.right })
    }

    /// Everything it could walk on. `room` is how much it needs above it.
    pub fn ledges(&self, room: impl Fn(&Screen) -> f32) -> Vec<Ledge> {
        (0..self.screens.len()).filter_map(|i| self.floor(i)).chain(self.panes.iter().flat_map(|p| self.edges(p.id, &room))).collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn screen(name: &str, all: Rect, scale: f32) -> Screen {
        Screen { name: name.into(), all, floor: all.bottom - 48.0 * scale, scale, main: all.left == 0.0 && all.top == 0.0 }
    }

    /// One screen, and on it the windows, the one in front first.
    pub fn desk(panes: &[(isize, Rect)]) -> World {
        World { screens: vec![screen("one", rect(0.0, 0.0, 2560.0, 1440.0), 1.0)], panes: panes.iter().map(|(id, at)| Pane { id: *id, at: *at }).collect(), bins: Bins::default() }
    }

    fn ends(world: &World, id: isize) -> Vec<(f32, f32)> {
        world.ledges(|_| 150.0).into_iter().filter(|l| l.place == Place::Pane(id)).map(|l| (l.left, l.right)).collect()
    }

    #[test]
    fn what_is_covered_is_no_place_to_sit() {
        let back = (2, rect(400.0, 500.0, 1400.0, 1200.0));
        assert_eq!(ends(&desk(&[back]), 2), [(400.0, 1400.0)]);
        assert_eq!(ends(&desk(&[(1, rect(700.0, 300.0, 900.0, 700.0)), back]), 2), [(400.0, 700.0), (900.0, 1400.0)], "one in front of its middle");
        assert_eq!(ends(&desk(&[(1, rect(300.0, 300.0, 1500.0, 700.0)), back]), 2), [], "all of it");
        assert_eq!(ends(&desk(&[(1, rect(300.0, 600.0, 1500.0, 900.0)), back]), 2), [(400.0, 1400.0)], "one below the edge");
        assert_eq!(ends(&desk(&[back, (1, rect(700.0, 300.0, 900.0, 700.0))]), 2), [(400.0, 1400.0)], "one behind it");
    }

    #[test]
    fn it_needs_room_above_it() {
        let world = desk(&[(1, rect(0.0, 0.0, 2560.0, 1392.0)), (2, rect(100.0, 1388.0, 900.0, 1400.0))]);
        assert_eq!((ends(&world, 1).len(), ends(&world, 2).len()), (0, 0), "a maximized window, and one that is as low as the floor");
        assert_eq!(world.ledges(|_| 150.0).len(), 1, "only the floor is left");
    }

    #[test]
    fn a_window_across_two_screens_has_an_edge_on_each() {
        let mut world = desk(&[(1, rect(2000.0, 600.0, 3000.0, 900.0))]);
        world.screens.push(screen("two", rect(2560.0, 200.0, 4480.0, 1280.0), 1.5));
        assert_eq!(ends(&world, 1), [(2000.0, 2560.0), (2560.0, 3000.0)]);
        assert_eq!((world.screen_at(v(2500.0, 700.0)), world.screen_at(v(2600.0, 700.0)), world.screen_at(v(9000.0, 0.0))), (0, 1, 1));
        assert_eq!((world.beside(0, 1.0, 700.0), world.beside(0, -1.0, 700.0), world.beside(0, 1.0, 100.0)), (Some(1), None, None));
    }
}
