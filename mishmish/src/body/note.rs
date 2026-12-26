//! It takes a yellow sheet, writes something on it, holds it up for you, and
//! pins it to the glass of the screen: how it holds itself meanwhile, and where
//! the sheet, the pencil and the pin are.
use super::figure::reaching;
use super::moves::{arm, stand, Stance};
use super::pose::{Face, Mouth, Pose};
use crate::geom::{mix, smooth, v, V2};
use crate::sayings::{self, letters};
use std::f32::consts::TAU;

/// The sheet in lengths of its own, from its middle: half of it.
pub const HALF: V2 = v(120.0, 100.0);
/// Between two of its lines, and where the first one is.
pub const PITCH: f32 = 32.0;
pub const FIRST: f32 = -48.0;
/// Where the pin goes in.
pub const PIN: V2 = v(16.0, -84.0);
/// How large it is on the glass: units for a length of its own.
pub const PINNED: f32 = 0.52;

/// When it writes, when the pin is in, when its hands are behind the sheet
/// again, and when all is over.
const WRITES: (f32, f32) = (0.95, 6.35);
pub const STICKS: f32 = 11.35;
pub const HANGS: f32 = 13.0;
pub const LONG: f32 = 13.5;

/// What it was told is written already: it takes that out and holds it up, and
/// between these two moments nothing is seen of it.
const SKIPS: (f32, f32) = (0.95, 6.40);

/// Where it is with that sheet, `t` seconds after it began.
pub fn at(n: u16, t: f32) -> f32 {
    if sayings::is_told(n) && t > SKIPS.0 { t + SKIPS.1 - SKIPS.0 } else { t }
}

/// When it gets to there, and how long all of it takes.
pub fn when(n: u16, at: f32) -> f32 {
    if sayings::is_told(n) && at > SKIPS.1 { at - SKIPS.1 + SKIPS.0 } else { at }
}

/// The line with who said it.
pub const LAST: usize = 4;

/// On which of the lines of the sheet the words are.
pub fn rows(lines: usize) -> impl Iterator<Item = usize> {
    let from = match lines { 1 | 2 => 1, _ => 0 };
    (from..from + lines).chain([LAST])
}

/// Where the sheet is: its middle, how large, and how it is turned.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    pub at: V2,
    pub by: f32,
    pub turn: f32,
}

impl Sheet {
    pub fn on(&self, p: V2) -> V2 {
        self.at + p.turned(self.turn) * self.by
    }
}

/// It pins it there a little askew.
pub const ASKEW: f32 = -0.035;

pub fn sheet(saying: u16, t: f32) -> Sheet {
    let (out, up, near) = (smooth(0.10, 0.75, t), smooth(6.75, 7.35, t), smooth(9.70, 10.35, t));
    let sways = smooth(7.35, 7.9, t) * smooth(9.70, 9.3, t);
    // It pushes the sheet along below its hand.
    let slides = pencil(saying, t).map_or(v(0.0, 0.0), |p| p.at) * (smooth(0.95, 1.4, t) * smooth(6.35, 5.9, t));
    let writes = v(-3.0 - 0.10 * slides.x, -23.0 - 0.07 * slides.y);
    let shows = v(0.0, -18.0 + 1.2 * (t * TAU / 1.5).sin() * sways);
    let at = v(33.0, -24.0).to(writes, out).to(shows, up).to(v(0.0, -40.0), near);
    // It bends the glass a little where the pin goes in.
    let hit = smooth(STICKS - 0.05, STICKS, t) * smooth(STICKS + 0.22, STICKS + 0.02, t);
    let by = mix(mix(mix(0.05, 0.31, out), 0.37, up), PINNED, near) * (1.0 - 0.015 * hit);
    Sheet { at, by, turn: 0.9 * (1.0 - out) + 0.05 * (t * TAU / 1.5).cos() * sways + ASKEW * near }
}

/// What it writes at `t`: the line, and how far from the middle of the sheet
/// its pencil is there. Between two lines the pencil is in the air.
#[derive(Clone, Copy, Debug)]
pub struct Pencil {
    pub row: usize,
    pub at: V2,
    /// Of the lines of the text, and the last one after them.
    pub n: usize,
    pub down: bool,
}

pub fn pencil(saying: u16, t: f32) -> Option<Pencil> {
    if sayings::is_told(saying) || !(WRITES.0..WRITES.1).contains(&t) {
        return None;
    }
    let one = sayings::get(saying);
    let lines: Vec<f32> = one.text.lines().map(|l| (letters(l) as f32 * 5.6).min(102.0)).chain([(letters(one.who) as f32 * 4.6).min(80.0)]).collect();
    let at = (t - WRITES.0) / (WRITES.1 - WRITES.0) * lines.len() as f32;
    let (n, k) = ((at as usize).min(lines.len() - 1), at.fract());
    let row = rows(lines.len() - 1).nth(n)?;
    let way = if one.arabic { -1.0 } else { 1.0 };
    let y = |row: usize| FIRST + PITCH * row as f32;
    // Over to the beginning of the next one, in the last part.
    const OVER: f32 = 0.80;
    let half = lines[n];
    let writes = v(way * mix(-half, half, (k / OVER).min(1.0)), y(row) - 5.0 + 4.0 * (t * TAU * 3.4).sin());
    let next = rows(lines.len() - 1).nth(n + 1).map_or(writes, |row| v(-way * lines[n + 1], y(row) - 5.0));
    let over = smooth(OVER, 1.0, k);
    Some(Pencil { row, at: writes.to(next, over) + v(0.0, -9.0 * (over * std::f32::consts::PI).sin()), n, down: k < OVER })
}

/// How far the line `n` of the text is written: up to there, or not at all, or
/// to its end.
pub enum Written {
    Not,
    To(f32),
    All,
}

pub fn written(saying: u16, n: usize, t: f32) -> Written {
    match pencil(saying, t) {
        Some(p) if p.n == n && p.down => Written::To(p.at.x),
        Some(p) if p.n < n => Written::Not,
        Some(_) => Written::All,
        None if t < WRITES.0 && !sayings::is_told(saying) => Written::Not,
        None => Written::All,
    }
}

/// Where the pin is, and how far it is in; None before it has taken one.
pub fn pin(saying: u16, t: f32) -> Option<(V2, f32)> {
    let sheet = sheet(saying, t);
    let there = sheet.on(PIN);
    // From behind its back, in front of the sheet, and in with one push.
    let (up, push) = (smooth(10.55, 11.10, t), smooth(STICKS - 0.10, STICKS, t));
    (t > 10.55).then(|| (v(62.0, -38.0).to(there + v(9.0, -9.0), up).to(there, push), push))
}

/// How much its hands are in front of the sheet: the left one, the right one.
pub fn before(t: f32) -> [bool; 2] {
    [(0.35..11.95).contains(&t), (0.55..10.45).contains(&t) || (10.55..12.0).contains(&t)]
}

/// Whether its right arm is in front as well, and not only the hand.
pub fn arm_before(t: f32) -> bool {
    (0.55..6.75).contains(&t) || (10.55..12.0).contains(&t)
}

/// How far down the sides its hands have it.
fn grip(t: f32) -> f32 {
    mix(10.0, -12.0, smooth(6.85, 7.35, t)) + 40.0 * smooth(9.70, 10.35, t)
}

pub fn pose(saying: u16, t: f32) -> Stance {
    let sheet = sheet(saying, t);
    let near = smooth(9.70, 10.35, t) * smooth(12.05, 12.85, t).mul_add(-1.0, 1.0);
    // So near that its shoulders are above the sheet.
    let size = 1.0 + 0.55 * near;
    let (takes, writes, shows) = (smooth(0.0, 0.35, t), smooth(0.70, 1.0, t) * smooth(6.75, 6.35, t), smooth(6.85, 7.35, t));
    let base = stand(t);
    let tip = pencil(saying, t).map_or(v(0.0, 0.0), |p| p.at);
    let done = smooth(11.95, 12.35, t);
    let fetch = smooth(10.35, 10.55, t);
    let hit = smooth(STICKS - 0.10, STICKS, t) * smooth(STICKS + 0.3, STICKS + 0.05, t);
    let mut pose = Pose {
        size: v(size, size),
        head: v(0.10 * writes * (tip.x / 100.0) + 0.05 * (fetch - done), 0.24 * writes + 0.06 * fetch * (1.0 - done)),
        tilt: 0.10 * writes * (t * TAU / 2.7).sin().max(-0.4) + 0.06 * shows * (1.0 - fetch) * (t * TAU / 1.5).sin(),
        nod: v(0.0, 2.2 * writes + 1.5 * hit),
        face: Face {
            open: [1.0 - 0.16 * writes; 2],
            gaze: v(0.35 * writes * tip.x / 100.0 + 0.10 * fetch * (1.0 - done), 0.62 * writes + 0.30 * fetch * (1.0 - done)),
            brows: v(0.5 * shows * (1.0 - fetch), 0.10 * writes),
            mouth: Mouth { smile: mix(0.45, 1.0, shows), open: 0.34 * shows * (1.0 - fetch) + 0.22 * done * smooth(13.4, 13.0, t), wide: 0.95 },
            blush: 1.0 + 0.3 * shows,
            ..Face::default()
        },
        ..base
    };
    // From between its feet, as the sheet is; it is larger itself near the glass.
    let to = |p: V2| p * (1.0 / size);
    let grip = grip(t);
    let left = sheet.on(v(-HALF.x + 2.0, grip));
    let holds = sheet.on(v(HALF.x - 2.0, grip));
    let writing = sheet.on(tip) + v(7.5, 0.5);
    let carries = pin(saying, t).map_or(v(62.0, -38.0), |(at, _)| at + v(5.5, 1.0));
    let right = holds.to(writing, smooth(0.70, 1.0, t)).to(holds, smooth(6.40, 6.85, t)).to(v(62.0, -38.0), fetch).to(carries, smooth(10.5, 10.6, t));
    let sides = [(0, left, takes * (1.0 - done)), (1, right, takes * (1.0 - done))];
    for (i, at, k) in sides {
        let mut like = arm(-0.4, 1.3, 0.3);
        like.more = if i == 1 { 0.42 } else { 0.22 };
        // Once more from there: the way to the far side of the sheet is long.
        let there = reaching(i, &pose, to(at), like);
        let there = reaching(i, &pose, to(at), there);
        pose.arms[i] = pose.arms[i].to(&there, k);
    }
    pose.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::figure::hand;

    #[test]
    fn its_hands_are_where_the_sheet_the_pencil_and_the_pin_are() {
        for n in 0..sayings::ALL.len() as u16 {
            for i in 0..=(LONG * 30.0) as usize {
                let t = i as f32 / 30.0;
                let (p, s) = (pose(n, t).pose, sheet(n, t));
                let hands = [0, 1].map(|i| hand(i, &p).times(p.size));
                if (1.0..11.9).contains(&t) {
                    let edge = s.on(v(-HALF.x, grip(t)));
                    assert!((hands[0] - edge).len() < 9.0, "{n} at {t}: the left hand is {:?} from the edge", hands[0] - edge);
                }
                if let Some(pencil) = pencil(n, t).filter(|_| (1.2..5.9).contains(&t)) {
                    assert!((hands[1] - s.on(pencil.at)).len() < 21.0, "{n} at {t}: the pencil is {:?} away", hands[1] - s.on(pencil.at));
                }
                if (11.2..11.9).contains(&t) {
                    assert!((hands[1] - pin(n, t).unwrap().0).len() < 12.0, "{n} at {t}: the pin is {:?} away", hands[1] - pin(n, t).unwrap().0);
                }
            }
        }
    }

    #[test]
    fn what_it_was_told_is_there_at_once_and_held_up_sooner() {
        let n = sayings::tell("water the plants").unwrap();
        assert!(matches!(written(n, 0, 0.3), Written::All) && pencil(n, 3.0).is_none());
        assert!(when(n, LONG) < 8.1 && when(0, LONG) == LONG && (at(n, when(n, STICKS)) - STICKS).abs() < 1e-4);
        // Nothing jumps where that is left out.
        let (a, b) = (sheet(n, at(n, 0.949)), sheet(n, at(n, 0.951)));
        assert!((a.at - b.at).len() < 0.5 && (a.by - b.by).abs() < 0.01, "{a:?} {b:?}");
        let hands = |t: f32| { let p = pose(n, at(n, t)).pose; [0, 1].map(|i| hand(i, &p)) };
        for i in 0..2 {
            assert!((hands(0.949)[i] - hands(0.951)[i]).len() < 3.0, "{:?} {:?}", hands(0.949), hands(0.951));
        }
    }

    #[test]
    fn all_of_it_is_written_line_by_line() {
        for (n, one) in sayings::ALL.iter().enumerate() {
            let lines = one.text.lines().count();
            assert_eq!(rows(lines).count(), lines + 1);
            assert!(matches!(written(n as u16, 0, 0.5), Written::Not) && (0..=lines).all(|l| matches!(written(n as u16, l, 6.5), Written::All)));
        }
    }
}
