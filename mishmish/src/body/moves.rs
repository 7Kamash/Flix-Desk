//! How it holds itself in everything it does, at a time in seconds since that
//! began. `motion` goes softly from one of these to the next, so none of them
//! has to begin or end where another does.
use super::figure::reaching;
use super::{note, paper};
use super::pose::{Arm, Face, Foot, Mouth, Pose};
use super::{habits, stunts};
use crate::geom::{mix, smooth, v, V2};
use crate::wish::Show;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// A pose, and what the whole of it does meanwhile.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stance {
    pub pose: Pose,
    /// How high its feet are above what it stands on, in units.
    pub lift: f32,
    /// How far it is turned over, about its middle.
    pub over: f32,
    /// To the side, in units.
    pub aside: f32,
    /// It may be any way up: `lift` is from the lowest part of it then, and not
    /// from its feet.
    pub any: bool,
}

impl From<Pose> for Stance {
    fn from(pose: Pose) -> Self {
        Stance { pose, ..Stance::default() }
    }
}

/// From -1 to 1 and back, once in so many seconds.
pub(super) fn swing(t: f32, secs: f32) -> f32 {
    (t / secs * TAU).sin()
}

/// Up at the beginning, down at the end, 1 between.
pub(super) fn bell(t: f32, long: f32, soft: f32) -> f32 {
    smooth(0.0, soft, t) * smooth(long, long - soft, t)
}

pub(super) fn arm(up: f32, forward: f32, bend: f32) -> Arm {
    Arm { up, forward, bend, more: 0.0 }
}

pub(super) fn foot(forward: f32, up: f32, sole: f32) -> Foot {
    Foot { forward, up, sole }
}

pub fn surprised() -> Face {
    Face { open: [1.16; 2], pupil: 0.78, brows: v(1.0, 0.25), mouth: Mouth { smile: 0.0, open: 0.55, wide: 0.85 }, ..Face::default() }
}

/// Eyes closed for joy.
pub fn content() -> Face {
    Face { open: [0.0; 2], arch: 1.0, blush: 1.35, ..Face::default() }
}

pub fn laughing(t: f32) -> Face {
    Face { open: [0.0; 2], arch: 1.0, mouth: Mouth { open: 0.62 + 0.12 * swing(t, 0.24), ..Mouth::default() }, blush: 1.3, ..Face::default() }
}

pub fn asleep(t: f32) -> Face {
    Face { open: [0.0; 2], arch: -1.0, mouth: Mouth { smile: 0.15, open: 0.10 + 0.05 * breath(t, BREATH), wide: 0.45 }, ..Face::default() }
}

fn breath(t: f32, secs: f32) -> f32 {
    swing(t, secs)
}

pub fn stand(t: f32) -> Pose {
    let b = breath(t, 3.8);
    Pose { size: v(1.0 - b * 0.005, 1.0 + b * 0.009), nod: v(0.0, -b * 0.4), arms: [arm(0.03 * b, 0.0, 0.0); 2], ..Pose::default() }
}

/// `way` is how far it went by now, in units, and `side` where to: -1 is left.
pub fn walk(way: f32, side: f32, fast: bool) -> Pose {
    walk_aged(way, side, fast, 0.0)
}

/// With the years its steps get short and its feet hardly leave the ground; it
/// bends forward and sways from one foot to the other.
pub fn walk_aged(way: f32, side: f32, fast: bool, old: f32) -> Pose {
    let (long, high) = if fast { (40.0, 7.0) } else { (27.0, 5.0) };
    let (long, high) = (long * (1.0 - 0.48 * old), high * (1.0 - 0.68 * old));
    let step = |i: usize| {
        let p = (way / long + i as f32 * 0.5).rem_euclid(1.0);
        // Half of the time a foot stays where it is while the body goes on.
        if p < 0.5 { foot(mix(1.0, -1.0, p * 2.0) * long * 0.25, 0.0, 0.0) } else { let q = p * 2.0 - 1.0; foot(mix(-1.0, 1.0, smooth(0.0, 1.0, q)) * long * 0.25, (q * PI).sin() * high, 0.0) }
    };
    let beat = way / long * TAU;
    let far = if fast { 0.85 } else { 0.50 } * (1.0 - 0.65 * old);
    Pose {
        turn: side * 1.02,
        head: v(-side * 0.36, 0.0),
        up: beat.sin().abs() * if fast { 3.4 } else { 1.5 } * (1.0 - 0.6 * old),
        lean: side * (if fast { 0.10 } else { 0.03 } + 0.11 * old) + beat.sin() * (0.030 + 0.035 * old),
        tilt: -beat.sin() * (0.045 + 0.035 * old),
        nod: v(side * (1.2 + 1.6 * old), (beat * 2.0).cos() * 0.5),
        // Each arm goes with the leg of the other side.
        arms: [arm(0.12, beat.cos() * far * -1.0, 0.15), arm(0.12, beat.cos() * far, 0.15)],
        feet: [step(0), step(1)],
        curl: (beat * 2.0).sin() * 0.05,
        tail: beat.sin() * 0.2,
        ..Pose::default()
    }
}

/// On the floor with its legs stretched out; on an edge they hang over it.
pub fn sit(t: f32, edge: bool) -> Pose {
    let b = breath(t, 4.2);
    let feet = if edge {
        // They swing by turns, now and then.
        let part = t.rem_euclid(21.0);
        let far = smooth(0.0, 1.5, part) * smooth(6.0, 4.0, part);
        let kick = |i: f32| swing(t + i * 0.65, 1.3) * far;
        [foot(10.0 + 2.4 * kick(0.0), -8.6 + 1.7 * kick(0.0), 0.22), foot(10.0 + 2.4 * kick(1.0), -8.6 + 1.7 * kick(1.0), 0.22)]
    } else {
        let wag = smooth(0.88, 0.96, swing(t, 17.0)) * swing(t, 0.5) * 0.8;
        [foot(14.0 + wag, 0.0, 1.0), foot(14.0 - wag, 0.0, 1.0)]
    };
    Pose { up: -8.4, feet, size: v(1.0 - b * 0.004, 1.0 + b * 0.008), nod: v(0.0, -b * 0.4 + 0.8), arms: [arm(-0.10 + 0.02 * b, 0.34, 0.10); 2], ..Pose::default() }
}

/// Knees bent, before a leap: `k` from 0 to 1.
pub fn crouch(k: f32, side: f32) -> Pose {
    Pose { turn: side * 0.9, head: v(-side * 0.25, -0.22 * k), size: v(1.0 + 0.07 * k, 1.0 - 0.13 * k), up: -5.0 * k, lean: side * 0.06 * k, arms: [arm(0.30 * k, -0.75 * k, 0.0); 2], face: Face { brows: v(0.1, -0.35), ..Face::default() }, ..Pose::default() }
}

/// In a leap: `rise` goes from 1 on the way up to -1 on the way down.
pub fn leap(rise: f32, side: f32) -> Pose {
    let (up, down) = (rise.max(0.0), (-rise).max(0.0));
    Pose {
        turn: side * 0.95,
        head: v(-side * 0.3, -0.16 * up + 0.16 * down),
        size: v(1.0 - 0.05 * rise.abs(), 1.0 + 0.07 * rise.abs()),
        lean: side * (0.13 * up - 0.05 * down),
        arms: [arm(1.05 + 0.75 * down, 0.45, 0.25), arm(1.05 + 0.75 * down, 0.45, 0.25)],
        feet: [foot(-5.0 * up + 4.0 * down, 2.0 - 3.0 * up, 0.0), foot(2.0 * up + 5.0 * down, 4.0 * up, 0.0)],
        ears: [-0.3 * rise, 0.3 * rise],
        curl: -0.35 * rise,
        face: Face { open: [1.06; 2], mouth: Mouth { open: 0.40, ..Mouth::default() }, ..Face::default() },
        ..Pose::default()
    }
}

/// There is nothing below it, and it hasn't quite noticed yet.
pub fn floating(t: f32) -> Pose {
    let seen = smooth(0.18, 0.30, t);
    let run = t * 30.0;
    Pose {
        head: v(0.0, 0.42 * smooth(0.02, 0.12, t) * smooth(0.34, 0.26, t)),
        arms: [arm(0.3 + seen * (1.1 + 0.5 * run.sin()), 0.0, 0.3), arm(0.3 + seen * (1.1 - 0.5 * run.sin()), 0.0, 0.3)],
        feet: [foot(7.0 * run.cos(), 2.5 + 2.5 * run.sin(), 0.0), foot(-7.0 * run.cos(), 2.5 - 2.5 * run.sin(), 0.0)],
        face: Face { gaze: v(0.0, 0.9 * (1.0 - seen)), ..surprised() },
        fluff: 1.0 + 0.12 * seen,
        ..Pose::default()
    }
}

/// Falling, or thrown: paddles with all it has.
pub fn tumble(t: f32, fast: f32) -> Pose {
    let run = t * 17.0;
    Pose {
        size: v(1.0 - 0.05 * fast, 1.0 + 0.07 * fast),
        arms: [arm(1.75 + 0.45 * run.sin(), 0.0, 0.25), arm(1.75 + 0.45 * (run + 2.0).sin(), 0.0, 0.25)],
        feet: [foot(4.0 * run.cos(), 1.0 + 3.0 * run.sin(), 0.35), foot(-4.0 * run.cos(), 1.0 - 3.0 * run.sin(), 0.35)],
        head: v(0.0, 0.12),
        ears: [-0.6 * fast, 0.6 * fast],
        curl: -0.4 * fast,
        face: surprised(),
        ..Pose::default()
    }
}

/// Held up by the hand of the person: `used` is 0 at first and 1 when it has
/// found that it likes it.
pub fn held(t: f32, used: f32) -> Pose {
    let legs = swing(t, 1.7);
    let joy = Face { mouth: Mouth { open: 0.28, ..Mouth::default() }, blush: 1.2, ..Face::default() };
    let pose = Pose { size: v(0.975, 1.035), nod: v(0.0, -1.5), feet: [foot(2.0 + 2.0 * legs, -2.4, 0.25), foot(2.0 - 2.0 * legs, -2.4, 0.25)], arms: [arm(0.55 + 0.10 * legs, 0.25, 0.35), arm(0.55 - 0.10 * legs, 0.25, 0.35)], ..Pose::default() };
    let first = Pose { arms: [arm(1.3 + 0.3 * swing(t, 0.3), 0.0, 0.4), arm(1.3 - 0.3 * swing(t, 0.3), 0.0, 0.4)], face: surprised(), ..pose };
    first.to(&Pose { face: joy, ..pose }, used)
}

/// How far it gets with both hands once, in units.
pub const REACH: f32 = 36.0;

/// One hand or foot of the two while it climbs, `way` being how far it got and
/// `long` how far each of them goes at once: how high it is, `high` being its
/// highest place, and how far it is off the wall. It stays where it is while
/// the body goes up, and then quickly goes on to the next place.
pub fn hold(way: f32, other: bool, high: f32, long: f32) -> (f32, f32) {
    const SWING: f32 = 0.26;
    let f = (way / long + if other { 0.5 } else { 0.0 }).rem_euclid(1.0);
    if f >= SWING {
        return (high - (f - SWING) * long, 0.0);
    }
    let (k, low) = (f / SWING, high - (1.0 - SWING) * long);
    (mix(low - f * long, high + (SWING - f) * long, smooth(0.0, 1.0, k)), (k * PI).sin())
}

/// How fast it is on its way up, 1 being the usual: slowly while a hand goes
/// on, and then it pulls.
pub fn pull(way: f32) -> f32 {
    let g = (way / REACH * 2.0).rem_euclid(1.0);
    mix(0.52, 1.75, smooth(0.36, 0.60, g) * smooth(1.04, 0.80, g))
}

/// How much longer its arms are while its whole weight is on them.
const LONG: f32 = 0.42;

/// On the side of a window, which is on its `side`; `way` is how far it has
/// climbed, in units. `motion` puts its hands onto the edge.
pub fn climb(way: f32, side: f32) -> Pose {
    let beat = (way / REACH * TAU).sin();
    let leg = |other: bool| { let (up, off) = hold(way, other, 17.0, REACH * 0.5); foot(17.0 - 5.0 * off, up, 0.0) };
    let work = smooth(0.9, 1.6, pull(way));
    Pose {
        // A little of its back is seen, and its face, for it looks up.
        turn: side * (1.66 + 0.14 * beat),
        head: v(-side * (0.70 + 0.10 * beat), -0.30 + 0.16 * work),
        // It leans back from the wall, and comes nearer when it pulls.
        lean: -side * mix(0.27, 0.13, work),
        tilt: side * 0.10 - 0.07 * beat,
        nod: v(-side * 1.5, -1.5 + 2.0 * work),
        size: v(1.0 + 0.02 * work, 1.03 - 0.04 * work),
        arms: [Arm { more: LONG, ..arm(-0.30, 2.0, 0.0) }; 2],
        // The left foot goes with the right hand.
        feet: [leg(true), leg(false)],
        tail: 0.3 * beat,
        face: Face { gaze: v(side * 0.25, -0.55), mouth: Mouth { smile: 0.55, wide: 0.8, open: 0.10 * work }, brows: v(0.25, -0.15 - 0.30 * work), squint: 0.35 * work, ..Face::default() },
        ..Pose::default()
    }
}

/// How long it takes to get over the upper edge.
pub const OVER: f32 = 1.95;

/// How far its feet are from the side of a window that it climbs, and below
/// the upper edge when it gets that into its hands.
pub const ASIDE: f32 = 18.0;
pub const TOP: f32 = 80.0;

/// Where it is `t` seconds after it got its hands on the upper edge of a
/// window that is on its `side`: how far its feet are inside of the corner,
/// and how far below the edge. And how it holds itself.
pub fn over(t: f32, side: f32) -> (V2, Pose) {
    // It hangs, pulls until it looks over the edge, lies on it with its belly,
    // gets a foot up, and stands.
    let (pull, lie, up) = (smooth(0.30, 0.88, t), smooth(0.98, 1.36, t), smooth(1.38, 1.80, t));
    let at = v(mix(mix(mix(ASIDE, 15.0, pull), 6.0, lie), -24.0, up) * -1.0, mix(mix(mix(TOP, 35.0, pull), 15.0, lie), 0.0, up) - 3.0 * (up * PI).sin());
    let kick = |i: f32| ((t * 15.0) + i * PI).sin() * smooth(0.12, 0.30, t) * smooth(1.38, 1.18, t);
    let leg = |i: f32| foot(mix(mix(15.0, 9.0, pull), -9.0, lie) * (1.0 - up) + 5.0 * kick(i) + if i == 0.0 { 13.0 * (up * PI).sin() } else { 0.0 }, mix(mix(9.0, 3.0, pull), 5.0, lie) * (1.0 - up) + 4.5 * kick(i) + if i == 0.0 { 11.0 * (up * PI).sin() } else { 0.0 }, 0.0);
    // For a moment only its head is above the edge, and it looks at you.
    let peers = smooth(0.78, 0.90, t) * smooth(1.16, 1.06, t);
    let work = (1.0 - peers) * smooth(1.75, 1.55, t);
    let pose = Pose {
        turn: side * mix(mix(mix(1.66, 1.30, pull), 0.95, lie), 0.35, up),
        head: v(-side * mix(mix(0.70, 0.45, pull), 0.2, up) - side * 0.35 * peers, -0.30 * (1.0 - pull) - 0.16 * pull * (1.0 - lie) + 0.14 * lie * (1.0 - up)),
        lean: side * (0.80 * lie * (1.0 - up) + mix(-0.25, 0.05, pull)),
        tilt: -side * 0.30 * lie * (1.0 - up),
        nod: v(0.0, -2.0 * pull * (1.0 - lie)),
        size: v(1.0 - 0.03 * (1.0 - pull), 1.0 + 0.05 * (1.0 - pull)),
        arms: [Arm { more: mix(LONG, 0.10, pull) * (1.0 - lie), ..arm(-0.25, mix(2.1, 0.7, up), 0.0) }; 2],
        feet: [leg(if side > 0.0 { 0.0 } else { 1.0 }), leg(if side > 0.0 { 1.0 } else { 0.0 })],
        face: Face { open: [1.0 + 0.12 * peers; 2], squint: 0.65 * work, brows: v(0.6 * peers, -0.5 * work), gaze: v(0.0, -0.3 * (1.0 - pull)), mouth: Mouth { smile: mix(0.8, 0.3, work), wide: mix(1.0, 0.7, work), open: 0.18 * work }, ..Face::default() },
        ..Pose::default()
    };
    (at, pose)
}

/// The window below it shakes: it sits low and holds on with both hands.
pub fn clutch(t: f32) -> Pose {
    let fear = swing(t, 0.17);
    Pose {
        up: -10.0 + 0.3 * fear,
        size: v(1.05, 0.90),
        nod: v(0.3 * fear, 3.0),
        head: v(0.05 * swing(t, 0.9), 0.08),
        arms: [arm(-0.30, 0.25, -0.10); 2],
        feet: [foot(11.0, -6.0, 0.20), foot(11.0, -6.0, 0.20)],
        ears: [-0.35, 0.35],
        fluff: 1.10,
        face: Face { brows: v(0.9, 0.55), mouth: Mouth { smile: -0.25, open: 0.24 + 0.05 * fear, wide: 0.95 }, ..surprised() },
        ..Pose::default()
    }
}

/// Hangs from an edge with both hands, `fear` being how much that is shaken:
/// from 0 to 1. `lost` is the hand that has slipped off just now.
pub fn dangle(t: f32, fear: f32, lost: Option<usize>) -> Pose {
    let legs = |i: f32| ((t * mix(5.0, 13.0, fear)) + i * PI).sin();
    // Behind its head.
    let mut arms = [Arm { more: HANGS, ..arm(2.05, 0.75, 0.10) }; 2];
    if let Some(i) = lost {
        arms[i] = arm(1.2 + 0.8 * (t * 21.0).sin(), 0.0, 0.5);
    }
    let brave = Face { brows: v(0.3, -0.5), squint: 0.5, mouth: Mouth { smile: 0.1, open: 0.12, wide: 0.7 }, ..Face::default() };
    Pose {
        size: v(0.96, 1.05),
        nod: v(0.0, -2.0),
        head: v(0.12 * swing(t, 1.3), 0.05),
        arms,
        feet: [foot(5.0 * legs(0.0), -2.0 + 3.0 * fear * legs(0.0), 0.20), foot(5.0 * legs(1.0), -2.0 + 3.0 * fear * legs(1.0), 0.20)],
        ears: [-0.3 * fear, 0.3 * fear],
        fluff: 1.0 + 0.10 * fear,
        face: brave.to(&Face { brows: v(1.0, 0.7), mouth: Mouth { smile: -0.35, open: 0.62, wide: 1.05 }, ..surprised() }, fear),
        ..Pose::default()
    }
}

/// How far its hands are above its feet when it hangs from an edge, and how
/// long its arms get from that.
pub const HANG: f32 = 95.0;
const HANGS: f32 = 0.72;

/// How long it takes to get up from there, and to be glad about it.
pub const UP: f32 = 3.2;

/// Pulls itself up again and sits down on the edge: how far its feet are below
/// that, and how it holds itself.
pub fn up(t: f32) -> (f32, Pose) {
    // It turns to the window, down a little, up to its chest, and then it
    // pushes. On top it turns around again, and sits down.
    let (low, pull, push) = (smooth(0.18, 0.42, t) * smooth(0.64, 0.46, t), smooth(0.45, 1.02, t), smooth(1.06, 1.46, t));
    let (round, back, sits) = (smooth(0.0, 0.34, t), smooth(1.34, 1.74, t), smooth(1.50, 1.80, t));
    let below = mix(mix(HANG, 40.0, pull), 3.0, push) * (1.0 - sits) + 5.0 * low - 4.0 * (sits * PI).sin();
    let work = smooth(0.2, 0.45, t) * smooth(1.48, 1.25, t);
    let kick = |i: f32| ((t * 13.0) + i * PI).sin() * work;
    let sit = sit(0.0, true);
    // It wipes its forehead.
    let wipe = smooth(1.98, 2.22, t) * smooth(3.0, 2.75, t);
    let relief = smooth(1.70, 2.0, t);
    let tired = Face { open: [mix(1.0, 0.0, wipe); 2], arch: 0.4, blush: 1.3, mouth: Mouth { smile: 0.5, open: 0.35 * wipe, wide: 0.8 }, brows: v(0.3, 0.4), ..Face::default() };
    let hard = Face { squint: 0.7, brows: v(0.0, -0.6), mouth: Mouth { smile: 0.1, open: 0.15, wide: 0.7 }, ..Face::default() };
    let hangs = Arm { more: HANGS * (1.0 - pull), ..arm(mix(2.05, 0.9, pull), 0.75 * (PI * round).cos() * (1.0 - pull), 0.10) };
    let rests = arm(-0.10, 0.30, 0.05);
    let wipes = arm(1.50, 0.0, 1.45 + 0.16 * swing(t, 0.45));
    let pose = Pose {
        turn: PI * (round + back),
        head: v(0.16 * kick(0.0) * 0.5, -0.20 * pull * (1.0 - push)),
        up: sit.up * sits,
        size: v(mix(0.97, 1.0, pull), mix(1.05, 1.0, pull)),
        lean: 0.07 * kick(0.0),
        tilt: -0.10 * wipe,
        arms: [hangs.to(&rests, push), hangs.to(&rests, push).to(&wipes, wipe)],
        // One foot after the other is on the edge at last.
        feet: [0, 1].map(|i| { let k = kick(i as f32); foot(mix(7.0 * k, sit.feet[i].forward, sits), mix(2.5 + 4.5 * k + if i == 0 { 10.0 * (push * PI).sin() } else { 0.0 }, sit.feet[i].up, sits), 0.22 * sits) }),
        tail: 0.9 * kick(0.0),
        face: hard.to(&tired, relief),
        ..Pose::default()
    };
    (below, pose)
}

/// How long it falls before its shorts are open.
pub const OPENS: f32 = 0.42;

/// On its way down: it finds its shorts behind its back, holds them up, and
/// they open. `aside` is how far it hangs over.
pub fn chute(t: f32, aside: f32) -> Pose {
    let (found, high, open) = (smooth(0.0, 0.10, t) * smooth(0.26, 0.18, t), smooth(0.18, 0.30, t), smooth(OPENS, OPENS + 0.16, t));
    let run = t * 17.0;
    let wild = arm(1.75 + 0.45 * run.sin(), 0.0, 0.25);
    let hold = arm(mix(2.30, 1.72, open), 0.0, mix(-0.05, 0.28, open));
    // First it looks up at them, then it is proud, and then it looks around.
    let up = smooth(OPENS, OPENS + 0.15, t) * smooth(1.5, 1.2, t);
    let proud = smooth(1.2, 1.5, t) * smooth(2.9, 2.6, t);
    let see = smooth(2.7, 3.2, t);
    let calm = Face { mouth: Mouth { open: 0.22, ..Mouth::default() }, blush: 1.25, gaze: v(0.55 * swing(t, 3.7), 0.55) * see, ..Face::default() };
    let look = Face { gaze: v(0.0, -0.95), brows: v(0.8, 0.2), mouth: Mouth { smile: 0.4, open: 0.40, wide: 0.9 }, ..Face::default() };
    let face = surprised().to(&calm, open).to(&look, up).to(&Face { ..content() }, if proud > 0.5 { 1.0 } else { 0.0 });
    let legs = |i: f32| (t * 3.1 + i * PI).sin();
    Pose {
        size: v(1.0 - 0.03 * open, 1.0 + 0.04 * open),
        head: v(0.30 * swing(t, 3.7) * see, -0.24 * up + 0.14 * see),
        nod: v(0.0, -1.0 * open),
        tilt: -0.35 * aside * open + 0.08 * proud,
        arms: [wild.to(&hold, high), wild.to(&arm(0.05, -1.15, 0.30), found).to(&hold, high)],
        feet: [foot(mix(4.0 * run.cos(), 2.0 + 2.5 * legs(0.0), open), mix(1.0 + 3.0 * run.sin(), -2.2 + legs(0.0), open), 0.30), foot(mix(-4.0 * run.cos(), 2.0 + 2.5 * legs(1.0), open), mix(1.0 - 3.0 * run.sin(), -2.2 + legs(1.0), open), 0.30)],
        ears: [-0.5 * (1.0 - open), 0.5 * (1.0 - open)],
        curl: -0.4 * (1.0 - open),
        face,
        ..Pose::default()
    }
}

/// How long its shorts lie on its head when it is down.
pub const COVERED: f32 = 3.0;

/// It sees nothing, finds out why, lifts them, and puts them away.
pub fn covered(t: f32) -> Pose {
    let base = stand(t);
    let feels = smooth(0.25, 0.50, t) * smooth(1.15, 0.95, t);
    let takes = smooth(0.95, 1.20, t) * smooth(2.10, 1.85, t);
    let lifts = smooth(1.25, 1.50, t);
    let away = smooth(1.85, 2.10, t) * smooth(2.65, 2.40, t);
    let shy = smooth(2.05, 2.30, t);
    let hand = |i: usize| {
        let s = if i == 0 { 1.0 } else { -1.0 };
        let grope = arm(1.04 + 0.16 * swing(t, 0.55) * s, 0.75, 0.35);
        let hold = arm(1.52 + 0.14 * lifts, 0.0, 0.82 - 0.10 * lifts);
        let back = arm(0.10, -1.05, 0.25);
        base.arms[i].to(&grope, feels).to(&hold, takes).to(&back, away)
    };
    Pose {
        head: v(0.42 * swing(t - 0.25, 0.80) * feels, 0.06 * lifts * (1.0 - away)),
        tilt: 0.12 * shy * smooth(COVERED, COVERED - 0.3, t),
        arms: [hand(0), hand(1)],
        face: Face { open: [1.0, 1.0], gaze: v(0.35 * swing(t, 0.9) * lifts * (1.0 - shy), 0.0), brows: v(0.7 * lifts, 0.35 * lifts), blush: 1.0 + 0.8 * lifts, mouth: Mouth { smile: mix(0.25, 0.9, shy), open: 0.10 * (1.0 - shy), wide: mix(0.6, 0.85, shy) }, ..Face::default() },
        ..base
    }
}

/// Sits where it fell, and everything turns.
pub fn dazed(t: f32) -> Pose {
    let round = t * 5.2;
    Pose { tilt: 0.17 * round.sin(), nod: v(3.0 * round.sin(), 1.0 + 0.8 * round.cos()), head: v(0.14 * round.sin(), 0.08 * round.cos()), arms: [arm(0.25, 0.1, 0.0); 2], face: Face { dizzy: 1.0, mouth: Mouth { smile: 0.0, open: 0.32, wide: 0.9 }, ..Face::default() }, ..sit(t, false) }
}

/// How long it takes to lie down, and to sit up again.
pub const LIES: f32 = 2.4;
pub const RISES: f32 = 1.1;

/// One breath while it sleeps, in seconds.
pub const BREATH: f32 = 4.8;

/// Sleeps on its back, its head away from `side`. It sits down first, and lets
/// itself back; `t` is since when, `clock` goes on.
pub fn sleep(t: f32, clock: f32, side: f32, thick: f32) -> Stance {
    let mut s = lie(smooth(0.55, 1.75, t), smooth(1.35, 2.3, t), clock, side, thick);
    let wake = smooth(1.5, 0.9, t);
    s.pose.face = asleep(clock).to(&Face { open: [0.45; 2], mouth: Mouth { smile: 0.4, open: 0.0, wide: 0.7 }, ..Face::default() }, wake);
    s
}

/// Up again until it sits.
pub fn rise(t: f32, clock: f32, side: f32, thick: f32) -> Stance {
    let mut s = lie(smooth(0.85, 0.12, t), smooth(0.35, 0.0, t), clock, side, thick);
    s.pose.face = Face { open: [0.25 + 0.5 * smooth(0.5, 1.0, t); 2], mouth: Mouth { smile: 0.2, open: 0.12, wide: 0.6 }, brows: v(0.5, 0.2), ..Face::default() };
    s
}

/// `k` is how far it lies on its back, `rest` how much its legs and arms do,
/// and `thick` what it wears there.
fn lie(k: f32, rest: f32, clock: f32, side: f32, thick: f32) -> Stance {
    let b = breath(clock, BREATH);
    let sits = sit(clock, false);
    let lean = -side * FRAC_PI_2 * k;
    let up = mix(sits.up, -1.0, k);
    let size = v(mix(1.0, 0.965 + 0.022 * b, k), mix(1.0, 1.015, k));
    // The trunk rolls on the ground.
    let (sin, cos) = (lean.sin().abs(), lean.cos());
    let middle = 32.5 + up;
    let ground = ((26.0 * size.x * sin).hypot(22.5 * cos) - middle * cos - 0.8 * k + thick * sin).max(0.0);
    // Now and then it scratches its belly, and once a foot moves.
    let part = clock.rem_euclid(73.0);
    let itch = smooth(20.0, 20.5, part) * smooth(22.6, 22.1, part) * rest;
    let kick = smooth(37.0, 37.2, part) * smooth(38.0, 37.7, part) * rest * (clock * 19.0).sin();
    let roll = smooth(36.0, 37.0, part) * smooth(46.0, 44.5, part) * rest;
    // The one that is nearer to you.
    let near = if side > 0.0 { 0 } else { 1 };

    let mut feet = [foot(12.0, 0.0, 0.10); 2];
    feet[near] = feet[near].to(&foot(-15.5, -4.5 + 1.2 * kick, 0.0), rest);
    feet[1 - near] = feet[1 - near].to(&foot(-9.0 + 3.0 * kick, 1.5, 0.0), rest);
    let mut pose = Pose {
        turn: side * mix(0.95, 1.22, k),
        head: v(-side * mix(0.55, 0.42 + 0.30 * roll, k), mix(0.10, -0.06, k)),
        // Its head lies on the ground itself.
        nod: v(side * (2.6 - 0.85 * thick) * k, mix(1.5, 2.5, k)),
        lean,
        size,
        up,
        ground,
        arms: [arm(-0.10, 0.34, 0.10); 2],
        feet,
        ears: [0.15 * k, -0.15 * k],
        curl: side * 0.30 * k,
        // Nobody sleeps under an umbrella.
        busy: smooth(0.0, 0.3, k),
        ..Pose::default()
    };
    // Both hands rest on its belly.
    let rub = itch * swing(clock, 0.23);
    let on_belly = [(near, v(side * 19.0, -31.0 - up + 2.6 * rub), arm(-0.62, 0.95, 0.30)), (1 - near, v(side * 27.5, -36.0 - up), arm(-0.70, 1.10, 0.70))];
    for (i, to, like) in on_belly {
        let there = reaching(i, &pose, to, like);
        pose.arms[i] = pose.arms[i].to(&there, rest);
    }
    Stance { pose, lift: ground, aside: side * (middle * sin - 16.0 * k), ..Stance::default() }
}

/// To the beat: `beat` counts them, a new figure comes every eight.
pub fn dance(beat: f32) -> Stance {
    let (hit, sway) = ((beat * PI).sin().abs(), (beat * PI).sin());
    let joy = Face { mouth: Mouth { open: 0.30 + 0.12 * hit, ..Mouth::default() }, blush: 1.2, ..Face::default() };
    let base = Pose { up: -2.2 + 3.4 * hit, size: v(1.03 - 0.05 * hit, 0.96 + 0.06 * hit), curl: 0.18 * sway, tail: 0.5 * sway, ears: [0.12 * sway; 2], face: joy, ..Pose::default() };
    let tap = |i: usize| if (sway > 0.0) == (i == 0) { foot(3.0 * hit, 4.0 * hit, 0.0) } else { foot(0.0, 0.0, 0.0) };
    match (beat / 8.0) as i64 % 4 {
        // From one foot to the other, with its arms out.
        0 => Stance { pose: Pose { lean: 0.09 * sway, tilt: -0.14 * sway, arms: [arm(0.8 + 0.5 * sway, 0.0, 0.5), arm(0.8 - 0.5 * sway, 0.0, 0.5)], feet: [tap(0), tap(1)], ..base }, aside: 3.5 * sway, ..Stance::default() },
        // Arms up, and hips to the sides.
        1 => Pose { turn: 0.42 * sway, head: v(-0.3 * sway, 0.0), arms: [arm(1.9 + 0.25 * hit, 0.0, 0.3), arm(1.9 + 0.25 * hit, 0.0, 0.3)], feet: [tap(0), tap(1)], face: content(), ..base }.into(),
        // Jumps, and claps above its head.
        2 => Stance { pose: Pose { arms: [arm(1.1 + 1.0 * hit, 0.0, 0.5 * hit); 2], feet: [foot(0.0, 0.0, 0.0); 2], tilt: 0.10 * (beat * PI * 0.5).sin(), ..base }, lift: 8.0 * hit, ..Stance::default() },
        // Once around itself in four beats.
        _ => Pose { turn: (beat % 4.0) / 4.0 * TAU, arms: [arm(0.95 + 0.2 * hit, 0.0, 0.2), arm(0.95 + 0.2 * hit, 0.0, 0.2)], feet: [tap(0), tap(1)], ..base }.into(),
    }
}

/// How long something takes that it shows.
pub fn long(show: Show) -> f32 {
    match show {
        Show::Wave => 2.6,
        Show::Look => 3.4,
        Show::Stretch | Show::Love | Show::Kiss => 2.4,
        Show::Yawn => 2.8,
        Show::Scratch | Show::Clap | Show::Bow => 2.0,
        Show::Hop => 1.3,
        Show::Laugh => 1.9,
        Show::Shake => 0.9,
        Show::Think | Show::Wash | Show::Sulk => 3.6,
        Show::Knock => 4.1,
        Show::Eat(_) => 3.8,
        Show::Ball => 6.0,
        Show::Rummage(_) => paper::RUMMAGE,
        Show::Fold(_) => paper::FOLD,
        Show::Note(n) => note::when(n, note::LONG),
        Show::Spin => 1.7,
        Show::Flip => 1.0,
        _ => stunts::long(show).max(habits::long(show)),
    }
}

/// How often a second it hits the ball.
pub const BALL: f32 = 1.1;
/// When its hand hits the glass.
pub const KNOCKS: [f32; 3] = [0.85, 1.27, 1.69];

pub fn show(what: Show, t: f32) -> Stance {
    let all = long(what);
    let k = bell(t, all, 0.35);
    let open = |open: f32| Mouth { open, ..Mouth::default() };
    let base = stand(t);
    match what {
        Show::Wave => Pose { tilt: 0.10 * k, arms: [base.arms[0], arm(1.40 * k, 0.0, (0.95 + 0.42 * swing(t, 0.46)) * k)], face: Face { mouth: open(0.34 * k), blush: 1.2, ..Face::default() }, ..base }.into(),
        Show::Look => { let far = swing(t, all) * k; Pose { turn: 0.25 * far, head: v(0.55 * far, -0.06), face: Face { gaze: v(0.8 * far, -0.1), ..Face::default() }, ..base }.into() }
        Show::Stretch => Pose { arms: [arm(2.15 * k, 0.0, 0.15 * k); 2], size: v(1.0 - 0.03 * k, 1.0 + 0.06 * k), up: 2.0 * k, head: v(0.0, -0.18 * k), fluff: 1.0 + 0.10 * k, face: Face { open: [1.0 - k; 2], mouth: open(0.25 * k), ..Face::default() }, ..base }.into(),
        Show::Yawn => { let wide = smooth(0.35, 1.0, t) * smooth(all, all - 0.8, t); Pose { head: v(0.0, -0.16 * wide), nod: v(0.0, -1.5 * wide), size: v(1.0, 1.0 + 0.025 * wide), arms: [arm(0.45 * wide, 0.0, 0.4 * wide); 2], face: Face { open: [1.0 - wide; 2], arch: -0.2, mouth: Mouth { smile: 0.0, open: wide, wide: 1.25 }, ..Face::default() }, ..base }.into() }
        Show::Scratch => Pose { tilt: -0.16 * k, arms: [arm(1.72 * k, 0.0, (0.72 + 0.16 * swing(t, 0.13)) * k), base.arms[1]], face: Face { open: [1.0 - k, 1.0 - 0.35 * k], ..Face::default() }, ..base }.into(),
        Show::Hop => { let p = (t / 0.62).fract(); let high = (p * PI).sin(); Stance { pose: Pose { size: v(1.05 - 0.10 * high, 0.93 + 0.13 * high), arms: [arm(0.5 + 1.2 * high, 0.0, 0.3); 2], curl: 0.3 * (p * PI).cos(), face: Face { mouth: open(0.5), blush: 1.3, ..content() }, ..base }, lift: 13.0 * high * smooth(all, all - 0.1, t), ..Stance::default() } }
        Show::Laugh => Pose { up: 1.5 * swing(t, 0.24) * k, tilt: 0.09 * swing(t, 1.2) * k, head: v(0.0, -0.10 * k), arms: [arm(-0.05, 0.75 * k, 0.35 * k); 2], face: laughing(t), ..base }.into(),
        Show::Shake => { let s = swing(t, 0.15) * bell(t, all, 0.2); Pose { turn: 0.42 * s, head: v(0.22 * s, 0.10), fluff: 1.0 + 0.28 * k, arms: [arm(0.35 * k, 0.0, 0.0); 2], wind: v(-4.0 * s, 0.0), face: Face { open: [0.0; 2], arch: -0.2, mouth: Mouth { smile: 0.4, ..Mouth::default() }, ..Face::default() }, ..base }.into() }
        Show::Think => Pose { tilt: 0.14 * k, head: v(0.18 * k, -0.14 * k), arms: [arm(-0.95 * k, 1.05 * k, -0.25 * k), arm(-1.00 * k, 2.12 * k, -0.15 * k)], face: Face { gaze: v(0.7 * k, -0.75 * k), brows: v(0.6 * k, 0.1), mouth: Mouth { smile: 0.35, wide: 0.6, ..Mouth::default() }, ..Face::default() }, ..base }.into(),
        Show::Sulk => Pose { turn: 0.55 * k, head: v(0.25 * k, 0.20 * k), nod: v(0.0, 1.5 * k), arms: [arm(-1.05 * k, 1.22 * k, -0.35 * k); 2], face: Face { open: [1.0 - 0.38 * k; 2], brows: v(-0.3 * k, -0.9 * k), mouth: Mouth { smile: mix(1.0, -0.9, k), wide: 0.7, ..Mouth::default() }, blush: 1.4, ..Face::default() }, ..base }.into(),
        Show::Love => Pose { tilt: 0.12 * swing(t, 1.4) * k, turn: 0.15 * swing(t, 1.4) * k, arms: [arm(-0.42 * k, 2.55 * k, 0.10 * k); 2], face: Face { blush: 1.6, ..content() }, ..base }.into(),
        // It comes near, its hand hits the glass three times, and then it waits
        // there with its nose on it.
        Show::Note(n) => note::pose(n, note::at(n, t)),
        Show::Knock => {
            let near = smooth(0.0, 0.55, t) * smooth(all, all - 0.55, t);
            let raised = smooth(0.25, 0.62, t) * smooth(2.25, 1.95, t);
            let waits = smooth(2.05, 2.40, t) * smooth(all - 0.15, all - 0.60, t);
            // Back slowly, and quickly to the glass.
            let hit = KNOCKS.iter().fold(0.0f32, |most, at| most.max(if t < *at { smooth(-0.12, 0.0, t - at).powi(2) } else { smooth(0.24, 0.03, t - at) }));
            let fist = arm(mix(0.10, -0.12, hit), mix(2.90, 1.85, hit), 0.10);
            let flat = arm(0.16 + 0.03 * swing(t, 0.95), 2.25, 0.35);
            let far = 0.36 * near + 0.05 * waits + 0.025 * hit * raised;
            Pose {
                size: v(1.0 + far, 1.0 + far),
                head: v(0.10 * raised * (1.0 - waits), 0.05 + 0.05 * hit * raised),
                tilt: -0.07 * raised + 0.10 * waits * smooth(2.7, 3.0, t),
                nod: v(0.0, 1.5 * hit * raised + 1.5 * waits),
                arms: [base.arms[0].to(&flat, waits), base.arms[1].to(&fist, raised).to(&flat, waits)],
                face: Face { open: [1.0 + 0.10 * near; 2], pupil: 1.0 + 0.10 * waits, brows: v(0.8 * near, mix(0.0, 0.25, waits) - 0.25 * raised), mouth: Mouth { smile: mix(0.6, 1.0, waits), open: 0.10 * raised + 0.30 * waits, wide: 0.9 }, blush: 1.0 + 0.25 * waits, ..Face::default() },
                ..base
            }.into()
        }
        // Both hands bring it to the mouth. It is chewed, with full cheeks.
        Show::Eat(_) => { let bite = if t < all - 0.6 { swing(t, 0.36).max(0.0) } else { 0.0 }; Pose { tilt: 0.05 * swing(t, 0.72) * k, arms: [arm(-0.57 * k, (1.73 + 0.13 * bite) * k, -0.50 * k); 2], face: Face { open: [1.0 - 0.75 * k; 2], squint: 0.4 * k, blush: 1.5, mouth: open(0.42 * bite * k), ..Face::default() }, ..base }.into() }
        Show::Wash => { let rub = swing(t, 0.42); Pose { tilt: 0.10 * rub * k, turn: 0.18 * swing(t, 1.7) * k, arms: [arm((1.55 + 0.30 * rub) * k, 0.0, 0.85 * k), arm((1.55 - 0.30 * rub) * k, 0.0, 0.85 * k)], fluff: 1.0 - 0.12 * k, face: Face { open: [0.0; 2], mouth: open(0.15), ..Face::default() }, ..base }.into() }
        // The ball goes up and down between its hands.
        Show::Ball => { let p = (t * BALL).fract(); let hit = smooth(0.80, 1.0, p) + smooth(0.22, 0.0, p); let up = 1.0 - (p * 2.0 - 1.0).powi(2); Pose { head: v(0.0, -0.34 * up * k), up: 2.0 * hit * k, arms: [arm(-0.62 * k, (1.30 + 0.42 * hit) * k, -0.10 * k); 2], face: Face { gaze: v(0.0, mix(0.2, -1.0, up) * k), mouth: open(0.30 * k), ..Face::default() }, ..base }.into() }
        Show::Rummage(_) => paper::rummage(t, 1.0, -paper::BASKET.y, false),
        Show::Fold(what) => paper::fold(what, t),
        Show::Bow => Pose { head: v(0.0, 0.62 * k), nod: v(0.0, 7.0 * k), size: v(1.0 + 0.03 * k, 1.0 - 0.06 * k), arms: [arm(-0.95 * k, 1.0 * k, -0.2 * k), arm(0.75 * k, 0.0, 0.1)], face: Face { open: [1.0 - k; 2], ..Face::default() }, ..base }.into(),
        Show::Clap => { let hit = swing(t, 0.30).max(0.0); Pose { up: 1.4 * hit * k, arms: [arm((-0.18 - 0.55 * hit) * k, 1.70 * k, (-0.10 - 0.42 * hit) * k); 2], face: Face { mouth: open(0.45 * k), blush: 1.2, ..content() }, ..base }.into() }
        Show::Spin => Pose { turn: TAU * smooth(0.15, all - 0.2, t), arms: [arm(1.0 * k, 0.0, 0.1); 2], up: 2.5 * k, tilt: 0.08 * k, face: Face { mouth: open(0.45 * k), ..content() }, ..base }.into(),
        // Over backwards, with a run-up in its knees.
        Show::Flip => { let p = ((t - 0.22) / 0.62).clamp(0.0, 1.0); let (knees, high) = (smooth(0.0, 0.18, t) * smooth(0.30, 0.20, t), (p * PI).sin()); Stance { pose: Pose { size: v(1.0 + 0.08 * knees - 0.04 * high, 1.0 - 0.15 * knees - 0.10 * high), up: -4.0 * knees, arms: [arm(0.4 + 1.2 * high, 0.0, 0.8 * high); 2], face: Face { mouth: open(0.6), ..content() }, ..base }, lift: 46.0 * high, over: -TAU * smooth(0.05, 0.95, p), ..Stance::default() } }
        // A hand to the mouth, and then to you.
        Show::Kiss => { let (at, away) = (smooth(0.1, 0.5, t) * smooth(1.15, 0.9, t), smooth(0.95, 1.3, t) * smooth(all, all - 0.4, t)); Pose { tilt: 0.12 * k, arms: [base.arms[0], arm(-1.05 * at + 0.15 * away, 2.40 * at + 1.75 * away, -0.15 * at + 0.1 * away)], face: Face { open: [1.0 - at, 1.0 - 0.9 * at.max(0.9 * away)], mouth: Mouth { smile: mix(1.0, 0.2, at), open: 0.25 * at, wide: mix(1.0, 0.45, at) }, blush: 1.5, ..Face::default() }, ..base }.into() }
        _ if habits::long(what) > 0.0 => habits::show(what, t),
        _ => stunts::show(what, t, 1.0),
    }
}

/// Where something looks that wants to see a place so far away, in units: the
/// eyes go first, and the head follows as far as it can.
pub fn toward(far: V2) -> (V2, V2) {
    let to = far * (1.0 / (far.len() + 90.0));
    (to, v(to.x * 0.46, to.y * 0.30))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wish::{Bin, Food, Paper};

    const ALL: [Show; 36] = [Show::Note(0), Show::Snow, Show::Shiver, Show::Fire, Show::Trim, Show::Blow, Show::Groom, Show::Dust, Show::Peekaboo, Show::Drum, Show::Butterfly, Show::Bubbles, Show::Juggle, Show::Ache, Show::Rummage(Bin::Own), Show::Fold(Paper::Plane), Show::Wave, Show::Look, Show::Stretch, Show::Yawn, Show::Scratch, Show::Hop, Show::Laugh, Show::Shake, Show::Think, Show::Sulk, Show::Love, Show::Knock, Show::Eat(Food::Milk), Show::Wash, Show::Ball, Show::Bow, Show::Clap, Show::Spin, Show::Flip, Show::Kiss];

    #[test]
    fn every_show_moves_softly_and_ends_at_rest() {
        for what in ALL {
            let steps = (long(what) * 120.0) as usize;
            let mut before = show(what, 0.0);
            for i in 1..=steps {
                let now = show(what, i as f32 / 120.0);
                assert!(now.pose.is_sound() && (now.lift - before.lift).abs() < 3.0 && now.lift > -0.01, "{what:?}");
                before = now;
            }
            assert!(before.lift.abs() < 1.5, "{what:?} ends on the ground: {}", before.lift);
            let whole = before.over / TAU;
            assert!((whole - whole.round()).abs() < 0.02, "{what:?} ends upright");
        }
    }

    #[test]
    fn a_foot_on_the_ground_stays_where_it_is() {
        for fast in [false, true] {
            for i in 0..200 {
                let way = i as f32 * 0.31;
                let (a, b) = (walk(way, 1.0, fast), walk(way + 0.2, 1.0, fast));
                for n in [0, 1] {
                    if a.feet[n].up == 0.0 && b.feet[n].up == 0.0 {
                        let slid = b.feet[n].forward + 0.2 - a.feet[n].forward;
                        assert!(slid.abs() < 0.02, "foot {n} at {way} slid by {slid}");
                    }
                }
                assert!(a.feet.iter().any(|f| f.up == 0.0), "one of them is always on the ground");
            }
        }
    }

    #[test]
    fn it_looks_to_where_something_is() {
        let ((eyes, head), (far, _)) = (toward(v(300.0, -100.0)), toward(v(3000.0, -1000.0)));
        assert!(eyes.x > 0.5 && eyes.y < 0.0 && head.x > 0.2 && far.x > eyes.x && far.len() < 1.0);
        assert_eq!(toward(v(0.0, 0.0)).0, v(0.0, 0.0));
    }
}
