//! How it looks in from the edge of a screen that something else has: always
//! only for a moment, and never twice the same way.
use super::moves::{laughing, stand, surprised, walk};
use super::pose::{Arm, Face, Foot, Mouth, Pose};
use crate::geom::{mix, smooth, v, V2};
use crate::world::Rect;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Peek {
    /// Leans in from the side, and waves.
    Lean,
    /// Its fingers come first, and hold on to the edge, then its head.
    Fingers,
    /// Its head is there all of a sudden.
    Pop,
    /// First only a hand that waves.
    Wave,
    /// Head down from the upper edge.
    Above,
    /// From below, its eyes only, as through a periscope.
    Below,
    /// On tiptoe, until it sees that you look.
    Sneak,
    /// Stands there and slides in, as if nothing were.
    Slide,
}

/// What is seen of it. All of this is for the left edge, places being counted
/// in units from one on the edge, and to the right is inside.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    /// Between its feet.
    pub at: V2,
    pub angle: f32,
    pub pose: Pose,
    /// What its hands hold on to, and how much they do.
    pub grips: [Option<(V2, f32)>; 2],
}

/// It is nearer to you than on the desktop.
const NEAR: f32 = 1.18;

fn arm(up: f32, forward: f32, bend: f32) -> Arm {
    Arm { up, forward, bend, more: 0.0 }
}

fn swing(t: f32, secs: f32) -> f32 {
    (t / secs * TAU).sin()
}

/// 1 between the two, coming and going as fast as is said.
fn between(t: f32, (from, comes): (f32, f32), (goes, to): (f32, f32)) -> f32 {
    smooth(from, comes, t) * smooth(to, goes, t)
}

impl Peek {
    pub const ALL: [Peek; 8] = [Peek::Lean, Peek::Fingers, Peek::Pop, Peek::Wave, Peek::Above, Peek::Below, Peek::Sneak, Peek::Slide];

    pub fn long(self) -> f32 {
        match self {
            Peek::Lean => 4.0,
            Peek::Fingers => 5.6,
            Peek::Pop => 3.3,
            Peek::Wave => 4.8,
            Peek::Above => 5.0,
            Peek::Below => 5.4,
            Peek::Sneak => 4.6,
            Peek::Slide => 4.0,
        }
    }

    /// The place on the edge of a screen, `along` being where between its ends.
    pub fn from(self, screen: &Rect, side: f32, along: f32) -> V2 {
        let edge = if side < 0.0 { screen.left } else { screen.right };
        let across = screen.left + screen.wide() * mix(0.14, 0.86, along);
        match self {
            Peek::Above => v(across, screen.top),
            Peek::Below => v(across, screen.bottom),
            Peek::Sneak | Peek::Slide => v(edge, screen.bottom),
            _ => v(edge, screen.top + screen.high() * mix(0.34, 0.82, along)),
        }
    }

    /// The other way around for the right edge.
    pub fn at(self, t: f32, side: f32) -> Shown {
        let left = self.shown(t);
        if side < 0.0 {
            return left;
        }
        let other = |g: Option<(V2, f32)>| g.map(|(at, sure)| (at.mirrored(), sure));
        Shown { at: left.at.mirrored(), angle: -left.angle, pose: left.pose.mirrored(), grips: [other(left.grips[1]), other(left.grips[0])] }
    }

    fn shown(self, t: f32) -> Shown {
        let base = Pose { size: v(NEAR, NEAR), ..stand(t) };
        let free = [None, None];
        let smile = |open: f32| Face { mouth: Mouth { open, ..Mouth::default() }, blush: 1.25, ..Face::default() };
        let waves = arm(1.30, 0.0, 0.95 + 0.42 * swing(t, 0.46));
        match self {
            Peek::Lean => {
                let k = between(t, (0.0, 0.75), (3.45, 3.95));
                let wave = between(t, (0.9, 1.2), (2.9, 3.2));
                Shown {
                    at: v(-mix(128.0, 16.0, k), 0.0),
                    angle: 0.52 * k,
                    pose: Pose { head: v(-0.25, 0.0), tilt: 0.10 * wave, arms: [base.arms[0], arm(1.0, 0.3, 0.6).to(&waves, wave)], face: Face { gaze: v(0.3 * (1.0 - wave), 0.0), ..smile(0.32 * wave) }, ..base },
                    grips: free,
                }
            }
            Peek::Fingers => {
                let (first, second) = (between(t, (0.15, 0.38), (5.20, 5.40)), between(t, (0.65, 0.88), (4.95, 5.15)));
                let hands = first.max(second);
                let out = between(t, (1.35, 2.35), (4.30, 4.62));
                // It looks around in there first, and then at you.
                let around = between(t, (1.7, 2.1), (2.7, 2.9));
                let glad = between(t, (2.95, 3.15), (4.25, 4.5));
                let looks = Face { open: [1.08; 2], brows: v(0.6, 0.1), gaze: v(0.85 * around * swing(t - 1.9, 1.7).max(-0.35), 0.10 * around), mouth: Mouth { smile: 0.4, open: 0.0, wide: 0.6 }, ..Face::default() };
                Shown {
                    at: v(mix(-37.0, -6.0, out) * NEAR - 14.0 * (1.0 - hands), 0.0),
                    angle: 0.24 * out,
                    // Behind the edge its arms are as long as they have to be.
                    pose: Pose { turn: mix(1.35, 0.20, out), head: v(-0.18 * out, 0.0), tilt: 0.10 * out + 0.10 * glad, arms: [Arm { more: 0.75 * (1.0 - out), ..arm(-0.4, 1.5, 0.0) }; 2], face: looks.to(&smile(0.40), glad), ..base },
                    grips: [Some((v(7.0, -58.0), second)), Some((v(6.0, -35.0), first))],
                }
            }
            Peek::Pop => {
                let k = between(t, (0.35, 0.47), (2.95, 3.10));
                let laughs = between(t, (1.35, 1.5), (2.7, 2.85));
                let boo = Face { mouth: Mouth { smile: 1.0, open: 0.95, wide: 1.25 }, blush: 1.2, ..surprised() };
                let hop = between(t, (0.47, 0.60), (0.75, 1.0));
                Shown {
                    at: v(-mix(128.0, 2.0 - 7.0 * hop, k), 0.0),
                    angle: 0.60 * k + 0.05 * hop,
                    pose: Pose { head: v(-0.22, -0.05), up: 1.6 * swing(t, 0.24) * laughs, arms: [arm(1.75, 0.0, 0.35 + 0.15 * swing(t, 0.2)), arm(1.75, 0.0, 0.35 - 0.15 * swing(t, 0.2))].map(|a| a.to(&arm(-0.05, 0.75, 0.35), laughs)), ears: [-0.4 * hop, 0.4 * hop], fluff: 1.0 + 0.14 * hop, face: if laughs > 0.5 { laughing(t) } else { boo }, ..base },
                    grips: free,
                }
            }
            Peek::Wave => {
                let (hand, head) = (between(t, (0.1, 0.4), (4.25, 4.6)), between(t, (1.9, 2.4), (4.0, 4.4)));
                Shown {
                    at: v(-mix(mix(96.0, 38.5, hand), 13.0, head), 0.0),
                    angle: 0.46 * head,
                    pose: Pose { head: v(-0.22 * head, 0.0), tilt: 0.12 * head, arms: [base.arms[0], waves], face: smile(0.42 * head), ..base },
                    grips: free,
                }
            }
            Peek::Above => {
                let k = between(t, (0.2, 0.75), (4.45, 4.95));
                // It hangs there, and swings a little.
                let rocks = 0.10 * swing(t, 2.3) * k;
                let bob = 9.0 * (-(t - 0.75).max(0.0) * 3.0).exp() * ((t - 0.75).max(0.0) * 11.0).sin();
                let wave = between(t, (1.9, 2.2), (3.7, 4.0));
                let puzzled = Face { open: [1.10; 2], brows: v(0.6, 0.2), mouth: Mouth { smile: 0.2, open: 0.15, wide: 0.6 }, ..Face::default() };
                let hangs = arm(2.05, 0.0, 0.10);
                Shown {
                    at: v(0.0, -mix(134.0, 48.0, k) + bob),
                    angle: PI + rocks,
                    pose: Pose { tilt: 0.16 * wave - rocks, curl: 0.5, arms: [hangs, hangs.to(&arm(1.05, 0.0, 0.75 + 0.42 * swing(t, 0.46)), wave)], ears: [0.35, -0.35], face: puzzled.to(&smile(0.45), smooth(1.7, 1.9, t)), ..base },
                    grips: free,
                }
            }
            Peek::Below => {
                let (eyes, smiles) = (between(t, (0.2, 1.0), (4.75, 5.35)), between(t, (2.95, 3.3), (4.15, 4.5)));
                let around = between(t, (1.1, 1.3), (2.6, 2.8)) * swing(t - 1.1, 1.7);
                let hold = between(t, (0.35, 0.6), (4.7, 4.95));
                Shown {
                    at: v(0.0, mix(mix(132.0, 77.0, eyes), 48.0, smiles)),
                    angle: 0.0,
                    pose: Pose { head: v(0.45 * around, 0.0), tilt: 0.12 * smiles, arms: [arm(1.4, 0.0, 0.2); 2], face: Face { gaze: v(0.9 * around, -0.1), open: [1.05; 2], ..Face::default() }.to(&smile(0.45), smiles), ..base },
                    grips: [Some((v(-37.0, -3.0), hold)), Some((v(37.0, -3.0), hold))],
                }
            }
            Peek::Sneak => {
                // Four steps, each with a stop.
                let steps = (t - 0.1).max(0.0) / 0.62;
                let way = 27.0 * (steps.floor() + smooth(0.10, 0.80, steps.fract())).min(4.0);
                let caught = smooth(2.65, 2.75, t);
                let runs = ((t - 3.35) * 190.0).max(0.0);
                let goes = walk(way, 1.0, false);
                let flees = walk(runs, -1.0, true);
                let hush = Face { brows: v(0.7, 0.0), gaze: v(0.4, 0.0), mouth: Mouth { smile: 0.2, open: 0.10, wide: 0.45 }, ..Face::default() };
                let paws = [arm(-0.45, 1.75 + 0.12 * swing(t, 0.62), -0.55); 2];
                let sneaks = Pose { size: v(NEAR * 1.02, NEAR * 0.95), up: goes.up - 2.0, lean: 0.10, arms: paws, feet: goes.feet.map(|f| Foot { up: f.up * 1.9, ..f }), face: hush, ..goes };
                let still = Pose { turn: 0.55, head: v(-0.50, 0.0), size: v(NEAR * 0.98, NEAR * 1.05), arms: paws, face: surprised(), ears: [-0.4, 0.4], fluff: 1.12, ..stand(t) };
                Shown { at: v(-48.0 + way - runs, 0.0), angle: 0.0, pose: if runs > 0.0 { Pose { size: v(NEAR, NEAR), ..flees } } else { sneaks.to(&still, caught) }, grips: free }
            }
            Peek::Slide => {
                let k = between(t, (0.1, 1.0), (3.0, 3.8));
                let brows = swing(t - 1.3, 0.5).max(0.0) * between(t, (1.3, 1.4), (2.2, 2.3));
                let wink = between(t, (2.35, 2.45), (2.70, 2.80));
                let cool = Face { open: [0.72, mix(0.72, 0.0, wink)], brows: v(0.9 * brows, 0.0), mouth: Mouth { smile: mix(0.35, 0.9, wink), open: 0.0, wide: 0.7 }, ..Face::default() };
                Shown { at: v(mix(-48.0, 38.0, k), 0.0), angle: 0.0, pose: Pose { arms: [arm(-0.95, 1.05, -0.25), arm(-1.0, 1.25, -0.35)], tilt: 0.10 * wink, face: cool, ..base }, grips: free }
            }
        }
    }
}

impl Pose {
    /// As in a mirror.
    pub fn mirrored(&self) -> Pose {
        let swap = |[a, b]: [f32; 2]| [b, a];
        Pose {
            turn: -self.turn,
            head: self.head.mirrored(),
            tilt: -self.tilt,
            nod: self.nod.mirrored(),
            lean: -self.lean,
            arms: [self.arms[1], self.arms[0]],
            feet: [self.feet[1], self.feet[0]],
            ears: swap(self.ears).map(|e| -e),
            curl: -self.curl,
            wind: self.wind.mirrored(),
            face: Face { open: swap(self.face.open), gaze: self.face.gaze.mirrored(), ..self.face },
            ..*self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::figure::outline;
    use crate::look::Look;
    use crate::world::rect;

    #[test]
    fn it_comes_from_out_of_sight_and_goes_back_there() {
        // A screen that has no other side near.
        let screen = rect(0.0, 0.0, 2000.0, 1400.0);
        for kind in Peek::ALL {
            for side in [-1.0f32, 1.0] {
                let from = kind.from(&screen, side, 0.4);
                let seen = |t: f32| {
                    let s = kind.at(t, side);
                    outline(&Look::default(), &s.pose).into_iter().flatten().filter(|p| screen.has(from + s.at + p.turned(s.angle))).count()
                };
                assert_eq!((seen(0.0), seen(kind.long())), (0, 0), "{kind:?} on {side}");
                let most = (0..100).map(|i| seen(kind.long() * i as f32 / 100.0)).max();
                assert!(most > Some(40), "{kind:?} on {side}: {most:?}");
            }
        }
    }

    #[test]
    fn it_moves_without_a_jump() {
        for kind in Peek::ALL {
            let steps = (kind.long() * 240.0) as usize;
            let all: Vec<Shown> = (0..=steps).map(|i| kind.at(i as f32 / 240.0, -1.0)).collect();
            for w in all.windows(2) {
                assert!((w[1].at - w[0].at).len() < 8.0 && (w[1].angle - w[0].angle).abs() < 0.08 && w[1].pose.is_sound(), "{kind:?}");
            }
        }
    }
}
