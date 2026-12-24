//! What carries it down when it falls from high up: how each of them falls and
//! swings, how it holds itself with it, and what it does when it is down.
use super::figure::reaching;
use super::moves::{self, COVERED, OPENS};
use super::pose::{Arm, Face, Foot, Mouth, Pose};
use crate::clothes::ChuteKind;
use crate::geom::{smooth, v, V2};
use std::f32::consts::{PI, TAU};

/// How it goes down with one of them at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// In units a second, down and to the side.
    pub fast: f32,
    pub aside: f32,
    /// Where the air holds it, from between its feet.
    pub at: V2,
    /// How far it leans when it hangs still, how strongly it comes back to
    /// that, how soon its swinging ends, and what keeps that going.
    pub rest: f32,
    pub pull: f32,
    pub calm: f32,
    pub push: f32,
}

/// How often two birds flap their wings, in a second.
pub const FLAPS: f32 = 2.9;

/// `t` is what the clock of the creature says: the drawing goes by that, too.
pub fn way(kind: ChuteKind, t: f32) -> Way {
    use ChuteKind::*;
    let wave = |fast: f32| (t * fast).sin();
    let all = Way { fast: 185.0, aside: 0.0, at: v(0.0, -150.0), rest: 0.0, pull: 7.0, calm: 0.45, push: 0.30 * wave(2.65) };
    match kind {
        None | Shorts => all,
        Round => Way { fast: 155.0, at: v(0.0, -190.0), pull: 5.0, calm: 0.5, push: 0.26 * wave(2.2), ..all },
        // To one side and to the other, and it leans into each turn.
        Glider => { let to = (t * 0.95).cos(); Way { fast: 160.0, aside: 100.0 * to, at: v(0.0, -170.0), rest: 0.18 * to, pull: 8.0, calm: 2.0, push: 0.0 } }
        // The wind has it, now here and now there.
        Kite => Way { fast: 170.0 + 40.0 * wave(3.3), aside: 58.0 * wave(2.1) + 26.0 * wave(3.7), at: v(0.0, -165.0), pull: 9.0, calm: 0.9, push: 0.55 * wave(3.0), ..all },
        // It hangs from one hand.
        Umbrella => Way { fast: 170.0 + 38.0 * wave(1.3), at: v(27.0, -150.0), rest: -0.19, pull: 6.0, calm: 0.9, push: 0.28 * wave(2.3), ..all },
        Blanket => Way { fast: 190.0, push: 0.34 * wave(2.65), ..all },
        // As leaves fall: across, and nearly still where it turns.
        Leaf => { let (s, c) = (t * 1.9).sin_cos(); Way { fast: 118.0 + 85.0 * c * c, aside: 118.0 * c, rest: -0.32 * s, pull: 14.0, calm: 3.0, push: 0.0, ..all } }
        Balloons => Way { fast: 135.0 + 30.0 * wave(2.6), aside: 16.0 * wave(0.8), at: v(0.0, -165.0), pull: 5.0, calm: 0.7, push: 0.18 * wave(2.2), ..all },
        Bubble => Way { fast: 122.0 + 18.0 * wave(1.7), aside: 36.0 * wave(0.9), at: v(0.0, -48.0), pull: 2.2, calm: 0.8, push: 0.17 * wave(1.3), ..all },
        Cloud => Way { fast: 128.0 + 26.0 * wave(1.6), aside: 24.0 * wave(0.7), at: v(0.0, 0.0), pull: 9.0, calm: 2.5, push: 0.30 * wave(1.2), ..all },
        Carpet => { let to = (t * 1.25).cos(); Way { fast: 150.0, aside: 135.0 * to, at: v(0.0, 0.0), rest: 0.15 * to, pull: 14.0, calm: 4.0, push: 0.0 } }
        // By fits and starts.
        Jetpack => Way { fast: 165.0 + 82.0 * wave(5.2), aside: 44.0 * wave(1.7), at: v(0.0, -48.0), pull: 16.0, calm: 3.2, push: 1.5 * wave(7.3), ..all },
        Propeller => Way { fast: 165.0 + 20.0 * wave(4.0), at: v(0.0, -112.0), pull: 9.0, calm: 0.7, push: 0.40 * wave(2.9), ..all },
        Birds => Way { fast: 145.0 + 48.0 * wave(FLAPS * TAU), aside: 34.0 * wave(1.0), pull: 7.0, calm: 0.7, push: 0.30 * wave(2.5), ..all },
    }
}

/// Whether it comes down over its head and lies there: cloth does, and a leaf.
pub fn lies(kind: ChuteKind) -> bool {
    matches!(kind, ChuteKind::None | ChuteKind::Shorts | ChuteKind::Round | ChuteKind::Blanket | ChuteKind::Leaf)
}

/// How long it has to do with it when it is down.
pub fn lasts(kind: ChuteKind) -> f32 {
    if lies(kind) { COVERED } else { 1.55 }
}

/// How far it goes from the middle of the creature, in units: to the sides, up
/// and down.
pub fn room(kind: ChuteKind) -> (f32, f32, f32) {
    use ChuteKind::*;
    match kind {
        None | Shorts | Blanket => (118.0, 162.0, 0.0),
        Round => (118.0, 188.0, 0.0),
        Glider => (138.0, 176.0, 0.0),
        Kite => (128.0, 212.0, 0.0),
        Umbrella => (122.0, 170.0, 0.0),
        Leaf => (122.0, 166.0, 0.0),
        Balloons => (118.0, 226.0, 0.0),
        Bubble => (112.0, 118.0, 122.0),
        Propeller => (128.0, 156.0, 122.0),
        Cloud | Jetpack => (128.0, 118.0, 122.0),
        Carpet => (158.0, 134.0, 122.0),
        Birds => (152.0, 184.0, 122.0),
    }
}

fn arm(up: f32, forward: f32, bend: f32) -> Arm {
    Arm { up, forward, bend, more: 0.0 }
}

fn foot(forward: f32, up: f32, sole: f32) -> Foot {
    Foot { forward, up, sole }
}

/// From -1 to 1 and back, once in so many seconds.
fn swing(t: f32, secs: f32) -> f32 {
    (t / secs * TAU).sin()
}

fn smile(open: f32) -> Mouth {
    Mouth { open, ..Mouth::default() }
}

/// The same with its hands there.
fn holding(pose: Pose, hands: [V2; 2], like: Arm) -> Pose {
    Pose { arms: [0, 1].map(|i| reaching(i, &pose, hands[i], like)), ..pose }
}

/// Where its hands are at the bar of a kite, and at the ropes of a swing.
const BAR: V2 = v(28.0, -98.0);
const ROPE: V2 = v(39.0, -50.0);

/// How it holds itself `t` seconds after it took it out, when its clock says
/// so; `aside` is how far it hangs behind.
pub fn pose(kind: ChuteKind, t: f32, clock: f32, aside: f32) -> Pose {
    use ChuteKind::*;
    // All begin the same way: it finds something behind its back, and up with
    // both hands.
    let begins = moves::chute(t, aside);
    let open = smooth(OPENS, OPENS + 0.16, t);
    let (past, way) = (t - OPENS, way(kind, clock));
    // At first it has to see what it has there.
    let new = smooth(1.3, 0.9, past);
    let legs = |i: f32, secs: f32| swing(t + i * secs * 0.5, secs);
    let glad = Face { mouth: smile(0.26), blush: 1.3, ..Face::default() };
    let up = Face { gaze: v(0.0, -0.95), brows: v(0.8, 0.2), mouth: Mouth { smile: 0.5, open: 0.40, wide: 0.9 }, ..Face::default() };
    let then = match kind {
        None | Shorts | Round | Blanket => return begins,
        Leaf => {
            // It lets itself be rocked.
            let calm = smooth(1.5, 2.0, past);
            return Pose { tilt: begins.tilt - 0.35 * aside * calm, face: begins.face.to(&moves::content(), if calm > 0.5 { 1.0 } else { 0.0 }), ..begins };
        }
        Glider => {
            // The hand on the side it goes to pulls.
            let to = way.aside / 100.0;
            Pose { arms: [arm(1.74 + 0.30 * to, 0.0, 0.26), arm(1.74 - 0.30 * to, 0.0, 0.26)], head: v(0.42 * to, -0.16 * new + 0.04), face: Face { gaze: v(0.7 * to, 0.15), brows: v(0.2, -0.2), ..glad }.to(&up, new), ..begins }
        }
        Kite => {
            let run = [0.0, 1.0].map(|i| foot(5.0 * legs(i, 0.9), -1.0 + 2.6 * legs(i + 0.5, 0.9), 0.22));
            let wow = Face { mouth: smile(0.50 + 0.12 * swing(t, 0.8)), brows: v(0.6, 0.0), blush: 1.3, ..Face::default() };
            holding(Pose { size: v(0.96, 1.05), head: v(0.24 * swing(t, 2.3), -0.10 * new), nod: v(0.0, 1.0), feet: run, face: wow.to(&up, new), ..begins }, [BAR.mirrored(), BAR], Arm { more: 0.74, ..arm(2.2, 0.2, 0.1) })
        }
        Umbrella => {
            // Very fine, and now and then it waves to somebody.
            let greets = smooth(0.55, 0.85, swing(t - 0.6, 4.4));
            let wave = arm(1.38, 0.0, 0.95 + 0.42 * swing(t, 0.46));
            let proud = if new < 0.5 && greets < 0.5 { moves::content() } else { glad };
            Pose {
                size: v(0.97, 1.045),
                nod: v(1.6, 0.0),
                tilt: 0.12 - 0.2 * (aside - way.rest),
                head: v(0.12 * swing(t, 4.4), -0.05),
                arms: [arm(0.42 + 0.06 * swing(t, 1.9), 0.0, 0.22).to(&wave, greets), Arm { more: 0.55, ..arm(2.36, 0.0, 0.05) }],
                feet: [foot(3.4 * swing(t, 2.6), -1.0, 0.1), foot(-3.4 * swing(t, 2.6), 1.6, 0.1)],
                face: proud.to(&up, new),
                ..begins
            }
        }
        Balloons => {
            let kick = [0.0, 1.0].map(|i| foot(2.0 + 4.4 * legs(i, 0.95), -1.6 + 2.4 * legs(i + 0.5, 0.95), 0.32));
            let laughs = swing(t, 3.4) > 0.2 && new < 0.5;
            Pose { head: v(0.20 * swing(t, 2.9), -0.22 * new - 0.04), feet: kick, face: if laughs { moves::laughing(t) } else { glad.to(&up, new) }, ..begins }
        }
        Bubble => {
            // It touches the wall, here and there.
            let sit = moves::sit(t, false);
            let touch = |i: usize| { let far = smooth(0.1, 0.8, swing(t + i as f32 * 1.7, 3.4)); arm(0.20, 0.42, 0.25).to(&arm(1.15, 0.35, 0.45), far) };
            let looks = v(0.75 * swing(t, 3.4), -0.55 + 0.35 * swing(t, 2.3));
            let wonder = Face { gaze: looks, brows: v(0.8, 0.2), mouth: Mouth { smile: 0.7, open: 0.30, wide: 0.75 }, blush: 1.2, ..Face::default() };
            Pose { up: -6.0, head: v(0.34 * looks.x, 0.26 * looks.y), arms: [touch(0), touch(1)], feet: [foot(14.0 + 1.5 * legs(0.0, 1.9), 1.0, 0.95), foot(14.0 + 1.5 * legs(1.0, 1.9), 1.0, 0.95)], face: wonder, tilt: -0.3 * aside, ..sit }
        }
        Cloud => {
            // As in a bed, but for a look over its edge.
            let sit = moves::sit(t, false);
            let peeps = smooth(0.35, 0.7, swing(t - 1.0, 5.2)) - smooth(0.35, 0.7, -swing(t - 1.0, 5.2));
            let cozy = if peeps.abs() < 0.3 && new < 0.5 { Face { mouth: Mouth { smile: 1.1, ..Mouth::default() }, ..moves::content() } } else { Face { gaze: v(0.8 * peeps, 0.5 * peeps.abs()), ..glad } };
            Pose { up: -7.0, head: v(0.40 * peeps, 0.12 * peeps.abs() - 0.06), tilt: 0.10 * peeps + 0.03 * swing(t, 3.1), arms: [arm(0.92, 0.10, 0.10); 2], feet: [foot(15.0 + legs(0.0, 2.4), 1.2, 0.95), foot(15.0 + legs(1.0, 2.4), 1.2, 0.95)], face: cozy, ..sit }
        }
        Carpet => {
            // On a wave, with its arms for the balance.
            let to = way.aside / 135.0;
            Pose {
                turn: 0.62 * to,
                head: v(-0.18 * to, -0.02),
                up: -3.4,
                size: v(1.03, 0.96 + 0.015 * swing(t, 1.1)),
                tilt: -0.5 * aside,
                arms: [arm(0.98 + 0.26 * swing(t, 1.7), 0.15, 0.20), arm(0.98 - 0.26 * swing(t, 1.7), -0.15, 0.20)],
                feet: [foot(5.0, 0.0, 0.0), foot(-5.0, 0.0, 0.0)],
                face: Face { gaze: v(0.4 * to, 0.1), brows: v(0.3, -0.25), mouth: smile(0.42), blush: 1.2, ..Face::default() },
                ..Pose::default()
            }
        }
        Jetpack => {
            // Each time it stutters, so does the heart.
            let off = smooth(0.35, 0.85, (clock * 5.2).sin());
            let shakes = (t * 61.0).sin();
            let brave = Face { brows: v(0.1, -0.5), squint: 0.35, mouth: Mouth { smile: 1.0, open: 0.34, wide: 1.1 }, blush: 1.2, ..Face::default() };
            Pose {
                nod: v(0.35 * shakes, 0.8),
                head: v(0.0, 0.06),
                arms: [arm(0.98 + 0.05 * shakes + 0.34 * off, 0.0, 0.12), arm(0.98 - 0.05 * shakes + 0.34 * off, 0.0, 0.12)],
                feet: [foot(-2.0 + 3.0 * off, -1.0 + 0.4 * shakes, 0.12), foot(-2.0 - 3.0 * off, -1.0 - 0.4 * shakes, 0.12)],
                ears: [-0.35, 0.35],
                face: brave.to(&moves::surprised(), off),
                ..Pose::default()
            }
        }
        Propeller => {
            // It turns a little the other way, and its neck gets long.
            let round = 0.85 * swing(t, 3.3) * smooth(0.2, 0.9, past);
            let funny = Face { mouth: smile(0.38), brows: v(0.5, 0.2), gaze: v(0.0, -0.5 * new), blush: 1.25, ..Face::default() };
            Pose {
                turn: round,
                head: v(0.18 * swing(t, 3.3), 0.0),
                size: v(0.95, 1.06),
                nod: v(0.0, -2.8),
                arms: [arm(0.72 + 0.12 * swing(t, 0.62), 0.0, 0.18), arm(0.72 - 0.12 * swing(t, 0.62), 0.0, 0.18)],
                feet: [foot(3.0 * legs(0.0, 1.3), -2.0, 0.25), foot(3.0 * legs(1.0, 1.3), -2.0, 0.25)],
                face: funny.to(&moves::surprised(), smooth(0.9, 0.5, past)),
                ..Pose::default()
            }
        }
        Birds => {
            // On a swing, and thanks go to one and to the other.
            let sit = moves::sit(t, true);
            let to = smooth(-0.4, 0.4, swing(t, 4.6)) * 2.0 - 1.0;
            let kick = 5.0 * swing(t, 2.5);
            let thanks = Face { gaze: v(0.6 * to, -0.75), mouth: smile(0.30), blush: 1.35, ..Face::default() };
            holding(Pose { head: v(0.30 * to, -0.26), feet: [foot(10.0 + kick, -7.4 - 0.25 * kick, 0.24), foot(10.0 + kick, -7.4 - 0.25 * kick, 0.24)], face: thanks, tilt: 0.05 * to, ..sit }, [ROPE.mirrored(), ROPE], arm(0.62, 0.25, 0.95))
        }
    };
    begins.to(&then, open)
}

/// What it does `t` seconds after it is down.
pub fn after(kind: ChuteKind, t: f32) -> Pose {
    use ChuteKind::*;
    if lies(kind) {
        return moves::covered(t);
    }
    let all = lasts(kind);
    let base = moves::stand(t);
    let k = smooth(0.0, 0.25, t) * smooth(all, all - 0.3, t);
    let wave = arm(1.40, 0.0, 0.95 + 0.42 * swing(t, 0.42));
    let back = arm(0.10, -1.05, 0.25);
    // It looks after what flies away, and waves to it.
    let bye = |to: V2| Pose {
        head: v(to.x * 0.45, to.y * 0.30) * k,
        tilt: 0.08 * k,
        arms: [base.arms[0], base.arms[1].to(&wave, k)],
        face: Face { gaze: to * k, mouth: smile(0.30 * k), blush: 1.0 + 0.3 * k, ..Face::default() },
        ..base
    };
    match kind {
        Balloons => bye(v(0.1, -1.0)),
        Kite => bye(v(0.8, -0.8)),
        Birds => bye(v(0.75 * swing(t, 1.4), -0.9)),
        Carpet => bye(v(0.95, -0.25)),
        // It pulls it in, hand over hand.
        Glider => {
            let hand = |i: f32| { let (s, c) = (t * 11.0 + i * PI).sin_cos(); arm(0.70 + 0.30 * s, 0.62 + 0.45 * c, 0.62) };
            let pulls = k * smooth(1.25, 1.05, t);
            Pose { up: -2.0 * pulls, head: v(0.0, 0.10 * pulls), arms: [base.arms[0].to(&hand(0.0), pulls), base.arms[1].to(&hand(1.0), pulls)], face: Face { brows: v(0.0, -0.45 * pulls), squint: 0.35 * pulls, mouth: Mouth { smile: 0.8, open: 0.12 * pulls, wide: 0.85 }, ..Face::default() }, ..base }
        }
        // Closes it, and puts it behind its back.
        Umbrella => {
            let holds = Arm { more: 0.30, ..arm(1.95, 0.0, 0.10) };
            let (closes, away) = (smooth(0.35, 0.60, t), smooth(0.72, 0.98, t));
            let hand = holds.to(&arm(1.2, 0.35, 0.5), closes).to(&back, away).to(&base.arms[1], smooth(1.15, 1.45, t));
            Pose { tilt: 0.10 * k, arms: [base.arms[0], hand], face: if t < 0.75 { moves::content() } else { Face { mouth: smile(0.16), blush: 1.2, ..Face::default() } }, ..base }
        }
        // Where is it?
        Bubble => {
            let laughs = t > 0.72;
            let startled = smooth(0.85, 0.65, t);
            Pose { up: -7.0 * smooth(0.35, 0.0, t), arms: [base.arms[0].to(&arm(0.95, 0.2, 0.5), startled * k), base.arms[1].to(&arm(0.95, 0.2, 0.5), startled * k)], fluff: 1.0 + 0.10 * startled, face: if laughs { moves::laughing(t) } else { moves::surprised() }, ..base }
        }
        Cloud => Pose { head: v(0.40 * swing(t, 1.3), 0.26) * k, arms: [base.arms[0].to(&arm(0.42, 0.1, 0.1), k), base.arms[1].to(&arm(0.42, 0.1, 0.1), k)], face: Face { gaze: v(0.7 * swing(t, 1.3), 0.7) * k, mouth: smile(0.14 * k), ..Face::default() }, ..base },
        // That was hot.
        Jetpack => {
            let takes = smooth(0.45, 0.70, t) * smooth(1.45, 1.20, t);
            Pose { arms: [base.arms[0].to(&back, takes), base.arms[1].to(&back, takes)], nod: v(0.0, 0.8 * k), face: Face { open: [1.0 - k; 2], arch: 0.6, mouth: Mouth { smile: 0.3, open: 0.40 * k, wide: 0.5 }, blush: 1.35, ..Face::default() }, ..base }
        }
        // Everything still goes round.
        _ => {
            let dizzy = smooth(1.15, 0.85, t);
            let takes = smooth(0.62, 0.86, t);
            let grips = arm(1.72, 0.0, 0.72);
            Pose { tilt: 0.13 * (t * 7.5).sin() * dizzy, nod: v(2.0 * (t * 7.5).sin(), 0.0) * dizzy, arms: [base.arms[0], base.arms[1].to(&grips, k).to(&back, takes).to(&base.arms[1], smooth(1.25, 1.5, t))], face: Face { dizzy: if dizzy > 0.5 { 1.0 } else { 0.0 }, mouth: Mouth { smile: 0.6, open: 0.22 * k, wide: 0.9 }, ..Face::default() }, ..base }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clothes::Kind;

    #[test]
    fn with_each_of_them_it_falls_slowly_and_holds_itself_well() {
        for kind in ChuteKind::ALL.iter().copied() {
            for i in 0..600 {
                let t = i as f32 / 60.0;
                let w = way(kind, t);
                assert!((60.0..260.0).contains(&w.fast) && w.aside.abs() < 150.0 && w.rest.abs() < 0.4 && w.pull > 0.0 && w.calm > 0.0, "{kind:?} at {t}: {w:?}");
                assert!(pose(kind, t, t + 3.0, 0.2 * (t * 2.0).sin()).is_sound() && after(kind, t).is_sound(), "{kind:?} at {t}");
            }
            let (aside, up, _) = room(kind);
            assert!(aside >= 84.0 && up >= 112.0 && lasts(kind) >= 1.0, "{kind:?}");
        }
    }
}
