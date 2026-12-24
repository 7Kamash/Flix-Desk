//! What it tries with its whole body: somersaults, a wheel and a roll, which go
//! well or not, a foot that slides away, and small things it shows off with.
//! `t` is in seconds since that began, and `side` where it looks: -1 is left.
use super::figure::{self, reaching, HEAD, NECK, TRUNK};
use super::moves::{arm, bell, content, dazed, foot, laughing, sit, stand, surprised, swing, Stance};
use super::pose::{Arm, Face, Foot, Mouth, Pose};
use crate::geom::{mix, smooth, v, V2};
use crate::wish::{Lands, Show, Stunt};
use std::f32::consts::{PI, TAU};

/// What it turns over about, from between its feet.
pub const MIDDLE: V2 = v(0.0, -48.0);

/// How far the lowest part of it is below its feet, when it is turned over by
/// `over` about its middle and leans as the pose has it. `hat` is how far that
/// goes above the middle of its head, and `thick` what it wears around it.
pub fn rests(pose: &Pose, over: f32, hat: f32, thick: f32) -> f32 {
    let angle = over + pose.lean;
    // The lowest place of something oval that is turned by so much itself.
    let low = |at: V2, half: V2, own: f32| {
        let (half, (s, c)) = (half.times(pose.size), (angle + own).sin_cos());
        at.times(pose.size).turned(angle).y + (half.x * s).hypot(half.y * c)
    };
    let neck = v(0.0, NECK - pose.up) + pose.nod * 0.5;
    let head = HEAD.0 + pose.nod + v(0.0, -pose.up);
    let on_neck = |p: V2| neck + (p - neck).turned(pose.tilt);
    let round = |half: V2| half + v(thick, 0.0);
    let (s, c) = pose.turn.sin_cos();
    let feet = [-13.6f32, 13.6].into_iter().zip(&pose.feet).map(|(x, f)| {
        // One that hangs over an edge is before it.
        let at = v(x * c + (1.5 + f.forward) * s, -f.up.max(0.0) - 4.5);
        low(at, v(7.5, 4.5), 0.0)
    });
    // It stands on its hands only with its arms stretched.
    let hands = [0, 1].into_iter().map(|i| low(figure::hand(i, pose), v(4.5, 4.5), 0.0) - 24.0 * smooth(0.30, 0.05, pose.arms[i].more)).filter(|_| pose.arms.iter().any(|a| a.more > 0.05));
    // In its fur it lies a little deeper.
    let all = [low(TRUNK.0 + v(0.0, -pose.up), round(TRUNK.1), 0.0) - 0.8, low(on_neck(head), HEAD.1, pose.tilt) - 0.8, low(on_neck(head + v(0.0, 6.0 - hat)), v(6.0, 6.0), 0.0)];
    all.into_iter().chain(feet).chain(hands).fold(f32::MIN, f32::max)
}

/// When it takes off, or begins to roll, and when it is down again.
pub fn flight(stunt: Stunt) -> (f32, f32) {
    match stunt {
        Stunt::Front => (0.36, 1.04),
        Stunt::Back => (0.38, 1.08),
        Stunt::Wheel => (0.36, 1.24),
        Stunt::Roll => (0.34, 1.10),
    }
}

/// What comes after that: how long it is, and from when on it is upright again
/// and can do something else.
fn after(lands: Lands) -> (f32, f32) {
    match lands {
        Lands::Feet => (1.75, 0.20),
        Lands::Seat => (3.0, 0.45),
        Lands::Belly => (3.6, 2.55),
        Lands::Head => (4.2, 1.95),
    }
}

/// How long it takes until a foot that slides has it down, or it stands again.
const SLIDES: f32 = 0.62;
const CATCHES: f32 = 1.05;
/// When it sneezes, and when it is down from each of its jumps.
const SNEEZES: f32 = 1.16;
const JUMPS: [(f32, f32, f32); 3] = [(0.18, 0.58, 24.0), (0.66, 1.06, 26.0), (1.16, 1.70, 40.0)];

pub fn long(show: Show) -> f32 {
    match show {
        Show::Stunt(stunt, lands) => flight(stunt).1 + after(lands).0,
        Show::Slip(true) => 3.3,
        Show::Slip(false) => 2.1,
        Show::Joy => 2.3,
        Show::Whirl => 4.1,
        Show::PushUps => 5.0,
        Show::Moonwalk => 3.6,
        Show::Sneeze => 2.9,
        Show::Balance => 3.9,
        _ => 0.0,
    }
}

/// Until when nothing can come between, for it is in the air or lies there.
pub fn bound(show: Show) -> f32 {
    match show {
        Show::Stunt(stunt, lands) => flight(stunt).1 + after(lands).1,
        Show::Flip => 0.86,
        Show::Slip(true) => SLIDES + 0.35,
        Show::Slip(false) => CATCHES,
        Show::Joy => JUMPS[2].1,
        Show::PushUps => long(show) - 0.7,
        _ => 0.0,
    }
}

/// When it hits what is below it, and how much that squashes it.
pub fn hits(show: Show) -> [(f32, f32); 3] {
    let none = (-1.0, 0.0);
    match show {
        Show::Stunt(stunt, lands) => {
            let down = flight(stunt).1;
            match lands {
                Lands::Feet => [(down, 3.0), none, none],
                Lands::Seat => [(down, 4.5), (down + 0.30, 2.0), none],
                Lands::Belly => [(down, 2.5), none, none],
                Lands::Head => [(down, 3.5), (down + 1.66, 3.0), none],
            }
        }
        Show::Slip(true) => [(SLIDES, 4.5), (SLIDES + 0.26, 1.8), none],
        Show::Slip(false) => [(CATCHES, 1.2), none, none],
        Show::Joy => JUMPS.map(|(_, down, _)| (down, 1.8)),
        Show::Sneeze => [(SNEEZES, -3.0), none, none],
        Show::Whirl => [(2.12, 1.0), none, none],
        Show::PushUps => [(3.10, -2.0), none, none],
        _ => [none; 3],
    }
}

/// Since when stars go around its head. They go once around in the time that
/// they are there.
pub fn stars(show: Show, t: f32) -> Option<f32> {
    let (from, secs) = match show {
        Show::Stunt(stunt, lands) => (flight(stunt).1 + match lands { Lands::Feet => return None, Lands::Seat => 0.05, Lands::Belly => 0.10, Lands::Head => 1.70 }, 1.6),
        Show::Whirl => (2.05, 1.5),
        _ => return None,
    };
    (from..from + secs).contains(&t).then(|| (t - from) / secs * 2.3)
}

/// How far it has gone by then to where it looks, in units; a slip counts from
/// 0 to 1.
pub fn way(show: Show, t: f32) -> f32 {
    match show {
        Show::Stunt(stunt, lands) => {
            let (up, down) = flight(stunt);
            let (p, e) = (((t - up) / (down - up)).clamp(0.0, 1.0), t - down);
            let slides = smooth(0.0, 0.42, e);
            match (stunt, lands) {
                (Stunt::Front, Lands::Feet) => 46.0 * p,
                (Stunt::Front, _) => 42.0 * p + 9.0 * slides,
                (Stunt::Back, Lands::Belly) => -34.0 * p + 6.0 * slides,
                (Stunt::Back, _) => -36.0 * p - 9.0 * slides,
                (Stunt::Wheel, Lands::Head) => 84.0 * eased(p, 0.5) + 40.0 * smooth(1.24, 1.66, e),
                (Stunt::Wheel, _) => 168.0 * eased(p, 0.5) + 10.0 * slides,
                (Stunt::Roll, Lands::Head) => 62.0 * eased(p, 0.6) + 34.0 * smooth(1.24, 1.66, e),
                (Stunt::Roll, _) => 150.0 * eased(p, 0.6) + 14.0 * slides,
            }
        }
        Show::Slip(falls) => { let k = (t / if falls { 1.15 } else { CATCHES }).clamp(0.0, 1.0); 1.0 - (1.0 - k) * (1.0 - k) }
        Show::Moonwalk => -84.0 * mix((t - 0.45) / 2.05, smooth(0.45, 2.5, t), 0.5).clamp(0.0, 1.0),
        Show::Sneeze => -24.0 * smooth(SNEEZES, SNEEZES + 0.30, t),
        _ => 0.0,
    }
}

/// How far it can go, to know whether there is room for that.
pub fn far(show: Show) -> f32 {
    match show {
        Show::Slip(_) => 0.0,
        _ => way(show, long(show)),
    }
}

/// Evenly, and by a part `soft` of that slowly at both ends.
fn eased(p: f32, soft: f32) -> f32 {
    mix(p, smooth(0.0, 1.0, p), soft)
}

/// All of these but for their way: that is the body's.
pub fn show(what: Show, t: f32, side: f32) -> Stance {
    let mut s = match what {
        Show::Stunt(what, lands) => stunt(what, lands, t, side),
        Show::Slip(true) => falls(t, side),
        Show::Slip(false) => catches(t, side),
        Show::Joy => joy(t, side),
        Show::Whirl => whirl(t, side),
        Show::PushUps => push_ups(t, side),
        Show::Moonwalk => moonwalk(t, side),
        Show::Sneeze => sneeze(t, side),
        Show::Balance => balance(t, side),
        _ => return stand(t).into(),
    };
    // What it has in its hands it puts away meanwhile.
    s.pose.busy = bell(t, long(what), 0.12);
    s.any = true;
    s
}

/// Rolled up, its knees at its belly and its chin on them.
fn tuck(side: f32) -> Pose {
    Pose {
        turn: side * 1.22,
        head: v(side * 0.10, 0.52),
        nod: v(side * 7.0, 13.0),
        up: -1.0,
        size: v(1.03, 0.94),
        arms: [arm(0.10, 1.05, 0.55); 2],
        feet: [foot(13.0, 13.0, 0.0), foot(11.0, 12.0, 0.0)],
        ears: [-0.25, 0.25],
        face: Face { open: [0.0; 2], arch: -0.35, squint: 0.4, mouth: Mouth { smile: 0.5, open: 0.12, wide: 0.7 }, ..Face::default() },
        ..Pose::default()
    }
}

/// Up it goes, as long as it can be.
fn stretched(side: f32) -> Pose {
    Pose { turn: side * 1.08, head: v(-side * 0.18, -0.14), size: v(0.95, 1.08), up: 1.0, arms: [arm(1.95, 0.35, 0.10); 2], feet: [foot(-3.0, 0.0, 0.0), foot(-1.0, 1.5, 0.0)], curl: -0.3, face: Face { open: [1.1; 2], brows: v(0.6, 0.0), mouth: Mouth { open: 0.45, ..Mouth::default() }, ..Face::default() }, ..Pose::default() }
}

/// Its feet look for the ground.
fn opened(side: f32) -> Pose {
    Pose { turn: side * 0.95, head: v(-side * 0.22, 0.20), size: v(0.98, 1.03), arms: [arm(1.25, 0.25, 0.10); 2], feet: [foot(5.0, 1.0, 0.0), foot(2.0, 0.0, 0.0)], curl: 0.25, face: Face { open: [1.1; 2], gaze: v(0.0, 0.7), mouth: Mouth { open: 0.35, ..Mouth::default() }, ..Face::default() }, ..Pose::default() }
}

/// Legs up and arms out, in the middle of a wheel.
fn spokes(side: f32) -> Pose {
    Pose {
        turn: side * 0.42,
        head: v(-side * 0.30, 0.0),
        nod: v(0.0, 8.0),
        size: v(0.98, 1.03),
        arms: [Arm { more: 0.42, ..arm(1.55, 0.0, 0.16) }; 2],
        feet: [foot(-15.0 * side, 1.0, 0.0), foot(15.0 * side, 1.0, 0.0)],
        face: Face { mouth: Mouth { open: 0.5, ..Mouth::default() }, blush: 1.2, ..content() },
        ..Pose::default()
    }
}

/// Bent low, `k` from 0 to 1, before it takes off.
fn ready(k: f32, side: f32, back: f32) -> Pose {
    Pose { turn: side * 0.95, head: v(-side * 0.25, 0.16 * k), size: v(1.0 + 0.09 * k, 1.0 - 0.17 * k), up: -6.0 * k, arms: [arm(0.25 * k, back * k, 0.1); 2], face: Face { brows: v(0.0, -0.45 * k), squint: 0.25 * k, mouth: Mouth { smile: 0.8, wide: 0.8, open: 0.0 }, ..Face::default() }, ..Pose::default() }
}

fn stunt(what: Stunt, lands: Lands, t: f32, side: f32) -> Stance {
    let (up, down) = flight(what);
    let (p, e) = (((t - up) / (down - up)).clamp(0.0, 1.0), t - down);
    // How far it is from upright, to where it looks, as it goes down; from
    // there on what it came down on says how it goes on.
    let backwards = what == Stunt::Back;
    let (begin, end) = (if backwards { TAU } else { 0.0 }, if backwards && lands != Lands::Head { 0.0 } else { TAU });
    if e > 0.0 {
        let mut s = match lands {
            Lands::Feet => feet(what, e, side),
            Lands::Seat => seat(e, side),
            Lands::Belly => belly(e, side),
            Lands::Head => head(e, side),
        };
        s.over = side * (end - begin + s.over);
        return s;
    }
    let to = end + match lands { Lands::Feet => 0.0, Lands::Seat => SEAT, Lands::Belly => BELLY, Lands::Head => -PI };
    let knees = smooth(0.0, up * 0.62, t);
    let off = smooth(up * 0.80, up + 0.03, t);
    let gone = smooth(0.0, 1.0, p);
    let (pose, soft, lift) = match what {
        Stunt::Front | Stunt::Back => {
            let k = smooth(0.06, 0.30, p) * smooth(0.98, 0.70, p);
            let back = if backwards { -0.95 } else { -0.70 };
            let first = ready(knees, side, back).to(&stretched(side), off);
            (first.to(&tuck(side), k).to(&opened(side), smooth(0.70, 0.95, p)), 0.62, 62.0 * 4.0 * p * (1.0 - p))
        }
        Stunt::Wheel => {
            // It lifts its arms, and one foot, and over it goes.
            let lifted = Pose { arms: [arm(1.75, 0.0, 0.10); 2], feet: [foot(0.0, 0.0, 0.0), foot(0.0, 0.0, 0.0)], turn: side * 0.30, size: v(0.98, 1.04), face: Face { mouth: Mouth { open: 0.35, ..Mouth::default() }, ..Face::default() }, ..Pose::default() };
            let first = stand(t).to(&lifted, smooth(0.0, 0.26, t));
            (first.to(&spokes(side), smooth(0.02, 0.26, p) * smooth(1.0, 0.80, p)), 0.50, 5.0 * (p * TAU).sin().abs() * (p * PI).sin())
        }
        Stunt::Roll => {
            // Its hands on the ground first, and its head between them.
            let low = Pose { nod: v(side * 9.0, 9.0), head: v(0.0, 0.45), arms: [arm(-0.10, 1.45, 0.0); 2], lean: 0.0, ..ready(1.0, side, 1.4) };
            let first = ready(knees, side, 0.6).to(&low, smooth(up * 0.45, up, t));
            (first.to(&tuck(side), smooth(0.0, 0.20, p) * smooth(1.0, 0.86, p)), 0.60, 0.0)
        }
    };
    let over = mix(begin, to, eased(p, if lands == Lands::Feet { soft } else { soft * 0.6 })) - begin;
    // It leans over a little before it goes.
    let leans = 0.16 * knees * (1.0 - off) * if backwards { -0.6 } else { 1.0 };
    let mut pose = pose;
    pose.lean = side * leans * (1.0 - gone);
    Stance { pose, lift, over: side * over, ..Stance::default() }
}

/// How far it is from upright when it comes down on these.
const SEAT: f32 = -0.50;
const BELLY: f32 = 1.36;

/// Well done: down it goes in its knees, and then it is proud.
fn feet(what: Stunt, e: f32, side: f32) -> Stance {
    let all = after(Lands::Feet).0;
    let (low, proud) = (smooth(0.0, 0.05, e) * smooth(0.36, 0.12, e), smooth(0.16, 0.40, e) * smooth(all, all - 0.35, e));
    let from = if what == Stunt::Wheel { 0.42 } else { 0.95 };
    let base = Pose { turn: side * from * smooth(0.40, 0.08, e), size: v(1.0 + 0.08 * low, 1.0 - 0.13 * low), up: -5.0 * low, arms: [arm(1.15 * low, 0.35 * low, 0.10); 2], ..stand(e) };
    let glad = Face { mouth: Mouth { open: 0.48, ..Mouth::default() }, blush: 1.35, ..content() };
    let high = Pose { size: v(0.985, 1.035), up: 1.5, head: v(0.0, -0.12), arms: [arm(1.72 + 0.05 * swing(e, 0.3), 0.0, 0.22); 2], face: glad, ..stand(e) };
    let show = match what {
        // A small bow, as they do.
        Stunt::Front => { let bows = smooth(0.78, 1.02, e) * smooth(1.62, 1.40, e); high.to(&Pose { head: v(0.0, 0.58), nod: v(0.0, 6.5), size: v(1.02, 0.95), arms: [arm(-0.92, 1.0, -0.2), arm(0.85, 0.0, 0.1)], face: Face { mouth: Mouth { open: 0.1, ..Mouth::default() }, ..content() }, ..stand(e) }, bows) }
        // One fist up, and it winks at you.
        Stunt::Back => { let winks = smooth(0.62, 0.70, e) * smooth(1.18, 1.08, e); let fist = arm(1.42 + 0.10 * swing(e, 0.40) * smooth(0.60, 0.40, e), 0.0, 0.80); Pose { tilt: -side * 0.13, turn: -side * 0.12, up: 1.0, size: v(1.0, 1.02), head: v(0.0, -0.06), arms: if side > 0.0 { [fist, arm(0.12, -0.20, 0.10)] } else { [arm(0.12, -0.20, 0.10), fist] }, face: Face { open: [1.0, 1.0 - winks], brows: v(0.4, 0.0), blush: 1.3, mouth: Mouth { open: 0.20 + 0.15 * winks, ..Mouth::default() }, ..Face::default() }, ..stand(e) } }
        Stunt::Wheel => high,
        // Dizzy from joy only.
        Stunt::Roll => Pose { arms: [arm(1.45 + 0.35 * swing(e, 0.36), 0.0, 0.45), arm(1.45 - 0.35 * swing(e, 0.36), 0.0, 0.45)], tilt: 0.08 * swing(e, 0.72), face: laughing(e), ..high },
    };
    let hop = if what == Stunt::Wheel { 7.0 * smooth(0.0, 0.1, e) * (((e - 0.55) / 0.34).clamp(0.0, 1.0) * PI).sin() } else { 0.0 };
    Stance { pose: base.to(&show, proud), lift: hop, ..Stance::default() }
}

/// How it looks when it went wrong: ashamed, but not for long.
fn shy(side: f32) -> Face {
    Face { open: [0.78; 2], gaze: v(side * 0.65, 0.45), brows: v(0.35, 0.55), blush: 1.9, mouth: Mouth { smile: 0.45, open: 0.0, wide: 0.6 }, ..Face::default() }
}

fn ouch() -> Face {
    Face { open: [0.0; 2], arch: -0.45, brows: v(-0.2, 0.7), mouth: Mouth { smile: -0.45, open: 0.42, wide: 1.0 }, blush: 1.2, ..Face::default() }
}

/// On its behind: its legs fly up, stars, and then it scratches its head.
fn seat(e: f32, side: f32) -> Stance {
    let all = after(Lands::Seat).0;
    let hit = smooth(0.0, 0.04, e) * smooth(0.30, 0.10, e);
    let legs = smooth(0.0, 0.06, e) * smooth(0.46, 0.20, e);
    let (gone, up) = (smooth(1.25, 1.50, e), smooth(all - 0.62, all - 0.10, e));
    let dizzy = Pose { arms: [arm(0.30, -0.35, 0.0), arm(0.30, -0.35, 0.0)], ..dazed(e) };
    let first = Pose { face: ouch(), arms: [arm(1.35, 0.3, 0.2); 2], tilt: 0.0, head: v(0.0, 0.1), nod: v(0.0, 2.5 * hit), ..dizzy };
    let hand = smooth(1.35, 1.60, e) * smooth(all - 0.45, all - 0.70, e);
    let scratches = arm(1.72, 0.0, 0.74 + 0.16 * swing(e, 0.17));
    let sits = sit(e, false);
    let sorry = Pose { tilt: -side * 0.15, head: v(side * 0.22, 0.08), arms: [sits.arms[0].to(&scratches, if side > 0.0 { hand } else { 0.0 }), sits.arms[1].to(&scratches, if side > 0.0 { 0.0 } else { hand })], face: shy(side), ..sits };
    let mut pose = first.to(&dizzy, smooth(0.22, 0.42, e)).to(&sorry, gone).to(&stand(e), up);
    pose.turn = side * mix(mix(1.0, 0.50, smooth(0.05, 0.5, e)), 0.0, up);
    pose.size = pose.size.times(v(1.0 + 0.10 * hit, 1.0 - 0.13 * hit));
    for (i, f) in pose.feet.iter_mut().enumerate() {
        *f = f.to(&foot(17.0, 15.0 - 3.0 * i as f32, 0.9), legs);
    }
    // Once more up, a little.
    let bounce = 7.0 * (((e - 0.08) / 0.22).clamp(0.0, 1.0) * PI).sin();
    Stance { pose, lift: bounce, over: SEAT * smooth(0.55, 0.06, e) - 0.05 * smooth(0.0, 0.3, e) * (1.0 - up), ..Stance::default() }
}

/// Flat on its belly. It looks up, and after a while it gets up.
fn belly(e: f32, side: f32) -> Stance {
    let all = after(Lands::Belly).0;
    let hit = smooth(0.0, 0.04, e) * smooth(0.34, 0.10, e);
    let (looks, up) = (smooth(0.95, 1.35, e), smooth(1.92, 2.50, e));
    let twitch = smooth(0.55, 0.60, e) * smooth(0.95, 0.85, e) * swing(e, 0.13);
    let flat = Pose {
        turn: side * 1.18,
        head: v(side * 0.05, 0.12),
        nod: v(side * 2.0, 1.0),
        size: v(0.93, 1.04),
        arms: [arm(1.80, -0.75, 0.0), arm(1.95, -0.60, 0.0)],
        feet: [foot(-7.0, 1.0 + 3.0 * twitch, 0.0), foot(-4.0, 2.0 - 1.0 * twitch, 0.0)],
        face: ouch(),
        ..Pose::default()
    };
    // Its head up and to you, its chin on its hands.
    let see = Pose {
        head: v(-side * 0.86, -0.10 + 0.03 * swing(e, 0.8)),
        tilt: -side * (0.98 + 0.05 * swing(e, 1.1)),
        nod: v(-side * 2.0, 2.0),
        arms: [arm(1.35, 1.25, 0.35), arm(1.35, 1.25, 0.35)],
        face: Face { dizzy: smooth(1.55, 1.45, e), ..Face { mouth: Mouth { smile: -0.1, open: 0.25, wide: 0.8 }, ..Face::default() } }.to(&shy(-side), smooth(1.50, 1.70, e)),
        ..flat
    };
    // It pushes itself up, and then it brushes its belly.
    let rises = Pose { turn: side * 1.0, head: v(-side * 0.25, 0.10), nod: v(side * 3.0, 2.0), arms: [arm(0.10, 1.45, 0.0); 2], feet: [foot(5.0, 0.0, 0.0), foot(-3.0, 0.0, 0.0)], up: -4.0, face: Face { squint: 0.6, brows: v(0.0, -0.4), mouth: Mouth { smile: 0.2, open: 0.0, wide: 0.7 }, ..Face::default() }, ..Pose::default() };
    let rub = swing(e, 0.28);
    let brush = Pose { head: v(0.0, 0.34), arms: [arm(-0.62 + 0.12 * rub, 1.05, -0.10), arm(-0.62 - 0.12 * rub, 1.05, -0.10)], turn: side * 0.18, face: Face { gaze: v(0.0, 0.7), blush: 1.6, mouth: Mouth { smile: 0.55, open: 0.0, wide: 0.7 }, ..Face::default() }, ..stand(e) };
    let brushes = smooth(2.52, 2.78, e) * smooth(all, all - 0.28, e);
    let mut pose = flat.to(&see, looks).to(&rises, smooth(1.86, 2.12, e)).to(&stand(e), smooth(2.22, 2.62, e)).to(&brush, brushes);
    pose.size = pose.size.times(v(1.0 - 0.14 * hit, 1.0 + 0.07 * hit));
    for a in &mut pose.arms {
        *a = a.to(&arm(2.20, -0.35, 0.0), hit);
    }
    let bounce = 5.0 * (((e - 0.10) / 0.20).clamp(0.0, 1.0) * PI).sin();
    Stance { pose, lift: bounce, over: mix(mix(BELLY, 1.50, smooth(0.0, 0.10, e)), 0.0, up), ..Stance::default() }
}

/// Head first. It kicks with its legs, falls over on its back, and has to
/// laugh about that.
fn head(e: f32, side: f32) -> Stance {
    let all = after(Lands::Head).0;
    let (hit, falls) = (smooth(0.0, 0.04, e) * smooth(0.32, 0.10, e), smooth(1.18, 1.66, e));
    let kick = smooth(0.12, 0.30, e) * smooth(1.42, 1.22, e);
    let leg = |i: f32| ((e * 17.0) + i * PI).sin() * kick;
    let stands = Pose {
        turn: side * 0.62,
        head: v(-side * 0.35, -0.16),
        nod: v(0.0, 6.0),
        size: v(1.02, 0.97),
        arms: [Arm { more: 0.40, ..arm(1.70, 0.10, 0.20 + 0.10 * leg(0.0)) }, Arm { more: 0.40, ..arm(1.70, 0.10, 0.20 + 0.10 * leg(1.0)) }],
        feet: [foot(9.0 * leg(0.0), 3.0 + 4.0 * leg(0.0), 0.0), foot(9.0 * leg(1.0), 3.0 + 4.0 * leg(1.0), 0.0)],
        ears: [0.3, -0.3],
        face: ouch().to(&Face { brows: v(1.0, 0.6), mouth: Mouth { smile: -0.1, open: 0.40, wide: 0.75 }, ..surprised() }, smooth(0.18, 0.30, e)),
        ..Pose::default()
    };
    let (laughs, up) = (smooth(2.72, 2.95, e), smooth(all - 0.62, all - 0.12, e));
    let dizzy = Pose { arms: [arm(0.30, -0.35, 0.0); 2], ..dazed(e) };
    let laugh = Pose { tilt: 0.09 * swing(e, 1.2), head: v(0.0, -0.10), arms: [arm(-0.05, 0.75, 0.35); 2], up: -8.4 + 1.2 * swing(e, 0.24), face: laughing(e), ..sit(e, false) };
    let mut pose = stands.to(&tuck(side), 0.65 * smooth(1.10, 1.36, e) * smooth(1.70, 1.45, e)).to(&dizzy, smooth(1.45, 1.78, e)).to(&laugh, laughs).to(&stand(e), up);
    if falls > 0.0 {
        pose.turn = side * mix(mix(0.62, 1.0, falls * smooth(2.0, 1.66, e)), mix(0.42, 0.0, up), smooth(1.66, 2.0, e));
    }
    pose.size = pose.size.times(v(1.0 + 0.11 * hit, 1.0 - 0.14 * hit));
    let legs = smooth(1.40, 1.66, e) * smooth(2.10, 1.80, e);
    for f in &mut pose.feet {
        *f = f.to(&foot(17.0, 13.0, 0.9), legs);
    }
    let wobble = 0.13 * swing(e, 0.62) * smooth(0.1, 0.5, e) * (1.0 - falls);
    let over = mix(-PI + wobble, -0.42, falls * falls) + 0.42 * smooth(1.70, 2.05, e);
    Stance { pose, over, ..Stance::default() }
}

/// Its arms go around like a windmill, and its feet find nothing to hold on
/// to; `much` is how much of that there is.
fn rows(t: f32, side: f32, much: f32) -> Pose {
    let run = t * 22.0;
    // One is up in front while the other one is down behind.
    let row = |i: f32| { let (s, c) = (run * 0.62 + i * PI).sin_cos(); Arm { more: 0.22 * much, ..arm(0.30 + 0.95 * much * (0.5 + 0.5 * s), (0.9 + 1.5 * c) * much, 0.10) } };
    // At first one of them is gone in front of it, and then both run.
    let gone = smooth(0.0, 0.07, t) * smooth(0.36, 0.22, t);
    let slide = |i: f32| foot(12.0 * much * (run + i * PI).cos(), 6.0 * much * (run + i * PI).sin().max(0.0), 0.0);
    let ahead = if side > 0.0 { 0 } else { 1 };
    let mut feet = [slide(0.0), slide(1.0)];
    feet[ahead] = feet[ahead].to(&foot(21.0, 9.0, 0.35), gone * much);
    feet[1 - ahead] = feet[1 - ahead].to(&foot(-6.0, 0.0, 0.0), gone * much);
    Pose {
        turn: side * 1.0,
        head: v(-side * 0.40, 0.05),
        up: 1.5 * much,
        arms: [row(0.0), row(1.0)],
        feet,
        ears: [-0.35 * much, 0.35 * much],
        curl: 0.35 * much * run.sin(),
        fluff: 1.0 + 0.12 * much,
        face: Face { brows: v(1.0, 0.7), mouth: Mouth { smile: -0.25, open: 0.55, wide: 1.0 }, ..surprised() },
        ..Pose::default()
    }
}

/// A foot slides away, and down it goes. Then it looks what that was.
fn falls(t: f32, side: f32) -> Stance {
    let all = long(Show::Slip(true));
    let e = t - SLIDES;
    let rowing = rows(t, side, smooth(0.0, 0.10, t));
    let lost = smooth(SLIDES - 0.24, SLIDES, t);
    let air = Pose { feet: [foot(18.0, 17.0, 0.6), foot(19.0, 12.0, 0.6)], arms: [arm(1.45, 0.9, 0.2), arm(1.45, 0.3, 0.2)], ..rowing };
    let hit = smooth(0.0, 0.04, e) * smooth(0.30, 0.10, e);
    let legs = smooth(0.42, 0.18, e);
    let sits = sit(t, false);
    let (looks, up) = (smooth(0.85, 1.10, e) * smooth(1.95, 1.75, e), smooth(1.92, 2.38, e));
    let startled = Pose { arms: [arm(0.35, -0.45, 0.0); 2], head: v(-side * 0.30, 0.10), nod: v(0.0, 2.5 * hit), face: ouch().to(&Face { mouth: Mouth { smile: 0.0, open: 0.18, wide: 0.6 }, brows: v(0.9, 0.4), ..Face::default() }, smooth(0.35, 0.5, e)), ..sits };
    // Back to where that was, with a hand on where it hurts.
    let near = if side > 0.0 { 0 } else { 1 };
    let mut back = Pose { turn: side * 0.72, head: v(-side * 1.30, 0.16), tilt: -side * 0.10, face: Face { gaze: v(-side * 0.6, 0.5), brows: v(-0.1, -0.5), blush: 1.6, mouth: Mouth { smile: -0.35, open: 0.0, wide: 0.6 }, ..Face::default() }, ..sits };
    let rub = swing(t, 0.30);
    back.arms[near] = reaching(near, &back, v(-side * (22.0 - 1.0 * rub), -14.0 - 4.5 * rub), arm(0.10, -0.80, 0.50));
    let mut pose = rowing.to(&air, lost).to(&startled, smooth(0.0, 0.16, e)).to(&back, looks).to(&stand(t), up);
    // It shakes that off, and is on its way again.
    let shakes = bell(t - (all - 0.62), 0.62, 0.15);
    pose.turn = side * mix(1.0, 0.72, smooth(0.0, 0.4, e) * (1.0 - up));
    pose.head.x += 0.30 * swing(t, 0.16) * shakes;
    pose.fluff += 0.14 * shakes;
    pose.size = pose.size.times(v(1.0 + 0.10 * hit, 1.0 - 0.13 * hit));
    if e > 0.0 {
        for f in &mut pose.feet {
            *f = f.to(&foot(17.0, 14.0, 0.8), legs);
        }
    }
    // It goes over backwards.
    let over = -0.30 * smooth(0.02, 0.22, t) * smooth(SLIDES - 0.05, SLIDES - 0.25, t) - 0.62 * lost * smooth(0.50, 0.04, e);
    let hop = 9.0 * (((t - SLIDES + 0.26) / 0.26).clamp(0.0, 1.0) * PI).sin() + 5.0 * (((e - 0.06) / 0.20).clamp(0.0, 1.0) * PI).sin();
    Stance { pose, lift: hop, over: side * over, ..Stance::default() }
}

/// What carried it down has closed, `t` seconds ago: it looks up, pulls at it,
/// sees that this is of no use, and rows with its arms.
pub fn dropped(t: f32) -> Pose {
    let (up, wild) = (smooth(0.0, 0.10, t) * smooth(0.48, 0.34, t), smooth(0.26, 0.46, t));
    let run = t * 21.0;
    let pull = |i: f32| arm(2.18 + 0.16 * (run * 1.3 + i * PI).sin(), 0.0, 0.05).to(&arm(1.72 + 0.62 * (run + i * 2.2).sin(), 0.35 * (run + i).cos(), 0.18), wild);
    let sees = Face { gaze: v(0.0, -1.0), mouth: Mouth { smile: -0.1, open: 0.35, wide: 0.7 }, ..surprised() };
    let cries = Face { gaze: v(0.0, 0.85), brows: v(1.0, 0.8), mouth: Mouth { smile: -0.35, open: 0.80, wide: 1.1 }, ..surprised() };
    Pose {
        size: v(1.0 - 0.05 * wild, 1.0 + 0.07 * wild),
        head: v(0.0, -0.30 * up + 0.16 * wild),
        arms: [pull(0.0), pull(1.0)],
        feet: [foot(8.0 * wild * run.cos(), -1.0 + 4.0 * wild * run.sin(), 0.30), foot(-8.0 * wild * run.cos(), -1.0 - 4.0 * wild * run.sin(), 0.30)],
        ears: [-0.6 * wild, 0.6 * wild],
        curl: -0.45 * wild,
        fluff: 1.0 + 0.12 * wild,
        face: sees.to(&cries, smooth(0.36, 0.46, t)),
        ..Pose::default()
    }
}

/// The same, but it stays on its feet, and wipes its forehead.
fn catches(t: f32, side: f32) -> Stance {
    let all = long(Show::Slip(false));
    let wild = smooth(0.0, 0.10, t) * smooth(CATCHES, CATCHES - 0.22, t);
    let rowing = rows(t, side, wild);
    let wide = Pose { turn: side * 0.72, head: v(-side * 0.40, 0.10), up: -4.0, size: v(1.05, 0.93), arms: [arm(1.10, 0.1, 0.0); 2], feet: [foot(-9.0, 0.0, 0.0), foot(9.0, 0.0, 0.0)], face: Face { brows: v(1.0, 0.3), mouth: Mouth { smile: 0.0, open: 0.22, wide: 0.6 }, ..surprised() }, ..Pose::default() };
    let wipe = smooth(1.30, 1.46, t) * smooth(all, all - 0.22, t);
    let phew = Pose { turn: side * 0.35, head: v(0.0, -0.06), tilt: -0.08, arms: [arm(0.0, 0.0, 0.0), arm(1.50, 0.0, 1.42 + 0.16 * swing(t, 0.36))], face: Face { open: [0.0; 2], arch: 0.5, blush: 1.4, brows: v(0.3, 0.4), mouth: Mouth { smile: 0.6, open: 0.34, wide: 0.75 }, ..Face::default() }, ..stand(t) };
    let pose = rowing.to(&wide, smooth(CATCHES - 0.16, CATCHES, t) * smooth(1.46, 1.28, t)).to(&phew, wipe);
    // Back and forth, less and less.
    let over = side * (-0.36 * smooth(0.0, 0.16, t) * smooth(0.42, 0.22, t) + 0.34 * swing(t - 0.24, 0.50) * smooth(0.20, 0.34, t) * smooth(CATCHES, CATCHES - 0.28, t));
    Stance { pose, over, ..Stance::default() }
}

/// Three jumps, the last one all the way around.
fn joy(t: f32, side: f32) -> Stance {
    let (mut lift, mut air, mut n) = (0.0, 0.0, 0);
    for (i, (up, down, high)) in JUMPS.into_iter().enumerate() {
        let p = ((t - up) / (down - up)).clamp(0.0, 1.0);
        if t >= up - 0.05 {
            n = i;
            (lift, air) = (high * 4.0 * p * (1.0 - p), (p * PI).sin());
        }
    }
    let to = [side, -side, side][n];
    let glad = Face { mouth: Mouth { open: 0.55, ..Mouth::default() }, blush: 1.4, ..content() };
    let base = Pose { up: -3.5 * (1.0 - air) * bell(t, 1.8, 0.12), size: v(1.05 - 0.09 * air, 0.93 + 0.12 * air).to(v(1.0, 1.0), smooth(1.75, 1.95, t)), face: glad, curl: 0.3 * (1.0 - 2.0 * air), ..stand(t) };
    // Its legs apart, and one arm in front of the other.
    let split = Pose { turn: to * 0.86 * bell(t, 1.25, 0.12), tilt: to * 0.10 * air, arms: [arm(1.35 + 0.35 * air, 0.5 * to, 0.25), arm(1.35 + 0.35 * air, -0.5 * to, 0.25)], feet: [foot(-13.0 * air, 7.0 * air, 0.0), foot(13.0 * air, 6.0 * air, 0.0)], ..base };
    let around = Pose { turn: side * TAU * smooth(JUMPS[2].0, JUMPS[2].1, t), arms: [arm(1.25 + 0.7 * air, 0.0, 0.12); 2], feet: [foot(-4.0 * air, 3.0 * air, 0.0), foot(4.0 * air, 2.0 * air, 0.0)], ..base };
    let rests = smooth(1.86, 2.3, t);
    Stance { pose: if n < 2 { split } else { around.to(&Pose { turn: side * TAU, ..stand(t) }, rests) }, lift, ..Stance::default() }
}

/// Around on one foot, faster and faster. Then the world goes on turning.
fn whirl(t: f32, side: f32) -> Stance {
    let spins = smooth(0.0, 0.30, t) * smooth(2.15, 1.95, t);
    let k = ((t - 0.22) / 1.85).clamp(0.0, 1.0);
    let sways = smooth(2.10, 2.35, t) * smooth(3.55, 3.15, t);
    let shakes = bell(t - 3.35, 0.7, 0.18);
    let round = (t - 2.1) * 5.6;
    let pose = Pose {
        turn: side * TAU * 4.0 * mix(k * k, smooth(0.0, 1.0, k), 0.55),
        head: v(0.16 * round.sin() * sways + 0.30 * swing(t, 0.17) * shakes, 0.05 * sways),
        tilt: 0.16 * round.sin() * sways,
        up: 3.0 * spins - 1.5 * sways,
        size: v(1.0 - 0.03 * spins, 1.0 + 0.05 * spins),
        lean: 0.05 * swing(t, 0.4) * spins + 0.13 * (round * 0.8).cos() * sways,
        arms: [arm(mix(1.05, 2.0, k) * spins + 0.75 * sways, 0.0, 0.10 + 0.25 * k * spins), arm(mix(1.05, 2.0, k) * spins + 0.75 * sways, 0.0, 0.10 + 0.25 * k * spins)],
        // It staggers from one foot to the other.
        feet: [foot(-2.0 * spins, 12.0 * spins + 4.0 * (round * 0.8).sin().max(0.0) * sways, 0.0), foot(0.0, 4.0 * (-round * 0.8).sin().max(0.0) * sways, 0.0)],
        fluff: 1.0 + 0.10 * spins + 0.16 * shakes,
        face: Face { mouth: Mouth { open: 0.5 * spins + 0.05, ..Mouth::default() }, blush: 1.3, ..content() }
            .to(&Face { dizzy: 1.0, mouth: Mouth { smile: 0.1, open: 0.30, wide: 0.85 }, ..Face::default() }, smooth(2.02, 2.10, t) * smooth(3.55, 3.45, t))
            .to(&Face::default(), smooth(3.45, 3.55, t)),
        ..stand(t)
    };
    Stance { pose, aside: 5.0 * (round * 0.8).cos() * sways, ..Stance::default() }
}

/// Down on its hands: two of them go well, and the third doesn't.
fn push_ups(t: f32, side: f32) -> Stance {
    let all = long(Show::PushUps);
    let (down, up) = (smooth(0.10, 0.62, t), smooth(all - 1.35, all - 0.80, t));
    let lies = down * (1.0 - up);
    // How far its arms are stretched.
    let push = |from: f32, secs: f32| smooth(from, from + secs * 0.45, t) * smooth(from + secs, from + secs * 0.60, t);
    let third = smooth(2.28, 2.95, t) * 0.62 * smooth(3.12, 3.02, t);
    let high = smooth(0.40, 0.70, t) * smooth(0.95, 0.75, t) + push(0.95, 0.68) + push(1.62, 0.68) + third;
    let work = smooth(0.9, 1.1, t) * smooth(3.1, 3.0, t);
    let tremble = smooth(2.45, 2.6, t) * smooth(3.05, 3.0, t) * swing(t, 0.07);
    let flat = smooth(3.02, 3.10, t);
    let over = mix(0.0, mix(1.50, 0.96, high) + 0.014 * tremble, lies);
    let strains = Face { squint: 0.7, open: [0.8; 2], brows: v(-0.1, -0.7), blush: 1.0 + 0.5 * work, mouth: Mouth { smile: 0.1, open: 0.12, wide: 0.75 }, ..Face::default() };
    let pants = Face { open: [0.0; 2], arch: 0.4, blush: 1.7, mouth: Mouth { smile: 0.2, open: 0.40 + 0.14 * swing(t, 0.36), wide: 0.8 }, ..Face::default() };
    let mut plank = Pose {
        turn: side * 1.12,
        head: v(-side * 0.80, -0.06),
        tilt: -side * 0.62,
        nod: v(-side * 1.5, 1.5),
        size: v(0.96, 1.03),
        arms: [arm(0.0, 1.45, 0.0); 2],
        feet: [foot(3.0, 0.0, 0.0), foot(5.0, 0.0, 0.0)],
        face: strains.to(&pants, flat),
        ..Pose::default()
    };
    // Its hands stay on the ground, below its shoulders.
    let below = rests(&plank, side * over, 0.0, 0.0);
    for i in [0, 1] {
        let ground = v(side * (48.0 * over.sin() + 2.0 + 7.0 * i as f32), below - 3.0).turned(-side * over);
        let long = Arm { more: 0.55 * high, ..plank.arms[i] };
        plank.arms[i] = reaching(i, &plank, v(ground.x / plank.size.x, ground.y / plank.size.y), long).to(&arm(1.80, -0.75, 0.0), flat);
    }
    // And it has muscles all the same.
    let flex = smooth(all - 0.95, all - 0.72, t) * smooth(all, all - 0.22, t);
    let strong = Pose { turn: side * 0.10, arms: [arm(0.98, 0.0, 1.55 + 0.12 * swing(t, 0.24)); 2], size: v(1.02, 1.02), head: v(0.0, -0.08), face: Face { open: [1.0, 0.0], brows: v(0.3, -0.2), blush: 1.4, mouth: Mouth { open: 0.30, ..Mouth::default() }, ..Face::default() }, ..stand(t) };
    let kneels = Pose { turn: side * 0.95, up: -5.0, nod: v(side * 3.0, 3.0), arms: [arm(0.0, 1.35, 0.0); 2], ..Pose::default() };
    let first = stand(t).to(&kneels, smooth(0.0, 0.28, t) * smooth(0.62, 0.36, t)).to(&plank, smooth(0.26, 0.56, t) * (1.0 - up));
    Stance { pose: first.to(&strong, flex), over: side * over, ..Stance::default() }
}

/// It looks one way and glides the other.
fn moonwalk(t: f32, side: f32) -> Stance {
    let all = long(Show::Moonwalk);
    let glides = smooth(0.25, 0.50, t) * smooth(2.62, 2.45, t);
    // A foot goes back flat, and the other one waits on its toes.
    let step = |i: f32| { let p = ((t - 0.45) / 0.56 + i * 0.5).rem_euclid(1.0); foot(mix(11.0, -11.0, (p * 2.0).min(1.0) - (p * 2.0 - 1.0).max(0.0)), if p < 0.5 { 0.0 } else { 3.6 * ((p * 2.0 - 1.0) * PI).sin().sqrt() }, 0.0) };
    let rest = Foot::default();
    let bob = swing(t - 0.45, 0.28);
    let turns = smooth(2.45, 2.95, t);
    let ends = smooth(2.85, 3.0, t) * smooth(all, all - 0.25, t);
    let cool = Face { open: [0.72; 2], brows: v(0.5, -0.25), blush: 1.2, mouth: Mouth { smile: 0.9, open: 0.0, wide: 0.8 }, ..Face::default() };
    let on_hat = arm(1.62, 0.55, 0.80);
    let (near, far) = if side > 0.0 { (0, 1) } else { (1, 0) };
    let mut pose = Pose {
        turn: side * (1.05 * smooth(0.0, 0.25, t) * smooth(3.0, 2.8, t) + TAU * turns),
        head: v(-side * 0.38 * glides, 0.16 * glides + 0.05 * bob * glides),
        lean: side * 0.13 * glides,
        up: 0.6 * bob * glides,
        feet: [rest.to(&step(0.0), glides), rest.to(&step(1.0), glides)],
        curl: side * 0.25 * glides,
        face: cool,
        ..stand(t)
    };
    pose.arms[near] = arm(0.0, 0.0, 0.0).to(&on_hat, glides);
    pose.arms[far] = arm(0.06, 0.0, 0.0).to(&arm(0.10, 0.80 * swing(t - 0.45, 0.56), 0.25), glides);
    // Around, and there it stands.
    let there = Pose { turn: side * TAU, tilt: side * 0.10, arms: if side > 0.0 { [arm(0.20, -0.3, 0.10), arm(1.75, 0.0, 0.05)] } else { [arm(1.75, 0.0, 0.05), arm(0.20, -0.3, 0.10)] }, face: Face { mouth: Mouth { open: 0.35, ..Mouth::default() }, ..cool }, ..stand(t) };
    Stance { pose: pose.to(&there, ends), lift: 3.0 * (turns * PI).sin(), ..Stance::default() }
}

/// Twice it is nothing, and then it throws it back.
fn sneeze(t: f32, side: f32) -> Stance {
    let all = long(Show::Sneeze);
    let breath = 0.75 * smooth(0.05, 0.34, t) * smooth(0.58, 0.46, t) + smooth(0.60, 0.98, t);
    let ah = breath.min(1.0) * smooth(SNEEZES, SNEEZES - 0.06, t);
    let choo = smooth(SNEEZES - 0.05, SNEEZES + 0.01, t) * smooth(SNEEZES + 0.62, SNEEZES + 0.26, t);
    let stares = smooth(SNEEZES + 0.40, SNEEZES + 0.52, t) * smooth(SNEEZES + 0.95, SNEEZES + 0.80, t);
    let rubs = smooth(SNEEZES + 0.78, SNEEZES + 1.0, t) * smooth(all, all - 0.25, t);
    let base = Pose { turn: side * 0.62 * smooth(0.0, 0.25, t) * smooth(SNEEZES + 0.90, SNEEZES + 0.66, t), ..stand(t) };
    let full = Pose { head: v(0.0, -0.36), nod: v(-side * 1.5, -2.5), size: v(1.03, 1.05), fluff: 1.10, arms: [arm(0.55, 0.35, 0.55); 2], face: Face { open: [0.22; 2], arch: -0.4, brows: v(0.9, 0.7), mouth: Mouth { smile: -0.15, open: 0.68, wide: 0.9 }, ..Face::default() }, ..base };
    let out = Pose { head: v(side * 0.10, 0.50), nod: v(side * 4.0, 6.0), size: v(1.05, 0.93), up: -3.0, fluff: 1.34, wind: v(side * 3.0, 0.0), arms: [arm(0.75, -0.65, 0.1); 2], feet: [foot(6.0, 0.0, 0.0), foot(8.0, 2.0, 0.2)], ears: [-0.4, 0.4], face: Face { open: [0.0; 2], arch: -0.5, squint: 0.8, brows: v(-0.3, -0.6), mouth: Mouth { smile: 0.0, open: 0.55, wide: 0.55 }, ..Face::default() }, ..base };
    let after = Pose { face: Face { mouth: Mouth { smile: 0.0, open: 0.10, wide: 0.45 }, ..surprised() }, ..base };
    // Its nose still itches.
    let nose = Pose { tilt: 0.05 * swing(t, 0.24), head: v(0.0, 0.08), arms: [base.arms[0], arm(-1.02, 2.42 + 0.05 * swing(t, 0.24), -0.10)], face: Face { open: [0.0; 2], arch: 0.6, blush: 1.7, mouth: Mouth { smile: 0.7, open: 0.0, wide: 0.6 }, ..Face::default() }, ..base };
    let hop = 5.0 * (((t - SNEEZES) / 0.24).clamp(0.0, 1.0) * PI).sin();
    Stance { pose: base.to(&full, ah).to(&out, choo).to(&after, stares).to(&nose, rubs), lift: hop, over: -side * 0.20 * smooth(SNEEZES, SNEEZES + 0.08, t) * smooth(SNEEZES + 0.40, SNEEZES + 0.16, t), ..Stance::default() }
}

/// On one leg, its arms out. It is harder than it looks.
fn balance(t: f32, side: f32) -> Stance {
    let all = long(Show::Balance);
    let k = smooth(0.0, 0.45, t) * smooth(3.05, 2.75, t);
    let wild = smooth(1.75, 2.05, t) * smooth(2.80, 2.55, t);
    let sway = swing(t, 1.25) * mix(0.35, 1.0, smooth(0.5, 1.7, t)) * (1.0 - wild) + 1.9 * swing(t - 1.9, 0.72) * wild;
    let glad = smooth(2.95, 3.15, t) * smooth(all, all - 0.22, t);
    let run = t * 21.0;
    let row = |i: f32| arm(1.10 - 0.16 * sway * (1.0 - 2.0 * i) + 0.50 * wild * (run + i * 2.0).sin(), 0.30 * wild * (run + i * 2.0).cos(), 0.08);
    let stands = if side > 0.0 { 0 } else { 1 };
    let mut pose = Pose {
        turn: side * 0.36,
        head: v(-0.10 * sway, 0.04),
        tilt: -0.09 * sway,
        up: 1.0,
        arms: [row(0.0), row(1.0)],
        face: Face { squint: 0.35, brows: v(0.1, -0.4), mouth: Mouth { smile: 0.25, open: 0.0, wide: 0.55 }, ..Face::default() }.to(&Face { brows: v(1.0, 0.6), mouth: Mouth { smile: -0.2, open: 0.42, wide: 0.9 }, ..surprised() }, wild),
        ..stand(t)
    };
    pose.feet[1 - stands] = foot(13.0 + 4.0 * wild * run.sin(), 14.0 + 4.0 * wild * run.cos(), 0.55);
    let proud = Pose { size: v(0.99, 1.03), up: 1.0, head: v(0.0, -0.10), arms: [arm(1.72, 0.0, 0.22); 2], face: Face { mouth: Mouth { open: 0.25, ..Mouth::default() }, blush: 1.35, ..content() }, ..stand(t) };
    let pose = stand(t).to(&pose, k).to(&proud, glad);
    Stance { over: 0.0, aside: 0.0, pose: Pose { lean: 0.10 * sway * k, ..pose }, ..Stance::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_becomes_of_it_it_moves_softly_and_ends_upright_on_the_ground() {
        let mut all = vec![Show::Slip(true), Show::Slip(false), Show::Joy, Show::Whirl, Show::PushUps, Show::Moonwalk, Show::Sneeze, Show::Balance];
        all.extend(Stunt::ALL.iter().flat_map(|s| Lands::ALL.map(|l| Show::Stunt(*s, l))));
        for what in all {
            for side in [-1.0, 1.0] {
                let mut before = show(what, 0.0, side);
                for i in 1..=(long(what) * 120.0) as usize {
                    let t = i as f32 / 120.0;
                    let now = show(what, t, side);
                    assert!(now.pose.is_sound() && now.lift > -0.01 && (now.lift - before.lift).abs() < 5.0, "{what:?} at {t}: {} {}", before.lift, now.lift);
                    before = now;
                }
                let whole = before.over / TAU;
                assert!(before.lift < 1.5 && (whole - whole.round()).abs() < 0.02, "{what:?} ends with {} {}", before.lift, before.over);
                assert!(bound(what) <= long(what));
            }
        }
    }
}
