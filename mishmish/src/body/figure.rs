//! What it is made of, and where each part is in a pose, from the back to the
//! front. It is about 100 high, stands on y = 0, and x = 0 is its middle.
use super::pose::{Arm, Foot, Pose};
use super::shape::{Ball, Limb};
use super::wear;
use crate::clothes::{HatKind, ScarfKind, ShoesKind, TieKind};
use crate::geom::{mix, smooth, v, v3, Turn, V2, V3};
use crate::look::{EarShape, HairStyle, Look, Tail};

/// The middle of the head and of the trunk, and half of their size.
pub const HEAD: (V2, V2) = (v(0.0, -75.0), v(28.5, 22.5));
pub const TRUNK: (V2, V2) = (v(0.0, -32.5), v(26.0, 22.5));
/// How high the neck is, which the head is tilted about.
pub const NECK: f32 = HEAD.0.y + HEAD.1.y;
/// The middle of the bare face on the head and half of its size, in radians.
pub const FACE: (V2, V2) = (v(0.0, 0.33), v(0.88, 0.76));
/// And of the second color on the belly.
pub const BELLY: (V2, V2) = (v(0.0, 0.12), v(0.72, 0.78));

/// Of two, 0 is on the left of the screen when it looks at you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Tail,
    Leg(usize),
    Foot(usize),
    Trunk,
    Arm(usize),
    Hand(usize),
    Ear(usize),
    Head,
    Face,
    /// The hair on the head, one lock after the other.
    Lock(usize),
    /// What it wears has the shape of what it is on. Of a hat, 0 is what is
    /// behind the head.
    Hat(usize),
    Bobble,
    Glasses,
    Scarf,
    /// At the neck, in front of the chin.
    Bow,
    Tie,
    /// What hangs around the neck, over the jacket.
    Necklace,
    Shirt,
    Jacket,
    Sleeve(usize),
    /// Of a glove.
    Cuff(usize),
    /// The upper part of trousers, and one leg of them.
    Hips,
    Trouser(usize),
    Sock(usize),
    /// What it has on its back: 0 is behind it, 1 is what goes over its
    /// shoulders in front, and 2 is over it when one sees it from behind.
    Back(usize),
    Umbrella,
    /// Something else, in its other hand.
    Held,
}

/// A bare hand: fingers in one, and a thumb.
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    /// The wrist, and which way the fingers are; shorter than 1 when they
    /// point to you or away.
    pub at: V2,
    pub way: V2,
    /// Where the thumb is seen, across the fingers: -1 to 1.
    pub thumb: f32,
    /// What is nearer to you is larger.
    pub size: f32,
}

/// A bare foot that looks out of the fur of the leg.
#[derive(Clone, Copy, Debug)]
pub struct Sole {
    /// The middle of its lower edge.
    pub at: V2,
    /// Which way its toes are: 0 to you, 1.5 to the right.
    pub turn: f32,
    pub sole: f32,
    pub side: f32,
    pub size: f32,
}

#[derive(Clone, Debug)]
pub enum Solid {
    Ball(Ball),
    Limb(Limb),
    Hand(Hand),
    Foot(Sole),
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub part: Part,
    pub solid: Solid,
    /// Whether it goes along when the head is tilted.
    pub on_head: bool,
}

pub struct Figure {
    pub pieces: Vec<Piece>,
    /// What the head is tilted about.
    pub neck: V2,
}

/// Something beside the axis of the body, as it is seen when that is turned.
fn spun(p: V3, turn: (f32, f32)) -> V3 {
    let (s, c) = turn;
    v3(p.x * c + p.z * s, p.y, p.z * c - p.x * s)
}

const SIDES: [f32; 2] = [-1.0, 1.0];

/// How much larger something looks that is so far in front.
fn near(z: f32) -> f32 {
    1.0 + z.clamp(-10.0, 30.0) * 0.011
}

/// An arm before the body is turned: the shoulder, and which way its upper and
/// its lower part go.
fn joints(side: f32, a: &Arm, up: f32) -> (V3, V3, V3) {
    // From hanging down to the side and up, and all of that forwards.
    let go = |angle: f32| {
        let ((s, c), (fs, fc)) = (angle.sin_cos(), a.forward.sin_cos());
        v3(s * side, c * fc, c * fs)
    };
    let angle = 0.62 + a.up;
    (v3(side * 20.5, -48.5 - up, 0.0), go(angle), go(angle - 0.26 + a.bend))
}

/// How long the upper and the lower part of an arm are, and from there to the
/// middle of its hand.
const ARM: (f32, f32, f32) = (13.0, 12.5, 4.0);

/// Where a hand is, as it is seen from between the feet before the body leans.
pub fn hand(i: usize, pose: &Pose) -> V2 {
    let (a, longer) = (&pose.arms[i], 1.0 + pose.arms[i].more);
    let (shoulder, upper, fore) = joints(SIDES[i], a, pose.up);
    spun(shoulder + upper * (ARM.0 * longer) + fore * (ARM.1 * longer + ARM.2), pose.turn.sin_cos()).flat()
}

/// How an arm has to be held so that its hand is at `to`, as it is seen from
/// between the feet before the body leans, and else as `like` as that goes. If
/// it is too far away, the arm is stretched towards it.
pub fn reaching(i: usize, pose: &Pose, to: V2, like: Arm) -> Arm {
    let (side, spin) = (SIDES[i], pose.turn.sin_cos());
    let longer = 1.0 + like.more;
    let hand = |q: [f32; 3]| {
        let (shoulder, upper, fore) = joints(side, &Arm { up: q[0], forward: q[1], bend: q[2], more: 0.0 }, pose.up);
        spun(shoulder + upper * (ARM.0 * longer) + fore * (ARM.1 * longer + ARM.2), spin).flat()
    };
    // No further than the arm is long.
    let from = spun(joints(side, &like, pose.up).0, spin).flat();
    let far = (to - from).len();
    let to = from.to(to, (((ARM.0 + ARM.1) * longer + ARM.2 - 0.6) / far.max(1.0)).min(1.0));
    const MOST: [(f32, f32); 3] = [(-1.3, 2.7), (-1.2, 3.0), (-0.9, 2.4)];
    let first = [like.up, like.forward, like.bend];
    let mut q = first;
    // Newton's way, held back a little by where it came from.
    for _ in 0..9 {
        let at = hand(q);
        let slope: [V2; 3] = std::array::from_fn(|n| {
            let mut near = q;
            near[n] += 0.01;
            (hand(near) - at) * 100.0
        });
        let off = to - at;
        let hold = 1.6f32;
        let mut m = [[0.0f32; 4]; 3];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] = slope[r].dot(slope[c]);
            }
            m[r][r] += hold * hold;
            m[r][3] = slope[r].dot(off) + hold * hold * 0.25 * (first[r] - q[r]);
        }
        for r in 0..3 {
            for below in r + 1..3 {
                let by = m[below][r] / m[r][r];
                for c in r..4 {
                    m[below][c] -= by * m[r][c];
                }
            }
        }
        let mut step = [0.0f32; 3];
        for r in (0..3).rev() {
            step[r] = (m[r][3] - (r + 1..3).map(|c| m[r][c] * step[c]).sum::<f32>()) / m[r][r];
        }
        for n in 0..3 {
            q[n] = (q[n] + step[n].clamp(-0.5, 0.5)).clamp(MOST[n].0, MOST[n].1);
        }
    }
    Arm { up: q[0], forward: q[1], bend: q[2], more: like.more }
}

/// The last two are how far in front its upper part is, and how much its hand
/// points to you.
fn arm(side: f32, a: &Arm, up: f32, turn: (f32, f32)) -> (Limb, Hand, f32, f32) {
    let (shoulder, upper, fore) = joints(side, a, up);
    let angle = 0.62 + a.up;
    let elbow = shoulder + upper * (ARM.0 * (1.0 + a.more));
    let wrist = elbow + fore * (ARM.1 * (1.0 + a.more));
    let soft = elbow * 0.72 + (shoulder + wrist) * 0.14;
    let seen = [shoulder, (shoulder + soft) * 0.5, soft, (soft + wrist) * 0.5, wrist].map(|p| spun(p, turn));
    let limb = Limb::new(&seen.map(V3::flat), &[5.6, 6.6, 6.8, 6.3, 5.6]);
    // The thumb is on the inside, on top when the arm is out to the side, and
    // always a little in front.
    let (s, c) = (angle - 0.26 + a.bend).sin_cos();
    let thumb = spun(v3(-side * c.abs(), -s * 0.9, 0.6).unit(), turn).flat();
    let way = spun(fore, turn).flat();
    let hand = Hand { at: seen[4].flat(), way, thumb: { let across = way.unit().side(); thumb.x * across.x + thumb.y * across.y }, size: near(seen[4].z) };
    (limb, hand, spun(shoulder + upper * 9.0, turn).z, spun(fore, turn).z)
}

fn leg(side: f32, f: &Foot, up: f32, turn: f32) -> (Limb, Sole, f32) {
    let spin = turn.sin_cos();
    let hip = spun(v3(side * 12.8, -19.0 - up, 0.0), spin);
    let foot = spun(v3(side * 13.6, -f.up, 1.5 + f.forward), spin);
    // The toes look out of its fur, from the side as well.
    let ankle = foot.flat() + v(-3.4 * spin.0 * (1.0 - f.sole), -5.6 - 3.0 * f.sole);
    let middle = hip.flat().to(ankle, 0.5);
    let by = mix(1.0, 0.84, spin.0.abs());
    let limb = Limb::new(&[hip.flat(), middle, ankle], &[9.6 * by, 10.6 * by, 10.0 * by]);
    (limb, Sole { at: foot.flat(), turn, sole: f.sole, side, size: near(foot.z - 8.0) }, foot.z)
}

/// The hair on the head at rest, from its middle: places, half of the width at
/// each, and whether it lies on the front or stands up.
fn hair(style: HairStyle) -> Vec<(Vec<V2>, Vec<f32>, bool)> {
    // Low, and over to one side.
    let wave = || (vec![v(-5.0, -15.0), v(-0.6, -18.6), v(3.6, -21.4), v(5.4, -24.9), v(3.8, -27.7), v(0.9, -27.5)], vec![1.4, 3.3, 3.1, 2.3, 1.3, 0.1], false);
    match style {
        HairStyle::None => Vec::new(),
        HairStyle::Wave => vec![wave()],
        HairStyle::Curl => {
            let curl = vec![v(7.6, -16.2), v(4.2, -17.7), v(0.6, -17.6), v(-2.3, -15.6), v(-2.9, -12.5), v(-1.0, -10.2), v(1.8, -10.4), v(3.0, -12.4), v(2.0, -13.8), v(0.9, -13.2)];
            vec![(curl, vec![0.6, 1.5, 2.0, 2.2, 2.1, 1.8, 1.4, 1.0, 0.6, 0.2], true)]
        }
        // All from one place, the middle one on top.
        HairStyle::Fringe => [2.0f32, -2.0, 1.0, -1.0, 0.0].iter().map(|i| {
            let x = |t: f32| (1.0 + 7.0 * i) * t;
            (vec![v(x(0.2), -20.0), v(x(0.6), -16.0), v(x(0.95), -11.0), v(x(1.05), -5.5 - 1.2 * i.abs())], vec![3.6, 4.6, 3.8, 0.2], true)
        }).collect(),
        HairStyle::Tuft => [1.0f32, -1.0, 0.0].iter().map(|i| (vec![v(i * 2.0, -18.0), v(i * 3.2, -24.0), v(i * 5.4, -29.5), v(i * 8.6 + 1.6, -33.5 + i * i * 3.0)], vec![2.6, 3.2, 2.2, 0.1], false)).collect(),
        HairStyle::Leaf => vec![
            (vec![v(0.0, -19.0), v(-0.8, -24.5), v(-0.4, -28.5), v(1.8, -32.0)], vec![1.9, 1.8, 1.6, 1.5], false),
            (vec![v(0.0, -28.0), v(5.5, -34.6), v(14.0, -36.0), v(22.0, -29.0)], vec![0.9, 5.4, 5.9, 0.1], false),
        ],
    }
}

/// From its root on the head, outwards and down: places, half of the width at
/// each, how far from the top it grows, and whether it hangs in front.
fn ear(shape: EarShape) -> Option<(Vec<V2>, Vec<f32>, f32, bool)> {
    Some(match shape {
        EarShape::None => return None,
        EarShape::Round => (vec![v(0.0, 0.0), v(2.5, -5.5), v(5.5, -11.0), v(8.0, -16.0)], vec![6.0, 9.4, 9.6, 6.0], 0.74, false),
        EarShape::Pointed => (vec![v(0.0, 0.0), v(2.0, -8.0), v(5.0, -16.0), v(9.5, -25.0)], vec![10.0, 9.2, 5.6, 0.2], 0.62, false),
        EarShape::Long => (vec![v(0.0, 0.0), v(0.5, -13.0), v(2.5, -26.0), v(5.0, -38.0), v(6.5, -45.0)], vec![5.0, 6.6, 7.6, 6.2, 3.0], 0.40, false),
        EarShape::Floppy => (vec![v(0.0, 0.0), v(9.0, -2.0), v(15.5, 7.0), v(17.5, 20.0), v(15.0, 31.0)], vec![4.6, 6.4, 7.8, 8.6, 4.6], 0.98, true),
    })
}

pub fn figure(look: &Look, pose: &Pose) -> Figure {
    let clothes = &look.clothes;
    let holds = clothes.hand.is_on() && wear::free(pose, 1) > 0.02;
    let pose = &wear::holding(look, pose);
    let spin = pose.turn.sin_cos();
    let limb = |part, l| Piece { part, solid: Solid::Limb(l), on_head: false };
    let mut pieces = Vec::with_capacity(20);

    let arms = [0, 1].map(|i| arm(SIDES[i], &pose.arms[i], pose.up, spin));
    if clothes.umbrella.is_on() {
        pieces.push(Piece { part: Part::Umbrella, solid: Solid::Hand(arms[0].1), on_head: false });
    }
    let trunk = Ball { top: 0.94, square: (2.2, 2.35), ..Ball::round(TRUNK.0 + v(0.0, -pose.up), TRUNK.1, Turn::new(pose.turn, 0.0)) };
    let on_trunk = |part| Piece { part, solid: Solid::Ball(trunk), on_head: false };
    if clothes.back.is_on() {
        pieces.push(on_trunk(Part::Back(0)));
    }
    let push_arm = |pieces: &mut Vec<Piece>, i: usize| {
        if i == 1 && clothes.hand.is_on() {
            pieces.push(Piece { part: Part::Held, solid: Solid::Hand(arms[1].1), on_head: false });
        }
        let (hand, arm) = (Piece { part: Part::Hand(i), solid: Solid::Hand(arms[i].1), on_head: false }, limb(Part::Arm(i), arms[i].0.clone()));
        let sleeve = (wear::sleeves(look) > 0.0).then(|| limb(Part::Sleeve(i), arms[i].0.clone()));
        let cuff = clothes.gloves.is_on().then(|| Piece { part: Part::Cuff(i), ..hand.clone() });
        let around = std::iter::once(arm).chain(sleeve).chain(cuff);
        // It looks out of the fur, and is before it when it points to you.
        if arms[i].3 > 0.62 {
            pieces.extend(around.chain([hand]));
        } else {
            pieces.push(hand);
            pieces.extend(around);
        }
    };
    // One that is held up comes from behind the shoulder.
    let behind = |i: usize| arms[i].2 < -5.0;
    let held_up = |i: usize| arms[i].0.at(0.3).1.y < 0.25 && arms[i].2 < 4.0;
    // A hand before the face is in front of the head; one beside it isn't.
    let raised = |i: usize| {
        let off = arms[i].1.at + arms[i].1.way * 6.0 - (HEAD.0 + pose.nod + v(0.0, -pose.up));
        // So is the nearer one with what it holds.
        i == 1 && holds && arms[1].2 > 12.0 || v(off.x / HEAD.1.x, off.y / HEAD.1.y).len() < 1.12
    };
    for i in [0, 1] {
        if behind(i) {
            push_arm(&mut pieces, i);
        }
    }

    let tail = tail(look.tail, pose, spin);
    if let Some((piece, true)) = &tail {
        pieces.push(piece.clone());
    }

    let legs = [0, 1].map(|i| leg(SIDES[i], &pose.feet[i], pose.up, pose.turn));
    let mut order = [0, 1];
    if legs[0].2 > legs[1].2 {
        order = [1, 0];
    }
    // Feet that are stretched towards you are in front of the belly.
    let ahead = |i: usize| legs[i].2 > 9.0;
    // A foot is below the fur of its leg (0), a shoe over that (1) and a boot
    // over the trousers too (2). One whose sole is seen is over all (3).
    let foot_at = |i: usize| match clothes.shoes.kind {
        _ if legs[i].1.sole > 0.5 => if ahead(i) { 3 } else { 2 },
        ShoesKind::None | ShoesKind::Sandals if !clothes.socks.is_on() => 0,
        // Its ears stand before the belly.
        ShoesKind::Bunny if legs[i].2 > 0.0 => 3,
        kind if wear::boots(kind) => 2,
        _ => 1,
    };
    // A sock is over the fur too, and the foot in it is not seen.
    let foot = |i: usize| {
        let piece = |part| Piece { part, solid: Solid::Foot(legs[i].1), on_head: false };
        let sock = clothes.socks.is_on();
        [sock.then(|| piece(Part::Sock(i))), (!sock || clothes.shoes.is_on()).then(|| piece(Part::Foot(i)))].into_iter().flatten()
    };
    let push_leg = |pieces: &mut Vec<Piece>, i: usize| {
        let trouser = (wear::trousers(look) > 0.0).then(|| limb(Part::Trouser(i), legs[i].0.clone()));
        for (n, part) in [Some(limb(Part::Leg(i), legs[i].0.clone())), trouser, None].into_iter().enumerate() {
            if foot_at(i) == n {
                pieces.extend(foot(i));
            }
            pieces.extend(part);
        }
    };
    for i in order {
        if !ahead(i) {
            push_leg(&mut pieces, i);
        }
    }
    for i in [0, 1] {
        if !behind(i) && !raised(i) && held_up(i) {
            push_arm(&mut pieces, i);
        }
    }
    pieces.push(on_trunk(Part::Trunk));
    for i in order {
        if ahead(i) {
            push_leg(&mut pieces, i);
        }
    }
    // A shirt with a collar goes into the trousers, the others over them.
    let tie = clothes.tie.kind;
    let is_tie = matches!(tie, TieKind::Tie | TieKind::Dotted | TieKind::Slim);
    let mut worn = [
        (Part::Hips, clothes.trousers.is_on()),
        (Part::Shirt, clothes.shirt.is_on()),
        (Part::Tie, is_tie),
        (Part::Jacket, clothes.jacket.is_on()),
        (Part::Necklace, clothes.tie.is_on() && !is_tie && tie != TieKind::BowTie),
        (Part::Back(1), clothes.back.is_on()),
    ];
    if wear::tucked(look) {
        worn.swap(0, 1);
    }
    pieces.extend(worn.into_iter().filter(|w| w.1).map(|w| on_trunk(w.0)));
    pieces.extend(order.into_iter().filter(|i| foot_at(*i) == 3).flat_map(foot));
    if let Some((piece, false)) = tail {
        pieces.push(piece);
    }
    for i in [0, 1] {
        if !behind(i) && !raised(i) && !held_up(i) {
            push_arm(&mut pieces, i);
        }
    }

    if clothes.back.is_on() {
        pieces.push(on_trunk(Part::Back(2)));
    }
    // The chin lies on a scarf, but a bow is in front of it.
    if clothes.scarf.is_on() {
        pieces.push(on_trunk(Part::Scarf));
    }
    head(look, pose, &mut pieces);
    if clothes.scarf.kind == ScarfKind::Bow || clothes.tie.kind == TieKind::BowTie {
        pieces.push(on_trunk(Part::Bow));
    }
    for i in [0, 1] {
        if !behind(i) && raised(i) {
            push_arm(&mut pieces, i);
        }
    }
    Figure { pieces, neck: v(0.0, NECK - pose.up) + pose.nod * 0.5 }
}

fn tail(kind: Tail, pose: &Pose, spin: (f32, f32)) -> Option<(Piece, bool)> {
    let at = |x: f32, y: f32| spun(v3(x, y - pose.up, -20.0), spin);
    // It is behind, unless it has turned its back to you.
    let far = spin.1 > -0.2;
    let solid = match kind {
        Tail::None => return None,
        Tail::Puff => Solid::Ball(Ball::round(at(22.0, -17.0).flat() + v(0.0, pose.tail * 3.0), v(7.4, 7.0), Turn::new(pose.turn, 0.0))),
        Tail::Bushy => {
            let root = v(8.0, -14.0);
            let points = [root, v(28.0, -9.0), v(41.0, -20.0), v(39.0, -38.0), v(46.0, -54.0)];
            let swung = |i: usize| root + (points[i] - root).turned(pose.tail * i as f32 / 4.0);
            Solid::Limb(Limb::new(&[0, 1, 2, 3, 4].map(|i| { let p = swung(i); at(p.x, p.y).flat() }), &[4.6, 8.6, 12.0, 11.0, 0.6]))
        }
    };
    Some((Piece { part: Part::Tail, solid, on_head: false }, far))
}

fn head(look: &Look, pose: &Pose, pieces: &mut Vec<Piece>) {
    let turn = Turn::new(pose.turn + pose.head.x, pose.head.y);
    let middle = HEAD.0 + pose.nod + v(0.0, -pose.up);
    let ball = Ball { square: (2.1, 2.25), ..Ball::round(middle, HEAD.1, turn) };
    let put = |part, l| Piece { part, solid: Solid::Limb(l), on_head: true };
    let on_it = |part, ball| Piece { part, solid: Solid::Ball(ball), on_head: true };
    let hat = &look.clothes.hat;
    if hat.is_on() {
        pieces.push(on_it(Part::Hat(0), ball));
    }
    let bobbles: Vec<(Piece, bool)> = wear::bobbles(hat.kind, &ball).into_iter().map(|(b, behind)| (on_it(Part::Bobble, b), behind)).collect();
    // One at a side is behind the head, one on top only behind its hat.
    let beside = !matches!(hat.kind, HatKind::Beanie | HatKind::Party);
    pieces.extend(bobbles.iter().filter(|b| b.1 && beside).map(|b| b.0.clone()));

    let mut in_front = Vec::new();
    if let Some((points, wide, along, hangs)) = ear(look.ears.shape).filter(|_| !wear::hides_ears(look)) {
        let by = look.ears.size.clamp(50, 160) as f32 / 100.0;
        for (i, side) in SIDES.into_iter().enumerate() {
            let (s, c) = along.sin_cos();
            let grows = turn.of(v3(s * side, -c, -0.12) * 0.92);
            let root = ball.at(grows.flat());
            let n = points.len() as f32 - 1.0;
            let all: Vec<V2> = points.iter().enumerate().map(|(k, p)| {
                let p = p.turned(pose.ears[i] * k as f32 / n) * by;
                root + turn.of(v3(p.x * side, p.y, 0.0)).flat()
            }).collect();
            let piece = put(Part::Ear(i), Limb::new(&all, &wide.iter().map(|w| w * by).collect::<Vec<_>>()));
            // The nearer one is in front when it looks to the side.
            if hangs || grows.z > 0.35 { in_front.push(piece) } else { pieces.push(piece) }
        }
    }

    let by = look.hair.size.clamp(50, 160) as f32 / 100.0 * (1.0 + 0.40 * look.lived.much().0);
    let style = if wear::hides_hair(look) { HairStyle::None } else { look.hair.style };
    let locks: Vec<(Piece, f32)> = hair(style).into_iter().enumerate().map(|(n, (points, wide, lies))| {
        let last = points.len() as f32 - 1.0;
        let wide: Vec<f32> = wide.iter().map(|w| w * by).collect();
        let mut depth = 0.0;
        let all: Vec<V2> = points.iter().enumerate().map(|(k, p)| {
            // It goes after the head, the tip the most.
            let p = points[0] + (*p - points[0]).turned(if lies { pose.curl * 0.12 } else { pose.curl } * k as f32 / last) * by;
            let on = 1.0 - (p.x / HEAD.1.x).powi(2) - (p.y / HEAD.1.y).powi(2);
            let z = if lies { on.max(0.05).sqrt() * 27.0 + 1.8 } else { 5.0 };
            let seen = turn.of(v3(p.x, p.y, z));
            depth += seen.z / points.len() as f32;
            // What lies on the front may not lose its height with a nod.
            middle + seen.flat()
        }).collect();
        (put(Part::Lock(n), Limb::new(&all, &wide)), depth)
    }).collect();

    let behind = |depth: f32| depth < -3.0;
    pieces.extend(locks.iter().filter(|(_, d)| behind(*d)).map(|(p, _)| p.clone()));
    pieces.push(on_it(Part::Head, ball));
    pieces.push(on_it(Part::Face, ball));
    pieces.extend(locks.into_iter().filter(|(_, d)| !behind(*d)).map(|(p, _)| p));
    pieces.extend(in_front);

    if look.clothes.glasses.is_on() {
        pieces.push(on_it(Part::Glasses, ball));
    }
    pieces.extend(bobbles.iter().filter(|b| b.1 && !beside).map(|b| b.0.clone()));
    if hat.is_on() {
        pieces.push(on_it(Part::Hat(1), ball));
    }
    pieces.extend(bobbles.into_iter().filter(|b| !b.1).map(|b| b.0));
}

impl Figure {
    /// The middle of a hand.
    pub fn hand(&self, i: usize) -> Option<V2> {
        self.pieces.iter().find_map(|p| match (&p.solid, p.part) { (Solid::Hand(h), Part::Hand(n)) if n == i => Some(h.at + h.way * ARM.2), _ => None })
    }
}

/// The lines around all that can be touched, as it is seen from between its
/// feet: what is thin or loose doesn't count.
pub fn outline(look: &Look, pose: &Pose) -> Vec<Vec<V2>> {
    let all = figure(look, pose);
    let place = |p: V2, on_head: bool| {
        let p = if on_head { all.neck + (p - all.neck).turned(pose.tilt) } else { p };
        p.times(pose.size).turned(pose.lean)
    };
    all.pieces.iter().filter_map(|p| {
        let line = match (&p.solid, p.part) {
            (Solid::Ball(b), Part::Head | Part::Trunk | Part::Tail) => b.edge(24),
            (Solid::Limb(l), Part::Arm(_) | Part::Leg(_) | Part::Ear(_) | Part::Tail) => l.edge(-1.0, 1.0),
            _ => return None,
        };
        Some(line.into_iter().map(|q| place(q, p.on_head)).collect())
    }).collect()
}

/// The line around the bare face, as it is seen, and for each place whether it
/// is on this side. What has gone around the side stays on the edge of the
/// head. Nothing is left of it from behind.
pub fn face_edge(head: &Ball, points: usize) -> Option<Vec<(V2, bool)>> {
    patch(head, FACE, points)
}

/// The same for any place on a ball, by its middle and half of its size.
pub fn patch(head: &Ball, (at, half): (V2, V2), points: usize) -> Option<Vec<(V2, bool)>> {
    let side = head.turn.of(V3::on_ball(at.x, at.y)).x.signum();
    let mut seen = false;
    let edge = (0..points).map(|i| {
        let (s, c) = (i as f32 / points as f32 * std::f32::consts::TAU).sin_cos();
        // Round above, and a little fuller below.
        let e = mix(2.05, 2.45, smooth(-0.5, 0.5, s));
        let full = (c.abs().powf(e) + s.abs().powf(e)).powf(-1.0 / e);
        let n = head.turn.of(V3::on_ball(at.x + c * full * half.x, at.y + s * full * half.y));
        seen |= n.z > 0.05;
        let near = n.z >= 0.0;
        (head.at(if near { n.flat() } else { v(side * (1.0 - n.y * n.y).max(0.0).sqrt(), n.y) }), near)
    }).collect();
    seen.then_some(edge)
}

/// How far a place of the head is from the middle of the face: below 1 is on
/// the bare skin.
pub fn on_face(n: V3) -> f32 {
    let (a, b) = (n.x.atan2(n.z), n.y.clamp(-1.0, 1.0).asin());
    let (x, y) = ((a - FACE.0.x).abs() / FACE.1.x, (b - FACE.0.y).abs() / FACE.1.y);
    (x.powf(2.2) + y.powf(2.2)).powf(1.0 / 2.2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clothes::Outfit;
    use crate::look::{Ears, Hair};

    fn places(f: &Figure) -> Vec<V2> {
        f.pieces.iter().flat_map(|p| match &p.solid {
            Solid::Ball(b) => b.edge(48),
            Solid::Limb(l) => l.edge(0.0, 1.0),
            Solid::Hand(h) => vec![h.at, h.at + h.way * 9.0],
            Solid::Foot(f) => vec![f.at],
        }).collect()
    }

    #[test]
    fn it_has_the_same_parts_in_every_pose() {
        let look = Look { ears: Ears { shape: EarShape::Long, size: 100 }, tail: Tail::Bushy, ..Look::default() };
        let parts = |pose: &Pose| { let mut all: Vec<String> = figure(&look, pose).pieces.iter().map(|p| format!("{:?}", p.part)).collect(); all.sort(); all };
        let rest = parts(&Pose::default());
        for turn in [0.0, 0.7, 1.5, 3.1, -1.2, -2.5] {
            let pose = Pose { turn, head: v(0.3, 0.2), up: 4.0, arms: [Arm { up: 2.0, ..Arm::default() }, Arm { forward: 0.8, ..Arm::default() }], feet: [Foot { forward: 12.0, up: 3.0, sole: 1.0 }, Foot::default()], ..Pose::default() };
            assert_eq!(rest, parts(&pose), "turned by {turn}");
        }
        assert_eq!(rest.len(), 2 * 5 + 1 + 1 + 1 + 1 + 1, "{rest:?}");
    }

    #[test]
    fn what_it_wears_is_there_from_every_side_and_in_its_place() {
        for outfit in Outfit::ALL {
            let look = Look { clothes: outfit.clothes(), ..Look::default() };
            let mut all: Vec<Vec<String>> = Vec::new();
            for (turn, sole) in [(0.0, 0.0), (0.0, 1.0), (1.2, 0.0), (3.1, 0.0), (-2.0, 0.0)] {
                let f = figure(&look, &Pose { turn, feet: [Foot { forward: 14.0 * sole, up: 0.0, sole }; 2], ..Pose::default() });
                let at = |part| f.pieces.iter().position(|p| p.part == part);
                let over = |upper, lower| at(upper).zip(at(lower)).is_none_or(|(a, b)| a > b);
                assert!(over(Part::Shirt, Part::Trunk) && over(Part::Jacket, Part::Shirt) && over(Part::Jacket, Part::Tie) && over(Part::Tie, Part::Shirt) && over(Part::Hat(1), Part::Face), "{outfit:?} {turn}");
                for i in [0, 1] {
                    assert!(over(Part::Sleeve(i), Part::Arm(i)) && over(Part::Trouser(i), Part::Leg(i)) && over(Part::Cuff(i), Part::Sleeve(i)));
                    // A coat hangs over shoes, but not over a sole or ears.
                    let ears = look.clothes.shoes.kind == ShoesKind::Bunny;
                    let coat = if look.clothes.jacket.is_on() { Part::Jacket } else { Part::Shirt };
                    assert!(if sole > 0.0 { over(Part::Foot(i), coat) } else { ears || over(coat, Part::Foot(i)) }, "{outfit:?} {turn}");
                }
                let mut parts: Vec<String> = f.pieces.iter().map(|p| format!("{:?}", p.part)).collect();
                parts.sort();
                all.push(parts);
            }
            assert!(all.windows(2).all(|w| w[0] == w[1]), "{outfit:?}");
        }
    }

    #[test]
    fn it_stands_on_the_ground() {
        let low = places(&figure(&Look::default(), &Pose::default())).iter().map(|p| p.y).fold(f32::MIN, f32::max);
        assert!((-0.5..=0.5).contains(&low), "{low}");
    }

    #[test]
    fn a_raised_arm_is_up_and_a_hand_before_the_face_in_front_of_it() {
        let hand = |i: usize, up: f32, bend: f32| {
            let mut pose = Pose::default();
            pose.arms[i] = Arm { up, bend, ..Arm::default() };
            let f = figure(&Look::default(), &pose);
            let place = |part| f.pieces.iter().position(|p| p.part == part).unwrap();
            let Solid::Hand(h) = &f.pieces[place(Part::Hand(i))].solid else { panic!() };
            (h.at, place(Part::Arm(i)) > place(Part::Head))
        };
        for (i, side) in [(0, -1.0), (1, 1.0)] {
            let ((rest, below), (up, beside), (_, before)) = (hand(i, 0.0, 0.0), hand(i, 1.5, 0.6), hand(i, 1.4, 2.4));
            assert!(up.y < rest.y - 30.0 && !below && !beside && before);
            assert!(rest.x.signum() == side && up.x.signum() == side, "each on its side");
        }
    }

    #[test]
    fn what_the_nearer_hand_holds_is_before_the_head() {
        let look: Look = crate::settings::read_over(&Look::default(), r#"{ "clothes": { "hand": { "kind": "flower" } } }"#);
        let place = |pose: Pose, part| figure(&look, &pose).pieces.iter().position(|p| p.part == part).unwrap();
        for (turn, busy, before) in [(-1.1, 0.0, true), (-1.1, 1.0, false), (0.0, 0.0, false), (1.1, 0.0, false), (3.14, 0.0, false)] {
            let pose = Pose { turn, busy, ..Pose::default() };
            assert_eq!(place(pose, Part::Held) > place(pose, Part::Head), before, "{turn} {busy}");
            assert!(place(pose, Part::Held) < place(pose, Part::Hand(1)), "in the hand, not on it");
        }
    }

    #[test]
    fn a_hand_gets_to_where_it_should_hold_on() {
        let look = Look::default();
        let ahead = |up: f32, forward: f32| Arm { up, forward, ..Arm::default() };
        for (i, turn, up, to, like) in [
            (0, 0.0, 0.0, v(-34.0, -74.0), ahead(1.9, 0.0)),
            (1, 0.0, 0.0, v(34.0, -74.0), ahead(1.9, 0.0)),
            (1, 0.0, -8.4, v(38.0, -22.0), ahead(0.0, 0.0)),
            // On the side of a window.
            (1, 1.3, 0.0, v(17.0, -70.0), ahead(-0.3, 2.3)),
            (1, 1.3, 0.0, v(17.0, -30.0), ahead(-0.3, 1.6)),
            (0, 1.3, 0.0, v(17.0, -64.0), ahead(-0.3, 2.3)),
            (0, 1.3, 0.0, v(17.0, -34.0), ahead(-0.3, 1.6)),
            (1, 0.4, 4.0, v(30.0, -64.0), ahead(1.2, 0.0)),
        ] {
            let mut pose = Pose { turn, up, ..Pose::default() };
            pose.arms[i] = reaching(i, &pose, to, like);
            let at = figure(&look, &pose).hand(i).unwrap();
            assert!((at - to).len() < 1.5, "{turn} {to:?}: hand {i} is at {at:?} with {:?}", pose.arms[i]);
        }
        // What is out of its reach it points to.
        let mut pose = Pose::default();
        pose.arms[1] = reaching(1, &pose, v(20.5, -200.0), Arm { up: 1.9, ..Arm::default() });
        let at = figure(&look, &pose).hand(1).unwrap();
        assert!(at.y < -72.0 && (at.x - 20.5).abs() < 9.0, "{at:?}");
    }

    #[test]
    fn from_the_side_one_arm_is_behind_and_from_behind_there_is_no_face() {
        let order = |turn| { let f = figure(&Look::default(), &Pose { turn, ..Pose::default() }); let at = |part| f.pieces.iter().position(|p| p.part == part).unwrap(); (at(Part::Arm(0)) < at(Part::Trunk), at(Part::Arm(1)) < at(Part::Trunk)) };
        assert_eq!((order(0.0), order(1.4), order(-1.4)), ((false, false), (false, true), (true, false)));
        let face = |turn| { let f = figure(&Look::default(), &Pose { turn, ..Pose::default() }); f.pieces.iter().find_map(|p| match (&p.solid, p.part) { (Solid::Ball(b), Part::Face) => Some(face_edge(b, 40)), _ => None }).unwrap() };
        assert!(face(0.0).is_some() && face(1.3).is_some() && face(3.1).is_none());
        // What is seen of it gets smaller all the way.
        let seen = |turn: f32| face(turn).map_or(0.0, |e| (0..e.len()).map(|i| { let (a, b) = (e[i].0, e[(i + 1) % e.len()].0); a.x * b.y - b.x * a.y }).sum::<f32>().abs());
        for (less, more) in [(1.2, 0.0), (1.6, 1.2), (2.0, 1.6), (2.4, 2.0), (-2.2, -1.4)] {
            assert!(seen(less) < seen(more) * 0.8, "{less}: {}, {more}: {}", seen(less), seen(more));
        }
    }

    #[test]
    fn every_choice_fits_together() {
        for shape in [EarShape::None, EarShape::Round, EarShape::Pointed, EarShape::Long, EarShape::Floppy] {
            for style in [HairStyle::None, HairStyle::Curl, HairStyle::Wave, HairStyle::Fringe, HairStyle::Tuft, HairStyle::Leaf] {
                for tail in [Tail::None, Tail::Puff, Tail::Bushy] {
                    let look = Look { ears: Ears { shape, size: 160 }, hair: Hair { style, ..Hair::default() }, tail, ..Look::default() };
                    for p in places(&figure(&look, &Pose::default())) {
                        assert!(p.x.abs() < 75.0 && (-190.0..1.0).contains(&p.y), "{shape:?} {style:?} {tail:?} {p:?}");
                    }
                }
            }
        }
    }
}
