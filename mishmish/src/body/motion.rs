//! The body in the world: where it is, how it gets from one place to the next,
//! and how it holds itself meanwhile. It is given wishes, does what they take
//! one after the other, and tells what it felt. Places are in pixels of the
//! desktop, everything about the body itself in units.
use super::chutes;
use super::figure::reaching;
use super::habits;
use super::moves::{self, Stance};
use super::paper;
use super::peek::Peek;
use super::pose::Pose;
use super::route::{caught, piece, route, ASIDE};
use super::stunts::{self, MIDDLE};
use crate::clothes::{ChuteKind, Kind};
use crate::geom::{mix, smooth, v, Dice, Spring, V2};
use crate::wish::{Bin, Felt, Show, Wish};
use crate::world::{Place, Rect, Screen, World};
use std::collections::VecDeque;
use std::f32::consts::TAU;

/// In units a second, each second.
pub const GRAVITY: f32 = 1700.0;
/// Half of its width, where it stands.
pub const HALF: f32 = 24.0;
/// What it needs above a ledge to be there.
pub const ROOM: f32 = 84.0;
/// How far below a screen it is out of sight.
const DEEP: f32 = 116.0;
/// So far below its bed its feet are when its head is there.
const BELOW: f32 = 104.0;
/// With so much below it, it opens its shorts, or whatever else it has.
const HIGH: f32 = 330.0;
/// Where its hands are when it hangs from an edge, and how far from the middle.
const GRIP: V2 = v(0.0, -moves::HANG);
const APART: f32 = 27.0;
/// It is shaken so much that it sits down and holds on, and that it slips.
/// These are the changes of its speed lately, in units a second.
const FEAR: (f32, f32) = (900.0, 2600.0);
const SLIPS: f32 = 5600.0;
/// On so many ways of a hundred its foot slides away, walking and running, but
/// not on short ones, and not again before so many seconds.
const TRIPS: (f32, f32) = (0.07, 0.18);
const SHORT: f32 = 160.0;
const STEADY: f32 = 40.0;
/// On so many of a hundred ways up the side of a window it loses its hold.
const SKIDS: f32 = 0.20;
/// So often what carries it down closes by mistake, and with less than that
/// below it, in units, it would be no fun.
const CLOSES: f32 = 0.20;
const LOW: f32 = 150.0;

/// One part of what a wish takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Stand(f32),
    Sit(f32),
    /// On the ledge it is on.
    Walk { to: f32, fast: bool },
    /// Where its feet land.
    Leap { to: V2, place: Place },
    Climb { pane: isize, side: f32 },
    Show(Show),
    /// Up with its balloon, and down without it.
    Dive,
    Dance(f32),
    Sleep,
    Leave,
    Come { screen: usize, x: f32 },
    Bed { to: V2 },
    Out { from: V2 },
    Peek { screen: usize, side: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Jump {
    /// Lands there. It may pass the ledge it comes from.
    To { to: V2, from: Option<Place> },
    /// Catches the side of a window, `by` that many seconds.
    Side { pane: isize, side: f32, to: V2, by: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Stand { secs: f32 },
    Sit { secs: f32 },
    Walk { to: f32, fast: bool },
    Crouch { jump: Jump },
    /// In the air: with a jump it goes where that says, without it just falls.
    Fly { jump: Option<Jump>, spin: f32, hard: Option<bool> },
    /// Down on its feet again, for a moment.
    Land,
    /// `down` is how far its feet are below the upper edge, in pixels.
    Climb { pane: isize, side: f32, down: f32, way: f32 },
    Over { pane: isize, side: f32 },
    /// There is nothing below it, and it hasn't noticed yet.
    Float,
    /// Its shorts carry it down, and swing it.
    Chute { spin: f32 },
    /// It is down, and they lie on its head; or it looks after what flies off.
    Covered,
    /// Takes a balloon, and that carries it up until its feet are at `to`.
    Soar { from: V2, to: V2 },
    Dazed,
    /// Hangs from the upper edge of a window that was shaken, by a place of it
    /// that is at `grab`; `calm` is for how long that has been still.
    Dangle { hold: Footing, grab: V2, spin: f32, calm: f32 },
    /// And up again from there.
    Up { hold: Footing },
    /// By the hand of the person, which has it at `grab`, in units.
    Held { grab: V2, hold: V2, spin: f32 },
    Show(Show),
    Dance { tempo: f32 },
    Sleep,
    /// Sits up again after that.
    Rise,
    Sink,
    /// Behind the lower edge of what its bed is in.
    Slip,
    Peek { screen: usize, side: f32, kind: Peek, along: f32 },
    /// Out of sight.
    Away,
}

/// What it stands on, and how far from the nearer end of that.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Footing {
    place: Place,
    off: f32,
    right: bool,
}

/// How soon something changes that can be seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace {
    /// It moves: as often as is allowed.
    Fast,
    /// Only its eyes do, or something small.
    Gentle,
    /// It only breathes, or nothing changes for so many seconds.
    Slow(f32),
    /// There is nothing to see.
    Never,
}

/// What the mind knows about how it feels, for the face.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Feel {
    pub joy: f32,
    pub sleepy: f32,
}

/// What carries it down when it falls from high up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chute {
    pub kind: ChuteKind,
    /// How much of it is out, from 0 to 1, how much it has it with both hands,
    /// and how far it is open: a little over 1 as the air comes in.
    pub out: f32,
    pub held: f32,
    pub open: f32,
    /// How long ago it came down: some lie on its head then, others leave it.
    pub down: Option<f32>,
    /// How long ago something went wrong with it.
    pub failed: Option<f32>,
    /// How far it hangs behind.
    pub swing: f32,
}

/// The balloon that carries it up to a bin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Balloon {
    /// The hand that has it.
    pub hand: usize,
    /// Its middle, from between the feet.
    pub at: V2,
    /// 1 is all of it.
    pub size: f32,
    /// How long ago it has burst.
    pub gone: Option<f32>,
}

/// Everything there is to draw of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sight {
    /// Between its feet, in pixels of the desktop.
    pub feet: V2,
    pub pose: Pose,
    /// How far its feet are above what is below them, in units, if there is
    /// something near.
    pub above: Option<f32>,
    /// It is only seen in here.
    pub within: Option<Rect>,
    /// Stars go around its head, for so long by now.
    pub stars: Option<f32>,
    /// Hearts, for having been stroked.
    pub hearts: f32,
    /// How much of its cane is there.
    pub cane: f32,
    pub show: Option<(Show, f32)>,
    /// The beats since it began to dance.
    pub dance: Option<f32>,
    pub chute: Option<Chute>,
    /// The opening of the bin it digs in, in units from between its feet.
    pub mouth: Option<V2>,
    pub balloon: Option<Balloon>,
    pub clock: f32,
}

pub struct Body {
    pub at: V2,
    /// Pixels of a unit at 100%, as it should be.
    pub size: f32,
    /// Pixels of a unit, here and now.
    unit: f32,
    pub feel: Feel,
    /// Whether its eyes follow the pointer.
    pub watches: bool,
    /// How thick what it wears is, in units, and how far its hat goes above the
    /// middle of its head.
    pub thick: f32,
    pub hat: f32,
    /// How often its feet slip, and what carries it down closes by mistake: 0
    /// is never, and 1 as usual.
    pub clumsy: f32,
    /// How much too long its fur is, which it trips over, and how old it is:
    /// both from 0 to 1.
    pub hair: f32,
    pub old: f32,
    /// Where it loses its hold on the side of a window.
    skid: Option<Skid>,
    /// How much it leans on its cane.
    cane: f32,
    /// As on a clock, about its feet.
    angle: f32,
    speed: V2,
    doing: Doing,
    since: f32,
    acts: VecDeque<Act>,
    /// Where it is going, and how often it looked for a way by now.
    goal: Option<(Place, f32, bool)>,
    tries: u8,
    /// Whether somebody waits for the wish to be done.
    wished: bool,
    on: Option<Footing>,
    carried: V2,
    side: f32,
    stride: f32,
    beat: f32,
    within: Option<Rect>,
    pressed: Option<(V2, f32)>,
    hand: V2,
    pull: V2,
    push: V2,
    stroke: Stroke,
    /// How fast what it is on goes, smoothed, and how much it was shaken.
    ride: V2,
    shaken: f32,
    /// What carries it down from high up: the one that was chosen, or none for
    /// another one each time; and the one it has now.
    pub chute: ChuteKind,
    with: ChuteKind,
    /// How far that is open, and when something went wrong with it.
    cloth: Spring,
    failed: Option<f32>,
    /// How far above the ground it will close by mistake, in units, or 0.
    closes: f32,
    /// With so much of its way left its foot slides away, and whether it falls
    /// then; how far it slides, in units, and when it did the last time.
    trips: Option<(f32, bool)>,
    slide: f32,
    slid: f32,
    /// Something else waits, and it ends what it shows as soon as it can.
    hurry: bool,
    /// How it looked in the last time, and how it will the next time, if that
    /// is no matter of chance.
    peeked: Option<Peek>,
    pub peeks: Option<Peek>,
    /// The opening of the bin, in units from where it stands.
    mouth: V2,
    /// Where its balloon burst, in pixels of the desktop, and when.
    burst: Option<(V2, f32)>,

    // How it holds itself.
    clock: f32,
    soft: Pose,
    lift: f32,
    aside: f32,
    turned: f32,
    /// How far the lowest part of it is above the ground, in units, while it
    /// may be any way up, and how fast it goes there.
    air: f32,
    goes: V2,
    squash: Spring,
    sway: Spring,
    curl: Spring,
    wind: V2,
    seen: (V2, f32),
    blink: f32,
    restless: bool,
    dice: Dice,
    felt: Vec<Felt>,
}

/// Down the side of a window, all in units.
#[derive(Clone, Copy, Debug)]
struct Skid {
    /// So far below the upper edge it begins, and so far it goes.
    at: f32,
    far: f32,
    /// For how long it has been slipping, in seconds.
    since: Option<f32>,
}

/// The pointer on its fur.
#[derive(Clone, Copy, Debug, Default)]
struct Stroke {
    at: Option<V2>,
    /// How far it went lately, how long all of it took, and how much of that
    /// is felt just now.
    far: f32,
    secs: f32,
    good: f32,
    told: f32,
}

impl Body {
    /// Out of sight at first.
    pub fn new(size: f32, seed: u64) -> Body {
        Body {
            at: v(0.0, 0.0),
            size,
            unit: size,
            feel: Feel::default(),
            watches: true,
            thick: 0.0,
            hat: 0.0,
            clumsy: 0.0,
            hair: 0.0,
            old: 0.0,
            skid: None,
            cane: 0.0,
            chute: ChuteKind::None,
            with: ChuteKind::Shorts,
            failed: None,
            closes: 0.0,
            trips: None,
            slide: 0.0,
            slid: -STEADY,
            hurry: false,
            angle: 0.0,
            speed: v(0.0, 0.0),
            doing: Doing::Away,
            since: 0.0,
            acts: VecDeque::new(),
            goal: None,
            tries: 0,
            wished: false,
            on: None,
            carried: v(0.0, 0.0),
            side: 1.0,
            stride: 0.0,
            beat: 0.0,
            within: None,
            pressed: None,
            hand: v(0.0, 0.0),
            pull: v(0.0, 0.0),
            push: v(0.0, 0.0),
            stroke: Stroke::default(),
            ride: v(0.0, 0.0),
            shaken: 0.0,
            cloth: Spring::default(),
            peeked: None,
            peeks: None,
            mouth: v(0.0, 0.0),
            burst: None,
            clock: 0.0,
            soft: Pose::default(),
            lift: 0.0,
            aside: 0.0,
            turned: 0.0,
            air: 0.0,
            goes: v(0.0, 0.0),
            squash: Spring::default(),
            sway: Spring::default(),
            curl: Spring::default(),
            wind: v(0.0, 0.0),
            seen: (v(0.0, 0.0), -99.0),
            blink: 2.0,
            restless: true,
            dice: Dice::new(seed),
            felt: Vec::new(),
        }
    }

    /// What it felt since the last time.
    pub fn felt(&mut self) -> Vec<Felt> {
        std::mem::take(&mut self.felt)
    }

    /// Whether a wish is still on its way.
    pub fn busy(&self) -> bool {
        self.wished
    }

    pub fn is_held(&self) -> bool {
        matches!(self.doing, Doing::Held { .. })
    }

    /// Where the pointer was last while it had it.
    pub fn hand(&self) -> V2 {
        self.hand
    }

    pub fn is_away(&self) -> bool {
        self.doing == Doing::Away
    }

    pub fn unit(&self) -> f32 {
        self.unit
    }

    /// What it shows, and for how long by now.
    pub fn showing(&self) -> Option<(Show, f32)> {
        if let Doing::Show(show) = self.doing { Some((show, self.since)) } else { None }
    }

    /// In one word, for whoever asks.
    pub fn doing(&self) -> &'static str {
        match self.doing {
            Doing::Stand { .. } | Doing::Land => "stand",
            Doing::Sit { .. } => "sit",
            Doing::Walk { .. } => "walk",
            Doing::Crouch { .. } => "leap",
            Doing::Fly { jump, .. } => if jump.is_some() { "leap" } else { "fall" },
            Doing::Climb { .. } | Doing::Over { .. } | Doing::Up { .. } => "climb",
            Doing::Float => "fall",
            Doing::Chute { .. } if self.failed.is_some() => "fall",
            Doing::Chute { .. } => "glide",
            Doing::Covered => "show",
            Doing::Soar { .. } => "soar",
            Doing::Dangle { .. } => "hang",
            Doing::Dazed => "dazed",
            Doing::Held { .. } => "held",
            Doing::Show(_) => "show",
            Doing::Dance { .. } => "dance",
            Doing::Sleep => "sleep",
            Doing::Rise => "sit",
            Doing::Sink | Doing::Slip => "leave",
            Doing::Peek { .. } => "peek",
            Doing::Away => "away",
        }
    }

    pub fn place(&self) -> Option<Place> {
        self.on.map(|o| o.place)
    }

    /// The window whose every move matters to it.
    pub fn clings_to(&self) -> Option<isize> {
        match (self.on, self.doing) {
            (Some(Footing { place: Place::Pane(id), .. }), _) => Some(id),
            (_, Doing::Climb { pane, .. } | Doing::Over { pane, .. }) => Some(pane),
            (_, Doing::Dangle { hold: Footing { place: Place::Pane(id), .. }, .. } | Doing::Up { hold: Footing { place: Place::Pane(id), .. } }) => Some(id),
            _ => None,
        }
    }

    fn begin(&mut self, doing: Doing) {
        self.doing = doing;
        self.since = 0.0;
        self.restless = true;
        self.hurry = false;
    }

    /// Nothing can come between these: they end by themselves.
    fn must_go_on(&self) -> bool {
        matches!(
            self.doing,
            Doing::Fly { .. } | Doing::Float | Doing::Chute { .. } | Doing::Covered | Doing::Dazed | Doing::Held { .. } | Doing::Dangle { .. } | Doing::Up { .. } | Doing::Climb { .. } | Doing::Over { .. } | Doing::Land | Doing::Rise | Doing::Sink | Doing::Slip | Doing::Peek { .. }
        ) || matches!(self.doing, Doing::Show(show) if self.since < stunts::bound(show))
    }

    pub fn wish(&mut self, wish: Wish, world: &World) {
        if self.is_held() {
            return self.felt.push(Felt::Failed);
        }
        self.wished = true;
        self.goal = None;
        self.tries = 0;
        self.acts.clear();
        let act = match wish {
            Wish::Stand { secs } => Act::Stand(secs),
            Wish::Sit { secs } => Act::Sit(secs),
            Wish::Show(show) => Act::Show(show),
            Wish::Dive => Act::Dive,
            Wish::Dance { tempo } => {
                // Another tempo is no other dance.
                if let Doing::Dance { tempo: old } = &mut self.doing {
                    *old = tempo;
                    return;
                }
                Act::Dance(tempo)
            }
            Wish::Sleep => Act::Sleep,
            Wish::Leave => Act::Leave,
            Wish::Come { screen, x } => Act::Come { screen, x },
            Wish::Bed { x, y } => Act::Bed { to: v(x, y) },
            Wish::Out { x, y } => Act::Out { from: v(x, y) },
            Wish::Peek { screen, side } => Act::Peek { screen, side },
            Wish::Go { place, x, fast } => {
                self.goal = Some((place, x, fast));
                return self.turn_to(wish, world);
            }
        };
        self.acts.push_back(act);
        // On the side of a window it goes on to the top first, unless it is in
        // a hurry: then it lets go.
        if let (Doing::Climb { side, .. }, Wish::Leave) = (self.doing, wish) {
            self.speed = v(side * 60.0, -90.0) * self.unit;
            return self.begin(Doing::Fly { jump: None, spin: 0.0, hard: None });
        }
        self.turn_to(wish, world);
    }

    /// Goes on with that, unless something has to end first.
    fn turn_to(&mut self, wish: Wish, world: &World) {
        if self.flies() && !matches!(wish, Wish::Leave | Wish::Peek { .. }) {
            // First down again.
            self.pop(world);
            self.begin(Doing::Float);
        } else if !self.must_go_on() {
            self.next(world);
        } else {
            self.hurry = true;
        }
    }

    /// Whether its balloon carries it.
    pub fn flies(&self) -> bool {
        self.on.is_none() && matches!(self.doing, Doing::Soar { .. } | Doing::Show(Show::Rummage(_)))
    }

    fn pop(&mut self, world: &World) {
        if let Some(b) = self.balloon(world) {
            self.burst = Some((self.drawn_at() + b.at * self.unit, self.clock));
            self.squash.speed += 3.0;
        }
        self.speed = v(0.0, 0.0);
    }

    /// Its balloon, or what is left of that. Below the upper end of the screen
    /// there may be no room for it: then it goes to the side.
    fn balloon(&self, world: &World) -> Option<Balloon> {
        let hand = paper::string(self.side);
        if let Some((at, when)) = self.burst.filter(|(_, when)| self.clock - when < 0.45) {
            return Some(Balloon { hand, at: (at - self.drawn_at()) * (1.0 / self.unit), size: 1.0, gone: Some(self.clock - when) });
        }
        let size = match self.doing {
            Doing::Soar { .. } => paper::blown(self.since),
            Doing::Show(Show::Rummage(_)) if self.on.is_none() => 1.0,
            _ => return None,
        };
        let top = world.screens[world.screen_at(self.at - v(0.0, 4.0))].all.top;
        let free = v(16.0 + 2.5 * (self.clock * 1.7).sin(), -154.0);
        let low = ((top - self.at.y) / self.unit + 21.0 - free.y).max(0.0);
        let at = free + v(low * 0.62, low);
        Some(Balloon { hand, at: v(-self.side * at.x, at.y), size, gone: None })
    }

    /// The wish can't come true.
    fn fail(&mut self) {
        self.acts.clear();
        self.goal = None;
        if std::mem::take(&mut self.wished) {
            self.felt.push(Felt::Failed);
        }
        if self.on.is_some() {
            self.begin(Doing::Stand { secs: f32::INFINITY });
        }
    }

    /// Goes on with the next act.
    fn next(&mut self, world: &World) {
        if self.acts.is_empty() {
            if let Some((place, x, fast)) = self.goal {
                let Some(on) = self.on else { return self.fail() };
                let there = on.place == place && piece(world, place, x, self.unit).is_some_and(|l| l.has(self.at.x) && (l.within(x, HALF * self.unit * 0.6) - self.at.x).abs() < 2.0);
                if there {
                    self.goal = None;
                } else {
                    self.tries += 1;
                    match route(world, on.place, self.at, (place, x), fast, self.unit) {
                        Some(way) if self.tries < 8 => self.acts.extend(way),
                        _ => return self.fail(),
                    }
                }
            }
        }
        let Some(act) = self.acts.pop_front() else {
            if std::mem::take(&mut self.wished) {
                self.felt.push(Felt::Done);
            }
            // It stays as it is until it wants something else.
            let rest = match self.doing {
                Doing::Sit { .. } => Doing::Sit { secs: f32::INFINITY },
                Doing::Away => Doing::Away,
                Doing::Show(_) if self.sits() => Doing::Sit { secs: f32::INFINITY },
                _ => Doing::Stand { secs: f32::INFINITY },
            };
            if self.doing != rest {
                self.begin(rest);
            }
            return;
        };
        let away = self.is_away();
        // Nobody jumps up from sleep, unless there is a hurry.
        if self.doing == Doing::Sleep && !matches!(act, Act::Sleep | Act::Leave) && self.soft.ground > 8.0 {
            self.acts.push_front(act);
            return self.begin(Doing::Rise);
        }
        match act {
            Act::Come { screen, x } => self.come(world, screen, x),
            Act::Peek { screen, side } if away => {
                let Some(s) = world.screens.get(screen) else { return self.fail() };
                // Another way each time.
                let others: Vec<Peek> = Peek::ALL.into_iter().filter(|p| Some(*p) != self.peeked).collect();
                let by_chance = others[(self.dice.roll() * others.len() as f32) as usize % others.len()];
                let kind = self.peeks.unwrap_or(by_chance);
                self.peeked = Some(kind);
                self.within = Some(s.all);
                self.unit = self.size * s.scale;
                self.soft = kind.at(0.0, side).pose;
                let along = self.dice.roll();
                self.begin(Doing::Peek { screen, side, kind, along });
            }
            Act::Leave | Act::Bed { .. } if away => self.next(world),
            Act::Out { from } if away => self.out(world, from),
            // It has to come first.
            _ if away => self.fail(),
            Act::Stand(secs) => self.begin(Doing::Stand { secs }),
            Act::Sit(secs) => self.begin(Doing::Sit { secs }),
            Act::Walk { to, .. } if (to - self.at.x).abs() < 1.0 => self.next(world),
            Act::Walk { to, fast } => {
                self.trips = self.stumbles((to - self.at.x).abs() / self.unit, fast);
                self.begin(Doing::Walk { to, fast });
            }
            Act::Leap { to, place } => {
                let from = self.on.map(|o| o.place).filter(|p| *p != place);
                self.begin(Doing::Crouch { jump: Jump::To { to, from } });
            }
            Act::Climb { pane, side } => {
                let Some(p) = world.pane(pane) else { return self.fail() };
                let feet = caught(p.at.bottom, self.at.y, self.unit);
                let to = v(if side < 0.0 { p.at.left } else { p.at.right } + side * ASIDE * self.unit, feet);
                self.side = -side;
                self.begin(Doing::Crouch { jump: Jump::Side { pane, side, to, by: 0.0 } });
            }
            Act::Show(Show::Rummage(bin)) => {
                let found = self.face_bin(world, bin);
                let too_high = found != Bin::Own && self.mouth.y < -Bin::LEAPS;
                if self.on.is_none() && (found == Bin::Own || too_high) {
                    // It is up there, and now there is nothing.
                    self.acts.push_front(act);
                    self.pop(world);
                    self.begin(Doing::Float);
                } else if too_high {
                    self.acts.push_front(act);
                    let top = world.screens[world.screen_at(self.at - v(0.0, 4.0))].all.top;
                    let to = (self.at.y + (self.mouth.y + paper::RIM) * self.unit).max(top + paper::HIGH * self.unit);
                    self.begin(Doing::Soar { from: self.at, to: v(self.at.x, to.min(self.at.y)) });
                } else {
                    self.begin(Doing::Show(Show::Rummage(found)));
                }
            }
            Act::Show(show) => {
                self.face_room(world, stunts::far(show));
                self.begin(Doing::Show(show));
            }
            Act::Bed { to } if world.screen_at(to) != world.screen_at(self.at - v(0.0, 4.0)) => {
                self.acts.push_front(act);
                self.acts.push_front(Act::Leave);
                self.next(world);
            }
            Act::Bed { to } if self.on.is_none() => {
                // Its head is there: now it climbs in.
                self.pop(world);
                let all = world.screens[world.screen_at(to)].all;
                self.within = Some(Rect { top: to.y, ..all });
                self.speed = v(0.0, -60.0 * self.unit);
                self.begin(Doing::Slip);
            }
            Act::Bed { to } => {
                let below = to.y + BELOW * self.unit;
                // Higher up there is no room for its balloon.
                if self.at.y <= below {
                    return self.fail();
                }
                self.acts.push_front(act);
                self.begin(Doing::Soar { from: self.at, to: v(to.x, below) });
            }
            // It is out already.
            Act::Out { .. } => self.next(world),
            Act::Dive if self.on.is_none() => {
                // High enough: now it lets go.
                self.pop(world);
                self.begin(Doing::Float);
            }
            Act::Dive => {
                let top = world.screens[world.screen_at(self.at - v(0.0, 4.0))].all.top + paper::HIGH * self.unit;
                let Some(x) = self.free(world, top).filter(|_| self.at.y > top) else { return self.fail() };
                self.acts.push_front(act);
                self.begin(Doing::Soar { from: self.at, to: v(x, top) });
            }
            Act::Dance(tempo) => {
                self.beat = 0.0;
                self.begin(Doing::Dance { tempo });
            }
            Act::Sleep => {
                self.lie_down(world);
                self.begin(Doing::Sleep);
            }
            Act::Leave => {
                self.within = world.screens.get(world.screen_at(self.at - v(0.0, 4.0))).map(|s| s.all);
                self.on = None;
                self.speed = v(0.0, -235.0 * self.unit);
                self.begin(Doing::Sink);
            }
            Act::Peek { .. } => {
                // First away, and then its head only.
                self.acts.push_front(act);
                self.acts.push_front(Act::Leave);
                self.next(world);
            }
        }
    }

    /// Whether its foot slides away on a way that long, in units, and where.
    fn stumbles(&mut self, long: f32, fast: bool) -> Option<(f32, bool)> {
        let often = if fast { TRIPS.1 } else { TRIPS.0 } * self.clumsy * (1.0 + 2.6 * self.hair);
        if often <= 0.0 || long < SHORT || self.clock - self.slid < STEADY || self.dice.roll() >= often {
            return None;
        }
        Some(((long * self.dice.between(0.35, 0.75)).max(96.0), self.dice.roll() < 0.55))
    }

    /// Whether it loses its hold on a way up that begins so far below the edge.
    fn skids(&mut self, down: f32) -> Option<Skid> {
        let long = down - moves::TOP;
        if long < 70.0 || self.dice.roll() >= SKIDS * self.clumsy {
            return None;
        }
        // Not further than it has come by then.
        let come = long * self.dice.between(0.40, 0.80);
        Some(Skid { at: down - come, far: (come * 0.85).min(self.dice.between(55.0, 130.0)), since: None })
    }

    /// Whether it is slipping down there just now.
    pub fn is_skidding(&self) -> bool {
        matches!(self.doing, Doing::Climb { .. }) && self.skid.is_some_and(|s| s.since.is_some())
    }

    /// Turns to where there is room for something that takes it so far, in
    /// units; less than 0 is backwards.
    fn face_room(&mut self, world: &World, far: f32) {
        let Some(l) = self.on.filter(|_| far != 0.0).and_then(|on| piece(world, on.place, self.at.x, self.unit)) else { return };
        let room = |side: f32| if side * far > 0.0 { l.right - self.at.x } else { self.at.x - l.left };
        if room(self.side) < (far.abs() + HALF) * self.unit && room(-self.side) > room(self.side) {
            self.side = -self.side;
        }
    }

    /// Goes so far to where it looks, in units, but not past the end of what it
    /// is on.
    fn go_along(&mut self, world: &World, far: f32) {
        let Some(l) = self.on.filter(|_| far != 0.0).and_then(|on| piece(world, on.place, self.at.x, self.unit)) else { return };
        let (off, x) = (HALF * 0.6 * self.unit, self.at.x);
        let to = x + self.side * far * self.unit;
        self.at.x = if to > x { to.min((l.right - off).max(x)) } else { to.max((l.left + off).min(x)) };
        self.on = self.footing(world, l.place, self.at.x);
    }

    /// Turns to the bin beside it, or puts its own where there is room.
    fn face_bin(&mut self, world: &World, bin: Bin) -> Bin {
        if let Some(at) = world.bins.at(bin) {
            let mouth = v((at.left + at.right) * 0.5 - self.at.x, at.top - self.at.y) * (1.0 / self.unit) + v(0.0, 6.0);
            if (18.0..60.0).contains(&mouth.x.abs()) && mouth.y < -14.0 {
                (self.side, self.mouth) = (mouth.x.signum(), mouth);
                return bin;
            }
        }
        if let Some(l) = self.on.and_then(|on| piece(world, on.place, self.at.x, self.unit)) {
            if (if self.side > 0.0 { l.right - self.at.x } else { self.at.x - l.left }) < 56.0 * self.unit {
                self.side = -self.side;
            }
        }
        self.mouth = v(paper::BASKET.x * self.side, paper::BASKET.y);
        Bin::Own
    }

    /// Up from below the screen, onto its floor.
    fn come(&mut self, world: &World, screen: usize, x: f32) {
        let Some(s) = world.screens.get(screen).or(world.screens.first()) else { return self.fail() };
        self.unit = self.size * s.scale;
        let u = self.unit;
        let x = x.clamp(s.all.left + HALF * u, s.all.right - HALF * u);
        self.at = v(x, s.all.bottom + DEEP * u);
        self.within = Some(s.all);
        (self.on, self.angle) = (None, 0.0);
        self.soft = moves::leap(1.0, 0.0);
        let to = v(x, s.floor);
        self.speed = arc(self.at, to, 34.0, u);
        self.begin(Doing::Fly { jump: Some(Jump::To { to, from: None }), spin: 0.0, hard: None });
    }

    /// Down from behind the lower edge of what its bed is in.
    fn out(&mut self, world: &World, from: V2) {
        let Some(s) = world.screens.get(world.screen_at(from)) else { return self.fail() };
        self.unit = self.size * s.scale;
        self.at = from;
        self.within = Some(Rect { top: from.y, ..s.all });
        (self.on, self.angle) = (None, 0.0);
        self.soft = moves::leap(0.0, 0.0);
        self.speed = v(0.0, 40.0 * self.unit);
        self.begin(Doing::Fly { jump: None, spin: 0.0, hard: None });
    }

    /// The person has pressed the button on it.
    pub fn press(&mut self, at: V2) {
        self.pressed = Some((at, self.clock));
        self.hand = at;
        (self.pull, self.push) = (v(0.0, 0.0), v(0.0, 0.0));
        self.restless = true;
    }

    /// The pointer is somewhere else, with the button down.
    pub fn drag(&mut self, at: V2) {
        self.hand = at;
        if let Some((from, _)) = self.pressed {
            if (at - from).len() > 5.0 {
                self.lift_up(from, None);
            }
        }
    }

    pub fn release(&mut self, world: &World) {
        if self.pressed.take().is_some() && !self.is_held() {
            self.squash.speed += 5.0;
            self.felt.push(Felt::Poked);
            self.restless = true;
            return;
        }
        let Doing::Held { spin, .. } = self.doing else { return };
        let u = self.unit;
        let fast = self.pull.len();
        self.speed = self.pull * (u * (2600.0 / fast.max(2600.0)));
        // Never below the floor, or it would fall out of the world.
        let floor = world.screens.get(world.screen_at(self.middle())).map_or(f32::MAX, |s| s.floor);
        let low = self.lowest();
        if low > floor - 1.0 {
            self.at.y -= low - floor + 1.0;
        }
        self.felt.push(if fast > 260.0 { Felt::Thrown } else { Felt::Fell });
        self.begin(Doing::Fly { jump: None, spin: spin + self.pull.x * 0.0022, hard: None });
    }

    /// Somebody else shows it from now on: here nothing is left of it.
    pub fn vanish(&mut self) {
        self.drop_all();
        (self.on, self.within, self.pressed, self.burst) = (None, None, None, None);
        (self.lift, self.aside, self.angle, self.turned) = (0.0, 0.0, 0.0, 0.0);
        (self.speed, self.stroke) = (v(0.0, 0.0), Stroke::default());
        self.felt.clear();
        self.begin(Doing::Away);
    }

    /// It is back, at this point: in the hand that has it there, or else it
    /// hops down from there.
    pub fn appear(&mut self, world: &World, at: V2, held: bool) {
        let Some(s) = world.screens.get(world.screen_at(at)) else { return };
        self.vanish();
        self.unit = self.size * s.scale;
        (self.hand, self.pull, self.push) = (at, v(0.0, 0.0), v(0.0, 0.0));
        self.felt.push(Felt::Lifted);
        if held {
            let hold = v(0.0, -88.0);
            self.at = at - hold * self.unit;
            self.soft = moves::held(self.clock, 0.0);
            self.begin(Doing::Held { grab: hold, hold, spin: 0.0 });
        } else {
            self.at = at;
            self.soft = moves::leap(1.0, 0.0);
            self.speed = v(0.0, -260.0 * self.unit);
            self.begin(Doing::Fly { jump: None, spin: 0.0, hard: None });
        }
    }

    /// Its head goes to where there is room for it.
    fn lie_down(&mut self, world: &World) {
        if self.soft.ground > 1.0 {
            return;
        }
        let long = 92.0 * self.unit;
        if let Some(l) = self.on.and_then(|on| piece(world, on.place, self.at.x, self.unit)) {
            let room = |side: f32| if side > 0.0 { self.at.x - l.left } else { l.right - self.at.x };
            if room(self.side) < long && room(-self.side) > room(self.side) {
                self.side = -self.side;
            }
        }
    }

    /// What it leaned in its sleep is how it is turned from now on, and so is
    /// how far it had turned over in the air.
    fn lie_free(&mut self) {
        if self.soft.ground > 1.0 || self.turned != 0.0 || self.lift > 3.0 {
            self.at = self.drawn_at();
            self.angle = upright(self.soft.lean + self.turned);
            (self.soft.lean, self.soft.ground, self.lift, self.aside, self.turned, self.air) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        }
    }

    /// Where its feet are drawn: beside the place it is at, or above it.
    fn drawn_at(&self) -> V2 {
        self.at + (v(self.aside, -self.lift) + MIDDLE - MIDDLE.turned(self.turned)) * self.unit
    }

    fn lift_up(&mut self, from: V2, world: Option<&World>) {
        self.pressed = None;
        if let (true, Some(world)) = (self.flies(), world) {
            self.pop(world);
        }
        self.lie_free();
        let grab = (from - self.at).turned(-self.angle) * (1.0 / self.unit);
        // It hangs by its scruff; or by a foot, if that is what one takes.
        let hold = if grab.y > -15.0 { v(grab.x * 0.8, -5.0) } else { v(grab.x * 0.25, -88.0) };
        self.acts.clear();
        self.goal = None;
        self.wished = false;
        (self.on, self.within) = (None, None);
        self.felt.push(Felt::Lifted);
        self.begin(Doing::Held { grab, hold, spin: 0.0 });
    }

    /// The pointer goes over it, or has left it.
    pub fn touch(&mut self, at: Option<V2>) {
        if let (Some(a), Some(b)) = (self.stroke.at, at) {
            self.stroke.far += (b - a).len() / self.unit;
            self.restless |= self.stroke.far > 6.0;
        }
        self.stroke.at = at;
    }

    fn sits(&self) -> bool {
        // What it does with its hands and its face it can do sitting.
        self.soft.up < -4.0
    }

    pub fn middle(&self) -> V2 {
        self.at + MIDDLE.turned(self.angle) * self.unit
    }

    /// The lowest place of it, whichever way up it is.
    fn lowest(&self) -> f32 {
        self.middle().y + (48.0 * self.angle.cos().abs()).max(30.0) * self.unit
    }

    fn footing(&self, world: &World, place: Place, x: f32) -> Option<Footing> {
        let (left, right) = match place {
            Place::Floor(i) => world.screens.get(i).map(|s| (s.all.left, s.all.right))?,
            Place::Pane(id) => world.pane(id).map(|p| (p.at.left, p.at.right))?,
        };
        let at_right = x - left > right - x;
        Some(Footing { place, off: if at_right { right - x } else { x - left }, right: at_right })
    }

    /// Where that is now; None if nobody could stand there anymore.
    fn spot(&self, world: &World, on: Footing) -> Option<V2> {
        let along = |left: f32, right: f32| if on.right { right - on.off } else { left + on.off };
        match on.place {
            Place::Floor(i) => world.screens.get(i).map(|s| v(along(s.all.left, s.all.right).clamp(s.all.left, s.all.right), s.floor)),
            Place::Pane(id) => {
                let p = world.pane(id)?.at;
                let x = along(p.left, p.right);
                world.edge(id, x, |_: &Screen| ROOM * 0.8 * self.unit)?;
                Some(v(x, p.top))
            }
        }
    }

    /// Where its feet belong now, if what it is on, or the hand that has it,
    /// has moved since the last step.
    pub fn carried_to(&self, world: &World) -> V2 {
        let at = match (self.on, self.doing) {
            (Some(on), _) => self.spot(world, on),
            (_, Doing::Held { grab, .. }) => Some(self.hand - grab.turned(self.angle) * self.unit),
            (_, Doing::Dangle { hold, grab, .. }) => self.grip(world, hold).map(|p| p - grab.turned(self.angle) * self.unit),
            (_, Doing::Up { hold }) => self.grip(world, hold).map(|p| v(p.x, p.y + moves::up(self.since).0 * self.unit)),
            (_, Doing::Climb { pane, side, down, .. }) => world.pane(pane).map(|p| v(if side < 0.0 { p.at.left } else { p.at.right } + side * ASIDE * self.unit, p.at.top + down)),
            _ => None,
        };
        at.unwrap_or(self.at)
    }

    /// The screens have changed: other sizes, other numbers.
    pub fn resettle(&mut self, world: &World) {
        self.restless = true;
        let unit = self.unit;
        if let (Some(Footing { place: Place::Floor(_), .. }), Some(_)) = (self.on, world.screens.first()) {
            let i = world.screen_at(self.at - v(0.0, 4.0));
            let s = &world.screens[i];
            let x = self.at.x.clamp(s.all.left + HALF * unit, s.all.right - HALF * unit);
            self.on = self.footing(world, Place::Floor(i), x);
            self.at = v(x, s.floor);
            if self.goal.is_some() || matches!(self.doing, Doing::Walk { .. } | Doing::Crouch { .. }) {
                self.fail();
            }
        }
    }

    /// On another screen it has another size, and it grows. Nothing of that
    /// happens on the way to a place that it has measured already.
    fn grow(&mut self, dt: f32, world: &World) {
        let to = self.size * world.screens[world.screen_at(if self.is_held() { self.hand } else { self.middle() })].scale;
        if (to - self.unit).abs() < to * 0.002 {
            return;
        }
        if self.on.is_some() && !matches!(self.doing, Doing::Crouch { .. }) || matches!(self.doing, Doing::Held { .. } | Doing::Away) {
            let was = self.unit;
            self.unit = if self.is_away() || (to - was).abs() < to * 0.004 { to } else { mix(was, to, 1.0 - (-dt * 9.0).exp()) };
            self.restless = true;
        }
    }

    /// `dt` seconds later.
    pub fn step(&mut self, dt: f32, world: &World, pointer: V2) {
        let dt = dt.clamp(0.0005, 0.25);
        self.clock += dt;
        if world.screens.is_empty() {
            return;
        }
        self.grow(dt, world);
        if let Some((from, since)) = self.pressed {
            if self.clock - since > 0.22 {
                self.lift_up(from, Some(world));
            }
        }
        if let Doing::Dangle { hold, .. } | Doing::Up { hold } = self.doing {
            // The edge has it as a hand would.
            match self.grip(world, hold) {
                Some(p) => {
                    self.carried = (p - self.hand) * (1.0 / (dt.max(0.008) * self.unit));
                    self.shake(dt);
                    self.hand = p;
                }
                None => return self.lose(Felt::Fell),
            }
        }
        self.ground(dt, world);
        if self.on.is_some() && self.doing != Doing::Dazed || self.is_held() {
            self.failed = None;
        }
        if self.is_held() || matches!(self.doing, Doing::Dangle { .. }) {
            // How fast the hand is, and how that changes, smoothed.
            let raw = (self.hand - self.seen_hand()) * (1.0 / (dt * self.unit));
            let was = self.pull;
            self.pull = self.pull.to(raw, 1.0 - (-dt * 26.0).exp());
            self.push = ((self.pull - was) * (1.0 / dt)).clamp(9000.0);
        }
        let steps = (dt / 0.009).ceil().max(1.0);
        for _ in 0..steps as usize {
            self.tick(dt / steps, world);
        }
        self.hold(dt, pointer);
    }

    /// Where the hand was at the last step: where it holds the body now.
    fn seen_hand(&self) -> V2 {
        match self.doing {
            Doing::Held { grab, .. } | Doing::Dangle { grab, .. } => self.at + grab.turned(self.angle) * self.unit,
            _ => self.hand,
        }
    }

    /// The place on the upper edge of a window that it holds on to. It needs no
    /// room above that, as it would for standing there.
    fn grip(&self, world: &World, on: Footing) -> Option<V2> {
        let Place::Pane(id) = on.place else { return None };
        let p = world.pane(id)?.at;
        Some(v(if on.right { p.right - on.off } else { p.left + on.off }, p.top))
    }

    /// How much it is shaken lately: every change of the speed counts, going
    /// evenly doesn't.
    fn shake(&mut self, dt: f32) {
        let was = self.ride;
        self.ride = self.ride.to(self.carried.clamp(2600.0), 1.0 - (-dt * 18.0).exp());
        self.shaken = (self.shaken * (-dt * 0.95).exp() + (self.ride - was).len()).min(8200.0);
    }

    /// How much it is afraid to fall, from 0 to 1.
    fn fear(&self) -> f32 {
        if self.shaken < FEAR.0 { 0.0 } else { smooth(FEAR.0, FEAR.1, self.shaken) }
    }

    /// Goes along with what it stands on, or finds that it is gone.
    fn ground(&mut self, dt: f32, world: &World) {
        let was = self.carried;
        self.carried = v(0.0, 0.0);
        if let Some(on) = self.on {
            match self.spot(world, on) {
                Some(p) => {
                    if (p - self.at).len() > 0.01 {
                        self.carried = (p - self.at) * (1.0 / (dt.max(0.008) * self.unit));
                        self.restless = true;
                    }
                    self.at = p;
                }
                None => return self.lose(Felt::Fell),
            }
            self.shake(dt);
            if let (Place::Pane(_), false) = (on.place, self.must_go_on()) {
                if self.shaken > SLIPS {
                    return self.slip(world, on);
                }
                // It wakes up from that, and stops what it was at.
                if self.fear() > 0.6 && matches!(self.doing, Doing::Sleep | Doing::Show(_) | Doing::Dance { .. } | Doing::Walk { .. } | Doing::Stand { .. } | Doing::Crouch { .. }) {
                    self.drop_all();
                    self.felt.push(Felt::Shaken);
                    self.begin(Doing::Sit { secs: f32::INFINITY });
                }
            }
        } else if !matches!(self.doing, Doing::Dangle { .. } | Doing::Up { .. }) {
            (self.ride, self.shaken) = (v(0.0, 0.0), 0.0);
        }
        // It is slower than the window it sits on.
        let push = (self.carried - was).clamp(1600.0);
        self.sway.speed = (self.sway.speed - push.x * 0.0030).clamp(-5.0, 5.0);
        // Hanging, it is stretched by that, but it stays what it is.
        let soft = if matches!(self.doing, Doing::Dangle { .. } | Doing::Up { .. }) { 0.0004 } else { 0.0022 };
        self.squash.speed = (self.squash.speed - push.y * soft).clamp(-6.0, 6.0);
    }

    /// The window it holds on to was moved out of the screen, with the place
    /// where it has it: it lets go while one can still see it.
    fn swept(&mut self, world: &World, x: f32) -> bool {
        let s = &world.screens[world.screen_at(v(x, self.at.y - 50.0 * self.unit))].all;
        let u = self.unit;
        if (s.left - 12.0 * u..=s.right + 12.0 * u).contains(&x) {
            return false;
        }
        self.at.x = self.at.x.clamp(s.left + HALF * u, s.right - HALF * u);
        self.lose(Felt::Fell);
        true
    }

    /// It wants nothing anymore.
    fn drop_all(&mut self) {
        self.acts.clear();
        self.goal = None;
        self.wished = false;
    }

    /// There is nothing below it anymore.
    fn lose(&mut self, how: Felt) {
        self.lie_free();
        self.on = None;
        self.drop_all();
        self.felt.push(how);
        self.begin(Doing::Float);
    }

    /// The window was shaken off below it. It has caught the edge, though.
    fn slip(&mut self, world: &World, on: Footing) {
        let Place::Pane(id) = on.place else { return };
        self.lie_free();
        self.drop_all();
        self.felt.push(Felt::Shaken);
        // Both hands need a place, if the window is that wide.
        let (u, wide) = (self.unit, world.pane(id).map_or(0.0, |p| p.at.wide()));
        let hold = Footing { off: on.off.max(((APART + 8.0) * u).min(wide * 0.5)), ..on };
        self.on = None;
        self.hand = self.grip(world, hold).unwrap_or(self.at);
        (self.pull, self.push) = (self.ride, v(0.0, 0.0));
        let grab = (self.hand - self.at).turned(-self.angle) * (1.0 / u);
        self.begin(Doing::Dangle { hold, grab, spin: 0.0, calm: 0.0 });
    }

    fn tick(&mut self, dt: f32, world: &World) {
        self.since += dt;
        let (u, t) = (self.unit, self.since);
        match self.doing {
            Doing::Stand { secs } | Doing::Sit { secs } => {
                if t >= secs {
                    self.next(world);
                }
            }
            Doing::Show(show) => {
                let far = if let Show::Slip(_) = show { self.slide } else { 1.0 } * (stunts::way(show, t) - stunts::way(show, t - dt));
                self.go_along(world, far);
                self.goes.x = self.side * far / dt;
                self.squash.speed += stunts::hits(show).iter().filter(|(at, _)| t - dt < *at && *at <= t).map(|(_, hard)| hard).sum::<f32>();
                // It has something else to do, or may not do that anymore.
                let enough = t >= stunts::bound(show) && (self.hurry || self.clumsy <= 0.0 && matches!(show, Show::Slip(_)));
                if t >= moves::long(show) || enough {
                    if self.flies() {
                        // It has what it wanted, and nothing carries it anymore.
                        self.pop(world);
                        self.begin(Doing::Float);
                    } else {
                        self.next(world);
                    }
                }
            }
            Doing::Soar { from, to } => {
                let past = t - paper::BLOWN;
                if past > 0.0 {
                    self.on = None;
                    let gap = (self.at.y - to.y).max(0.0);
                    let top = ((from.y - to.y) / 6.5).clamp(120.0 * u, 260.0 * u);
                    // Softly up, and softly to where it wants to be.
                    let near = smooth(0.0, 90.0 * u, gap);
                    let fast = top * smooth(0.0, 1.1, past).max(0.03) * mix(0.10, 1.0, near);
                    let sway = 6.0 * u * (past * 1.6).sin() * smooth(0.0, 1.2, past) * near;
                    // The wind takes it there, if that isn't above it.
                    let aside = mix(to.x, from.x, smooth(0.0, (from.y - to.y).max(1.0), gap));
                    self.at = v(aside + sway, (self.at.y - fast * dt).max(to.y));
                    self.speed = v(0.0, -fast);
                    if gap <= 0.3 {
                        (self.at.x, self.speed) = (to.x, v(0.0, 0.0));
                        self.next(world);
                    }
                }
            }
            Doing::Dance { tempo } => self.beat += dt * tempo.clamp(50.0, 190.0) / 60.0,
            Doing::Sleep | Doing::Away => {}
            Doing::Rise => {
                if t >= moves::RISES {
                    self.next(world);
                }
            }
            Doing::Walk { to, fast } => {
                let gap = to - self.at.x;
                self.side = gap.signum();
                // Very old, it doesn't run any more.
                let fast = fast && self.old <= 0.7;
                // It begins and ends slowly.
                // What is far away makes it run.
                let top = if fast { 84.0 + ((gap.abs() / u - 250.0) * 0.12).clamp(0.0, 150.0) } else { 33.0 } * u;
                let speed = top * (1.0 - 0.45 * self.old) * smooth(0.05, 0.40, t).max(0.05) * mix(0.35, 1.0, smooth(0.0, 12.0 * u, gap.abs())) * (1.0 - self.fear());
                if let Some((_, falls)) = self.trips.filter(|(left, _)| self.clumsy > 0.0 && gap.abs() < left * u) {
                    // Then it goes on.
                    (self.trips, self.slid) = (None, self.clock);
                    self.slide = (speed / u * 0.55).clamp(22.0, 72.0);
                    self.acts.push_front(Act::Walk { to, fast });
                    return self.begin(Doing::Show(Show::Slip(falls)));
                }
                let step = (speed * dt).min(gap.abs());
                self.at.x += self.side * step;
                self.stride += step / u;
                let place = self.on.map(|o| o.place);
                self.on = place.and_then(|p| self.footing(world, p, self.at.x));
                if (to - self.at.x).abs() < 0.05 {
                    self.next(world);
                }
            }
            Doing::Crouch { jump } => {
                let to = match jump { Jump::To { to, .. } | Jump::Side { to, .. } => to };
                if (to.x - self.at.x).abs() > 4.0 * u {
                    self.side = (to.x - self.at.x).signum();
                }
                if t >= 0.26 {
                    self.on = None;
                    self.speed = arc(self.at, to, 15.0 + (to.x - self.at.x).abs() / u * 0.12, u);
                    let jump = match jump {
                        // It has it when it is at its highest.
                        Jump::Side { pane, side, to, .. } => {
                            let high = ((self.at.y - to.y) / u).max(1.0);
                            let by = (2.0 * high / GRAVITY).sqrt();
                            self.speed = v((to.x - self.at.x) / by, -by * GRAVITY * u);
                            Jump::Side { pane, side, to, by }
                        }
                        other => other,
                    };
                    self.squash.speed -= 4.0;
                    self.begin(Doing::Fly { jump: Some(jump), spin: 0.0, hard: None });
                }
            }
            Doing::Fly { .. } => self.fly(dt, world),
            Doing::Land => {
                if t >= 0.20 {
                    self.next(world);
                }
            }
            Doing::Climb { pane, side, mut down, way } => {
                let Some(p) = world.pane(pane).map(|p| p.at) else { return self.lose(Felt::Fell) };
                // Hand over hand: it goes up when it pulls. A long way it goes
                // faster.
                let step = 47.0 * dt * moves::pull(way) * smooth(0.0, 0.4, t) * (1.0 + smooth(250.0, 900.0, down / u) * 0.9) * (1.0 - 0.35 * self.old);
                let mut step = step;
                if let Some(s) = self.skid.as_mut().filter(|s| s.since.is_some() || down / u <= s.at) {
                    let was = s.since.unwrap_or(0.0);
                    s.since = Some(was + dt);
                    // Down, and its hands stay as they are.
                    let slid = s.far * (habits::slides(was + dt) - habits::slides(was));
                    if was + dt >= habits::SKID {
                        self.skid = None;
                    }
                    (down, step) = (down + slid * u, 0.0);
                }
                let down = down - step * u;
                let edge = if side < 0.0 { p.left } else { p.right };
                self.at = v(edge + side * ASIDE * u, p.top + down);
                if self.swept(world, edge) {
                    return;
                }
                self.doing = Doing::Climb { pane, side, down, way: way + step };
                if world.covered(pane, v(edge - side * 3.0, (self.at.y - 50.0 * u).max(p.top + 1.0))) {
                    return self.lose(Felt::Fell);
                }
                if down <= moves::TOP * u {
                    self.begin(Doing::Over { pane, side });
                }
            }
            Doing::Over { pane, side } => {
                let Some(p) = world.pane(pane).map(|p| p.at) else { return self.lose(Felt::Fell) };
                let edge = if side < 0.0 { p.left } else { p.right };
                let (from, _) = moves::over(t, -side);
                // It may have been a little lower when it got there.
                self.at = v(edge - side * from.x * u, p.top + from.y * u);
                if self.swept(world, edge) {
                    return;
                }
                if t >= moves::OVER {
                    self.at.x = edge - side * HALF * u;
                    self.on = self.footing(world, Place::Pane(pane), self.at.x);
                    self.squash.speed += 2.5;
                    self.begin(Doing::Land);
                }
            }
            Doing::Dangle { hold, grab, spin, calm } => {
                let Some(p) = self.grip(world, hold) else { return self.lose(Felt::Fell) };
                let grab = grab.to(GRIP, 1.0 - (-dt * 10.0).exp());
                // As from a hand, but it keeps itself from turning over.
                let arm = MIDDLE - grab;
                let long = 46.0;
                let hangs = self.angle + (-arm.x).atan2(arm.y.max(12.0));
                let turn = -(GRAVITY * 0.8 - self.push.y * 0.5) / long * hangs.sin() + self.push.x * 0.55 / long * hangs.cos() - 3.0 * spin;
                let spin = (spin + turn * dt).clamp(-9.0, 9.0);
                self.angle = (upright(self.angle) + spin * dt).clamp(-1.15, 1.15);
                self.at = p - grab.turned(self.angle) * u;
                if self.swept(world, p.x) {
                    return;
                }
                let calm = if self.shaken < FEAR.0 { calm + dt } else { 0.0 };
                self.doing = Doing::Dangle { hold, grab, spin, calm };
                if calm > 0.8 && self.angle.abs() < 0.16 && spin.abs() < 1.2 {
                    if self.spot(world, hold).is_some() {
                        self.sway.at += self.angle;
                        self.angle = 0.0;
                        self.begin(Doing::Up { hold });
                    } else if calm > 9.0 {
                        // There is no room up there, and its arms are tired.
                        self.lose(Felt::Fell);
                    }
                }
            }
            Doing::Up { hold } => {
                let Some(p) = self.grip(world, hold) else { return self.lose(Felt::Fell) };
                self.at = v(p.x, p.y + moves::up(t).0 * u);
                if self.shaken > SLIPS && t < 1.3 {
                    let grab = (p - self.at) * (1.0 / u);
                    return self.begin(Doing::Dangle { hold, grab, spin: 0.0, calm: 0.0 });
                }
                if t >= moves::UP {
                    (self.on, self.at) = (Some(hold), p);
                    // For a while it only sits there.
                    self.acts.push_front(Act::Sit(7.0));
                    self.next(world);
                }
            }
            Doing::Chute { .. } => self.glide(dt, world),
            Doing::Covered => {
                if t >= chutes::lasts(self.with) {
                    self.next(world);
                }
            }
            Doing::Float => {
                if t >= 0.62 {
                    self.speed = v(0.0, 0.0);
                    let spin = self.dice.between(-1.5, 1.5);
                    self.begin(Doing::Fly { jump: None, spin, hard: None });
                }
            }
            Doing::Dazed => {
                if t >= 2.3 {
                    // Shakes it off, and then goes on with what is next.
                    self.acts.push_front(Act::Show(Show::Shake));
                    self.next(world);
                }
            }
            Doing::Held { grab, hold, spin } => {
                let grab = grab.to(hold, 1.0 - (-dt * 9.0).exp());
                // A weight on a string: its middle hangs below the hand.
                let arm = MIDDLE - grab;
                let long = arm.len().max(24.0) * 1.1;
                let hangs = self.angle + (-arm.x).atan2(arm.y);
                let turn = -(GRAVITY * 0.85 - self.push.y) / long * hangs.sin() + self.push.x / long * hangs.cos() - 2.6 * spin;
                let spin = (spin + turn * dt).clamp(-16.0, 16.0);
                self.angle = upright(self.angle + spin * dt);
                self.at = self.hand - grab.turned(self.angle) * u;
                self.doing = Doing::Held { grab, hold, spin };
            }
            Doing::Slip => {
                self.speed.y -= 260.0 * u * dt;
                self.at.y += self.speed.y * dt;
                if self.within.is_none_or(|w| self.at.y < w.top - 8.0 * u) {
                    self.begin(Doing::Away);
                    self.within = None;
                    self.next(world);
                }
            }
            Doing::Sink => {
                self.speed.y += GRAVITY * u * dt;
                self.at.y += self.speed.y * dt;
                if self.within.is_none_or(|w| self.at.y > w.bottom + DEEP * u) {
                    self.begin(Doing::Away);
                    self.within = None;
                    self.next(world);
                }
            }
            Doing::Peek { screen, side, kind, along } => {
                let Some(s) = world.screens.get(screen) else { return self.begin(Doing::Away) };
                let seen = kind.at(t, side);
                self.angle = seen.angle;
                self.at = kind.from(&s.all, side, along) + seen.at * u;
                if t >= kind.long() {
                    self.angle = 0.0;
                    self.within = None;
                    self.begin(Doing::Away);
                    self.next(world);
                }
            }
        }
    }

    /// Keeps its middle within the outer walls of the screens: how far it was
    /// pushed back, and from which side.
    fn walled(&self, world: &World, middle: V2) -> Option<(f32, f32)> {
        let screen = world.screen_at(middle);
        let walls = &world.screens[screen].all;
        [-1.0f32, 1.0].into_iter().find_map(|side| {
            let wall = if side < 0.0 { walls.left } else { walls.right };
            let past = (middle.x + side * HALF * self.unit - wall) * side;
            (past > 0.0 && world.beside(screen, side, middle.y).is_none()).then_some((past, side))
        })
    }

    /// How far it is to the next ledge below it, in units.
    fn deep(&self, world: &World) -> f32 {
        let (u, low, x) = (self.unit, self.lowest(), self.middle().x);
        // Below everything, or beside it, there is nothing to float to.
        world.ledges(|_| ROOM * u).iter().filter(|l| l.has(x) && l.y >= low).map(|l| (l.y - low) / u).min_by(f32::total_cmp).unwrap_or(0.0)
    }

    /// Where one can fall far enough from that height for something to carry
    /// one: as near as there is such a place on its screen.
    fn free(&self, world: &World, top: f32) -> Option<f32> {
        let (u, s) = (self.unit, &world.screens[world.screen_at(self.at - v(0.0, 4.0))].all);
        let ledges = world.ledges(|_| ROOM * u);
        let deep = |x: &f32| ledges.iter().filter(|l| l.has(*x) && l.y >= top).map(|l| l.y - top).min_by(f32::total_cmp).is_some_and(|deep| deep > (HIGH + 60.0) * u);
        let far = |x: &f32| (x - self.at.x).abs();
        let all = (0..=40).map(|n| mix(s.left + HALF * u, s.right - HALF * u, n as f32 / 40.0));
        all.chain([self.at.x]).filter(deep).min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Down on its shorts, once they are open: the air has them, and it swings
    /// below them.
    fn glide(&mut self, dt: f32, world: &World) {
        let Doing::Chute { mut spin } = self.doing else { return };
        let (u, t) = (self.unit, self.since);
        if self.closed(dt, world) {
            return self.drop_down(dt, world);
        }
        let way = chutes::way(self.with, self.clock);
        let before = self.lowest();
        let open = smooth(moves::OPENS, moves::OPENS + 0.10, t);
        if t >= moves::OPENS && self.cloth.at == 0.0 {
            // With a jerk.
            (self.cloth.at, self.cloth.speed) = (0.02, 9.0);
            self.squash.speed -= 5.5;
        }
        if self.cloth.at > 0.0 {
            self.cloth.step(dt, 1.0, 1.9, 0.34);
        }
        let most = mix(470.0, way.fast, open) * u;
        self.speed.y += (most - self.speed.y) * (1.0 - (-dt * if self.speed.y > most { 11.0 } else { 3.5 }).exp());
        self.speed.x -= self.speed.x * mix(0.5, 1.6, open) * dt;
        // Upright first, and from then on back and forth.
        let turn = if open < 0.5 { -upright(self.angle) * 70.0 - 11.0 * spin } else { -way.pull * upright(self.angle - way.rest).sin() - way.calm * spin + way.push };
        spin += turn * dt;
        let hangs = self.at + way.at.turned(self.angle) * u + self.speed * dt + v(self.angle.sin() * 34.0 + way.aside * open, 0.0) * (u * dt);
        self.angle = upright(self.angle) + spin * dt;
        self.at = hangs - way.at.turned(self.angle) * u;
        if let Some((past, side)) = self.walled(world, self.middle()) {
            self.at.x -= side * past;
            if self.speed.x * side > 0.0 {
                self.speed.x *= -0.4;
            }
        }
        self.doing = Doing::Chute { spin };
        let (after, x) = (self.lowest(), self.middle().x);
        let ledge = world.ledges(|_| ROOM * u).into_iter().filter(|l| before <= l.y + 1.0 && after >= l.y && l.has(x)).min_by(|a, b| a.y.total_cmp(&b.y));
        if let Some(l) = ledge {
            self.at.x = x;
            self.sway.at += self.angle;
            self.angle = 0.0;
            self.at.y = l.y;
            self.on = self.footing(world, l.place, x);
            self.squash.speed += 4.5;
            self.speed = v(0.0, 0.0);
            self.felt.push(Felt::Landed { hard: false });
            return self.begin(Doing::Covered);
        }
        self.back_in(world, before);
    }

    /// Whether what carries it down has closed by mistake. That happens where
    /// it was to, if it may.
    fn closed(&mut self, dt: f32, world: &World) -> bool {
        if self.failed.is_none() && self.closes > 0.0 && self.clumsy > 0.0 && self.cloth.at > 0.8 && self.since > moves::OPENS + 0.6 {
            let deep = self.deep(world);
            if deep < LOW {
                self.closes = 0.0;
            } else if deep < self.closes {
                self.failed = Some(self.clock);
                self.squash.speed += 3.0;
            }
        }
        if self.failed.is_some() {
            self.cloth = Spring { at: self.cloth.at * (-dt * 13.0).exp(), speed: 0.0 };
        }
        self.failed.is_some()
    }

    /// And then it falls, as anybody would.
    fn drop_down(&mut self, dt: f32, world: &World) {
        let Doing::Chute { mut spin } = self.doing else { return };
        let (u, before) = (self.unit, self.lowest());
        self.speed.y += (GRAVITY - 1100.0 * (self.speed.y / (1150.0 * u)).max(0.0).powi(2)) * u * dt;
        self.speed.x -= self.speed.x * 0.5 * dt;
        spin += (-upright(self.angle) * 30.0 - 6.0 * spin) * dt;
        let mut middle = self.middle() + self.speed * dt;
        if let Some((past, side)) = self.walled(world, middle) {
            middle.x -= side * past;
            self.speed.x *= -0.4;
        }
        self.angle = upright(self.angle) + spin * dt;
        self.at = middle - MIDDLE.turned(self.angle) * u;
        self.doing = Doing::Chute { spin };
        let after = self.lowest();
        let ledge = world.ledges(|_| ROOM * u).into_iter().filter(|l| before <= l.y + 1.0 && after >= l.y && l.has(middle.x)).min_by(|a, b| a.y.total_cmp(&b.y));
        if let Some(l) = ledge {
            // It hurts nobody, but one sees that it was no landing.
            self.speed.y = self.speed.y.max(800.0 * u);
            self.doing = Doing::Fly { jump: None, spin, hard: None };
            return self.land(world, l.place, l.y);
        }
        self.back_in(world, before);
    }

    /// However it got there: below everything there is no floor.
    fn back_in(&mut self, world: &World, low: f32) {
        let u = self.unit;
        let lowest = world.screens.iter().map(|s| s.all.bottom).fold(f32::MIN, f32::max);
        if low > lowest + 60.0 * u {
            let middle = self.middle();
            let s = &world.screens[world.screen_at(middle)];
            self.at = v(middle.x.clamp(s.all.left + HALF * u, s.all.right - HALF * u), s.floor - 1.0);
            self.angle = 0.0;
        }
    }

    fn fly(&mut self, dt: f32, world: &World) {
        let Doing::Fly { jump, mut spin, hard } = self.doing else { return };
        let u = self.unit;
        let before = self.lowest();
        self.speed.y += GRAVITY * u * dt;
        if jump.is_none() {
            // It is light and furry: the air holds it.
            self.speed.y -= GRAVITY * u * dt * (self.speed.y / (1150.0 * u)).max(0.0).powi(2);
            self.speed.x -= self.speed.x * 0.35 * dt;
            // As a cat it turns its feet down, unless it is about to land.
            if hard.is_none() {
                spin += (-upright(self.angle) * 8.0 - spin * 1.0) * dt;
            }
            self.angle += spin * dt;
        }
        let mut middle = self.middle() + self.speed * dt;
        if let Some((past, side)) = self.walled(world, middle) {
            middle.x -= side * past;
            if self.speed.x * side > 0.0 {
                self.squash.speed -= (self.speed.x.abs() / u * 0.006).min(6.0);
                self.speed.x *= -0.5;
                spin = -spin * 0.5 - side * 2.0;
            }
        }
        self.at = middle - MIDDLE.turned(self.angle) * u;
        self.doing = Doing::Fly { jump, spin, hard };
        // High above everything it has an idea; but first it has to be seen.
        if jump.is_none() && hard.is_none() && self.failed.is_none() && self.speed.y > 250.0 * u && world.screens.iter().any(|s| s.all.has(middle)) && self.deep(world) > HIGH {
            self.cloth = Spring::default();
            self.closes = if self.clumsy > 0.0 && self.dice.roll() < CLOSES * self.clumsy { self.deep(world) * self.dice.between(0.40, 0.72) } else { 0.0 };
            self.with = if self.chute == ChuteKind::None {
                // Not the same one twice.
                let others: Vec<ChuteKind> = ChuteKind::ALL.iter().copied().filter(|k| *k != self.with).collect();
                others[(self.dice.roll() * others.len() as f32) as usize % others.len()]
            } else {
                self.chute
            };
            return self.begin(Doing::Chute { spin });
        }

        if let Some(Jump::Side { pane, side, to, by }) = jump {
            if self.since >= by {
                let edge = world.pane(pane).map(|p| if side < 0.0 { p.at.left } else { p.at.right } + side * ASIDE * u);
                let near = edge.is_some_and(|x| (x - to.x).abs() < 30.0 * u);
                match world.pane(pane) {
                    Some(p) if near && p.at.bottom > self.at.y - 60.0 * u => {
                        let down = self.at.y - p.at.top;
                        self.skid = self.skids(down / u);
                        return self.begin(Doing::Climb { pane, side, down, way: 0.0 });
                    }
                    _ => self.doing = Doing::Fly { jump: None, spin: 0.0, hard: None },
                }
            }
            return;
        }
        if self.speed.y <= 0.0 {
            return;
        }
        let past = match jump { Some(Jump::To { from, .. }) => from, _ => None };
        let after = self.lowest();
        let ledge = world.ledges(|_| ROOM * u).into_iter().filter(|l| Some(l.place) != past && before <= l.y + 1.0 && after >= l.y && l.has(middle.x)).min_by(|a, b| a.y.total_cmp(&b.y));
        if let Some(l) = ledge {
            return self.land(world, l.place, l.y);
        }
        // What it leapt to isn't there anymore: from here on it just falls.
        if let Some(Jump::To { to, .. }) = jump {
            if self.at.y > to.y + 10.0 * u {
                self.doing = Doing::Fly { jump: None, spin: 0.0, hard: None };
            }
        }
        if jump.is_none() {
            self.back_in(world, before);
        }
    }

    fn land(&mut self, world: &World, place: Place, y: f32) {
        let Doing::Fly { jump, hard, .. } = self.doing else { return };
        let fast = self.speed.y / self.unit;
        let free = jump.is_none();
        if free && hard.is_none() && fast > 430.0 {
            // Once more up, and over until its feet are below.
            let up = (fast * 0.34).min(330.0);
            let turn = -upright(self.angle);
            self.at.y -= self.lowest() - y + 0.5;
            self.squash.speed += (fast * 0.010).min(8.0);
            self.speed = v(self.speed.x * 0.5, -up * self.unit);
            self.begin(Doing::Fly { jump, spin: turn / (2.0 * up / GRAVITY), hard: Some(fast > 780.0) });
            return;
        }
        self.sway.at += upright(self.angle);
        self.angle = 0.0;
        self.within = None;
        self.at.y = y;
        self.on = self.footing(world, place, self.at.x);
        self.squash.speed += (fast * 0.011).clamp(1.0, 9.0);
        self.speed = v(0.0, 0.0);
        let hard = hard.unwrap_or(false);
        if free {
            self.felt.push(Felt::Landed { hard });
        }
        self.begin(if hard { Doing::Dazed } else { Doing::Land });
    }

    /// How it holds itself in what it does.
    fn stance(&self) -> Stance {
        let (t, side) = (self.since, self.side);
        let edge = matches!(self.on, Some(Footing { place: Place::Pane(_), .. }));
        match self.doing {
            Doing::Stand { .. } | Doing::Land | Doing::Away => moves::stand(self.clock).into(),
            Doing::Sit { .. } => moves::sit(self.clock, edge).into(),
            Doing::Walk { fast, .. } => moves::walk_aged(self.stride, side, fast && self.old <= 0.7, self.old).into(),
            Doing::Crouch { jump } => {
                let far = match jump { Jump::To { to, .. } | Jump::Side { to, .. } => (to.x - self.at.x).abs() / self.unit };
                let side = if matches!(jump, Jump::Side { .. }) || far > 12.0 { side } else { 0.0 };
                moves::crouch(smooth(0.0, 0.18, t), side).into()
            }
            Doing::Fly { jump: Some(jump), .. } => {
                let side = if matches!(jump, Jump::Side { .. }) || self.speed.x.abs() > 25.0 * self.unit { side } else { 0.0 };
                moves::leap((-self.speed.y / (420.0 * self.unit)).clamp(-1.0, 1.0), side).into()
            }
            Doing::Fly { jump: None, .. } => moves::tumble(self.clock, (self.speed.y.abs() / (900.0 * self.unit)).min(1.0)).into(),
            Doing::Climb { side, way, .. } => {
                let climbs = moves::climb(way, -side);
                self.skid.and_then(|s| s.since).map_or(climbs, |t| habits::skid(climbs, t)).into()
            }
            Doing::Over { side, .. } => moves::over(t, -side).1.into(),
            Doing::Float => moves::floating(t).into(),
            Doing::Chute { .. } => self.failed.map_or(chutes::pose(self.with, t, self.clock, self.angle), |at| stunts::dropped(self.clock - at)).into(),
            Doing::Covered => chutes::after(self.with, t).into(),
            Doing::Dangle { .. } => moves::dangle(self.clock, self.fear(), self.lost()).into(),
            Doing::Up { .. } => moves::up(t).1.into(),
            Doing::Dazed => moves::dazed(t).into(),
            Doing::Held { .. } => moves::held(self.clock, smooth(0.5, 1.2, t)).into(),
            Doing::Dance { .. } => moves::dance(self.beat),
            Doing::Sleep => moves::sleep(t, self.clock, side, self.thick),
            Doing::Rise => moves::rise(t, self.clock, side, self.thick),
            Doing::Sink | Doing::Slip => moves::leap((-self.speed.y / (300.0 * self.unit)).clamp(-1.0, 1.0), 0.0).into(),
            Doing::Peek { side, kind, .. } => kind.at(t, side).pose.into(),
            Doing::Soar { .. } => paper::soar(t, side).into(),
            Doing::Show(Show::Rummage(_)) => paper::rummage(t, side, -self.mouth.y, self.on.is_none()),
            Doing::Show(show) if stunts::long(show) > 0.0 => stunts::show(show, t, side),
            Doing::Show(show) => {
                let mut s = moves::show(show, t);
                // What takes the whole body can't be done sitting.
                let whole = matches!(show, Show::Hop | Show::Flip | Show::Spin | Show::Shake | Show::Stretch | Show::Knock | Show::Bow | Show::Fold(_) | Show::Note(_) | Show::Trim | Show::Juggle | Show::Ache | Show::Snow | Show::Shiver | Show::Fire);
                if self.sits() && !whole {
                    let sit = moves::sit(self.clock, edge);
                    (s.pose.up, s.pose.feet) = (sit.up + s.pose.up, sit.feet);
                }
                s
            }
        }
    }

    /// The hand that has slipped off the edge just now, while that is shaken.
    fn lost(&self) -> Option<usize> {
        let Doing::Dangle { .. } = self.doing else { return None };
        let turns = self.clock / 0.72;
        (self.fear() > 0.55 && self.since > 0.5 && turns.fract() < 0.62 && turns as i64 % 3 != 2).then_some(turns as i64 as usize % 3)
    }

    /// Where its hands hold on to something, in pixels of the desktop, and how
    /// much they do.
    fn grips(&self, world: &World) -> [Option<(V2, f32)>; 2] {
        let (u, t) = (self.unit, self.since);
        let both = |at: V2, wide: f32, sure: f32| [-1.0, 1.0].map(|s| Some((v(at.x + s * wide * u, at.y + 1.5 * u), sure)));
        match self.doing {
            Doing::Climb { pane, side, way, .. } => {
                let Some(p) = world.pane(pane) else { return [None; 2] };
                let edge = if side < 0.0 { p.at.left } else { p.at.right };
                [false, true].map(|other| {
                    let (up, off) = moves::hold(way, other, 78.0, moves::REACH);
                    Some((v(edge - side * (3.5 - 9.0 * off) * u, self.at.y - up * u), smooth(0.0, 0.12, t)))
                })
            }
            Doing::Over { pane, side } => {
                let Some(p) = world.pane(pane) else { return [None; 2] };
                let edge = if side < 0.0 { p.at.left } else { p.at.right };
                // The one on the far side of it gets further in.
                let far = if side < 0.0 { 1 } else { 0 };
                [0, 1].map(|i| {
                    let (from, x) = if i == far { (0.0, 15.0) } else { (0.10, 5.0) };
                    Some((v(edge - side * x * u, p.at.top + 1.0 * u), smooth(from, from + 0.15, t) * smooth(1.63, 1.36, t)))
                })
            }
            Doing::Dangle { hold, .. } => {
                let Some(p) = self.grip(world, hold) else { return [None; 2] };
                let mut all = both(p, APART, smooth(0.0, 0.10, t));
                if let Some(i) = self.lost() {
                    all[i] = None;
                }
                all
            }
            // When it turns around, they change places.
            Doing::Up { hold } => self.grip(world, hold).map_or([None; 2], |p| both(p, mix(APART, 33.0, smooth(0.5, 1.0, t)) * self.soft.turn.cos(), smooth(1.52, 1.30, t))),
            Doing::Peek { screen, side, kind, along } => {
                let Some(s) = world.screens.get(screen) else { return [None; 2] };
                let from = kind.from(&s.all, side, along);
                kind.at(t, side).grips.map(|g| g.map(|(at, sure)| (from + at * u, sure)))
            }
            Doing::Show(Show::Rummage(_)) => {
                let side = self.mouth.x.signum();
                // The one that is nearer to you digs.
                let digs = if side > 0.0 { 1 } else { 0 };
                // Flying, the other one has the balloon.
                [0, 1].map(|i| (i == digs || self.on.is_some()).then(|| (self.at + (self.mouth + paper::dig(t, i != digs, side)) * u, paper::digs(t))))
            }
            Doing::Sit { .. } | Doing::Stand { .. } if self.fear() > 0.02 => {
                let Some(Footing { place: Place::Pane(id), .. }) = self.on else { return [None; 2] };
                let Some(p) = world.pane(id) else { return [None; 2] };
                both(self.at, 34.0, self.fear()).map(|g| g.map(|(at, sure)| (v(at.x.clamp(p.at.left, p.at.right), at.y), sure)))
            }
            _ => [None; 2],
        }
    }

    /// Goes softly from the pose it has to the one it should have.
    fn hold(&mut self, dt: f32, pointer: V2) {
        let stance = self.stance();
        let mut target = stance.pose;
        self.look(dt, &mut target, pointer);
        self.enjoy(dt, &mut target);
        self.face(&mut target);
        let fear = if self.on.is_some_and(|on| matches!(on.place, Place::Pane(_))) && matches!(self.doing, Doing::Sit { .. } | Doing::Stand { .. } | Doing::Walk { .. } | Doing::Land) { self.fear() } else { 0.0 };
        if fear > 0.0 {
            target = target.to(&moves::clutch(self.clock), fear);
        }
        if self.old > 0.0 && matches!(self.doing, Doing::Stand { .. } | Doing::Sit { .. } | Doing::Walk { .. } | Doing::Land) {
            target = habits::stoop(target, self.old);
        }
        // Then it walks with a cane.
        let leans = self.old > 0.7 && fear <= 0.0 && matches!(self.doing, Doing::Stand { .. } | Doing::Walk { .. });
        self.cane = if leans { (self.cane + dt / 0.4).min(1.0) } else { (self.cane - dt / 0.25).max(0.0) };
        if self.cane > 0.0 {
            let holds = super::pose::Arm { up: 0.30, forward: target.arms[1].forward * 0.4 + 0.30, bend: 0.10, more: 0.0 };
            target.arms[1] = target.arms[1].to(&holds, self.cane);
        }
        target.busy = match self.doing {
            Doing::Climb { .. } | Doing::Over { .. } | Doing::Dangle { .. } | Doing::Up { .. } | Doing::Chute { .. } | Doing::Covered | Doing::Soar { .. } | Doing::Peek { .. } => 1.0,
            Doing::Show(Show::Rummage(_) | Show::Fold(_) | Show::Note(_) | Show::Eat(_) | Show::Ball | Show::Clap | Show::Wash | Show::Think | Show::Bow | Show::Sulk | Show::Spin | Show::Hop | Show::Flip | Show::Trim | Show::Groom | Show::Dust | Show::Peekaboo | Show::Drum | Show::Bubbles | Show::Juggle | Show::Ache | Show::Snow | Show::Shiver | Show::Fire) => 1.0,
            _ => target.busy.max(fear),
        };

        // The short way around.
        self.soft.turn += ((target.turn - self.soft.turn) / TAU).round() * TAU;
        let (rate, calm) = match self.doing {
            Doing::Fly { .. } | Doing::Climb { .. } | Doing::Walk { .. } | Doing::Over { .. } | Doing::Crouch { .. } | Doing::Float | Doing::Chute { .. } | Doing::Sink | Doing::Slip | Doing::Dance { .. } => (20.0, false),
            Doing::Held { .. } => (14.0, false),
            Doing::Dangle { .. } | Doing::Up { .. } => (17.0, false),
            // Softly out of what it was at, and then nothing of it is lost.
            Doing::Show(_) if stance.any => (mix(12.0, 34.0, smooth(0.0, 0.30, self.since)), false),
            Doing::Show(_) | Doing::Dazed | Doing::Land | Doing::Covered | Doing::Rise | Doing::Soar { .. } => (15.0, false),
            Doing::Peek { .. } => (30.0, false),
            // It lies down in its own time.
            Doing::Sleep => (12.0, true),
            Doing::Stand { .. } | Doing::Sit { .. } => if fear > 0.0 { (16.0, false) } else { (8.0, true) },
            Doing::Away => (30.0, true),
        };
        let part = 1.0 - (-dt * rate).exp();
        self.soft = self.soft.to(&target, part);
        // Lying, its height and its lean belong together.
        let quick = if self.soft.ground > 0.5 { part } else { 1.0 - (-dt * 26.0).exp() };
        let was = self.lift;
        (self.lift, self.air) = if stance.any {
            // It lies or stands on whatever of it is lowest.
            (stance.lift + stunts::rests(&self.soft, stance.over, self.hat, self.thick) + MIDDLE.y - MIDDLE.turned(stance.over).y, stance.lift)
        } else {
            (mix(self.lift, stance.lift, quick), 0.0)
        };
        self.goes = if stance.any { v(self.goes.x, (was - self.lift) / dt) } else { v(0.0, 0.0) };
        self.aside = mix(self.aside, stance.aside, quick);
        self.turned = stance.over;

        // What follows after everything else: weight, fur and hair.
        let own = match self.doing {
            Doing::Held { .. } | Doing::Dangle { .. } => self.pull,
            Doing::Walk { fast, .. } => v(self.side * if fast { 84.0 } else { 33.0 }, 0.0),
            Doing::Climb { .. } => v(0.0, -20.0),
            Doing::Over { .. } | Doing::Up { .. } | Doing::Peek { .. } => v(0.0, 0.0),
            // As it feels that itself, upside down or not.
            Doing::Show(_) if stance.any => self.goes.turned(-stance.over),
            _ => self.speed * (1.0 / self.unit),
        };
        let moving = if self.on.is_some() && !stance.any && !matches!(self.doing, Doing::Walk { .. }) { self.carried } else { own };
        self.squash.step(dt, 0.0, 3.3, 0.26);
        self.sway.step(dt, 0.0, 1.7, 0.24);
        let to = (-moving.x * 0.0011).clamp(-0.5, 0.5);
        self.curl.step(dt, to, 2.7, 0.22);
        self.wind = self.wind.to((moving * -0.013).clamp(5.5), 1.0 - (-dt * 9.0).exp());

        let still = self.squash.still(0.0, 0.004) && self.sway.still(0.0, 0.004) && self.curl.still(to, 0.006) && self.wind.len() < 0.05 && (self.lift - stance.lift).abs() < if self.soft.ground > 0.5 { 0.5 } else { 0.05 };
        // Its breath alone is no reason to hurry.
        let but = |p: &Pose| Pose { nod: v(p.nod.x, p.nod.y * 0.1), ground: 0.0, ..*p };
        self.restless = !(calm && still && but(&self.soft).off(&but(&target)) < 0.03);
    }

    /// Its eyes and then its head go to where the pointer is, if that moves.
    fn look(&mut self, _dt: f32, target: &mut Pose, pointer: V2) {
        if (pointer - self.seen.0).len() > 3.0 {
            self.seen = (pointer, self.clock);
        }
        let strength = match self.doing {
            Doing::Stand { .. } | Doing::Sit { .. } | Doing::Land => 1.0,
            Doing::Walk { .. } => 0.35,
            _ => 0.0,
        };
        if !self.watches || strength == 0.0 {
            return;
        }
        // After a while it looks at you again.
        let still = self.clock - self.seen.1;
        if still < 7.0 {
            let head = self.at + v(0.0, -74.0 * self.unit);
            let (eyes, turn) = moves::toward((pointer - head) * (1.0 / self.unit));
            target.face.gaze += eyes * strength;
            target.head += turn * (strength * 0.85);
        }
    }

    /// The pointer strokes it.
    fn enjoy(&mut self, dt: f32, target: &mut Pose) {
        let s = &mut self.stroke;
        let can = matches!(self.doing, Doing::Stand { .. } | Doing::Sit { .. } | Doing::Sleep | Doing::Show(_) | Doing::Dance { .. });
        // Half of what it felt is gone after a third of a second.
        let felt = can && s.at.is_some() && s.far > 9.0;
        s.far *= (-dt * 2.1).exp();
        s.good = mix(s.good, if felt { 1.0 } else { 0.0 }, 1.0 - (-dt * if felt { 5.0 } else { 2.2 }).exp());
        if felt {
            s.secs += dt;
            if s.secs - s.told > 0.5 {
                s.told = s.secs;
                self.felt.push(Felt::Stroked { secs: s.secs });
            }
        } else if s.good < 0.05 {
            (s.secs, s.told) = (0.0, 0.0);
        }
        if s.good > 0.01 && can {
            let aside = s.at.map_or(0.0, |p| ((p.x - self.at.x) / (self.unit * 40.0)).clamp(-1.0, 1.0));
            let good = s.good;
            let mut joy = *target;
            joy.face = moves::content();
            joy.tilt += 0.16 * aside;
            joy.head += v(0.12 * aside, 0.10);
            joy.nod += v(2.0 * aside, 1.2 + 0.7 * (self.clock * 9.0).sin());
            joy.fluff += 0.05;
            *target = target.to(&joy, good);
        }
    }

    /// Blinks, and shows how it feels.
    fn face(&mut self, target: &mut Pose) {
        let calm = matches!(self.doing, Doing::Stand { .. } | Doing::Sit { .. } | Doing::Walk { .. } | Doing::Land);
        if calm {
            let (joy, sleepy) = (self.feel.joy.clamp(-1.0, 1.0), self.feel.sleepy.clamp(0.0, 1.0));
            target.face.mouth.smile *= mix(0.55, 1.0, (joy + 1.0) / 2.0) - 0.7 * (-joy).max(0.0);
            target.face.brows.y += 0.5 * (-joy).max(0.0);
            for open in &mut target.face.open {
                *open *= 1.0 - 0.42 * sleepy;
            }
        }
        let at = self.clock - self.blink;
        if at > BLINK {
            // Now and then twice.
            self.blink = self.clock + if self.dice.roll() < 0.14 { 0.12 } else { self.dice.between(2.4, 6.8) };
        } else if at > 0.0 {
            self.restless = true;
        }
    }

    /// How far its lids are open while it blinks.
    fn lids(&self) -> f32 {
        let k = (self.clock - self.blink) / BLINK;
        if (0.0..1.0).contains(&k) { (k * 2.0 - 1.0).abs().powf(1.6) } else { 1.0 }
    }

    pub fn pace(&self) -> Pace {
        let blink = (self.blink - self.clock).max(0.0);
        match self.doing {
            Doing::Away => Pace::Never,
            Doing::Stand { .. } | Doing::Sit { .. } => {
                if self.stroke.good > 0.02 || self.pressed.is_some() {
                    Pace::Fast
                } else if self.restless || blink == 0.0 {
                    if self.since < 0.8 || self.carried != v(0.0, 0.0) || !self.sway.still(0.0, 0.02) || !self.squash.still(0.0, 0.02) { Pace::Fast } else { Pace::Gentle }
                } else {
                    Pace::Slow(blink.clamp(0.01, 0.20))
                }
            }
            Doing::Sleep if !self.restless => Pace::Slow(0.25),
            Doing::Sleep => if self.since < 2.0 { Pace::Fast } else { Pace::Gentle },
            _ => Pace::Fast,
        }
    }

    pub fn sight(&self, world: &World) -> Option<Sight> {
        if self.is_away() {
            return None;
        }
        let mut pose = self.soft;
        let lids = self.lids();
        pose.face.open = pose.face.open.map(|o| o * lids);
        let squash = self.squash.at.clamp(-0.30, 0.34);
        pose.size = v(pose.size.x * (1.0 + squash * 0.55), pose.size.y * (1.0 - squash));
        pose.curl += self.curl.at;
        pose.ears = [pose.ears[0] + self.curl.at * 0.8, pose.ears[1] + self.curl.at * 0.8];
        pose.tail += self.curl.at;
        pose.wind += self.wind;
        // Over about its middle, and swaying about its feet.
        let over = self.angle + self.turned;
        pose.lean += over + if pose.ground > 1.0 { 0.0 } else { self.sway.at.clamp(-0.45, 0.45) };
        let u = self.unit;
        let feet = self.drawn_at();
        // How far the ground is below its feet, or above them.
        let high = (self.at.y - feet.y) / u;
        if self.turned != 0.0 {
            pose.ground = high - self.air;
        }
        for (i, grip) in self.grips(world).into_iter().enumerate() {
            if let Some((at, sure)) = grip.filter(|g| g.1 > 0.01) {
                let to = ((at - feet) * (1.0 / u)).turned(-pose.lean);
                let held = reaching(i, &pose, v(to.x / pose.size.x, to.y / pose.size.y), pose.arms[i]);
                pose.arms[i] = pose.arms[i].to(&held, sure);
            }
        }
        let above = match self.doing {
            Doing::Held { .. } | Doing::Climb { .. } | Doing::Over { .. } | Doing::Dangle { .. } | Doing::Up { .. } | Doing::Sink | Doing::Slip | Doing::Peek { .. } => None,
            _ if self.on.is_some() => Some(high),
            _ => {
                let low = self.lowest();
                world.ledges(|_| ROOM * u).iter().filter(|l| l.has(self.at.x) && l.y >= low - 2.0).map(|l| (l.y - low) / u).min_by(f32::total_cmp).filter(|h| *h < 70.0)
            }
        };
        Some(Sight {
            feet,
            pose,
            above,
            within: self.within,
            stars: match self.doing {
                Doing::Dazed => Some(self.since),
                Doing::Show(show) => stunts::stars(show, self.since),
                _ => None,
            },
            hearts: self.stroke.good,
            cane: self.cane,
            show: self.showing(),
            dance: matches!(self.doing, Doing::Dance { .. }).then_some(self.beat),
            chute: match self.doing {
                Doing::Chute { .. } => Some(Chute { kind: self.with, out: smooth(0.08, 0.24, self.since), held: smooth(0.20, 0.32, self.since), open: self.cloth.at, down: None, failed: self.failed.map(|t| self.clock - t), swing: self.angle }),
                Doing::Covered => Some(Chute { kind: self.with, out: 1.0, held: 1.0, open: self.cloth.at, down: Some(self.since), failed: None, swing: 0.0 }),
                _ => None,
            },
            mouth: matches!(self.doing, Doing::Show(Show::Rummage(_))).then(|| self.mouth + (self.at - feet) * (1.0 / u)),
            balloon: self.balloon(world),
            clock: self.clock,
        })
    }
}

const BLINK: f32 = 0.19;

/// The same angle, as near to upright as it can be said.
fn upright(angle: f32) -> f32 {
    angle - (angle / TAU).round() * TAU
}

/// How fast it has to take off to land there, `high` units above the higher
/// one of the two on the way.
fn arc(from: V2, to: V2, high: f32, u: f32) -> V2 {
    let g = GRAVITY * u;
    let rise = from.y - to.y;
    let top = rise.max(0.0) + high * u;
    let secs = (2.0 * top / g).sqrt() + (2.0 * (top - rise) / g).sqrt();
    v((to.x - from.x) / secs, -(2.0 * g * top).sqrt())
}

impl V2 {
    /// No longer than that.
    fn clamp(self, most: f32) -> V2 {
        let long = self.len();
        if long > most { self * (most / long) } else { self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wish::{Lands, Stunt};
    use crate::world::tests::{desk, screen};
    use crate::world::{rect, Pane};

    const U: f32 = 1.4;
    const LOW: Rect = rect(600.0, 1180.0, 1500.0, 1380.0);
    const HIGH: Rect = rect(600.0, 700.0, 1500.0, 1300.0);

    fn run(b: &mut Body, w: &World, secs: f32) -> Vec<Felt> {
        let mut felt = Vec::new();
        for _ in 0..(secs * 60.0) as usize {
            b.step(1.0 / 60.0, w, v(0.0, 0.0));
            felt.extend(b.felt());
            assert!(b.at.x.is_finite() && b.at.y.is_finite(), "{}", b.doing());
        }
        felt
    }

    /// On the floor, at `x`.
    fn there(w: &World, x: f32) -> Body {
        let mut b = Body::new(U, 3);
        b.wish(Wish::Come { screen: 0, x }, w);
        assert!(run(&mut b, w, 3.0).contains(&Felt::Done));
        assert_eq!((b.at, b.place()), (v(x, 1392.0), Some(Place::Floor(0))));
        b
    }

    fn go(b: &mut Body, w: &World, place: Place, x: f32) -> Vec<Felt> {
        b.wish(Wish::Go { place, x, fast: true }, w);
        let mut felt = Vec::new();
        for _ in 0..60 {
            felt.extend(run(b, w, 1.0));
            if !b.busy() {
                break;
            }
        }
        felt
    }

    #[test]
    fn it_walks_to_where_it_wants_to_be_and_then_rests() {
        let w = desk(&[]);
        let mut b = there(&w, 700.0);
        assert_eq!(go(&mut b, &w, Place::Floor(0), 1100.0), [Felt::Done]);
        assert!((b.at.x - 1100.0).abs() < 2.0 && b.at.y == 1392.0);
        b.wish(Wish::Sit { secs: 90.0 }, &w);
        run(&mut b, &w, 3.0);
        assert!(matches!(b.pace(), Pace::Slow(_)), "{:?}", b.pace());
        b.wish(Wish::Sleep, &w);
        run(&mut b, &w, 6.0);
        assert!(matches!(b.pace(), Pace::Slow(secs) if secs >= 0.25), "{:?}", b.pace());
    }

    #[test]
    fn it_leaps_onto_a_low_window_and_climbs_a_high_one() {
        for (window, how) in [(LOW, "leap"), (HIGH, "climb")] {
            let w = desk(&[(7, window)]);
            let mut b = there(&w, 300.0);
            b.wish(Wish::Go { place: Place::Pane(7), x: 900.0, fast: false }, &w);
            let mut did = Vec::new();
            while b.busy() && did.len() < 3600 {
                run(&mut b, &w, 0.017);
                did.push(b.doing());
            }
            assert!(did.contains(&how), "{how}");
            assert!(b.place() == Some(Place::Pane(7)) && (b.at.x - 900.0).abs() < 2.0 && b.at.y == window.top, "{:?}", b.at);
        }
    }

    #[test]
    fn on_one_way_up_of_five_it_loses_its_hold_slides_down_and_climbs_on() {
        let w = desk(&[(7, HIGH)]);
        let mut skids = [0, 0];
        for (n, clumsy) in [0.0, 1.0].into_iter().enumerate() {
            for seed in 0..if n == 0 { 10 } else { 120 } {
                let mut b = there(&w, 300.0);
                (b.dice, b.clumsy) = (Dice::new(seed * 7 + 1), clumsy);
                b.wish(Wish::Go { place: Place::Pane(7), x: 900.0, fast: false }, &w);
                let (mut slid, mut low, mut steps) = (0.0f32, f32::MIN, 0);
                while b.busy() && steps < 4200 {
                    let (was, before) = (b.at.y, b.is_skidding());
                    run(&mut b, &w, 0.017);
                    steps += 1;
                    if before && b.is_skidding() {
                        slid += b.at.y - was;
                        low = low.max(b.at.y);
                        assert!(b.at.y >= was - 0.01 && b.at.y - was < 14.0 && b.sight(&w).unwrap().pose.is_sound(), "{was} {} {}", b.at.y, b.unit);
                    }
                }
                skids[n] += (slid > 0.0) as u32;
                assert!(low < 1392.0 && b.place() == Some(Place::Pane(7)) && (b.at.x - 900.0).abs() < 2.0, "{seed}: {:?}", b.at);
                assert!(slid == 0.0 || slid > 25.0, "{slid}");
            }
        }
        println!("{} of 120", skids[1]);
        assert!(skids[0] == 0 && (12..=36).contains(&skids[1]), "{skids:?}");
    }

    #[test]
    fn it_goes_along_with_the_window_it_sits_on() {
        let mut w = desk(&[(7, HIGH)]);
        let mut b = there(&w, 300.0);
        go(&mut b, &w, Place::Pane(7), 700.0);
        b.wish(Wish::Sit { secs: 60.0 }, &w);
        run(&mut b, &w, 1.0);
        for i in 0..60 {
            w.panes[0].at = rect(600.0 + i as f32 * 9.0, 700.0 - i as f32 * 3.0, 1500.0 + i as f32 * 9.0, 1300.0);
            let to = b.carried_to(&w);
            run(&mut b, &w, 0.017);
            assert!((b.at - to).len() < 0.01 && (b.at - v(700.0 + i as f32 * 9.0, 700.0 - i as f32 * 3.0)).len() < 2.0, "{:?} {i}", b.at);
        }
        assert_eq!(b.doing(), "sit");
        // It sits near the left end, so the other end can go where it wants.
        w.panes[0].at.right -= 300.0;
        run(&mut b, &w, 0.1);
        assert!(b.at.x < w.panes[0].at.left + 105.0);
    }

    #[test]
    fn when_the_window_is_gone_it_notices_late_and_falls_softly() {
        let mut w = desk(&[(7, HIGH)]);
        let mut b = there(&w, 300.0);
        go(&mut b, &w, Place::Pane(7), 900.0);
        w.panes.clear();
        assert_eq!(run(&mut b, &w, 0.4), [Felt::Fell]);
        assert!((b.at.y - HIGH.top).abs() < 1.0, "for a moment it stays in the air");
        let felt = run(&mut b, &w, 8.0);
        assert!(matches!(felt[..], [Felt::Landed { .. }]), "{felt:?}");
        assert_eq!((b.place(), b.doing()), (Some(Place::Floor(0)), "stand"));
        assert_eq!(b.sight(&w).unwrap().pose.lean.abs() < 0.02, true, "on its feet");
    }

    #[test]
    fn a_window_that_goes_in_the_middle_of_the_way_is_no_harm() {
        for (window, during) in [(LOW, "leap"), (HIGH, "leap"), (HIGH, "climb")] {
            for late in [0.0, 0.1, 0.25] {
                let (full, none) = (desk(&[(7, window)]), desk(&[]));
                let mut b = there(&full, 500.0);
                b.wish(Wish::Go { place: Place::Pane(7), x: 800.0, fast: false }, &full);
                let mut steps = 0;
                while b.doing() != during || b.place().is_some() {
                    run(&mut b, &full, 0.017);
                    steps += 1;
                    assert!(steps < 3000, "{during}");
                }
                run(&mut b, &full, late);
                run(&mut b, &none, 8.0);
                assert_eq!((b.place(), b.busy()), (Some(Place::Floor(0)), false), "{during}, {late} s later: {:?} {}", b.at, b.doing());
            }
        }
    }

    #[test]
    fn however_it_is_thrown_it_lands_on_a_screen() {
        let mut w = desk(&[(7, HIGH), (8, LOW)]);
        w.screens.push(screen("two", rect(2560.0, -300.0, 4480.0, 780.0), 1.5));
        let mut dice = Dice::new(9);
        let mut b = there(&w, 300.0);
        for _ in 0..150 {
            let from = b.at - v(0.0, 50.0 * b.unit());
            b.press(from);
            let to = v(dice.between(-200.0, 4700.0), dice.between(-500.0, 1500.0));
            let steps = 4 + (dice.roll() * 30.0) as usize;
            for i in 1..=steps {
                b.drag(from.to(to, i as f32 / steps as f32));
                run(&mut b, &w, 0.017);
            }
            assert!(b.is_held());
            b.release(&w);
            let felt = run(&mut b, &w, 15.0);
            assert!(felt.iter().any(|f| matches!(f, Felt::Landed { .. })), "{felt:?} at {:?} {}", b.at, b.doing());
            assert!(b.place().is_some() && w.screens.iter().any(|s| s.all.has(b.at - v(0.0, 2.0))), "{:?}", b.at);
        }
    }

    #[test]
    fn from_high_up_its_shorts_carry_it_down_slowly() {
        let w = desk(&[]);
        for (high, opens) in [(250.0, false), (1000.0, true)] {
            let mut b = there(&w, 800.0);
            b.chute = ChuteKind::Shorts;
            b.press(v(800.0, 1300.0));
            for i in 0..90 {
                b.drag(v(800.0, 1300.0 - high * (i as f32 / 60.0).min(1.0)));
                run(&mut b, &w, 0.017);
            }
            b.release(&w);
            let (mut did, mut fastest, mut before) = (Vec::new(), 0.0f32, b.at.y);
            while b.place().is_none() && did.len() < 1200 {
                run(&mut b, &w, 0.017);
                did.push(b.doing());
                let shorts = b.sight(&w).unwrap().chute;
                if shorts.is_some_and(|s| s.open > 0.9) && b.place().is_none() {
                    fastest = fastest.max((b.at.y - before) * 60.0 / U);
                }
                before = b.at.y;
            }
            assert_eq!(did.contains(&"glide"), opens, "from {high}");
            assert_eq!(b.place(), Some(Place::Floor(0)));
            if opens {
                assert!(fastest > 100.0 && fastest < 420.0, "{fastest} units a second");
                assert!(b.sight(&w).unwrap().chute.is_some_and(|s| s.down.is_some()), "they lie on its head");
                run(&mut b, &w, moves::COVERED + 0.5);
            }
            run(&mut b, &w, 3.0);
            assert!(b.sight(&w).unwrap().chute.is_none() && b.doing() == "stand");
        }
    }

    #[test]
    fn it_goes_up_to_jump_down_again_where_there_is_room_for_that() {
        // Nothing in the way, a window right above it, and one everywhere.
        for (panes, x) in [(vec![], 800.0), (vec![(7, rect(500.0, 400.0, 1700.0, 1200.0))], 480.0), (vec![(7, rect(-20.0, 400.0, 2600.0, 1200.0))], 0.0)] {
            let w = desk(&panes);
            let mut b = there(&w, 800.0);
            b.wish(Wish::Dive, &w);
            let (mut did, mut felt) = (Vec::new(), run(&mut b, &w, 0.02));
            while b.busy() && did.len() < 3000 {
                felt.extend(run(&mut b, &w, 0.017));
                did.push(b.doing());
            }
            if x == 0.0 {
                assert_eq!((&felt[..], b.place()), (&[Felt::Failed][..], Some(Place::Floor(0))));
                continue;
            }
            assert!(did.contains(&"soar") && did.contains(&"glide"), "{panes:?}");
            assert!(matches!(felt[..], [Felt::Landed { .. }, Felt::Done]) && b.place() == Some(Place::Floor(0)), "{felt:?}");
            assert!((b.at.x - x).abs() < 90.0, "{}", b.at.x);
        }
    }

    /// Whatever carries it brings it down softly; without a choice of its
    /// owner it takes one after the other.
    #[test]
    fn all_that_carries_it_down_is_soft() {
        let w = desk(&[]);
        let fall = |b: &mut Body| {
            b.press(b.at - v(0.0, 40.0 * U));
            let from = b.at - v(0.0, 40.0 * U);
            for i in 0..90 {
                b.drag(from - v(0.0, 1000.0 * (i as f32 / 60.0).min(1.0)));
                run(b, &w, 0.017);
            }
            b.release(&w);
            let (mut felt, mut with, mut fastest, mut before, mut steps) = (Vec::new(), None, 0.0f32, b.at.y, 0);
            while b.place().is_none() && steps < 2000 {
                felt.extend(run(b, &w, 0.017));
                let chute = b.sight(&w).unwrap().chute;
                with = chute.map(|c| c.kind).or(with);
                if chute.is_some_and(|c| c.open > 0.9) && b.place().is_none() {
                    fastest = fastest.max((b.at.y - before) * 60.0 / U);
                }
                (before, steps) = (b.at.y, steps + 1);
            }
            felt.extend(run(b, &w, moves::COVERED + 3.0));
            let landed: Vec<_> = felt.iter().filter(|f| matches!(f, Felt::Landed { .. })).collect();
            assert!(!landed.is_empty() && landed.iter().all(|f| matches!(f, Felt::Landed { hard: false })), "{with:?}: {felt:?}");
            assert!(fastest > 60.0 && fastest < 420.0, "{with:?}: {fastest} units a second");
            assert!(b.sight(&w).unwrap().chute.is_none(), "{with:?} is gone");
            with.unwrap()
        };
        for kind in <ChuteKind as crate::clothes::Kind>::ALL {
            let mut b = there(&w, 800.0);
            b.chute = *kind;
            assert_eq!(fall(&mut b), *kind);
        }
        let mut b = there(&w, 800.0);
        let took: Vec<_> = (0..6).map(|_| fall(&mut b)).collect();
        assert!(took.windows(2).all(|p| p[0] != p[1]), "{took:?}");
    }

    /// Whatever it holds on to, it is all on the screen, and down again at last.
    #[test]
    fn a_balloon_carries_it_to_a_bin_that_is_high_up() {
        let mut w = desk(&[]);
        for top in [10.0, 500.0, 1130.0] {
            w.bins.bin = Some(rect(14.0, top, 62.0, top + 48.0));
            let mut b = there(&w, 38.0 + 31.0 * U);
            b.wish(Wish::Show(Show::Rummage(Bin::There)), &w);
            let (mut did, mut felt) = (Vec::new(), Vec::new());
            while b.busy() && did.len() < 3000 {
                felt.extend(run(&mut b, &w, 0.017));
                did.push(b.doing());
                let Some(s) = b.sight(&w) else { panic!("it is there") };
                if let (Some((Show::Rummage(bin), t)), Some(ball)) = (s.show, s.balloon) {
                    let hand = s.mouth.unwrap();
                    assert!(bin == Bin::There && s.pose.is_sound() && (-100.0..-45.0).contains(&hand.y), "{hand:?} at {t}");
                    assert!(s.feet.y - 100.0 * U >= 0.0 && s.feet.y + (ball.at.y - 19.0) * U >= 0.0, "all of it can be seen");
                }
            }
            assert_eq!(did.contains(&"soar"), top < 1200.0, "{top}");
            assert_eq!(did.contains(&"glide"), top < 600.0, "{top}");
            assert!(matches!(felt[..], [Felt::Landed { .. }, Felt::Done]) && b.place() == Some(Place::Floor(0)), "{felt:?} from {top}");
        }
        // The hand takes it from there, or it is told something else.
        for how in 0..4 {
            w.bins.bin = Some(rect(14.0, 10.0, 62.0, 58.0));
            let mut b = there(&w, 38.0 + 31.0 * U);
            b.wish(Wish::Show(Show::Rummage(Bin::There)), &w);
            run(&mut b, &w, if how == 3 { 14.0 } else { 5.0 });
            match how {
                0 => {
                    b.press(b.at - v(0.0, 60.0 * U));
                    run(&mut b, &w, 0.5);
                    assert!(b.is_held() && b.sight(&w).unwrap().balloon.is_none_or(|ball| ball.gone.is_some()));
                    b.release(&w);
                }
                1 => b.wish(Wish::Show(Show::Wave), &w),
                2 => b.wish(Wish::Leave, &w),
                _ => w.bins.bin = None,
            }
            run(&mut b, &w, if how == 2 { 2.0 } else { 25.0 });
            assert_eq!((b.is_away(), b.busy()), (how == 2, false), "{how}: {}", b.doing());
            assert!(b.is_away() || b.place() == Some(Place::Floor(0)));
        }
    }

    #[test]
    fn it_lies_down_to_sleep_and_sits_up_again_before_anything_else() {
        let w = desk(&[]);
        let mut b = there(&w, 800.0);
        b.wish(Wish::Sleep, &w);
        run(&mut b, &w, 5.0);
        let lies = b.sight(&w).unwrap();
        assert!(lies.pose.lean.abs() > 1.4 && lies.pose.ground > 10.0, "on its back: {}", lies.pose.lean);
        assert!((lies.feet.x - 800.0).abs() < 60.0 * U);
        b.wish(Wish::Show(Show::Wave), &w);
        run(&mut b, &w, 0.3);
        assert!(b.doing() == "sit" && b.showing().is_none());
        run(&mut b, &w, moves::RISES);
        assert!(b.showing().is_some() && b.sight(&w).unwrap().pose.lean.abs() < 0.15);
        // Near the wall its head is where there is room for it.
        for x in [40.0, 2520.0] {
            go(&mut b, &w, Place::Floor(0), x);
            b.wish(Wish::Sleep, &w);
            run(&mut b, &w, 5.0);
            assert_eq!(b.sight(&w).unwrap().pose.lean > 0.0, x < 1000.0, "at {x}");
        }
    }

    #[test]
    fn on_a_window_that_is_shaken_it_holds_on_and_gets_up_again() {
        let mut w = desk(&[(7, HIGH)]);
        let mut b = there(&w, 300.0);
        go(&mut b, &w, Place::Pane(7), 900.0);
        b.wish(Wish::Sit { secs: 90.0 }, &w);
        run(&mut b, &w, 1.0);
        let shake = |b: &mut Body, w: &mut World, secs: f32, far: f32| {
            let (mut did, mut felt) = (Vec::new(), Vec::new());
            for i in 0..(secs * 60.0) as usize {
                let by = far * (i as f32 / 60.0 * 15.0).sin();
                w.panes[0].at = rect(HIGH.left + by, HIGH.top, HIGH.right + by, HIGH.bottom);
                felt.extend(run(b, w, 0.017));
                did.push(b.doing());
            }
            w.panes[0].at = HIGH;
            (did, felt)
        };
        // Moving it as one does is no reason to be afraid.
        for i in 0..60 {
            w.panes[0].at = rect(HIGH.left + i as f32 * 9.0, HIGH.top, HIGH.right + i as f32 * 9.0, HIGH.bottom);
            run(&mut b, &w, 0.017);
        }
        assert_eq!((b.doing(), b.fear() < 0.3), ("sit", true), "{}", b.shaken);
        w.panes[0].at = HIGH;
        run(&mut b, &w, 6.0);
        // A little: it stays there, with both hands on the edge.
        let (did, _) = shake(&mut b, &mut w, 1.0, 26.0);
        assert!(did.iter().all(|d| *d == "sit") && b.fear() > 0.1, "{}", b.shaken);
        run(&mut b, &w, 6.0);
        // Much: it slips, but it doesn't fall.
        let (did, felt) = shake(&mut b, &mut w, 3.0, 220.0);
        assert!(did.contains(&"hang") && felt.contains(&Felt::Shaken), "{}", b.shaken);
        assert_eq!((b.doing(), b.place(), b.clings_to()), ("hang", None, Some(7)));
        let s = b.sight(&w).unwrap();
        assert!(s.feet.y > HIGH.top + 40.0 * U, "it hangs below the edge");
        // When that is over, it climbs up again, and sits.
        let felt = run(&mut b, &w, 3.5 + moves::UP);
        assert_eq!((b.doing(), b.place(), b.at.y), ("sit", Some(Place::Pane(7)), HIGH.top), "{felt:?}");
        assert!(!felt.contains(&Felt::Fell));
        // And if the window goes meanwhile, it falls as always.
        let _ = shake(&mut b, &mut w, 3.0, 220.0);
        w.panes.clear();
        assert!(run(&mut b, &w, 12.0).contains(&Felt::Fell));
        assert_eq!(b.place(), Some(Place::Floor(0)));
    }

    #[test]
    fn whoever_moves_the_window_out_of_the_screen_does_not_take_it_along() {
        for during in ["climb", "hang"] {
            let mut w = desk(&[(7, HIGH)]);
            let mut b = there(&w, 300.0);
            b.wish(Wish::Go { place: Place::Pane(7), x: 800.0, fast: true }, &w);
            while b.doing() != "climb" {
                run(&mut b, &w, 0.017);
            }
            if during == "hang" {
                run(&mut b, &w, 25.0);
                for i in 0..180 {
                    w.panes[0].at = rect(HIGH.left + 220.0 * (i as f32 / 4.0).sin(), HIGH.top, HIGH.right, HIGH.bottom);
                    run(&mut b, &w, 0.017);
                }
            }
            assert_eq!(b.doing(), during);
            w.panes[0].at = rect(-1400.0, 700.0, -500.0, 1300.0);
            for _ in 0..600 {
                run(&mut b, &w, 0.017);
                assert!(b.at.x > 0.0, "{during}: {:?} {}", b.at, b.doing());
            }
            assert_eq!(b.place(), Some(Place::Floor(0)));
        }
    }

    #[test]
    fn it_never_looks_in_the_same_way_twice_in_a_row() {
        let w = desk(&[]);
        let mut b = there(&w, 800.0);
        let mut before = None;
        let mut all = Vec::new();
        for i in 0..40 {
            b.wish(Wish::Peek { screen: 0, side: if i % 2 == 0 { -1.0 } else { 1.0 } }, &w);
            run(&mut b, &w, 9.0);
            assert!(b.is_away() && b.peeked != before);
            before = b.peeked;
            all.push(format!("{before:?}"));
        }
        all.sort();
        all.dedup();
        assert_eq!(all.len(), Peek::ALL.len(), "all of them in time");
    }

    #[test]
    fn whatever_it_is_told_while_it_goes_away_it_ends_well() {
        let w = desk(&[]);
        for wish in [Wish::Show(Show::Wave), Wish::Sleep, Wish::Sit { secs: 5.0 }, Wish::Dance { tempo: 100.0 }] {
            let mut b = there(&w, 800.0);
            b.wish(Wish::Leave, &w);
            run(&mut b, &w, 0.3);
            assert_eq!(b.doing(), "leave");
            b.wish(wish, &w);
            assert_eq!(run(&mut b, &w, 4.0), [Felt::Failed], "{wish:?}");
            assert!(b.is_away() && b.pace() == Pace::Never && b.sight(&w).is_none());
            b.wish(Wish::Peek { screen: 0, side: 1.0 }, &w);
            run(&mut b, &w, 1.0);
            b.wish(wish, &w);
            run(&mut b, &w, 5.0);
            assert!(b.is_away());
        }
    }

    #[test]
    fn a_click_is_no_throw_and_a_stroke_is_felt() {
        let w = desk(&[]);
        let mut b = there(&w, 800.0);
        let on = v(800.0, 1300.0);
        b.press(on);
        b.drag(on + v(2.0, 1.0));
        run(&mut b, &w, 0.1);
        b.release(&w);
        assert_eq!(run(&mut b, &w, 0.5), [Felt::Poked]);
        let mut felt = Vec::new();
        for i in 0..180 {
            b.touch(Some(on + v(40.0 * (i as f32 * 0.2).sin(), 0.0)));
            felt.extend(run(&mut b, &w, 0.017));
        }
        let longest = felt.iter().filter_map(|f| if let Felt::Stroked { secs } = f { Some(*secs) } else { None }).fold(0.0, f32::max);
        assert!(longest > 1.5 && b.sight(&w).unwrap().hearts > 0.5, "{felt:?}");
        b.touch(None);
        run(&mut b, &w, 3.0);
        assert!(b.sight(&w).unwrap().hearts < 0.05);
    }

    #[test]
    fn a_screen_that_is_taken_away_leaves_it_on_another() {
        let mut w = desk(&[]);
        w.screens.push(screen("two", rect(2560.0, 0.0, 5120.0, 1440.0), 1.0));
        let mut b = there(&w, 2300.0);
        assert_eq!(go(&mut b, &w, Place::Floor(1), 3000.0), [Felt::Done]);
        assert_eq!(b.place(), Some(Place::Floor(1)));
        w.screens.pop();
        b.resettle(&w);
        run(&mut b, &w, 1.0);
        assert!(b.place() == Some(Place::Floor(0)) && b.at.x < 2560.0);
        w.panes.push(Pane { id: 3, at: HIGH });
        assert_eq!(go(&mut b, &w, Place::Pane(3), 1200.0), [Felt::Done], "and it can go on from there");
    }

    #[test]
    fn a_somersault_works_or_not_but_it_stays_on_its_ledge_and_gets_up() {
        let w = desk(&[(7, LOW)]);
        for stunt in Stunt::ALL {
            for lands in Lands::ALL {
                for x in [650.0, 1050.0, 1450.0] {
                    let mut b = there(&w, 300.0);
                    go(&mut b, &w, Place::Pane(7), x);
                    b.wish(Wish::Show(Show::Stunt(stunt, lands)), &w);
                    let mut felt = Vec::new();
                    for _ in 0..420 {
                        felt.extend(run(&mut b, &w, 0.017));
                        assert!(b.place() == Some(Place::Pane(7)) && (LOW.left..LOW.right).contains(&b.at.x) && b.at.y == LOW.top, "{stunt:?} {lands:?} from {x}: {:?}", b.at);
                    }
                    assert_eq!((&felt[..], b.doing()), (&[Felt::Done][..], "stand"), "{stunt:?} {lands:?}");
                }
            }
        }
    }

    #[test]
    fn nothing_that_comes_between_a_somersault_does_it_harm() {
        for late in 1..14 {
            let secs = late as f32 * 0.2;
            for how in 0..3 {
                let mut w = desk(&[(7, HIGH)]);
                let mut b = there(&w, 300.0);
                go(&mut b, &w, Place::Pane(7), 1000.0);
                b.wish(Wish::Show(Show::Stunt(Stunt::Front, Lands::Head)), &w);
                run(&mut b, &w, secs);
                match how {
                    0 => w.panes.clear(),
                    1 => b.wish(Wish::Go { place: Place::Pane(7), x: 700.0, fast: false }, &w),
                    _ => {
                        b.press(b.at - v(0.0, 60.0));
                        b.drag(b.at - v(40.0, 260.0));
                        run(&mut b, &w, 0.5);
                        b.release(&w);
                    }
                }
                run(&mut b, &w, 25.0);
                assert!(b.place().is_some() && b.doing() == "stand" && !b.busy(), "{how} after {secs}: {}", b.doing());
                assert!(b.sight(&w).unwrap().pose.lean.abs() < 0.05, "on its feet");
            }
        }
    }

    #[test]
    fn a_foot_slides_away_now_and_then_and_it_goes_on_afterwards() {
        let w = desk(&[(7, LOW)]);
        let mut slips = [0, 0];
        for (n, clumsy) in [0.0, 1.0].into_iter().enumerate() {
            for seed in 0..60 {
                let mut b = there(&w, 300.0);
                go(&mut b, &w, Place::Pane(7), 660.0);
                b.dice = Dice::new(seed);
                b.clumsy = clumsy;
                b.clock += 100.0;
                b.wish(Wish::Go { place: Place::Pane(7), x: 1440.0, fast: true }, &w);
                let (mut felt, mut slipped) = (Vec::new(), false);
                for _ in 0..1500 {
                    felt.extend(run(&mut b, &w, 0.017));
                    slipped |= matches!(b.showing(), Some((Show::Slip(_), _)));
                    assert!(b.place() == Some(Place::Pane(7)) && b.at.x < LOW.right && b.at.y == LOW.top, "{seed}");
                }
                slips[n] += slipped as u32;
                assert!(felt == [Felt::Done] && (b.at.x - 1440.0).abs() < 2.0, "{seed}: {felt:?}");
            }
        }
        assert!(slips[0] == 0 && (2..30).contains(&slips[1]), "{slips:?}");
    }

    #[test]
    fn what_carries_it_down_closes_now_and_then_and_it_arrives_all_the_same() {
        let w = desk(&[]);
        let mut closed = [0, 0];
        for (n, clumsy) in [0.0, 1.0].into_iter().enumerate() {
            for seed in 0..60 {
                let mut b = there(&w, 800.0);
                b.dice = Dice::new(seed);
                b.clumsy = clumsy;
                b.press(v(800.0, 1300.0));
                for i in 0..90 {
                    b.drag(v(800.0, 1300.0 - 1100.0 * (i as f32 / 60.0).min(1.0)));
                    run(&mut b, &w, 0.017);
                }
                b.release(&w);
                let (mut did, mut felt) = (Vec::new(), Vec::new());
                for _ in 0..1500 {
                    felt.extend(run(&mut b, &w, 0.017));
                    if did.last() != Some(&b.doing()) {
                        did.push(b.doing());
                    }
                }
                let glides = did.iter().filter(|d| **d == "glide").count();
                let fails = did.windows(2).any(|d| d == ["glide", "fall"]);
                closed[n] += fails as u32;
                assert!(glides == 1 && b.place() == Some(Place::Floor(0)) && b.doing() == "stand", "{seed}: {did:?}");
                assert!(!fails || felt.contains(&Felt::Landed { hard: true }), "{felt:?}");
            }
        }
        assert!(closed[0] == 0 && (4..24).contains(&closed[1]), "{closed:?}");
    }
}
