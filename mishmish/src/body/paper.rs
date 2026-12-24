//! How it gets paper out of a bin, folds something from it, and plays with
//! that: how it holds itself, and where the paper is meanwhile. Places are in
//! units, from between its feet as it stands there.
use super::figure::reaching;
use super::moves::{content, stand, surprised, Stance};
use super::pose::{Arm, Face, Foot, Mouth, Pose};
use crate::geom::{mix, smooth, v, V2};
use crate::wish::Paper;
use std::f32::consts::{PI, TAU};

/// How long it looks for paper, and how long it has fun with one sheet.
pub const RUMMAGE: f32 = 5.4;
pub const FOLD: f32 = 6.8;
/// When what it folds is done.
pub const DONE: f32 = 2.3;
/// Where the middle of the opening of its own basket is.
pub const BASKET: V2 = v(37.0, -29.0);
/// How high an opening is above its feet when it can look into it.
pub const RIM: f32 = 47.0;
/// And how high its own head is: so much of it has to be on the screen.
pub const HIGH: f32 = 104.0;
/// When a paper flies out of there: when, how fast and how high, and whether
/// that is a whole sheet.
pub const OUT: [(f32, V2, bool); 9] = [
    (1.15, v(-34.0, -150.0), false),
    (1.45, v(30.0, -132.0), true),
    (1.75, v(-72.0, -140.0), false),
    (2.05, v(12.0, -168.0), false),
    (2.30, v(-50.0, -120.0), true),
    (2.60, v(44.0, -150.0), false),
    (2.85, v(-92.0, -128.0), false),
    (3.10, v(-16.0, -146.0), true),
    (3.30, v(60.0, -118.0), false),
];

fn arm(up: f32, forward: f32, bend: f32) -> Arm {
    Arm { up, forward, bend, more: 0.0 }
}

fn foot(forward: f32, up: f32) -> Foot {
    Foot { forward, up, sole: 0.0 }
}

fn swing(t: f32, secs: f32) -> f32 {
    (t / secs * TAU).sin()
}

/// 1 between the two, coming and going as fast as is said.
fn between(t: f32, (from, comes): (f32, f32), (goes, to): (f32, f32)) -> f32 {
    smooth(from, comes, t) * smooth(to, goes, t)
}

/// Its hands at these places, as they are seen.
fn hands(mut pose: Pose, to: [V2; 2], k: f32) -> Pose {
    for i in 0..2 {
        let there = reaching(i, &pose, to[i], arm(-0.7, 1.4, 0.2));
        pose.arms[i] = pose.arms[i].to(&there, k);
    }
    pose
}

/// The hand that has the balloon, if the bin is on its `side`.
pub fn string(side: f32) -> usize {
    if side > 0.0 { 0 } else { 1 }
}

/// How it holds that.
const STRING: Arm = Arm { up: 2.30, forward: 0.0, bend: 0.0, more: 0.12 };

/// How long it takes until it has its balloon, and that carries it.
pub const BLOWN: f32 = 1.05;

/// How large its balloon is by then.
pub fn blown(t: f32) -> f32 {
    let k = ((t - 0.30) / 0.55).clamp(0.0, 1.0);
    // A little too large at first.
    k * (1.0 + 0.9 * (1.0 - k) * k)
}

/// It takes a balloon from behind its back, and up it goes to a bin that is too
/// high for it.
pub fn soar(t: f32, side: f32) -> Pose {
    let base = stand(t);
    let i = string(side);
    let back = between(t, (0.0, 0.16), (0.26, 0.42));
    let up = smooth(0.28, 0.52, t);
    let (past, air) = (t - BLOWN, smooth(BLOWN, BLOWN + 0.35, t));
    let ouch = between(past, (0.0, 0.12), (0.9, 1.3));
    let mut arms = base.arms;
    arms[i] = arms[i].to(&arm(0.10, -1.05, 0.25), back).to(&STRING, up);
    arms[1 - i] = arms[1 - i].to(&arm(0.62 + 0.24 * swing(t, 1.3), 0.0, 0.25), air).to(&arm(1.45 + 0.35 * swing(t, 0.30), 0.0, 0.3), ouch);
    let legs = |n: f32| swing(t + n * 0.5, mix(1.9, 0.42, ouch));
    // At the balloon, then down in surprise, and then to where it goes.
    let looks = v(-side * 0.35, -0.95) * (up * (1.0 - ouch)) * smooth(1.6, 1.3, past) + v(0.0, 0.9) * ouch + v(side * 0.55, -0.85) * smooth(1.5, 2.1, past);
    let glad = Face { gaze: looks, brows: v(0.6, 0.0), mouth: Mouth { smile: 0.9, open: 0.30 * smooth(0.5, 0.7, t), ..Mouth::default() }, blush: 1.3, ..Face::default() };
    Pose {
        turn: side * 0.34 * smooth(1.5, 2.3, past),
        head: v(looks.x * 0.35, looks.y * 0.20),
        lean: 0.07 * swing(t, 3.4) * air,
        size: v(1.0 - 0.03 * up, 1.0 + 0.045 * up + 0.02 * air),
        up: 1.6 * smooth(0.75, BLOWN, t) * (1.0 - air),
        arms,
        feet: [0.0, 1.0].map(|n| Foot { sole: 0.22 * air, ..foot(4.5 * legs(n) * air, (-2.2 + 1.4 * legs(n)) * air) }),
        face: glad.to(&Face { gaze: looks, ..surprised() }, ouch),
        ..base
    }
}

/// How much its hands are in the bin.
pub fn digs(t: f32) -> f32 {
    between(t, (0.74, 0.92), (3.42, 3.60))
}

/// Where they are there, seen from the middle of its opening: one holds on to
/// the rim, and the other one goes in and out. `side` is where the bin is.
pub fn dig(t: f32, holds: bool, side: f32) -> V2 {
    let beat = swing(t, 0.44);
    if holds { v(-side * 13.0, -1.0) } else { v(side * (3.0 + 5.0 * swing(t, 0.61)), 2.0 - 7.0 * beat) }
}

/// Looks for paper in a bin on its `side`, whose opening is so `high` above its
/// feet. If that is too high, it leaps up and hangs there; or it `flies`, with
/// its balloon in the other hand.
pub fn rummage(t: f32, side: f32, high: f32, flies: bool) -> Stance {
    let lift = if flies { 0.0 } else { (high - RIM).max(0.0) };
    // At the upper end of a screen it hangs lower, and has to look up.
    let below = if flies { smooth(RIM, HIGH - 8.0, high) } else { 0.0 };
    let low = smooth(RIM, 26.0, high);
    let (up, down) = (smooth(0.42, 0.74, t), smooth(3.60, 3.92, t));
    let on = up * (1.0 - down);
    let hop = if lift > 0.0 { 9.0 * ((up * PI).sin() + (down * PI).sin() * 0.6) } else { 0.0 };
    let knees = between(t, (0.14, 0.34), (0.38, 0.46)) * smooth(0.0, 6.0, lift);
    let digs = digs(t);
    let beat = swing(t, 0.44);
    let kick = |i: f32| ((t * 11.0) + i * PI).sin() * on * smooth(0.0, 12.0, lift);
    // With a sheet in its hand.
    let glad = between(t, (3.95, 4.15), (RUMMAGE - 0.05, RUMMAGE));
    let base = stand(t);
    let raised = arm(1.55, 0.0, 0.45 + 0.12 * swing(t, 0.4));
    let has = if side > 0.0 { 1 } else { 0 };
    let mut arms = base.arms;
    if flies {
        arms[1 - has] = STRING;
        // As far up as it takes.
        arms[has].more = 0.72 * below * digs;
    }
    arms[has] = arms[has].to(&raised, glad);
    let looks = Face { gaze: v(side * 0.4, mix(-0.7, mix(0.8, -0.8, below), digs)), brows: v(0.5, 0.0), mouth: Mouth { smile: 0.5, open: 0.14 * digs, wide: 0.8 }, ..Face::default() };
    let work = Face { squint: 0.5 * (beat > 0.0) as u8 as f32, ..looks };
    let joy = Face { mouth: Mouth { open: 0.5, ..Mouth::default() }, blush: 1.3, gaze: v(side * 0.5, -0.6), ..Face::default() };
    let turned = smooth(0.0, 0.25, t) * smooth(3.95, 3.70, t);
    Stance {
        pose: Pose {
            // Flying, both of its hands are to be seen.
            turn: side * turned * if flies { 0.42 } else { mix(0.85, 1.15, digs) },
            head: v(if flies { side * 0.42 * turned } else { -side * 0.30 * digs + side * 0.10 * (1.0 - digs) * turned }, mix(-0.24 * smooth(20.0, 80.0, high), mix(0.20, 0.42, low) - 0.42 * below, digs) * turned),
            tilt: 0.07 * beat * digs,
            lean: side * (mix(0.10, 0.62, low) + 0.05 * beat) * digs,
            size: v(1.0 + 0.06 * knees, 1.0 - 0.12 * knees),
            up: -5.0 * knees + 1.2 * swing(t, 0.36).abs() * glad,
            arms,
            feet: [0, 1].map(|i| {
                let (k, legs) = (kick(i as f32), swing(t + i as f32 * 0.7, 1.7));
                if flies { Foot { sole: 0.22, ..foot(4.0 * legs, -2.2 + 1.2 * legs) } } else { foot(5.0 * k, (3.0 * k).max(0.0)) }
            }),
            tail: 0.9 * beat * digs,
            face: work.to(&joy, smooth(3.75, 4.0, t)),
            ..base
        },
        lift: if flies { 1.4 * swing(t, 2.3) * smooth(0.0, 0.6, t) } else { lift * on + hop },
        ..Stance::default()
    }
}

/// Where the ways of what flies go through, one after the other, and how long
/// one part of that takes.
const PLANE: ([V2; 13], f32) = (
    [v(27.0, -62.0), v(66.0, -72.0), v(104.0, -82.0), v(126.0, -104.0), v(108.0, -130.0), v(62.0, -136.0), v(0.0, -138.0), v(-62.0, -134.0), v(-108.0, -120.0), v(-124.0, -96.0), v(-98.0, -82.0), v(-60.0, -86.0), v(-17.0, -93.0)],
    0.205,
);
const BIRD: ([V2; 11], f32) = (
    [v(0.0, -64.0), v(16.0, -84.0), v(48.0, -98.0), v(64.0, -118.0), v(38.0, -138.0), v(-10.0, -140.0), v(-52.0, -126.0), v(-58.0, -104.0), v(-20.0, -112.0), v(46.0, -136.0), v(118.0, -168.0)],
    0.235,
);

/// Where it is on that way after so long, and which way it goes.
fn along<const N: usize>((points, each): &([V2; N], f32), t: f32) -> (V2, V2) {
    let last = N - 1;
    let x = (t / each).clamp(0.0, last as f32 - 0.001);
    let (i, k) = (x as usize, x.fract());
    let at = |i: isize| points[i.clamp(0, last as isize) as usize];
    let (a, b, c, d) = (at(i as isize - 1), at(i as isize), at(i as isize + 1), at(i as isize + 2));
    let (k2, k3) = (k * k, k * k * k);
    let place = b * (2.0 * k3 - 3.0 * k2 + 1.0) + (c - a) * (0.5 * (k3 - 2.0 * k2 + k)) + c * (3.0 * k2 - 2.0 * k3) + (d - b) * (0.5 * (k3 - k2));
    let way = b * (6.0 * k2 - 6.0 * k) + (c - a) * (0.5 * (3.0 * k2 - 4.0 * k + 1.0)) + c * (6.0 * k - 6.0 * k2) + (d - b) * (0.5 * (3.0 * k2 - 2.0 * k));
    (place, way)
}

/// When it lets go of the plane, and of the bird.
const THROWS: f32 = 3.05;
const LEAVES: f32 = 3.45;

/// Where something is that it has folded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Where {
    /// In this hand.
    Hand(usize),
    /// Between both hands.
    Hands,
    /// Alone, on its way.
    Free { at: V2, way: V2 },
    /// On its head.
    Head,
}

/// `t` seconds after it began with the sheet.
pub fn whereabouts(paper: Paper, t: f32) -> Where {
    match paper {
        Paper::Plane if t >= THROWS => {
            let past = t - THROWS;
            let (at, way) = along(&PLANE, past);
            if past >= PLANE.1 * 12.0 { Where::Head } else { Where::Free { at, way } }
        }
        Paper::Bird if t >= LEAVES => { let (at, way) = along(&BIRD, t - LEAVES); Where::Free { at, way } }
        Paper::Plane if t > DONE + 0.1 => Where::Hand(1),
        Paper::Flower if t > DONE + 0.1 => Where::Hand(1),
        Paper::Boat if t > 3.0 => {
            // It is blown away, over a sea that isn't there.
            let far = smooth(3.7, 6.2, t);
            Where::Free { at: v(mix(33.0, 112.0, far), 0.0), way: v(1.0, 0.0) }
        }
        Paper::Hat if t > 2.75 => Where::Head,
        _ => Where::Hands,
    }
}

/// It folds a sheet, and then it plays with what that is.
pub fn fold(paper: Paper, t: f32) -> Stance {
    let base = stand(t);
    let k = smooth(0.0, 0.35, t);
    // Both hands work before its belly.
    let folds = k * smooth(DONE + 0.25, DONE, t);
    let (a, b) = (swing(t, 0.52), swing(t + 0.13, 0.52));
    let busy = hands(base, [v(-8.0 - 3.0 * a, -37.0 + 2.5 * b), v(8.0 + 3.0 * b, -37.0 - 2.5 * a)], 1.0);
    let working = Pose {
        head: v(0.10 * swing(t, 1.6), 0.24),
        tilt: 0.05 * swing(t, 1.1),
        // The tip of its tongue belongs to it, as good as that goes.
        face: Face { gaze: v(0.0, 0.85), squint: 0.35, brows: v(0.0, -0.35), mouth: Mouth { smile: 0.4, open: 0.10, wide: 0.5 }, ..Face::default() },
        ..busy
    };
    // It is done: there it is.
    let done = between(t, (DONE - 0.05, DONE + 0.12), (DONE + 0.45, DONE + 0.70));
    let joy = Face { open: [1.08; 2], brows: v(0.6, 0.1), mouth: Mouth { open: 0.38, ..Mouth::default() }, blush: 1.3, ..Face::default() };
    let after = after(paper, t, &base, &joy);
    let ends = smooth(FOLD - 0.05, FOLD - 0.45, t);
    let pose = base.to(&after.pose, ends).to(&working, folds);
    let pose = Pose { up: pose.up + 2.2 * done, face: if done > 0.5 && folds < 0.5 { joy } else { pose.face }, ..pose };
    Stance { pose, lift: after.lift * ends * (1.0 - folds), ..Stance::default() }
}

/// What follows once it is folded.
fn after(paper: Paper, t: f32, base: &Pose, joy: &Face) -> Stance {
    let head = v(0.0, -78.0);
    // Its eyes and its head go along with it.
    let follows = |at: V2| { let to = (at - head) * (1.0 / ((at - head).len() + 45.0)); (to, v(to.x * 0.55, to.y * 0.40)) };
    match paper {
        Paper::Plane => {
            let aims = between(t, (DONE + 0.10, DONE + 0.42), (THROWS - 0.10, THROWS));
            let throws = between(t, (THROWS - 0.08, THROWS + 0.02), (THROWS + 0.25, THROWS + 0.6));
            let hits = THROWS + PLANE.1 * 12.0;
            let (eyes, turn) = match whereabouts(paper, t) { Where::Free { at, .. } => follows(at), Where::Head => (v(-0.35, -1.0), v(-0.10, -0.20)), _ => (v(0.7, -0.2), v(0.30, 0.0)) };
            let ouch = between(t, (hits - 0.02, hits + 0.05), (hits + 0.35, hits + 0.55));
            let laughs = smooth(hits + 0.45, hits + 0.7, t);
            let hold = base.arms[1].to(&arm(1.42, 0.0, 1.20), aims.max(smooth(DONE, DONE + 0.2, t) * smooth(THROWS, THROWS - 0.05, t))).to(&arm(1.30, 0.55, -0.10), throws);
            let laugh = Face { open: [0.0; 2], arch: 1.0, mouth: Mouth { open: 0.55 + 0.12 * swing(t, 0.24), ..Mouth::default() }, blush: 1.4, ..Face::default() };
            let watch = Face { gaze: eyes, ..*joy };
            Stance::from(Pose {
                head: turn + v(0.0, 0.16 * ouch),
                lean: -0.07 * aims + 0.10 * throws,
                nod: v(0.0, 2.6 * ouch),
                up: 1.3 * swing(t, 0.24) * laughs,
                arms: [base.arms[0].to(&arm(0.35, 0.0, 0.2), aims), hold],
                face: watch.to(&Face { open: [0.0; 2], arch: -0.3, mouth: Mouth { smile: 0.0, open: 0.4, wide: 0.7 }, ..Face::default() }, ouch).to(&laugh, laughs),
                ..*base
            })
        }
        Paper::Flower => {
            // First it smells it, and then it is for you.
            let smells = between(t, (DONE + 0.45, DONE + 0.75), (4.05, 4.30));
            let gives = smooth(4.10, 4.50, t);
            let hold = base.arms[1].to(&arm(-0.35, 1.75, 0.55), smooth(DONE, DONE + 0.2, t));
            Stance::from(Pose {
                head: v(0.16 * smells, 0.10 * smells),
                tilt: 0.12 * smells - 0.12 * gives,
                size: v(1.0 + 0.05 * gives, 1.0 + 0.05 * gives),
                arms: [base.arms[0].to(&arm(0.05, -0.5, 0.2), gives), hold.to(&arm(-0.62, 2.30, 0.10), smells).to(&arm(-0.05, 1.62, 0.15), gives)],
                face: joy.to(&Face { open: [0.0; 2], arch: 1.0, mouth: Mouth { smile: 1.0, open: 0.0, wide: 0.8 }, blush: 1.5, ..Face::default() }, smells).to(&Face { blush: 1.7, mouth: Mouth { open: 0.25, ..Mouth::default() }, ..Face::default() }, gives),
                ..*base
            })
        }
        Paper::Boat => {
            let puts = between(t, (DONE + 0.35, DONE + 0.62), (3.05, 3.35));
            let blows = between(t, (3.55, 3.75), (4.75, 4.95));
            let waves = between(t, (5.0, 5.25), (6.1, 6.4));
            let (eyes, turn) = match whereabouts(paper, t) { Where::Free { at, .. } => follows(at + v(0.0, -10.0)), _ => (v(0.2, 0.9), v(0.1, 0.25)) };
            let puff = Face { open: [0.75; 2], gaze: eyes, squint: 0.4, brows: v(0.0, -0.3), blush: 1.5, mouth: Mouth { smile: 0.0, open: 0.34, wide: 0.32 }, ..Face::default() };
            let pose = Pose {
                turn: 0.9 * puts.max(blows) + 0.25 * waves,
                head: turn,
                lean: 0.34 * puts + 0.16 * blows,
                arms: [base.arms[0].to(&arm(0.10, -0.5, 0.1), blows), base.arms[1].to(&arm(0.10, -0.5, 0.1), blows).to(&arm(1.40, 0.0, 0.95 + 0.42 * swing(t, 0.46)), waves)],
                face: Face { gaze: eyes, ..*joy }.to(&puff, blows),
                ..*base
            };
            hands(pose, [v(24.0, -20.0), v(32.0, -18.0)], puts).into()
        }
        Paper::Hat => {
            let lifts = between(t, (DONE + 0.10, DONE + 0.38), (2.85, 3.10));
            let salutes = between(t, (3.55, 3.75), (4.75, 4.95));
            let turns = between(t, (5.0, 5.2), (6.0, 6.3));
            Stance::from(Pose {
                turn: 0.40 * swing(t - 5.0, 1.2) * turns,
                head: v(0.0, -0.10 * lifts - 0.06 * salutes),
                size: v(1.0 - 0.02 * salutes, 1.0 + 0.035 * salutes),
                arms: [base.arms[0].to(&arm(1.86, 0.0, 0.55), lifts), base.arms[1].to(&arm(1.86, 0.0, 0.55), lifts).to(&arm(1.02, 0.35, 1.62), salutes)],
                face: joy.to(&Face { open: [0.92; 2], brows: v(0.0, -0.5), mouth: Mouth { smile: 0.8, open: 0.0, wide: 0.9 }, ..Face::default() }, salutes),
                ..*base
            })
        }
        Paper::Bird => {
            let holds = smooth(LEAVES + 0.20, LEAVES, t) * smooth(DONE, DONE + 0.3, t);
            let waves = between(t, (LEAVES + 0.9, LEAVES + 1.2), (6.0, 6.35));
            let (eyes, turn) = match whereabouts(paper, t) { Where::Free { at, .. } => follows(at), _ => (v(0.0, 0.1), v(0.0, 0.05)) };
            let waving = base.arms[1].to(&arm(1.40, 0.0, 0.95 + 0.42 * swing(t, 0.46)), waves);
            let pose = Pose { head: turn, face: Face { gaze: eyes, ..*joy }, arms: [base.arms[0], waving], ..*base };
            hands(pose, [v(-9.0, -40.0), v(9.0, -40.0)], holds).into()
        }
        Paper::Heart => {
            let gives = smooth(3.55, 4.15, t);
            let shy = between(t, (DONE + 0.5, DONE + 0.8), (3.45, 3.65));
            let pose = Pose {
                tilt: 0.12 * swing(t, 1.5) * shy + 0.06 * swing(t, 1.8) * gives,
                turn: 0.22 * swing(t, 1.5) * shy,
                size: v(1.0 + 0.06 * gives, 1.0 + 0.06 * gives),
                head: v(0.0, 0.10 * shy),
                face: joy.to(&Face { blush: 1.7, ..content() }, (shy > 0.5) as u8 as f32).to(&Face { blush: 1.7, pupil: 1.12, mouth: Mouth { open: 0.25, ..Mouth::default() }, ..Face::default() }, gives),
                ..*base
            };
            hands(pose, [v(-12.0, mix(-34.0, -36.0, gives)), v(12.0, mix(-34.0, -36.0, gives))], smooth(DONE, DONE + 0.2, t)).into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_hangs_where_it_can_look_into_the_bin_and_comes_down_again() {
        for (side, high) in [(1.0, 110.0), (-1.0, 84.0), (1.0, 40.0)] {
            let at = |t: f32| rummage(t, side, high, false);
            assert!(at(0.0).lift.abs() < 0.001 && at(RUMMAGE).lift.abs() < 0.001);
            let middle = at(2.0);
            assert!((high - middle.lift - RIM.min(high)).abs() < 1.0, "{high}: {}", middle.lift);
            assert!(middle.pose.turn * side > 0.5 && digs(2.0) == 1.0);
        }
    }

    #[test]
    fn whatever_it_folds_moves_softly_and_ends_at_rest() {
        for paper in Paper::ALL {
            let mut before = fold(paper, 0.0);
            let mut was = whereabouts(paper, 0.0);
            for i in 1..=(FOLD * 240.0) as usize {
                let t = i as f32 / 240.0;
                let now = fold(paper, t);
                assert!(now.pose.is_sound() && now.pose.lean.abs() < 0.7, "{paper:?} at {t}");
                let far = (now.pose.up - before.pose.up).abs().max((now.pose.head - before.pose.head).len()).max((now.pose.size - before.pose.size).len());
                assert!(far < 0.8, "{paper:?} at {t}: {far}");
                let at = whereabouts(paper, t);
                if let (Where::Free { at: a, .. }, Where::Free { at: b, .. }) = (was, at) {
                    assert!((a - b).len() < 4.0, "{paper:?} at {t}");
                }
                (before, was) = (now, at);
            }
            let rest = stand(FOLD);
            assert!(before.pose.off(&Pose { face: before.pose.face, ..rest }) < 0.2, "{paper:?} ends as it began");
        }
    }
}
