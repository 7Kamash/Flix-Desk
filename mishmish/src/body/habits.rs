//! Its fur is cut, and small things it does when it has nothing else to do:
//! how it holds itself meanwhile, and where that is what it has with it.
use super::figure::{reaching, HEAD};
use super::moves::{arm, bell, content, laughing, stand, surprised, swing, Stance};
use super::pose::{Face, Mouth, Pose};
use crate::geom::{mix, smooth, v, V2};
use crate::wish::Show;
use std::f32::consts::{PI, TAU};

/// What its fur is cut with, one after the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Comb,
    Clipper,
    Scissors,
}

/// Each with when it is taken and when it is put away.
const TOOLS: [(Tool, f32, f32); 3] = [(Tool::Comb, 0.30, 2.70), (Tool::Clipper, 2.90, 5.40), (Tool::Scissors, 5.60, 7.90)];
/// The scissors close so often in a second.
pub const SNIPS: f32 = 2.6;

pub fn long(show: Show) -> f32 {
    match show {
        Show::Trim => 9.0,
        Show::Blow => 2.6,
        Show::Groom => 4.4,
        Show::Dust => 2.8,
        Show::Peekaboo => 4.6,
        Show::Drum => 3.4,
        Show::Butterfly => 7.0,
        Show::Bubbles => 5.6,
        Show::Juggle => 5.4,
        Show::Ache => 3.6,
        Show::Snow => 7.4,
        Show::Shiver => 3.2,
        Show::Fire => 15.0,
        _ => 0.0,
    }
}

/// The one it has in its hand then, for how long, and how much of it is there.
pub fn tool(t: f32) -> Option<(Tool, f32, f32)> {
    TOOLS.iter().find(|(_, from, to)| (*from..*to).contains(&t)).map(|(tool, from, to)| (*tool, t - from, bell(t - from, to - from, 0.18)))
}

/// How much of what has grown is off by then.
pub fn shorn(t: f32) -> f32 {
    0.70 * smooth(3.2, 5.2, t) + 0.30 * smooth(5.8, 7.6, t)
}

/// How much of the dirt has gone, in the bath.
pub fn washed(t: f32) -> f32 {
    smooth(0.7, 3.0, t)
}

/// Where the hand with the tool is, as seen from between its feet.
pub fn cuts(t: f32) -> V2 {
    let rest = v(33.0, -40.0);
    let Some((tool, e, _)) = tool(t) else { return rest };
    let all = TOOLS.iter().find(|a| a.0 == tool).map_or(1.0, |a| a.2 - a.1);
    let at = match tool {
        Tool::Comb => {
            // Down through the fur slowly, and back up beside it.
            let p = ((e - 0.2).max(0.0) / 0.72).fract();
            let (down, back) = (smooth(0.0, 0.66, p), smooth(0.66, 1.0, p));
            let y = mix(-90.0, -58.0, down - back);
            v(33.0 + 4.0 * (back * PI).sin() - 2.0 * (down * PI).sin(), y)
        }
        // Up over the belly, and then up the side of its head.
        Tool::Clipper => {
            let (a, b) = (smooth(0.15, 1.15, e), smooth(1.35, 2.25, e));
            v(9.0, -22.0).to(v(17.0, -44.0), a).to(v(34.0, -60.0).to(v(27.0, -94.0), b), smooth(1.05, 1.40, e))
        }
        // From one side of its hair to the other.
        Tool::Scissors => v(31.0, -88.0).to(v(13.0, -101.0), smooth(0.2, 2.0, e)) + v(0.0, -1.5 * (e * SNIPS * TAU).sin().abs()),
    };
    rest.to(at, smooth(0.0, 0.32, e) * smooth(all, all - 0.32, e))
}

/// A hand goes there, as far as it can.
fn put(mut pose: Pose, i: usize, to: V2, k: f32) -> Pose {
    let mut like = arm(0.5, 1.2, 0.5);
    like.more = 0.30;
    let there = reaching(i, &pose, to, like);
    pose.arms[i] = pose.arms[i].to(&there, k);
    pose
}

/// The butterfly, from between the feet: it comes, sits on the nose for a
/// while, and goes.
pub fn butterfly(t: f32) -> V2 {
    let nose = v(0.0, HEAD.0.y + 3.0);
    let (near, away) = (smooth(0.0, 2.5, t), smooth(4.7, 6.8, t));
    let free = 1.0 - near + away;
    let drift = v(7.0 * (t * 4.1).sin(), 6.0 * (t * 5.7).cos()) * smooth(0.0, 0.25, free);
    v(-82.0, -118.0).to(nose, near).to(v(80.0, -132.0), away) + drift
}

/// Whether it sits there.
pub fn sits(t: f32) -> bool {
    (2.5..4.7).contains(&t)
}

const THROW: f32 = 0.34;
/// Where each of the three is that it throws, and how far it has turned.
pub fn thrown(n: usize, t: f32) -> (V2, f32) {
    let u = t / THROW + n as f32;
    let (turn, p) = ((u / 3.0).floor(), (u / 3.0).fract() * 3.0);
    let from = if (turn as i64 * 3 - n as i64).rem_euclid(2) == 0 { 17.0f32 } else { -17.0 };
    // In a hand for a while, and then over to the other one.
    let (hold, fly) = ((p / 0.8).min(1.0), ((p - 0.8) / 2.2).clamp(0.0, 1.0));
    let low = v(from + from.signum() * 5.0 * (1.0 - hold), -50.0 + 4.0 * (hold * PI).sin());
    let to = v(-from - from.signum() * 5.0, -50.0);
    (low.to(to, fly) + v(0.0, -62.0 * 4.0 * fly * (1.0 - fly)), u * 1.4)
}

/// When it lets go of the first ball and of the second, and when they hit.
pub const TOSSED: [f32; 2] = [2.65, 4.75];
pub const HITS: [f32; 2] = [3.40, 5.60];
/// From where they go.
const LEAVES: [V2; 2] = [v(35.0, -67.0), v(0.0, -62.0)];
/// Where the second one comes down: on its head.
const CROWN: V2 = v(0.0, -101.0);

/// How large the snowball in its hands is, if it has one.
pub fn packed(t: f32) -> Option<f32> {
    let first = 6.6 * smooth(0.45, 1.75, t);
    let second = 6.0 * smooth(3.45, 4.15, t);
    if (0.45..TOSSED[0]).contains(&t) { Some(first) } else if (3.45..TOSSED[1]).contains(&t) { Some(second) } else { None }
}

/// How far a ball is on its way out of the hands.
fn leaving(n: usize, t: f32) -> f32 {
    smooth(TOSSED[n] - 0.26, TOSSED[n], t)
}

/// Where the ball is that they hold at `hands`.
pub fn held(hands: V2, t: f32) -> V2 {
    if t < TOSSED[0] { hands.to(LEAVES[0], leaving(0, t)) } else { hands.to(LEAVES[1], leaving(1, t)) }
}

/// The one that flies, from between its feet; `floor` is how far below them
/// the ground is.
pub fn tossed(t: f32, floor: f32) -> Option<V2> {
    let n = (0..2).find(|n| (TOSSED[*n]..HITS[*n]).contains(&t))?;
    let p = (t - TOSSED[n]) / (HITS[n] - TOSSED[n]);
    Some(LEAVES[n].to(hit(n, floor), p) + v(0.0, -[34.0, 52.0][n] * 4.0 * p * (1.0 - p)))
}

pub fn hit(n: usize, floor: f32) -> V2 {
    if n == 0 { v(78.0, floor - 3.0) } else { CROWN }
}

/// How far the fire is beside it, and how much of it burns.
pub const HEARTH: f32 = 52.0;
pub fn burns(t: f32) -> f32 {
    smooth(2.3, 4.2, t) * smooth(14.3, 12.2, t)
}
/// When each of the logs is put down.
pub const LOGS: [f32; 3] = [0.55, 1.00, 1.45];

pub fn show(what: Show, t: f32) -> Stance {
    let all = long(what);
    let k = bell(t, all, 0.35);
    let base = stand(t);
    match what {
        Show::Trim => {
            let proud = smooth(7.95, 8.25, t) * smooth(all, all - 0.3, t);
            let (which, e, there) = tool(t).unwrap_or((Tool::Comb, 0.0, 0.0));
            let is = |tool| if which == tool { there } else { 0.0 };
            let hum = is(Tool::Clipper) * (e * 38.0).sin();
            let (tickles, looks) = (is(Tool::Clipper), is(Tool::Scissors));
            let face = Face::default()
                .to(&Face { open: [0.0; 2], blush: 1.3, ..Face::default() }, is(Tool::Comb))
                .to(&Face { open: [0.35, 0.1], squint: 0.7, brows: v(0.2, -0.3), mouth: Mouth { smile: 0.7, open: 0.28, wide: 1.1 }, blush: 1.4, ..Face::default() }, tickles)
                .to(&Face { gaze: v(0.55, -1.0), brows: v(0.8, 0.2), mouth: Mouth { smile: 0.2, open: 0.10, wide: 0.5 }, ..Face::default() }, looks)
                .to(&Face { mouth: Mouth { open: 0.3, ..Mouth::default() }, ..content() }, proud);
            let mut pose = Pose { tilt: -0.10 * is(Tool::Comb) - 0.06 * tickles + 0.012 * hum, nod: v(0.3 * hum, 0.0), head: v(0.0, -0.10 * looks), face, ..base };
            pose.arms[0] = pose.arms[0].to(&arm(-0.90, 1.05, -0.3), tickles);
            let pose = put(pose, 1, cuts(t), smooth(0.0, 0.35, t) * smooth(8.2, 7.9, t));
            // As if there were a mirror.
            let glad = Pose { size: v(0.98, 1.04), up: 1.5, turn: 0.30 * swing(t - 7.95, 1.0), head: v(0.0, -0.12), arms: [arm(-0.95, 1.05, -0.2), arm(1.5, 0.0, 0.9)], face: pose.face, ..base };
            pose.to(&glad, proud).into()
        }
        // The hair is in its eyes: it blows that up, and once more.
        Show::Blow => {
            let puff = |at: f32| smooth(at, at + 0.08, t) * smooth(at + 0.42, at + 0.10, t);
            let p = puff(0.60) + puff(1.45);
            let fills = (smooth(0.20, 0.55, t) * smooth(0.66, 0.60, t)).max(smooth(1.05, 1.40, t) * smooth(1.51, 1.45, t));
            Pose { head: v(0.0, -0.10 * k), size: v(1.0 + 0.02 * fills, 1.0 + 0.02 * fills), curl: 0.9 * p, wind: v(0.0, -5.0 * p), face: Face { gaze: v(0.0, -1.0) * k, brows: v(0.5 * k, -0.4 * k), mouth: Mouth { smile: mix(1.0, 0.0, k), open: 0.22 * k * (1.0 - fills), wide: mix(1.0, 0.36, k) }, blush: 1.0 + 0.6 * fills, ..Face::default() }, ..base }.into()
        }
        // As a cat does: a lick, and over the face with it.
        Show::Groom => {
            let p = ((t - 0.3).max(0.0) / 1.27).fract();
            let wipes = smooth(0.38, 0.52, p) * smooth(1.0, 0.92, p);
            let around = (p - 0.45) / 0.5 * TAU;
            let to = v(3.0, -63.0 + 1.6 * (p * 20.0).sin() * (1.0 - wipes)).to(v(17.0 + 5.0 * around.cos(), -78.0 + 9.0 * around.sin()), wipes);
            let pose = Pose { tilt: (0.05 + 0.09 * wipes) * k, face: Face { open: [1.0 - 0.8 * k, 1.0 - k], mouth: Mouth { smile: 0.7, open: 0.16 * (1.0 - wipes) * k, wide: 0.7 }, blush: 1.2, ..Face::default() }, ..base };
            put(pose, 1, to, k).into()
        }
        // It beats the dust out of its fur.
        Show::Dust => {
            let hit = |i: f32| (t / 0.42 + i * 0.5).fract();
            let beat = |i: f32| smooth(0.0, 0.25, hit(i)) * smooth(0.95, 0.45, hit(i));
            let arms = [0.0, 1.0].map(|i| arm((-0.55 + 0.55 * beat(i)) * k, (1.15 - 0.10 * beat(i)) * k, -0.25 * k));
            Pose { arms, tilt: 0.05 * swing(t, 0.84) * k, head: v(0.0, 0.32 * k), fluff: 1.0 + 0.10 * k, face: Face { gaze: v(0.0, 0.7 * k), brows: v(-0.1 * k, -0.6 * k), mouth: Mouth { smile: mix(1.0, -0.3, k), open: 0.0, wide: 0.7 }, ..Face::default() }, ..base }.into()
        }
        // Gone, and there again.
        Show::Peekaboo => {
            let hides = smooth(0.25, 0.55, t) * smooth(1.55, 1.40, t) + smooth(2.25, 2.50, t) * smooth(3.45, 3.30, t);
            let found = smooth(1.42, 1.60, t) * smooth(2.30, 2.10, t) + smooth(3.32, 3.50, t) * smooth(all, all - 0.35, t);
            let mut pose = Pose { head: v(0.0, 0.10 * hides), up: 2.0 * found, face: Face { mouth: Mouth { open: 0.10 * hides, ..Mouth::default() }, ..Face::default() }.to(&laughing(t), found), ..base };
            for i in [0, 1] {
                pose = put(pose, i, v(if i == 0 { -11.0 } else { 11.0 }, -71.0), hides);
                pose.arms[i] = pose.arms[i].to(&arm(1.15, 0.0, 1.1 + 0.15 * swing(t, 0.3)), found);
            }
            pose.into()
        }
        Show::Drum => {
            let beat = |i: f32| ((t / 0.36 + i * 0.5).fract() * PI).sin();
            let arms = [0.0, 1.0].map(|i| arm(-0.80 * k, (1.0 + 0.42 * beat(i)) * k, -0.30 * k));
            Pose { arms, tilt: 0.09 * swing(t, 0.72) * k, up: 0.9 * beat(0.5) * k, face: Face { mouth: Mouth { open: 0.22 * k, ..Mouth::default() }, ..content() }, ..base }.into()
        }
        // It holds quite still while that sits on its nose.
        Show::Butterfly => {
            let to = butterfly(t) - HEAD.0;
            let near = smooth(2.3, 2.6, t) * smooth(4.8, 4.6, t);
            let gaze = v((to.x / 60.0).clamp(-1.0, 1.0), (to.y / 45.0).clamp(-1.0, 1.0)).to(v(0.0, 0.65), near) * k;
            let still = Face { gaze, pupil: 1.0 + 0.12 * k, brows: v(0.6 * k, 0.2 * k), mouth: Mouth { smile: 0.6, open: 0.16 * k * (1.0 - near), wide: 0.7 }, blush: 1.0 + 0.4 * near, ..Face::default() };
            let waves = smooth(5.5, 5.8, t) * smooth(all, all - 0.35, t);
            Pose { head: v(0.42 * gaze.x * (1.0 - near), 0.22 * gaze.y * (1.0 - near)), arms: [arm(0.25 * near, 0.0, 0.1), arm(1.35 * waves + 0.25 * near, 0.0, (0.95 + 0.40 * swing(t, 0.46)) * waves)], face: still, ..base }.into()
        }
        Show::Bubbles => {
            let blows = blows(t);
            let pose = Pose { size: v(1.0 + 0.015 * blows, 1.0), head: v(0.10 * k, -0.06 * k), tilt: 0.04 * k, face: Face { gaze: v(0.5, -0.4 - 0.4 * (1.0 - blows)) * k, mouth: Mouth { smile: mix(1.0, 0.1, blows), open: 0.20 * blows, wide: mix(1.0, 0.40, blows) }, blush: 1.0 + 0.6 * blows, ..Face::default() }, ..base };
            put(pose, 1, v(15.0, -61.0).to(v(24.0, -54.0), 1.0 - blows), k).into()
        }
        Show::Juggle => {
            let mut pose = Pose { head: v(0.12 * swing(t, 0.68) * k, -0.26 * k), up: 0.8 * swing(t, 0.34) * k, face: Face { gaze: v(0.35 * swing(t, 0.68), -0.8) * k, mouth: Mouth { open: 0.28 * k, ..Mouth::default() }, ..Face::default() }, ..base };
            for i in [0, 1] {
                let side = if i == 0 { -1.0 } else { 1.0 };
                pose = put(pose, i, v(side * (19.0 + 3.0 * swing(t + 0.17 * i as f32, 0.68)), -47.0 + 3.0 * swing(t + 0.34 * i as f32, 0.68)), k);
            }
            pose.into()
        }
        // It isn't as young as it was: a hand to its back.
        Show::Ache => {
            let sore = smooth(0.4, 0.9, t) * smooth(all, all - 0.9, t);
            let hurts = Face { open: [0.25; 2], squint: 0.5, brows: v(0.3, 0.8), mouth: Mouth { smile: -0.4, open: 0.30 + 0.12 * swing(t, 0.9), wide: 0.8 }, ..Face::default() };
            Pose { turn: 0.55 * sore, lean: 0.05 * sore, head: v(0.0, 0.22 * sore), size: v(1.0 + 0.02 * sore, 1.0 - 0.05 * sore), arms: [arm(-0.35 * sore, -1.0 * sore, 0.4 * sore), arm(-0.4 * sore, 0.9 * sore, -0.2 * sore)], face: Face::default().to(&hurts, sore), ..base }.into()
        }
        Show::Snow => {
            // Down to the snow twice, and each time up again with some of it.
            let down = smooth(0.0, 0.45, t) * smooth(1.85, 1.40, t) + smooth(3.0, 3.35, t) * smooth(4.2, 3.85, t);
            let has = smooth(0.1, 0.5, t) * smooth(TOSSED[0] + 0.35, TOSSED[0] + 0.05, t) + smooth(3.0, 3.35, t) * smooth(TOSSED[1] + 0.35, TOSSED[1] + 0.05, t);
            let side = leaving(0, t) * smooth(3.12, 2.75, t);
            let back = smooth(2.05, 2.30, t) * smooth(2.60, 2.35, t);
            let high = leaving(1, t) * smooth(5.22, 4.85, t);
            let looks_up = smooth(4.45, 4.75, t) * smooth(5.62, 5.55, t);
            let (hurt, glad) = (smooth(5.58, 5.64, t) * smooth(6.20, 5.95, t), smooth(5.95, 6.25, t) * smooth(all, all - 0.35, t));
            let r = packed(t).unwrap_or(5.0).max(3.0);
            // It presses the ball together, from both sides.
            let pats = (0.5 + 0.5 * swing(t, 0.30)) * (1.0 - down) * (1.0 - side - high).max(0.0) * 2.6;
            let digs = v(2.5 * swing(t, 0.55), -1.5 * swing(t, 0.275)) * down;
            let ball = v(0.0, -45.0).to(v(0.0, -13.0), down) + digs + v(-5.0, 6.0) * back;
            let face = Face { gaze: v(0.0, 0.9 * down.max(0.5 * has)), mouth: Mouth { open: 0.16, ..Mouth::default() }, blush: 1.4, ..Face::default() }
                .to(&Face { gaze: v(1.0, -0.2), mouth: Mouth { open: 0.5, ..Mouth::default() }, blush: 1.4, ..Face::default() }, smooth(2.1, 2.4, t) * smooth(3.3, 3.0, t))
                .to(&Face { gaze: v(0.0, -1.0), mouth: Mouth { open: 0.35, ..Mouth::default() }, blush: 1.4, ..Face::default() }, looks_up)
                .to(&Face { open: [0.0; 2], arch: -0.2, squint: 0.6, brows: v(0.5, 0.6), mouth: Mouth { smile: -0.1, open: 0.45, wide: 0.7 }, ..Face::default() }, hurt)
                .to(&laughing(t), glad);
            let mut pose = Pose {
                size: v(1.0 + 0.04 * down + 0.05 * hurt, 1.0 - 0.15 * down - 0.07 * hurt + 0.03 * high),
                nod: v(0.0, 3.4 * down + 2.0 * hurt),
                head: v(0.35 * side, 0.26 * down - 0.26 * looks_up),
                turn: -0.18 * back,
                tilt: 0.09 * swing(t, 1.1) * glad,
                up: 1.4 * swing(t, 0.24) * glad,
                face,
                ..base
            };
            pose.arms = [0, 1].map(|i| pose.arms[i].to(&arm(-0.05, 0.75, 0.35), glad));
            for i in [0, 1] {
                let from = if i == 0 { -1.0 } else { 1.0 };
                pose = put(pose, i, ball + v(from * (r * 0.8 + 1.5 - pats), 1.0), has.min(1.0));
                // The arms swing after it as it leaves them.
                let after = [arm(0.55, 0.9, 0.7), arm(1.55, 0.6, 0.35)][i];
                pose.arms[i] = pose.arms[i].to(&after, side).to(&arm(2.0, 0.55, 0.45), high);
            }
            pose.turn += 0.40 * side;
            pose.into()
        }
        Show::Shiver => {
            let shakes = k * (0.6 + 0.4 * swing(t, 1.6).abs());
            let teeth = 0.5 + 0.5 * swing(t, 0.13);
            let cold = Face { open: [0.72; 2], squint: 0.35, brows: v(0.35, 0.9), gaze: v(0.0, 0.25), mouth: Mouth { smile: -0.25, open: 0.12 + 0.22 * teeth, wide: 1.4 }, blush: 0.7, ..Face::default() };
            Pose {
                turn: 0.045 * swing(t, 0.105) * shakes,
                nod: v(0.7 * swing(t, 0.09) * shakes, 1.8 * k),
                size: v(1.0 - 0.03 * k, 1.0 - 0.045 * k),
                head: v(0.0, 0.10 * k),
                arms: [arm(-1.05 * k, (1.25 + 0.05 * swing(t, 0.11)) * k, -0.35 * k); 2],
                fluff: 1.0 + 0.16 * k,
                face: base.face.to(&cold, k),
                ..base
            }
            .into()
        }
        Show::Fire => {
            // It bends to the side with every log, and then with the light.
            let lays = LOGS.iter().map(|at| smooth(at - 0.38, at - 0.05, t) * smooth(at + 0.30, at + 0.02, t)).sum::<f32>().min(1.0);
            let lights = smooth(1.75, 2.10, t) * smooth(2.95, 2.55, t);
            let bends = lays.max(lights);
            let warm = smooth(2.9, 3.7, t) * smooth(13.6, 12.7, t);
            let near = smooth(0.0, 0.3, t) * smooth(all, all - 0.9, t);
            // Now and then it rubs its hands.
            let rubs = smooth(7.0, 7.4, t) * smooth(9.2, 8.8, t);
            let glad = Face { gaze: v(0.7, 0.35), blush: 1.0 + 0.8 * warm, squint: 0.25, mouth: Mouth { smile: 1.0, open: 0.16, wide: 1.0 }, ..Face::default() };
            let enjoys = smooth(5.0, 5.5, t) * smooth(7.0, 6.6, t) + smooth(9.6, 10.1, t) * smooth(12.3, 11.9, t);
            let face = base.face.to(&Face { gaze: v(0.8, 0.8), ..Face::default() }, bends * near).to(&glad.to(&Face { blush: 1.9, ..content() }, enjoys), warm);
            let pose = Pose { turn: 0.50 * near, head: v(0.15 * near, 0.20 * bends), lean: 0.07 * bends + 0.03 * warm, nod: v(1.2 * bends, 2.4 * bends), size: v(1.0 + 0.02 * bends, 1.0 - 0.07 * bends), tilt: 0.05 * swing(t, 3.4) * warm, face, ..base };
            let pose = put(pose, 1, v(34.0, -21.0), bends);
            let sway = 1.4 * swing(t, 1.9);
            let rub = v(0.0, 2.2 * swing(t, 0.34)) * rubs;
            let pose = put(pose, 1, v(33.0, -41.0 + sway).to(v(25.0, -41.0), rubs) + rub, warm);
            put(pose, 0, v(22.0, -36.0 - sway).to(v(21.0, -41.0), rubs) - rub, warm).into()
        }
        _ => base.into(),
    }
}

/// How much it blows just now.
pub fn blows(t: f32) -> f32 {
    smooth(0.55, 0.80, t) * smooth(2.10, 1.85, t) + smooth(2.90, 3.15, t) * smooth(4.55, 4.30, t)
}

/// It has slipped off the side of a window, `t` seconds ago, and has it again
/// after a while.
pub const SKID: f32 = 1.9;
/// The part of the way down that is behind it then.
pub fn slides(t: f32) -> f32 {
    smooth(0.10, 0.95, t).powf(1.25)
}

pub fn skid(climbs: Pose, t: f32) -> Pose {
    let (wild, tired) = (smooth(0.0, 0.10, t) * smooth(1.15, 0.90, t), smooth(1.0, 1.25, t) * smooth(SKID, SKID - 0.25, t));
    let run = t * 24.0;
    let mut pose = climbs;
    for (i, foot) in pose.feet.iter_mut().enumerate() {
        foot.forward += 7.0 * wild * (run + i as f32 * PI).sin();
        foot.up += 6.0 * wild * (1.0 + (run + i as f32 * PI).cos());
    }
    pose.lean = climbs.lean * (1.0 + 0.5 * wild);
    pose.size = v(1.0 - 0.03 * wild + 0.02 * tired * swing(t, 0.36), 1.0 + 0.07 * wild);
    pose.wind = v(0.0, -4.0 * wild);
    pose.face = climbs.face.to(&Face { mouth: Mouth { smile: -0.3, open: 0.7, wide: 1.0 }, ..surprised() }, wild);
    pose.face = pose.face.to(&Face { open: [0.0; 2], arch: 0.4, brows: v(0.5, 0.7), mouth: Mouth { smile: 0.0, open: 0.35 + 0.12 * swing(t, 0.36), wide: 0.8 }, ..Face::default() }, tired);
    pose
}

/// Old age, 0 to 1, in how it stands and walks: bent, with heavy lids.
pub fn stoop(mut pose: Pose, old: f32) -> Pose {
    pose.head.y += 0.16 * old;
    pose.nod += v(1.6 * pose.turn.sin(), 2.4) * old;
    pose.size = pose.size.times(v(1.0 + 0.02 * old, 1.0 - 0.055 * old));
    for open in &mut pose.face.open {
        *open *= 1.0 - 0.26 * old;
    }
    pose.face.brows += v(-0.1, 0.45) * old;
    pose
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fur_is_combed_first_and_all_of_it_is_cut_in_the_end() {
        assert_eq!([1.0, 4.0, 7.0].map(|t| tool(t).unwrap().0), [Tool::Comb, Tool::Clipper, Tool::Scissors]);
        assert!(tool(0.0).is_none() && tool(8.5).is_none());
        assert!(shorn(2.8) == 0.0 && shorn(8.0) > 0.999 && washed(0.5) == 0.0 && washed(3.2) > 0.999);
        let all: Vec<V2> = (0..900).map(|n| cuts(n as f32 / 100.0)).collect();
        assert!(all.windows(2).all(|w| (w[0] - w[1]).len() < 4.0), "the hand never jumps");
    }

    #[test]
    fn what_it_throws_it_catches_again() {
        for n in 0..3 {
            let all: Vec<V2> = (0..500).map(|i| thrown(n, i as f32 / 100.0).0).collect();
            assert!(all.windows(2).all(|w| (w[0] - w[1]).len() < 5.0), "one of them jumps");
            assert!(all.iter().any(|p| p.y < -100.0) && all.iter().all(|p| p.x.abs() < 24.0));
        }
        let all: Vec<V2> = (0..700).map(|i| butterfly(i as f32 / 100.0)).collect();
        assert!(all.windows(2).all(|w| (w[0] - w[1]).len() < 4.0));
    }

    #[test]
    fn a_snowball_leaves_and_comes_down_and_the_fire_goes_out() {
        let end = long(Show::Snow);
        let all: Vec<V2> = (0..740).filter_map(|i| tossed(i as f32 / 100.0, 0.0)).collect();
        assert!(all.len() > 140 && all.iter().all(|p| p.x.abs() < 80.0 && p.y > -140.0 && p.y < 0.0));
        assert!(packed(0.0).is_none() && packed(2.0).unwrap() > 6.0 && packed(3.0).is_none() && packed(end).is_none());
        // Never in its hands and in the air at once.
        assert!((0..740).all(|i| packed(i as f32 / 100.0).is_none() || tossed(i as f32 / 100.0, 0.0).is_none()));
        assert!(burns(0.0) == 0.0 && burns(8.0) == 1.0 && burns(long(Show::Fire)) == 0.0);
        for what in [Show::Snow, Show::Shiver, Show::Fire] {
            let n = (long(what) * 60.0) as usize;
            let hands: Vec<_> = (0..=n).map(|i| show(what, i as f32 / 60.0).pose.arms).collect();
            let far: Vec<_> = hands.windows(2).enumerate().filter(|(_, w)| (0..2).any(|i| (w[0][i].up - w[1][i].up).abs() > 0.35 || (w[0][i].forward - w[1][i].forward).abs() > 0.45)).map(|(n, w)| (n as f32 / 60.0, w[0], w[1])).collect();
            assert!(far.is_empty(), "{what:?}: an arm jumps: {far:?}");
        }
    }

    #[test]
    fn who_slips_off_a_window_is_whole_all_the_time() {
        for i in 0..200 {
            assert!(skid(super::super::moves::climb(i as f32, 1.0), i as f32 / 100.0).is_sound());
        }
        assert!(slides(0.0) == 0.0 && slides(1.0) == 1.0);
    }
}
