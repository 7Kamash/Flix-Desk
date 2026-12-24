//! How clothes sit on it. What is below them grows no fur.
use super::figure::{Hand, Part, NECK};
use super::pose::{Arm, Pose};
use super::shape::Ball;
use crate::clothes::*;
use crate::geom::{mix, smooth, v, v3, V2, V3};
use crate::look::{HairStyle, Look};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How far down a shirt goes, on a trunk that is 1 from its middle, and from
/// where on trousers do.
pub const HEM: f32 = 0.60;
pub const WAIST: f32 = 0.34;

/// Whether the sleeves are the jacket's; some have none.
pub fn sleeved(kind: JacketKind) -> bool {
    !matches!(kind, JacketKind::None | JacketKind::Vest | JacketKind::Apron | JacketKind::Safety | JacketKind::Life)
}

/// How far along the arm the shirt's own sleeves go.
fn shirt_sleeves(kind: ShirtKind) -> f32 {
    use ShirtKind::*;
    match kind {
        None | Tank | Basketball => 0.0,
        Dress => 0.34,
        Plain | Star | Smile | Apricot | Rainbow | Striped | Dots | Camo | Polo | Hawaii | Football | Sailor => 0.42,
        Raglan => 0.68,
        Hero | Formal | Checked | Sweater | Cable | Snow | Turtleneck | Hoodie | Pajama | Thobe => 0.97,
    }
}

/// How far along the arm the sleeves go: 0 is none, 1 to the hand.
pub fn sleeves(look: &Look) -> f32 {
    match look.clothes.jacket.kind {
        kind if !sleeved(kind) => shirt_sleeves(look.clothes.shirt.kind),
        // Wide ones.
        JacketKind::Bisht => 0.90,
        _ => 0.97,
    }
}

/// Trousers go into these.
pub fn boots(kind: ShoesKind) -> bool {
    matches!(kind, ShoesKind::Boots | ShoesKind::Cowboy | ShoesKind::Wellies | ShoesKind::Moon)
}

/// Whether shoes go up around the ankle, where no fur has room.
pub fn high(kind: ShoesKind) -> bool {
    boots(kind) || matches!(kind, ShoesKind::HighTops | ShoesKind::Hiking | ShoesKind::Skates | ShoesKind::IceSkates)
}

/// Trousers without legs.
pub fn is_skirt(kind: TrousersKind) -> bool {
    skirt(kind).is_some()
}

/// How far down the legs the trousers go: 1 is down to the foot.
pub fn trousers(look: &Look) -> f32 {
    match look.clothes.trousers.kind {
        TrousersKind::None => 0.0,
        kind if is_skirt(kind) => 0.0,
        TrousersKind::Swim => 0.66,
        TrousersKind::DenimShorts => 0.70,
        TrousersKind::Shorts | TrousersKind::SportShorts => 0.78,
        // They are in the boots.
        _ if boots(look.clothes.shoes.kind) => 0.50,
        _ => 0.96,
    }
}

fn long_trousers(look: &Look) -> bool {
    use TrousersKind::*;
    matches!(look.clothes.trousers.kind, Formal | Jeans | Ripped | Cargo | Checked | Camo | Sport | Pajama | Overalls)
}

/// The lower edge of what goes further down than the trunk: how high above the
/// ground that is while it stands, and half of how wide it is.
pub fn long_shirt(kind: ShirtKind) -> Option<(f32, f32)> {
    match kind {
        ShirtKind::Dress => Some((10.5, 35.0)),
        ShirtKind::Thobe => Some((8.0, 28.0)),
        _ => None,
    }
}

pub fn long_jacket(kind: JacketKind) -> Option<(f32, f32)> {
    match kind {
        JacketKind::Coat => Some((10.5, 31.0)),
        JacketKind::Robe => Some((11.0, 31.0)),
        JacketKind::Doctor => Some((11.5, 30.0)),
        JacketKind::Bisht => Some((8.0, 33.0)),
        _ => None,
    }
}

pub fn skirt(kind: TrousersKind) -> Option<(f32, f32)> {
    match kind {
        TrousersKind::Skirt | TrousersKind::PlaidSkirt => Some((11.5, 35.0)),
        TrousersKind::Tutu => Some((16.0, 45.0)),
        _ => None,
    }
}

/// Whether the shirt goes into the trousers, or those over it.
pub fn tucked(look: &Look) -> bool {
    let (shirt, trousers) = (look.clothes.shirt.kind, look.clothes.trousers.kind);
    long_shirt(shirt).is_none() && (shirt == ShirtKind::Formal || trousers == TrousersKind::Overalls || is_skirt(trousers))
}

/// How far around from its front a jacket begins, `down` from the neck to its
/// hem: they are open, but for one against the rain.
pub fn gap(kind: JacketKind, down: f32) -> f32 {
    match kind {
        // Down to its button, and a little below that.
        JacketKind::Suit => 0.05 + 0.50 * smooth(0.66, 0.10, down) + 0.16 * smooth(0.72, 1.0, down),
        JacketKind::Tuxedo => 0.05 + 0.56 * smooth(0.74, 0.10, down) + 0.18 * smooth(0.80, 1.0, down),
        JacketKind::Vest => 0.52 * smooth(0.48, 0.08, down) + 0.14 * smooth(0.88, 1.0, down),
        JacketKind::Denim => 0.24 + 0.06 * down,
        JacketKind::Leather => 0.22 + 0.04 * down,
        JacketKind::Bomber => 0.18 + 0.03 * down,
        JacketKind::Varsity => 0.20 + 0.03 * down,
        JacketKind::Track => 0.26 * smooth(0.36, 0.06, down),
        JacketKind::Cardigan => 0.05 + 0.48 * smooth(0.62, 0.08, down),
        JacketKind::Puffer => 0.20,
        JacketKind::Coat => 0.44 * smooth(0.36, 0.05, down),
        JacketKind::Robe => 0.46 * smooth(0.40, 0.05, down) + 0.10 * smooth(0.60, 1.0, down),
        JacketKind::Doctor => 0.12 + 0.42 * smooth(0.42, 0.05, down) + 0.06 * down,
        JacketKind::Bisht => 0.42,
        JacketKind::Safety => 0.02 + 0.44 * smooth(0.46, 0.08, down),
        JacketKind::Life => 0.07,
        JacketKind::None | JacketKind::Raincoat | JacketKind::Apron | JacketKind::Space => 0.0,
    }
}

/// How a hat sits on a head that is 1 from its middle everywhere: where its
/// top is, and how far from there it covers the fur, in radians. 0 is for what
/// lets the fur stand.
fn fit(kind: HatKind) -> Option<(V3, f32)> {
    Some(match kind {
        HatKind::None => return None,
        HatKind::Beanie => (v3(0.0, -0.995, 0.06), 1.12),
        HatKind::Cap | HatKind::BackCap | HatKind::Propeller => (v3(0.0, -0.995, 0.08), 1.04),
        HatKind::Bucket => (v3(0.0, -0.985, 0.16), 0.98),
        HatKind::Straw => (v3(0.05, -0.985, 0.165), 0.95),
        HatKind::Sombrero | HatKind::Cowboy | HatKind::Explorer => (v3(0.0, -0.985, 0.17), 0.95),
        HatKind::TopHat => (v3(0.10, -0.985, 0.13), 0.92),
        HatKind::Fedora => (v3(-0.05, -0.985, 0.15), 0.95),
        // Down on one side.
        HatKind::Beret => (v3(0.20, -0.975, 0.05), 0.86),
        HatKind::Graduation => (v3(0.0, -0.97, 0.24), 0.98),
        HatKind::Shemagh | HatKind::Ghutra => (v3(0.0, -0.99, 0.10), 1.10),
        HatKind::Fez => (v3(0.06, -0.985, 0.10), 0.62),
        HatKind::Kufi => (v3(0.0, -0.985, 0.12), 0.80),
        HatKind::Turban => (v3(0.0, -0.985, 0.12), 1.04),
        HatKind::Chef => (v3(0.0, -0.985, 0.14), 0.90),
        HatKind::HardHat | HatKind::Helmet => (v3(0.0, -0.99, 0.12), 1.04),
        HatKind::Captain => (v3(0.0, -0.99, 0.07), 0.98),
        HatKind::Pirate | HatKind::Viking | HatKind::Wizard => (v3(0.0, -0.985, 0.13), 0.98),
        HatKind::Santa | HatKind::Nightcap => (v3(0.0, -0.99, 0.10), 1.04),
        HatKind::Party => (v3(0.26, -0.96, 0.08), 0.50),
        // The fur stands in it.
        HatKind::Crown => (v3(0.10, -0.99, 0.06), 0.0),
        HatKind::Visor | HatKind::Headband | HatKind::Flowers => (v3(0.0, -0.985, 0.17), 0.0),
        HatKind::Space | HatKind::Halo | HatKind::Headphones | HatKind::Earmuffs | HatKind::Bow | HatKind::Bunny | HatKind::CatEars | HatKind::Antlers => (v3(0.0, -1.0, 0.0), 0.0),
    })
}

/// Whether there is cloth on this place of a part, `at` being as a lock of its
/// fur has it. Those at an edge look out below it.
pub fn covers(look: &Look, part: Part, at: V3) -> bool {
    let c = &look.clothes;
    match part {
        // Cloth that hangs down is all around it, but for the face.
        Part::Head if matches!(c.hat.kind, HatKind::Shemagh | HatKind::Ghutra) && at.x.atan2(at.z).abs() > 1.0 => true,
        Part::Head => fit(c.hat.kind).is_some_and(|(up, wide)| at.dot(up.unit()) > (wide - 0.13).max(0.0).cos()),
        Part::Trunk => {
            let long = long_jacket(c.jacket.kind).is_some();
            // On what is long the trunk is only the upper part.
            let down = if long { (at.y + 0.96) / (WIDEST + 0.96) * SHARE } else { (at.y + 0.96) / (HEM + 0.96) };
            let over = c.jacket.is_on() && c.jacket.kind != JacketKind::Apron && at.x.atan2(at.z).abs() > gap(c.jacket.kind, down) + 0.12;
            let to = if over && long || long_shirt(c.shirt.kind).is_some() { 1.0 } else { HEM - 0.12 };
            (over || c.shirt.is_on()) && at.y < to || c.trousers.is_on() && at.y > WAIST + 0.12
        }
        // The cuff of a shirt has no fur below it.
        Part::Arm(_) => at.y < sleeves(look) - if shows_cuff(look) { 0.0 } else { 0.07 } && sleeves(look) > 0.0,
        Part::Leg(_) => long_trousers(look) || trousers(look) > 0.0 && at.y < trousers(look) - 0.10 || (high(c.shoes.kind) || c.socks.is_on()) && at.y > 0.62,
        _ => false,
    }
}

/// Whether the shirt looks out of the sleeves of the jacket.
pub fn shows_cuff(look: &Look) -> bool {
    matches!(look.clothes.jacket.kind, JacketKind::Suit | JacketKind::Tuxedo | JacketKind::Bisht) && shirt_sleeves(look.clothes.shirt.kind) > 0.9
}

/// Hair that stands up has no room in most hats.
pub fn hides_hair(look: &Look) -> bool {
    let lies = matches!(look.hair.style, HairStyle::Curl | HairStyle::Fringe);
    let kind = look.clothes.hat.kind;
    kind == HatKind::Space && look.hair.style != HairStyle::Curl || !lies && fit(kind).is_some_and(|f| f.1 > 0.0)
}

/// Its own ears are below these.
pub fn hides_ears(look: &Look) -> bool {
    matches!(look.clothes.hat.kind, HatKind::Space | HatKind::Shemagh | HatKind::Ghutra | HatKind::Bunny | HatKind::CatEars)
}

/// How much thicker its back is by what it wears, in units: it lies on that.
pub fn thick(look: &Look) -> f32 {
    let shirt: f32 = match look.clothes.shirt.kind {
        ShirtKind::None => 0.0,
        ShirtKind::Formal => 2.4,
        _ => 3.4,
    };
    shirt.max(match look.clothes.jacket.kind {
        JacketKind::None | JacketKind::Apron => 0.0,
        JacketKind::Puffer | JacketKind::Raincoat | JacketKind::Life | JacketKind::Space | JacketKind::Coat | JacketKind::Robe => 6.0,
        JacketKind::Bisht => 7.5,
        _ => 4.2,
    })
}

/// How far above the middle of the head there is something it wears.
pub fn tall(look: &Look) -> f32 {
    use HatKind::*;
    let hat: f32 = match look.clothes.hat.kind {
        None => 0.0,
        Visor | Headband | Flowers | Headphones | Earmuffs | Kufi | HardHat | Helmet => 34.0,
        Space => 40.0,
        // There is light around it.
        Halo => 58.0,
        Cap | BackCap | Bucket | Straw | Crown | Fedora | Beret | Graduation | Shemagh | Ghutra | Turban | Captain => 36.0,
        Bow | CatEars | Propeller | Cowboy | Explorer | Fez => 46.0,
        Beanie => 44.0,
        TopHat | Sombrero | Pirate | Viking | Chef | Santa | Nightcap => 48.0,
        Party | Wizard | Bunny | Antlers => 58.0,
    };
    // What is above its head in its hands.
    let umbrella = match look.clothes.umbrella.kind { UmbrellaKind::None => 0.0, UmbrellaKind::Clear | UmbrellaKind::Cat | UmbrellaKind::Frog => 90.0, UmbrellaKind::Mushroom => 84.0, _ => 80.0 };
    let hand = match look.clothes.hand.kind { HandKind::Balloon | HandKind::HeartBalloon => 74.0, HandKind::None => 0.0, _ => 34.0 };
    hat.max(umbrella).max(hand)
}

/// The same for its hat alone: it may have to stand on that.
pub fn hat(look: &Look) -> f32 {
    let clothes = Clothes { hat: look.clothes.hat.clone(), ..Clothes::default() };
    tall(&Look { clothes, ..Look::default() })
}

/// How far to a side something it wears goes, from its middle.
pub fn aside(look: &Look) -> f32 {
    let umbrella: f32 = match look.clothes.umbrella.kind { UmbrellaKind::None => 0.0, UmbrellaKind::Beach => 84.0, UmbrellaKind::Paper => 80.0, _ => 76.0 };
    let back = match look.clothes.back.kind { BackKind::Wings | BackKind::Butterfly => 66.0, _ => 0.0 };
    let hand = match look.clothes.hand.kind { HandKind::None => 0.0, HandKind::Flag | HandKind::Wand => 80.0, HandKind::Balloon | HandKind::HeartBalloon | HandKind::Lantern | HandKind::Bouquet => 76.0, _ => 70.0 };
    umbrella.max(back).max(hand).max(60.0)
}

/// Something that is round about an axis, as hats are, on a head that looks
/// somewhere. Its parts are circles: how high one is, and how wide.
pub struct Round {
    pub ball: Ball,
    /// To its top, to its right and to its front, as they are seen.
    pub up: V3,
    pub side: V3,
    pub front: V3,
    pub wide: f32,
}

impl Round {
    pub fn new(kind: HatKind, head: &Ball) -> Option<Round> {
        let (up, wide) = fit(kind)?;
        let up = up.unit();
        let side = (v3(1.0, 0.0, 0.0) - up * up.x).unit();
        let front = v3(up.y * side.z - up.z * side.y, up.z * side.x - up.x * side.z, up.x * side.y - up.y * side.x);
        Some(Round { ball: *head, up: head.turn.of(up), side: head.turn.of(side), front: head.turn.of(front), wide })
    }

    /// Where that place is seen, and how near it is.
    pub fn put(&self, right: f32, high: f32, ahead: f32) -> (V2, f32) {
        let p = self.side * right + self.up * high + self.front * ahead;
        (self.ball.at(p.flat()), p.z)
    }

    /// The same by a circle and the way around it: 0 is in front, 1.57 on its
    /// right.
    pub fn at(&self, (high, wide): (f32, f32), around: f32) -> (V2, f32) {
        let (s, c) = around.sin_cos();
        self.put(wide * s, high, wide * c)
    }

    /// Which way around it is towards you.
    pub fn nearest(&self) -> f32 {
        self.side.z.atan2(self.front.z)
    }

    fn arc(&self, circle: (f32, f32), from: f32, to: f32, steps: usize) -> Vec<V2> {
        (0..=steps).map(|i| self.at(circle, self.nearest() + from + (to - from) * i as f32 / steps as f32).0).collect()
    }

    /// The part of a circle that is before it, from the left to the right:
    /// 1.57 to each side is all of that.
    pub fn near(&self, circle: (f32, f32), half: f32, steps: usize) -> Vec<V2> {
        self.arc(circle, -half, half, steps)
    }

    /// And the one behind it, from the right to the left.
    pub fn far(&self, circle: (f32, f32), steps: usize) -> Vec<V2> {
        self.arc(circle, FRAC_PI_2, 3.0 * FRAC_PI_2, steps)
    }

    /// The line around all of these circles, over its top from the right to
    /// the left.
    pub fn over(&self, circles: &[(f32, f32)], steps: usize) -> Vec<V2> {
        let flat = self.up.flat();
        let (tall, deep) = (flat.len(), self.up.z.abs());
        let up = if tall > 1e-3 { flat * (1.0 / tall) } else { v(0.0, -1.0) };
        let mut line: Vec<V2> = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let (s, c) = (i as f32 / steps as f32 * PI).sin_cos();
            // Each is seen as an oval. The one that goes the furthest that way
            // is at the edge.
            let long = c.hypot(deep * s).max(1e-4);
            let far = |o: &(f32, f32)| o.0 * tall * s + o.1 * long;
            let Some((high, wide)) = circles.iter().copied().max_by(|a, b| far(a).total_cmp(&far(b))) else { break };
            let p = self.ball.at(up * (high * tall + wide * deep * deep * s / long) + up.side() * (wide * c / long));
            if line.last().is_none_or(|l| (*l - p).len() > 0.2) {
                line.push(p);
            }
        }
        line
    }
}

/// The furry balls on a hat, and whether each is behind it. They are all of
/// the same size.
pub fn bobbles(kind: HatKind, head: &Ball) -> Vec<(Ball, bool)> {
    let Some(hat) = Round::new(kind, head) else { return Vec::new() };
    // To the right, up and ahead, and how large.
    let (places, size): (&[[f32; 3]], f32) = match kind {
        HatKind::Beanie => (&[[0.0, 1.56, 0.0]], 6.8),
        HatKind::Party => (&[[0.0, 2.22, 0.0]], 4.4),
        HatKind::Earmuffs => (&[[-1.04, 0.02, 0.0], [1.04, 0.02, 0.0]], 9.6),
        HatKind::Santa => (&[[1.18, 0.40, 0.13]], 5.4),
        HatKind::Nightcap => (&[[-1.27, 0.04, 0.13]], 4.6),
        _ => return Vec::new(),
    };
    places.iter().map(|[right, high, ahead]| {
        let (at, z) = hat.put(*right, *high, *ahead);
        let behind = if kind == HatKind::Beanie || kind == HatKind::Party { hat.up.z < 0.0 } else { z < -0.35 };
        (Ball::round(at, v(size, size * 0.96), head.turn), behind)
    }).collect()
}

/// Of what is long: how far down the trunk it follows that, on a trunk that is
/// 1 from its middle, and how much of all of it that is.
pub const WIDEST: f32 = 0.30;
pub const SHARE: f32 = 0.60;

/// Cloth around the trunk. A place on it goes by how far down it is, 0 being
/// at the neck and 1 at its hem, and by the way around it from its front.
pub struct Torso {
    ball: Ball,
    turn: f32,
    from: f32,
    hem: f32,
    /// How much wider it is at its hem.
    flare: f32,
    /// How many thick rings it has, or 0.
    pub rings: f32,
    /// How much of it is on the trunk, and where the lower edge of the rest is:
    /// half of how wide it is, and how far below the middle of the trunk.
    share: f32,
    low: V2,
}

impl Torso {
    /// `off` is how far it is from the trunk.
    pub fn new(trunk: &Ball, turn: f32, off: f32, hem: f32, flare: f32) -> Torso {
        // From -PI to PI.
        let turn = (turn + PI).rem_euclid(TAU) - PI;
        Torso { ball: Ball { half: trunk.half + v(off, off * 0.7), ..*trunk }, turn, from: -0.96, hem, flare, rings: 0.0, share: 1.0, low: v(0.0, 0.0) }
    }

    /// Something long, down to so high above the ground, `wide` being half of
    /// it there. It lies on the ground when it sits, and falls together when it
    /// lies down.
    pub fn long(trunk: &Ball, pose: &Pose, off: f32, (low, wide): (f32, f32)) -> Torso {
        let ((s, c), high) = (pose.lean.sin_cos(), (low + pose.up).max(5.0));
        // As wide as there is room above what it lies on.
        let room = (pose.ground + high * c * pose.size.y) / (s.abs() * pose.size.x).max(0.05);
        let wide = mix(wide, wide.min(room.max(20.0)), smooth(0.0, 2.5, pose.ground));
        let low = v(wide, -high - trunk.middle.y);
        Torso { share: SHARE, low, ..Torso::new(trunk, pose.turn, off, WIDEST, 0.0) }
    }

    /// The same from the waist on. It falls flat when it lies down, or it would
    /// be in the ground.
    pub fn skirt(trunk: &Ball, pose: &Pose, off: f32, (low, wide): (f32, f32)) -> Torso {
        let low = (low, mix(wide, trunk.half.x + 2.0, smooth(0.15, 0.9, pose.lean.abs())));
        Torso { from: WAIST - 0.10, hem: WAIST + 0.02, share: 0.16, ..Torso::long(trunk, pose, off, low) }
    }

    /// How far down on it something is that is `down` on a usual shirt, as long
    /// as that is on the trunk.
    pub fn like(&self, down: f32) -> f32 {
        (mix(-0.96, HEM, down) - self.from) / (self.hem - self.from) * self.share
    }

    /// How long it is in front, and half of how wide it is where it is on the
    /// trunk.
    pub fn size(&self) -> (f32, f32) {
        (self.at(1.0, 0.0).y - self.at(0.0, 0.0).y, self.ball.half.x)
    }

    /// `x` is from its left to its right side, as it is seen. What goes around
    /// it is lower in front.
    pub fn at(&self, down: f32, x: f32) -> V2 {
        let y = mix(self.from, self.hem, (down / self.share).min(1.0));
        let p = self.ball.at(v((1.0 - y * y).max(0.0).sqrt(), y)) - self.ball.middle;
        let below = if self.share < 1.0 { ((down - self.share) / (1.0 - self.share)).clamp(0.0, 1.0) } else { 0.0 };
        let wide = mix(p.x, self.low.x, below.powf(1.2)) + self.flare * smooth(0.55, 1.0, down) + if self.rings > 0.0 { 1.5 * (down * self.rings * PI).sin().abs().powf(0.6) } else { 0.0 };
        self.ball.middle + v(wide * x, mix(p.y, self.low.y, below) + mix(1.0, 3.6, down) * (1.0 - x * x))
    }

    /// Which way around it is towards you.
    pub fn nearest(&self) -> f32 {
        -self.turn
    }

    /// Where it is seen, and how much of it: 0 is at the edge, less is behind.
    pub fn seen(&self, down: f32, way: f32) -> (V2, f32) {
        let (s, c) = (self.turn + way).sin_cos();
        (self.at(down, s), c)
    }

    /// What is behind an edge is on that: from -1 to 1.
    fn x(&self, way: f32) -> f32 {
        (self.turn + way).clamp(-FRAC_PI_2, FRAC_PI_2).sin()
    }

    /// Around it, from one `x` to another.
    pub fn row(&self, down: f32, from: f32, to: f32) -> Vec<V2> {
        (0..=16).map(|i| self.at(down, mix(from, to, i as f32 / 16.0))).collect()
    }

    /// All around it between two rows.
    pub fn band(&self, from: f32, to: f32) -> Vec<V2> {
        let mut line = self.row(from, -1.0, 1.0);
        line.extend(self.row(to, 1.0, -1.0));
        line
    }

    fn edge(&self, x: impl Fn(f32) -> f32) -> impl DoubleEndedIterator<Item = V2> {
        (0..=24).map(|i| { let down = i as f32 / 24.0; self.at(down, x(down)) }).collect::<Vec<_>>().into_iter()
    }

    pub fn outline(&self) -> Vec<V2> {
        self.edge(|_| 1.0).chain(self.row(1.0, 1.0, -1.0)).chain(self.edge(|_| -1.0).rev()).collect()
    }

    /// Its two halves if it is open in front, as far as they are seen: `gap` is
    /// half of the opening. What is behind has gone around the edge.
    pub fn halves(&self, gap: impl Fn(f32) -> f32) -> Vec<Vec<V2>> {
        let (left, right) = (|k: f32| self.x(-gap(k)), |k: f32| self.x(gap(k)));
        let seen = |wide: &dyn Fn(f32) -> f32| (0..=8).any(|i| wide(i as f32 / 8.0) > 0.02);
        let mut out = Vec::new();
        if seen(&|k| left(k) + 1.0) {
            out.push(self.edge(|_| -1.0).chain(self.row(1.0, -1.0, left(1.0))).chain(self.edge(left).rev()).collect());
        }
        if seen(&|k| 1.0 - right(k)) {
            out.push(self.edge(|_| 1.0).chain(self.row(1.0, 1.0, right(1.0))).chain(self.edge(right).rev()).collect());
        }
        out
    }

    /// The line where a half begins, `side` being -1 or 1, if it is seen.
    pub fn opening(&self, side: f32, gap: impl Fn(f32) -> f32, (from, to): (f32, f32)) -> Vec<V2> {
        (0..=20).map(|i| mix(from, to, i as f32 / 20.0)).map(|k| self.seen(k, side * gap(k))).filter(|s| s.1 > 0.02).map(|s| s.0).collect()
    }

    /// Something sewn on it, by the places of its corners. None if it is behind.
    pub fn patch(&self, corners: &[(f32, f32)]) -> Option<Vec<V2>> {
        let seen = corners.iter().any(|(_, way)| (self.turn + way).cos() > 0.03);
        seen.then(|| corners.iter().map(|(down, way)| self.at(*down, self.x(*way))).collect())
    }
}

/// A ring around the neck: `a` is the way around it, 0 being in front, where it
/// is the lowest.
pub fn ring(pose: &Pose, wide: f32, low: f32) -> impl Fn(f32) -> V2 {
    let neck = v(pose.nod.x * 0.5, NECK + 2.0 - pose.up + pose.nod.y * 0.5);
    move |a| neck + v(wide * a.sin(), low - 4.0 + 9.6 * a.cos())
}

/// How much a hand is free to hold something: 1 is all of it.
pub fn free(pose: &Pose, i: usize) -> f32 {
    let Arm { up, bend, .. } = pose.arms[i];
    smooth(1.0, 0.55, up.abs().max(bend.abs() * 0.8)) * (1.0 - pose.busy)
}

/// How it holds itself with what it has in its hands.
pub fn holding(look: &Look, pose: &Pose) -> Pose {
    let mut out = *pose;
    // How far each arm is up and bent for that.
    let hand = match look.clothes.hand.kind {
        HandKind::None => None,
        // What hangs down needs room below the hand.
        HandKind::Lantern | HandKind::Teddy => Some((0.48, 1.16)),
        HandKind::Bouquet | HandKind::Cup | HandKind::IceCream => Some((0.30, 1.52)),
        _ => Some((0.40, 1.46)),
    };
    for (i, how) in [look.clothes.umbrella.is_on().then_some((0.46, 1.52)), hand].into_iter().enumerate() {
        if let Some((up, bend)) = how {
            let (k, a) = (free(pose, i), pose.arms[i]);
            out.arms[i] = Arm { up: mix(a.up, up, k), forward: mix(a.forward, 0.30 + a.forward * 0.2, k), bend: mix(a.bend, bend, k), ..a };
        }
    }
    out
}

/// An umbrella in this hand: the middle of its rim, which way is up, and how
/// far it is open. It is put away while the hand does something else.
pub fn umbrella(pose: &Pose, hand: &Hand) -> Option<(V2, V2, f32)> {
    let at = hand.at + hand.way * 4.0;
    let open = free(pose, 0);
    // It leans over the head, whichever side that is on.
    let up = v((-at.x * 0.0085).clamp(-0.34, 0.34), -0.95).unit();
    (open > 0.02).then_some((at + up * 64.0, up, open))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::figure::{figure, Solid, HEAD, TRUNK};
    use crate::geom::Turn;

    fn head(turn: f32, nod: f32) -> Ball {
        Ball::round(HEAD.0, HEAD.1, Turn::new(turn, nod))
    }

    #[test]
    fn a_hat_is_on_top_of_the_head_wherever_that_looks() {
        for kind in HatKind::ALL {
            for (turn, nod) in [(0.0, 0.0), (0.8, 0.0), (1.57, 0.2), (3.14, -0.2), (-2.2, 0.3)] {
                let hat = Round::new(*kind, &head(turn, nod)).unwrap();
                assert!(hat.put(0.0, 1.0, 0.0).0.y < HEAD.0.y - 0.85 * HEAD.1.y, "{kind:?} at {turn}");
                for (a, b) in [(hat.up, hat.side), (hat.up, hat.front), (hat.side, hat.front)] {
                    assert!(a.dot(b).abs() < 1e-4 && (a.len() - 1.0).abs() < 1e-3);
                }
                // Its front is where the face is.
                assert!((hat.front.z - turn.cos()).abs() < 0.45 && (hat.front.x - turn.sin()).abs() < 0.45);
                let near = hat.near((0.6, 0.8), FRAC_PI_2, 8);
                assert!(near[0].x < near[8].x && hat.far((0.6, 0.8), 8)[0].x > HEAD.0.x);
            }
        }
        assert!(Round::new(HatKind::None, &head(0.0, 0.0)).is_none());
    }

    #[test]
    fn the_line_around_a_hat_is_around_all_of_it() {
        for turn in [0.0, 0.7, 2.0] {
            let hat = Round::new(HatKind::Beanie, &head(turn, 0.1)).unwrap();
            let circles = [(0.4, 1.0), (0.7, 0.9), (1.0, 0.6), (1.2, 0.1)];
            let line = hat.over(&circles, 40);
            assert!(line[0].x > line.last().unwrap().x, "from the right to the left");
            let high = |x: f32| line.windows(2).filter(|w| (w[1].x..=w[0].x).contains(&x)).map(|w| w[0].to(w[1], (w[0].x - x) / (w[0].x - w[1].x).max(1e-3)).y).fold(f32::MAX, f32::min);
            for c in circles {
                for i in 0..24 {
                    let (p, _) = hat.at(c, i as f32 / 24.0 * TAU);
                    let top = high(p.x);
                    assert!(top == f32::MAX || p.y > top - 0.5, "{p:?} is above {top}");
                }
            }
        }
    }

    #[test]
    fn below_clothes_there_is_no_fur() {
        let bare = Look::default();
        let (top, chin, breast, side, hip) = (v3(0.0, -1.0, 0.0), v3(0.0, 0.9, 0.4), v3(0.0, -0.3, 0.95), v3(0.95, -0.3, 0.0), v3(0.0, 0.8, 0.6));
        assert!(![(Part::Head, top), (Part::Trunk, breast), (Part::Arm(0), v3(0.0, 0.1, 0.0)), (Part::Leg(0), v3(0.0, 0.1, 0.0))].iter().any(|(p, at)| covers(&bare, *p, *at)));
        for kind in HatKind::ALL {
            let look = Look { clothes: Clothes { hat: Hat::of(*kind), shirt: Shirt::of(ShirtKind::Plain), ..Clothes::default() }, ..Look::default() };
            // In some the fur stands.
            assert_eq!(covers(&look, Part::Head, top), fit(*kind).unwrap().1 > 0.0, "{kind:?}");
            assert!(!covers(&look, Part::Head, chin) && covers(&look, Part::Trunk, breast) && !covers(&look, Part::Trunk, hip));
            assert!(covers(&look, Part::Arm(0), v3(0.2, 0.1, 0.0)) && !covers(&look, Part::Arm(1), v3(0.2, 0.7, 0.0)) && !covers(&look, Part::Leg(0), v3(0.0, 0.1, 0.0)));
        }
        // An open jacket alone shows the fur of the breast.
        let look = Look { clothes: Clothes { jacket: Jacket::of(JacketKind::Denim), trousers: Trousers::of(TrousersKind::Jeans), ..Clothes::default() }, ..Look::default() };
        assert!(!covers(&look, Part::Trunk, breast) && covers(&look, Part::Trunk, side) && covers(&look, Part::Trunk, hip));
        assert!(covers(&look, Part::Arm(1), v3(0.0, 0.8, 0.0)) && covers(&look, Part::Leg(1), v3(0.0, 0.8, 0.0)));
    }

    #[test]
    fn a_jacket_is_open_in_front_and_closed_behind() {
        let area = |line: &Vec<V2>| (0..line.len()).map(|i| { let (a, b) = (line[i], line[(i + 1) % line.len()]); a.x * b.y - b.x * a.y }).sum::<f32>().abs() * 0.5;
        for kind in JacketKind::ALL {
            let share = |turn: f32| {
                let t = Torso::new(&Ball::round(TRUNK.0, TRUNK.1, Turn::new(turn, 0.0)), turn, 3.0, HEM, 2.0);
                t.halves(|k| gap(*kind, k)).iter().map(area).sum::<f32>() / area(&t.outline())
            };
            let open = (0..=10).any(|i| gap(*kind, i as f32 / 10.0) > 0.1);
            assert!(if open { (0.45..0.97).contains(&share(0.0)) } else { share(0.0) > 0.90 }, "{kind:?}: {}", share(0.0));
            for behind in [PI, -PI, 2.6, -2.6, 3.0 * PI] {
                assert!((0.98..1.02).contains(&share(behind)), "{kind:?} at {behind}: {}", share(behind));
            }
            // Turning, it opens and closes without a jump.
            let all: Vec<f32> = (0..=120).map(|i| share(i as f32 / 120.0 * TAU)).collect();
            assert!(all.windows(2).all(|w| (w[0] - w[1]).abs() < 0.06), "{kind:?} {all:?}");
        }
    }

    #[test]
    fn what_is_long_lies_on_the_ground_and_not_in_it() {
        let shirts = ShirtKind::ALL.iter().filter_map(|k| long_shirt(*k));
        let all: Vec<(f32, f32)> = shirts.chain(JacketKind::ALL.iter().filter_map(|k| long_jacket(*k))).chain(TrousersKind::ALL.iter().filter_map(|k| skirt(*k))).collect();
        let stands = Pose::default();
        let sits = Pose { up: -8.0, ..stands };
        let sleeps = [(4.0, 1.0), (9.0, -1.0), (30.0, 1.0)].map(|(t, side)| crate::body::moves::sleep(t, 0.4, side, 3.4).pose);
        for (low, pose) in all.iter().flat_map(|low| [stands, sits].into_iter().chain(sleeps).map(move |p| (*low, p))) {
            let trunk = Ball::round(TRUNK.0 + v(0.0, -pose.up), TRUNK.1, Turn::new(pose.turn, 0.0));
            let (s, c) = pose.lean.sin_cos();
            for p in Torso::long(&trunk, &pose, 2.4, low).outline() {
                let deep = p.x * s * pose.size.x + p.y * c * pose.size.y - pose.ground;
                assert!(deep < 1.0, "{low:?} is {deep} below the ground, leaning {}", pose.lean);
            }
        }
    }

    #[test]
    fn it_holds_an_umbrella_above_itself_unless_its_hand_is_busy() {
        let look = Look { clothes: Clothes { umbrella: Umbrella::of(UmbrellaKind::Plain), ..Clothes::default() }, ..Look::default() };
        let held = |pose: &Pose| {
            let f = figure(&look, pose);
            let Some(Solid::Hand(hand)) = f.pieces.iter().find(|p| p.part == Part::Umbrella).map(|p| p.solid.clone()) else { panic!() };
            umbrella(pose, &hand)
        };
        for turn in [0.0, 0.8, -1.4, 3.1] {
            let (rim, up, open) = held(&Pose { turn, ..Pose::default() }).unwrap();
            assert!(open > 0.95 && rim.y < -105.0 && rim.x.abs() < 30.0 && up.y < 0.0, "{turn}: {rim:?}");
        }
        assert!(held(&Pose { arms: [Arm { up: 2.0, ..Arm::default() }, Arm::default()], ..Pose::default() }).is_none());
        assert_eq!(holding(&Look::default(), &Pose::default()), Pose::default());
    }
}
