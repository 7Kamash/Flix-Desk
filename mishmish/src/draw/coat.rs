//! The fur: where each lock grows, which way it lies, and which color it has.
//! Grown once for a look; from then on the locks go along with the part they
//! grow on, all around it.
use crate::body::figure::{on_face, Part, Piece, Solid, BELLY, FACE};
use crate::body::shape::Limb;
use crate::body::wear;
use crate::clothes::{GlovesKind, HatKind, Kind, Wear};
use crate::color::{hex, Ramp, Rgb};
use crate::geom::{hills, mix, smooth, v3, Dice, V2, V3};
use crate::look::{EarShape, HairStyle, Look, Tail};
use std::f32::consts::PI;

/// How many drawings of locks there are (painter.rs), and the one of a single
/// smooth hair, which combed hair is made of.
pub const PICTURES: u8 = 7;
pub const HAIR: u8 = 6;
/// No part has more locks than this: velvet would need too many, and what is
/// below them has nearly the same color.
const MOST: usize = 3200;
const GOLDEN: f32 = 2.399_963_2;
/// Where the light is.
pub const LIGHT: V3 = v3(0.40, -0.62, 0.675);

/// One lock.
#[derive(Clone, Copy, Debug)]
pub struct Strand {
    /// On a ball: where it grows on one of radius 1. On a limb: how far across,
    /// and how far along.
    pub at: V3,
    /// To its tip, in units: on a ball as it is when that looks at you, on a
    /// limb across, along, and out of it.
    pub way: V3,
    pub wide: f32,
    /// How much lighter it is than its place.
    pub tone: f32,
    /// How much of the second color it has.
    pub second: f32,
    pub picture: u8,
    pub flip: bool,
    /// How easily its tip is moved.
    pub loose: f32,
}

/// How the fur of one part is.
#[derive(Clone, Copy)]
struct Cut {
    long: f32,
    wide: f32,
    /// How many locks lie over each other.
    cover: f32,
    /// How much it lies flat, stands off, and hangs down.
    comb: f32,
    lift: f32,
    fall: f32,
    mess: f32,
    /// How different neighbours are, and how many of them stand out.
    grain: f32,
    stray: f32,
    seed: u64,
}

/// How light something is there that faces this way.
pub fn lit(n: V3, light: V3) -> f32 {
    // To the power of 1.25: this is asked for every lock.
    let x = (0.5 + 0.5 * n.dot(light)).max(0.0);
    0.17 + 0.66 * x * x.sqrt().sqrt()
}

/// The part of `to` that lies along the skin at `at`.
fn along(at: V3, to: V3) -> V3 {
    to - at * at.dot(to)
}

/// All around a ball, combed away from `pole`, and from another place that
/// matters `by`.
fn on_ball(half: V2, pole: V3, (other, by): (V3, f32), cut: &Cut) -> Vec<Strand> {
    let count = ((cut.cover * 4.0 * PI * half.x * half.y / (cut.long * cut.wide * 0.5)) as usize).min(MOST);
    let mut dice = Dice::new(cut.seed);
    let mut all: Vec<Strand> = (0..count).map(|i| {
        // Evenly spread, as the seeds of a sunflower are.
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / count as f32;
        let (s, c) = (i as f32 * GOLDEN + dice.about() * 0.3).sin_cos();
        let r = (1.0 - y * y).sqrt();
        let at = v3(c * r, y, s * r);
        let away = (along(at, pole * -1.0).unit() + along(at, other * -1.0).unit() * by).unit();
        let aside = v3(at.y * away.z - at.z * away.y, at.z * away.x - at.x * away.z, at.x * away.y - at.y * away.x);
        // Neighbours swirl together, and each a little on its own.
        let (s, c) = (hills(at.x * 2.3 + 5.0, at.y * 2.3 + at.z * 1.7, cut.seed) * 0.55 + dice.about() * cut.mess).sin_cos();
        let down = along(at, v3(0.0, 1.0, 0.0));
        let way = (away * c + aside * s) * cut.comb + at * cut.lift + down * cut.fall;
        // Some are longer, and stand out from the others.
        let more = dice.roll() < cut.stray;
        let way = if more { way.unit() + at * 0.30 } else { way };
        Strand {
            at,
            way: way.unit() * (cut.long * dice.between(0.74, 1.22) * if more { 1.20 } else { 1.0 }),
            wide: cut.wide * dice.between(0.78, 1.25),
            tone: (hills(at.x * 5.0, at.y * 5.0 + at.z * 3.0, cut.seed + 9) * 0.035 + dice.about() * 0.085) * cut.grain,
            second: 0.0,
            picture: (dice.bits() % HAIR as u64) as u8,
            flip: dice.roll() < 0.5,
            loose: dice.between(0.6, 1.0) * cut.long / 8.0,
        }
    }).collect();
    // What lies further along is below the hairs that come from above it.
    let order = |s: &Strand| -s.at.dot(pole) - s.at.dot(other) * by + s.at.y * cut.fall * 0.8;
    all.sort_by(|a, b| order(b).total_cmp(&order(a)));
    all
}

/// On the side of a limb that is seen, combed to its tip.
fn on_limb(limb: &Limb, cut: &Cut) -> Vec<Strand> {
    let wide = limb.wide.iter().sum::<f32>() / limb.wide.len() as f32;
    // Its root is round, and has hair as well.
    let cap = limb.cap() * 0.96;
    let count = ((cut.cover * PI * wide * limb.long() / (cut.long * cut.wide * 0.5)) as usize).min(MOST / 4);
    let mut dice = Dice::new(cut.seed);
    (0..count).map(|i| {
        let along = 1.0 - (i as f32 + dice.roll()) / count as f32 * (1.0 + cap);
        let around = ((i as f32 * 0.618_034).fract() - 0.5) * PI * 0.98;
        let (across, out) = around.sin_cos();
        let (s, c) = (dice.about() * cut.mess).sin_cos();
        let way = v3(across * cut.lift + s * cut.comb, c * cut.comb, out * cut.lift).unit();
        Strand {
            at: v3(across, along, 0.0),
            way: way * (cut.long * dice.between(0.78, 1.18)),
            wide: cut.wide * dice.between(0.8, 1.2),
            tone: dice.about() * 0.085 * cut.grain,
            second: 0.0,
            picture: (dice.bits() % HAIR as u64) as u8,
            flip: dice.roll() < 0.5,
            loose: dice.between(0.6, 1.0) * cut.long / 8.0,
        }
    }).collect()
}

/// Hair that is combed smooth: line beside line, all along the lock.
fn combed(limb: &Limb, fine: f32, seed: u64) -> Vec<Strand> {
    let most = limb.wide.iter().copied().fold(0.0, f32::max);
    let wide = 0.72f32.max(2.2 / fine);
    let lanes = ((most * 2.0 / (wide * 0.46)) as usize).max(4);
    let steps = (limb.long() / 1.05) as usize + 2;
    let mut dice = Dice::new(seed);
    // Each line has its own light all along it, and begins somewhere else.
    let own: Vec<(f32, f32)> = (0..lanes).map(|_| (dice.about() * 0.055, dice.roll())).collect();
    let mut out = Vec::with_capacity(lanes * steps);
    for step in 0..steps {
        for (lane, (own, begins)) in own.iter().enumerate() {
            let around = ((lane as f32 + 0.5) / lanes as f32 - 0.5) * PI * 0.94;
            out.push(Strand {
                at: v3(around.sin(), ((step as f32 + begins - 0.5) / (steps - 1) as f32).clamp(0.0, 1.0), 0.0),
                way: v3(0.0, 3.4f32.max(3.2 / fine), 0.0),
                wide,
                tone: *own,
                second: 0.0,
                picture: HAIR,
                flip: false,
                loose: 0.0,
            });
        }
    }
    out
}

/// The colors of a look.
#[derive(Clone, Copy)]
pub struct Dye {
    pub fur: Ramp,
    pub second: Ramp,
    pub hair: Ramp,
    pub leaf: Ramp,
    pub stem: Ramp,
    pub inner: Ramp,
    pub skin: Ramp,
    pub hands: Ramp,
    pub feet: Ramp,
    pub nose: Ramp,
    pub blush: Rgb,
    pub blush_by: f32,
    pub worn: Worn,
}

/// The colors of what it wears: of each piece its own and the second one.
#[derive(Clone, Copy)]
pub struct Worn {
    pub hat: [Ramp; 2],
    pub glasses: [Ramp; 2],
    /// Whether one sees through its glasses.
    pub clear: bool,
    pub tie: [Ramp; 2],
    pub scarf: [Ramp; 2],
    pub shirt: [Ramp; 2],
    pub jacket: [Ramp; 2],
    pub trousers: [Ramp; 2],
    pub socks: [Ramp; 2],
    pub gloves: [Ramp; 2],
    pub shoes: [Ramp; 2],
    pub back: [Ramp; 2],
    pub umbrella: [Ramp; 2],
    pub hand: [Ramp; 2],
}

pub fn dyed<K: Kind>(piece: &Wear<K>) -> [Option<Rgb>; 2] {
    let usual = piece.kind.usual();
    [Rgb::read(&piece.color).or(Rgb::read(usual.0)), Rgb::read(&piece.second).or(Rgb::read(usual.1))]
}

/// Something light takes the color of the fur around it into its shadows.
fn warm(own: Ramp, fur: Ramp) -> Ramp {
    let mut out = own;
    for (i, by) in [0.66, 0.44, 0.14].into_iter().enumerate() {
        out.0[i] = own.0[i].to(fur.0[i + 1], by);
    }
    out
}

impl Dye {
    pub fn of(look: &Look) -> Dye {
        let read = |text: &str, or: Rgb| Rgb::read(text).unwrap_or(or);
        let (_, dirt, old) = look.lived.much();
        // Dust and mud lie on all of it, and with the years it gets grey.
        let worn = |c: Rgb, by: f32| c.to(hex(0xD9D6D2), 0.42 * old * by).to(hex(0x6E5A41), 0.50 * dirt * by);
        let chosen = read(&look.fur.color, hex(0xEDAA7C));
        let own = worn(chosen, 1.0);
        // Without a color of its own it is the fur, much lighter.
        let [light, strong, which] = chosen.lch();
        let pale = |by: f32, of: f32| Rgb::from_lch([(light + by).min(0.95), strong * of, which + 12.0]);
        let second = worn(read(&look.fur.second, pale(0.13, 0.45)), 0.95);
        let blush = read(&look.cheeks.color, hex(0xF58F7C));
        let skin = worn(read(&look.skin, pale(0.09, 0.62)), 0.36);
        let fur = Ramp::of(own);
        // A color of their own has shadows of its own too. They are small and
        // lie low, so they are drawn with the darker half of their colors.
        let low = |c: Rgb| { let r = Ramp::of(c); Ramp(std::array::from_fn(|i| r.at(i as f32 * 0.25 + 0.18))) };
        let bare = |text: &str| Rgb::read(text).map_or(warm(Ramp::of(skin), fur), |c| low(worn(c, 0.5)));
        let c = &look.clothes;
        let two = |colors: [Option<Rgb>; 2]| colors.map(|c| Ramp::of(c.unwrap_or(hex(0xF4F5F8))));
        // Some leave the fingers bare.
        let glove = (c.gloves.is_on() && !matches!(c.gloves.kind, GlovesKind::Fingerless | GlovesKind::Watch | GlovesKind::Bracelets)).then(|| dyed(&c.gloves)[0]).flatten();
        Dye {
            fur,
            second: warm(Ramp::of(second), fur),
            hair: Ramp::of(Rgb::read(&look.hair.color).map_or(own, |c| worn(c, 0.8))),
            leaf: Ramp::of(read(&look.hair.color, hex(0x8DB45C))),
            stem: Ramp::of(fur.at(0.0).to(hex(0x6F5A33), 0.6)),
            inner: warm(Ramp::of(second.to(blush, 0.34)), fur),
            skin: warm(Ramp::of(skin), fur),
            hands: glove.map_or_else(|| bare(&look.hands), low),
            feet: bare(&look.feet),
            nose: Ramp::of(read(&look.nose.color, hex(0xC67F62))),
            blush,
            blush_by: if look.cheeks.on { look.cheeks.strength.min(100) as f32 / 100.0 } else { 0.0 },
            worn: Worn {
                hat: two(dyed(&c.hat)),
                glasses: two(dyed(&c.glasses)),
                clear: dyed(&c.glasses)[1].is_none(),
                tie: two(dyed(&c.tie)),
                scarf: two(dyed(&c.scarf)),
                shirt: two(dyed(&c.shirt)),
                jacket: two(dyed(&c.jacket)),
                trousers: two(dyed(&c.trousers)),
                socks: two(dyed(&c.socks)),
                gloves: two(dyed(&c.gloves)),
                shoes: two(dyed(&c.shoes)),
                back: two(dyed(&c.back)),
                umbrella: two(dyed(&c.umbrella)),
                hand: two(dyed(&c.hand)),
            },
        }
    }
}

/// The fur of one part.
pub struct Coat {
    pub part: Part,
    pub strands: Vec<Strand>,
    /// Its color, and the second one, which some of its locks have.
    pub ramp: Ramp,
    pub other: Ramp,
    pub long: f32,
}

impl Coat {
    /// `fine` is how many pixels a unit has: fewer and thicker locks do for a
    /// small one. Bare skin has none.
    pub fn new(look: &Look, piece: &Piece, dye: &Dye, fine: f32) -> Option<Coat> {
        let length = look.fur.length.min(100) as f32 / 100.0;
        // On the screen a lock is never smaller than about three pixels.
        let (grown, dirt, _) = look.lived.much();
        let long = mix(1.5, 15.0, (length + 0.62 * grown).powf(1.1)).min(15.0 + 4.5 * grown).max(3.4 / fine);
        let wide = (long * 0.46).clamp(1.2, 5.0).max(2.6 / fine);
        let seed = match piece.part { Part::Tail => 1, Part::Leg(i) => 10 + i as u64, Part::Trunk => 2, Part::Arm(i) => 20 + i as u64, Part::Ear(i) => 30 + i as u64, Part::Head => 3, Part::Lock(i) => 40 + i as u64, Part::Bobble => 4, _ => 0 } * 17 + 100;
        let base = Cut { long, wide, cover: 4.6, comb: 1.0, lift: 0.40, fall: 0.40 + 0.45 * grown, mess: 0.38 + 0.26 * grown + 0.10 * dirt, grain: 1.0 + 0.3 * dirt, stray: 0.05 + 0.10 * grown, seed };
        let short = |most: f32| { let long = long.min(most * (1.0 + 0.55 * grown)).max(3.0 / fine); Cut { long, wide: (long * 0.46).clamp(1.1, 5.0).max(2.4 / fine), ..base } };
        // It turns white at its ears and around its face first, then on its
        // back and arms, and at last its legs and its tail.
        let from = match piece.part { Part::Ear(_) => 0.0, Part::Head => 0.10, Part::Lock(_) => 0.20, Part::Trunk => 0.35, Part::Arm(_) => 0.45, _ => 0.55 };
        let white = 0.75 * smooth(from, from + 0.45, look.lived.much().2);
        let (mut ramp, mut other) = (dye.fur, dye.second);
        let mut strands = match (&piece.solid, piece.part) {
            // Bare skin, and what it wears.
            (Solid::Hand(_) | Solid::Foot(_), _) => return None,
            (_, Part::Face | Part::Hat(_) | Part::Glasses | Part::Scarf | Part::Bow | Part::Tie | Part::Necklace | Part::Shirt | Part::Jacket | Part::Sleeve(_) | Part::Hips | Part::Trouser(_) | Part::Back(_)) => return None,
            (Solid::Ball(b), Part::Head) => {
                // From the crown to both sides, and around the face.
                let face = V3::on_ball(FACE.0.x, FACE.0.y);
                let mut all = on_ball(b.half, v3(0.05, -0.94, 0.34).unit(), (face, 0.72), &Cut { fall: 0.45, lift: 0.42, ..base });
                all.retain(|s| on_face(s.at) > 0.98);
                for s in &mut all {
                    // Below the chin it hangs down on the breast.
                    let chin = smooth(0.35, 0.85, s.at.y) * smooth(-0.35, 0.25, s.at.z);
                    s.way = (s.way.unit() + v3(s.at.x * 0.25, 0.95, 0.25) * chin).unit() * (s.way.len() * mix(1.0, 1.12, chin));
                    s.tone += 0.15 * chin - 0.08 * smooth(1.30, 1.0, on_face(s.at));
                    // On top it stands up a little, over to one side.
                    let top = smooth(-0.88, -0.99, s.at.y);
                    s.way = (s.way.unit() + v3(0.7, -0.9, 0.0) * top).unit() * (s.way.len() * mix(1.0, 1.15, top));
                }
                all
            }
            (Solid::Ball(b), Part::Trunk) => {
                let mut all = on_ball(b.half, v3(0.0, -1.0, 0.0), (v3(0.0, 0.0, 0.0), 0.0), &Cut { lift: 0.32, cover: 5.6, mess: 0.30, ..base });
                for s in &mut all {
                    s.tone -= 0.04 * smooth(0.5, 1.0, s.at.y);
                    if look.fur.belly {
                        let (a, down) = (s.at.x.atan2(s.at.z), s.at.y.clamp(-1.0, 1.0).asin());
                        // Its edge goes in and out.
                        let off = (((a - BELLY.0.x) / BELLY.1.x).powi(2) + ((down - BELLY.0.y) / BELLY.1.y).powi(2)).sqrt();
                        s.second = smooth(1.08, 0.96, off + s.tone * 1.2 + hills(s.at.x * 6.0, s.at.y * 6.0, seed) * 0.10);
                    }
                }
                all
            }
            (Solid::Ball(b), part) => {
                if part == Part::Bobble {
                    // Of earmuffs they are all there is but the band.
                    ramp = dye.worn.hat[(look.clothes.hat.kind != HatKind::Earmuffs) as usize];
                }
                on_ball(b.half, v3(0.0, -0.4, -0.9).unit(), (v3(0.0, 0.0, 0.0), 0.0), &Cut { lift: 0.9, ..short(if part == Part::Bobble { 4.6 } else { 7.0 }) })
            }
            (Solid::Limb(l), Part::Lock(n)) => {
                ramp = match (look.hair.style, n) { (HairStyle::Leaf, 0) => dye.stem, (HairStyle::Leaf, _) => dye.leaf, _ => dye.hair };
                combed(l, fine, seed)
            }
            (Solid::Limb(l), Part::Ear(_)) => {
                other = dye.inner;
                let mut all = on_limb(l, &Cut { lift: 0.40, ..short(5.0) });
                for s in &mut all {
                    let (across, along) = (s.at.x, s.at.y);
                    s.second = match look.ears.shape {
                        EarShape::Floppy => 0.0,
                        _ => smooth(1.15, 0.85, ((across / 0.58).powi(2) + ((along - 0.52) / 0.36).powi(2)).sqrt()),
                    };
                    // The inside is hollow.
                    s.tone -= s.second * 0.05;
                }
                all
            }
            (Solid::Limb(l), Part::Tail) => {
                let mut all = on_limb(l, &Cut { lift: 0.75, long: long.max(7.0) * 1.1, ..base });
                if look.tail == Tail::Bushy {
                    for s in &mut all {
                        s.second = smooth(0.62, 0.80, s.at.y + 0.04 * (s.at.x * 9.0).sin());
                    }
                }
                all
            }
            (Solid::Limb(l), Part::Leg(_)) => {
                let mut all = on_limb(l, &Cut { lift: 0.24, ..short(6.4) });
                for s in &mut all {
                    s.tone -= 0.13 * smooth(0.75, 0.0, s.at.y) + 0.05;
                    s.way = s.way * mix(1.0, 0.38, smooth(0.40, 1.0, s.at.y));
                }
                all
            }
            (Solid::Limb(l), _) => {
                let mut all = on_limb(l, &Cut { lift: 0.30, ..short(9.0) });
                for s in &mut all {
                    s.way = s.way * mix(1.0, 0.45, smooth(0.55, 1.0, s.at.y));
                }
                all
            }
        };
        if dirt > 0.0 && !matches!(piece.part, Part::Lock(_) | Part::Bobble) {
            // Some places have more of it.
            for s in &mut strands {
                s.tone -= 0.20 * dirt * smooth(0.05, 0.45, hills(s.at.x * 2.9 + 3.0, s.at.y * 2.9 + s.at.z * 2.1, seed + 77));
            }
        }
        strands.retain(|s| !wear::covers(look, piece.part, s.at));
        // A hat of fur stays as it is.
        if white > 0.0 && !matches!(piece.part, Part::Bobble) && !(matches!(look.hair.style, HairStyle::Leaf) && matches!(piece.part, Part::Lock(_))) {
            let silver = Ramp::of(hex(0xE6E4E2));
            let grey = |r: Ramp| Ramp(std::array::from_fn(|i| r.0[i].to(silver.0[i], white)));
            (ramp, other) = (grey(ramp), grey(other));
        }
        Some(Coat { part: piece.part, strands, ramp, other, long })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::figure::figure;
    use crate::body::pose::Pose;
    use crate::look::{Ears, Fur};

    fn coats(look: &Look, fine: f32) -> Vec<Coat> {
        let dye = Dye::of(look);
        figure(look, &Pose::default()).pieces.iter().filter_map(|p| Coat::new(look, p, &dye, fine)).collect()
    }

    #[test]
    fn a_coat_grows_the_same_each_time_and_not_too_thick() {
        for (length, lived) in [(0, 0.0), (20, 0.0), (50, 0.0), (100, 0.0), (50, 1.0), (100, 1.0)] {
            let look = Look { lived: crate::look::Lived::of(lived, lived, lived), fur: Fur { length, belly: true, ..Fur::default() }, ears: Ears { shape: EarShape::Round, size: 100 }, tail: Tail::Bushy, ..Look::default() };
            let count = |fine: f32| {
                let (a, b) = (coats(&look, fine), coats(&look, fine));
                assert!(a.iter().zip(&b).all(|(a, b)| a.strands.len() == b.strands.len() && a.strands.iter().zip(&b.strands).all(|(a, b)| a.way == b.way && a.tone == b.tone)));
                assert!(a.iter().flat_map(|c| &c.strands).all(|s| s.way.len() < 36.0 && s.tone.abs() < 0.75));
                a.iter().map(|c| c.strands.len()).sum::<usize>()
            };
            let (small, large) = (count(1.2), count(5.0));
            assert!(small <= large && small < 12000 && large < 16000, "fur {length}: {small} and {large} locks");
        }
    }

    #[test]
    fn nothing_grows_on_the_bare_face() {
        let all = coats(&Look::default(), 2.0);
        let head = all.iter().find(|c| c.part == Part::Head).unwrap();
        assert!(head.strands.iter().all(|s| on_face(s.at) > 0.95));
        assert!(head.strands.len() > 300 && !all.iter().any(|c| matches!(c.part, Part::Face | Part::Hand(_) | Part::Foot(_))));
    }

    #[test]
    fn what_faces_the_light_is_lighter() {
        assert!(lit(LIGHT, LIGHT) > 0.8 && lit(LIGHT * -1.0, LIGHT) < 0.2);
        assert!((LIGHT.len() - 1.0).abs() < 0.01);
    }
}
