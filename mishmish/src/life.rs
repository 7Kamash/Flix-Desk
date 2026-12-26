//! All of it but the windows: the mind, the body, and the desktop they are on.
//! Whoever runs it says what time it is and what has changed, and asks how
//! soon it wants to go on.
use crate::body::motion::{Body, Feel, Pace, Sight, ROOM};
use crate::body::moves::KNOCKS;
use crate::body::note;
use crate::body::stunts;
use crate::body::wear::{hat, thick};
use crate::draw::props::Bubble;
use crate::body::habits::{self, HITS, LOGS};
use crate::event::Event;
use crate::look::{Lived, Look};
use crate::geom::{mix, v, V2};
use crate::mind::{Mind, Needs, Seen, State, Thought};
use crate::settings::Settings;
use crate::sound::Sound;
use crate::wish::{Felt, Lands, Show, Wish};
use crate::world::{Bins, Rect, Screen, World};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Time {
    /// Seconds that never jump back.
    pub now: f64,
    /// Seconds since 1970.
    pub clock: i64,
    /// The local hour, from 0 to 24.
    pub hour: f32,
}

/// How it is, for a page that shows it.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// Days with you, and the first is 1.
    pub age: u32,
    /// 0 when it is new, 1 when it has grown up.
    pub grown: f32,
    /// 0 while it is young, 1 when it is as old as it gets.
    pub old: f32,
    /// How much too long its fur is, from 0 to 1.
    pub hair: f32,
    /// The same, and more, as it is drawn.
    pub lived: Lived,
    pub needs: Needs,
    /// From -1 to 1.
    pub joy: f32,
    /// What it has learnt by now.
    pub tricks: Vec<Show>,
    /// In one word: stand, sit, walk, climb, sleep, away...
    pub doing: String,
    pub asleep: bool,
    /// Somebody else shows it, in its bed.
    pub in_bed: bool,
    /// The screen it is on; none when it is out of sight.
    pub screen: Option<String>,
    /// Where its feet are, in pixels of the desktop, unless it is out of sight.
    pub at: Option<[i32; 2]>,
    /// What it shows just now.
    pub shows: Option<Show>,
}

/// A sheet on the glass: which saying, where its middle is on the desktop, and
/// how wide it is, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hung {
    pub n: u16,
    pub at: V2,
    pub wide: f32,
}

pub struct Life {
    set: Settings,
    /// Its look, with what its days have done to that.
    looks: Look,
    /// How long and how dirty its fur was before somebody began to change that.
    fur: (f32, f32),
    mind: Mind,
    body: Body,
    world: World,
    time: Time,
    pointer: V2,
    /// When the mind is asked again, if nothing happens before.
    think_at: f64,
    /// What it is showing, and for how long by now.
    shown: Option<(Show, f32)>,
    bubble: Option<Bubble>,
    snored: f64,
    /// Whether its balloon carried it at the last step, or its shorts did.
    flew: (bool, bool),
    skidded: bool,
    sounds: Vec<Sound>,
    /// Where its bed is on the desktop, as long as one can see that.
    bed: Option<Rect>,
    /// The sheet whose pin is in, while it still stands before that; and then
    /// for whoever hangs it there.
    sticks: Option<Hung>,
    hung: Option<Hung>,
}

/// The seconds between two pictures while it moves: 60 of them are the most.
pub const FRAME: f64 = 1.0 / 60.0;

impl Life {
    pub fn new(set: Settings, state: State, seed: u64) -> Life {
        let mut body = Body::new(set.high() / 100.0, seed);
        body.hat = hat(&set.look);
        let mut life = Life { looks: set.look.clone(), fur: (state.hair, state.needs.dirt()), set, mind: Mind::new(state, seed ^ 0x5eed), body, world: World::default(), time: Time::default(), pointer: V2::default(), think_at: 0.0, shown: None, bubble: None, snored: 0.0, flew: (false, false), skidded: false, sounds: Vec::new(), bed: None, sticks: None, hung: None };
        life.live();
        life
    }

    /// What it looks like just now.
    pub fn looks(&self) -> &Look {
        &self.looks
    }

    /// Its fur grows and gets dirty, and in the bath or below the scissors that
    /// goes away little by little.
    fn live(&mut self) {
        let state = self.mind.state();
        let now = (state.hair, state.needs.dirt());
        let part = |show: Show, done: fn(f32) -> f32| match self.body.showing() {
            Some((s, t)) if s == show => done(t),
            // It is about to.
            _ if self.mind.shows(show) => 0.0,
            _ => 1.0,
        };
        let (cut, washed) = (part(Show::Trim, habits::shorn), part(Show::Wash, habits::washed));
        if cut >= 1.0 {
            self.fur.0 = now.0;
        }
        if washed >= 1.0 {
            self.fur.1 = now.1;
        }
        self.looks.lived = Lived::of(mix(self.fur.0, now.0, cut), mix(self.fur.1, now.1, washed), self.mind.old());
        (self.body.hair, self.body.old) = (now.0, self.mind.old());
    }

    pub fn set(&mut self, set: Settings) {
        self.set = set;
        self.looks = Look { lived: self.looks.lived, ..self.set.look.clone() };
        self.body.hat = hat(&self.set.look);
        // In its bed all of that can wait, unless it gets up by itself.
        self.think_at = if self.is_in_bed() && !self.state().by_itself { f64::INFINITY } else { 0.0 };
    }

    pub fn settings(&self) -> &Settings {
        &self.set
    }

    /// What it keeps for the next time.
    pub fn state(&self) -> &State {
        self.mind.state()
    }

    /// What it thinks or dreams of, for all to see.
    pub fn bubble(&self) -> Option<Bubble> {
        self.bubble
    }

    /// One goes before the next one comes.
    fn think(&mut self, dt: f32) {
        let what: Option<Thought> = self.mind.thought().filter(|_| !self.body.is_away() && self.body.place().is_some());
        let to = match (self.bubble, what) {
            (None, None) => return,
            (None, Some(what)) => {
                // Where there is room for it on the screen: above it, or beside.
                let (at, u) = (self.body.at, self.body.unit());
                let screen = self.world.screens[self.world.screen_at(at - v(0.0, 2.0))].all;
                let side = if screen.right - at.x < 90.0 * u { -1.0 } else { 1.0 };
                let at = if at.y - screen.top > 152.0 * u { v(side * 21.0, -47.0) } else { v(side * 56.0, -8.0) };
                self.bubble = Some(Bubble { what, shown: 0.0, at });
                1.0
            }
            (Some(b), what) => (what == Some(b.what)) as u8 as f32,
        };
        if let Some(b) = &mut self.bubble {
            b.shown = if to > b.shown { (b.shown + dt / 0.5).min(1.0) } else { (b.shown - dt / 0.4).max(to) };
            if b.shown <= 0.0 {
                self.bubble = None;
            }
        }
    }

    /// Where it plays with snow just now.
    pub fn scoops(&self) -> Option<[i32; 2]> {
        (self.body.showing().is_some_and(|(show, _)| show == Show::Snow)).then(|| [self.body.at.x as i32, self.body.at.y as i32])
    }

    pub fn status(&self) -> Status {
        let (away, in_bed) = (self.body.is_away(), self.is_in_bed());
        Status {
            age: self.mind.age(),
            grown: self.mind.grown(),
            old: self.mind.old(),
            hair: self.state().hair,
            lived: self.looks.lived,
            needs: self.state().needs,
            joy: self.mind.mood().joy,
            tricks: self.state().tricks().collect(),
            doing: if in_bed { "bed" } else { self.body.doing() }.into(),
            asleep: self.state().asleep,
            in_bed,
            screen: self.world.screens.get(self.world.screen_at(self.body.at - v(0.0, 2.0))).filter(|_| !away).map(|s| s.name.clone()),
            at: (!away && !in_bed).then(|| [self.body.at.x.round() as i32, self.body.at.y.round() as i32]),
            shows: self.body.showing().map(|(show, _)| show),
        }
    }

    /// The desktop as it is now.
    pub fn look(&mut self, world: World) {
        let other = self.world.screens != world.screens;
        // Where the bin is, others find out.
        self.world = World { bins: std::mem::take(&mut self.world.bins), ..world };
        if other {
            self.body.resettle(&self.world);
        }
    }

    /// Where the bin and the folders on the desktop are.
    pub fn bins(&mut self, bins: Bins) {
        self.world.bins = bins;
    }

    /// Whether it wants to know that soon.
    pub fn wants_bins(&self) -> bool {
        self.mind.wants_bins(self.time.now, &self.set)
    }

    /// One window has moved, or is gone.
    pub fn moved(&mut self, id: isize, at: Option<Rect>) {
        match at {
            Some(at) => self.world.panes.iter_mut().filter(|p| p.id == id).for_each(|p| p.at = at),
            None => self.world.panes.retain(|p| p.id != id),
        }
    }

    /// The window whose every move matters to it.
    pub fn clings_to(&self) -> Option<isize> {
        self.body.clings_to()
    }

    pub fn is_away(&self) -> bool {
        self.body.is_away()
    }

    pub fn is_held(&self) -> bool {
        self.body.is_held()
    }

    /// Pixels of a unit.
    pub fn unit(&self) -> f32 {
        self.body.unit()
    }

    /// Where its feet are when what it is on has moved since the last step.
    pub fn feet(&self) -> V2 {
        self.body.carried_to(&self.world)
    }

    pub fn press(&mut self, at: V2) {
        self.body.press(at);
    }

    pub fn drag(&mut self, at: V2) {
        self.body.drag(at);
    }

    /// Over its bed it stays there.
    pub fn release(&mut self) {
        if self.over_bed() {
            self.body.vanish();
            self.bubble = None;
            self.ask(|mind, seen, _| { mind.to_bed(seen); None });
            self.think_at = f64::INFINITY;
        } else {
            self.body.release(&self.world);
        }
    }

    /// Where one can put it to bed, in pixels of the desktop.
    pub fn bed(&mut self, at: Option<Rect>) {
        self.bed = at;
    }

    pub fn is_in_bed(&self) -> bool {
        self.state().in_bed
    }

    /// Whether the person holds it over its bed: with the hand, or most of it.
    fn over_bed(&self) -> bool {
        let near = 12.0 * self.body.unit();
        let on = |p: V2| self.bed.is_some_and(|b| Rect { left: b.left - near, top: b.top - near, right: b.right + near, bottom: b.bottom + near }.has(p));
        self.body.is_held() && (on(self.body.middle()) || on(self.body.hand()))
    }

    /// Takes it out of there: into the hand that has it at this point, or it
    /// hops down from there.
    pub fn out_of_bed(&mut self, at: V2, held: bool, time: Time) {
        if !self.is_in_bed() {
            return;
        }
        (self.time, self.think_at) = (time, 0.0);
        self.ask(|mind, seen, _| { mind.out_of_bed(seen); None });
        self.body.size = self.size();
        self.body.appear(&self.world, at, held);
    }

    /// Pixels of a unit at 100%. It grows.
    fn size(&self) -> f32 {
        self.set.high() / 100.0 * mix(0.78, 1.0, self.mind.grown())
    }

    /// What time it is, for one who asks while nothing else happens.
    pub fn pass(&mut self, time: Time) {
        self.time = time;
        self.ask(|mind, seen, _| { mind.pass(seen); None });
        self.live();
    }

    pub fn touch(&mut self, at: Option<V2>) {
        self.body.touch(at);
    }

    /// The mind says something about it, or nothing.
    fn ask(&mut self, what: impl FnOnce(&mut Mind, &Seen, &Settings) -> Option<Wish>) {
        let size = self.body.size;
        let ledges = self.world.ledges(|s| ROOM * size * s.scale);
        let seen = Seen {
            world: &self.world,
            ledges: &ledges,
            place: self.body.place(),
            at: self.body.at,
            unit: self.body.unit(),
            busy: self.body.busy(),
            held: self.body.is_held(),
            pointer: self.pointer,
            bed: self.bed,
            now: self.time.now,
            clock: self.time.clock,
            hour: self.time.hour,
        };
        if let Some(wish) = what(&mut self.mind, &seen, &self.set) {
            self.body.wish(wish, &self.world);
        }
    }

    pub fn wish(&mut self, wish: Wish) {
        self.body.wish(wish, &self.world);
    }

    /// The screen this point is on.
    pub fn screen_at(&self, p: V2) -> Option<Screen> {
        self.world.screens.get(self.world.screen_at(p)).cloned()
    }

    /// A sheet that hangs on the glass from now on, whatever it does itself.
    pub fn hung(&mut self) -> Option<Hung> {
        self.hung.take()
    }

    /// Once the pin is in, the sheet stays, even if somebody takes it away.
    fn pins(&mut self) {
        match self.body.showing() {
            Some((Show::Note(n), t)) if t < note::HANGS => {
                let (sheet, u) = (note::sheet(n, note::HANGS), self.unit());
                self.sticks = (t >= note::STICKS).then(|| Hung { n, at: self.feet() + sheet.at * u, wide: note::HALF.x * 2.0 * sheet.by * u });
            }
            _ => self.hung = self.sticks.take().or(self.hung),
        }
    }

    /// What there was to hear since the last time.
    pub fn sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// What belongs to a movement is heard at the right moment of it.
    fn listen(&mut self, felt: &[Felt]) {
        for f in felt {
            self.sounds.extend(match f {
                Felt::Lifted => Some(Sound::Chirp),
                Felt::Landed { hard: true } => Some(Sound::Thud),
                Felt::Landed { hard: false } => Some(Sound::Hop),
                // Again and again while it is stroked.
                Felt::Stroked { secs } if (secs / 1.5) as u32 > ((secs - 0.5) / 1.5) as u32 => Some(Sound::Purr),
                _ => None,
            });
        }
        let now = self.body.showing();
        if let Some((show, t)) = now {
            let before = self.shown.filter(|(s, was)| *s == show && *was <= t).map_or(-1.0, |(_, was)| was);
            let new = |at: f32| before < at && at <= t;
            self.sounds.extend(voices(show).iter().filter(|(at, _)| new(*at)).map(|(_, sound)| *sound));
            self.sounds.extend(thuds(show).into_iter().filter(|(at, _)| new(*at)).map(|(_, sound)| sound));
        }
        self.shown = now;
        let flies = (self.body.flies(), self.body.doing() == "glide");
        self.sounds.extend((self.flew.0 && !flies.0).then_some(Sound::Pop).into_iter().chain((flies.1 && !self.flew.1).then_some(Sound::Flap)));
        // What carried it has closed.
        self.sounds.extend((self.flew.1 && self.body.doing() == "fall").then_some(Sound::Chirp));
        self.flew = flies;
        let skids = self.body.is_skidding();
        self.sounds.extend((skids && !self.skidded).then_some(Sound::Chirp));
        self.skidded = skids;
        if self.body.doing() == "sleep" && self.time.now - self.snored > 14.0 {
            // Not at once, and not all night long.
            if self.snored > 0.0 && (self.time.now / 14.0) as u64 % 5 < 2 {
                self.sounds.push(Sound::Snore);
            }
            self.snored = self.time.now;
        }
    }

    pub fn event(&mut self, event: &Event, time: Time) {
        if let Event::Snow { at, much } = event {
            // Said again and again, and nothing to be asked about.
            return self.mind.snow(*at, *much, time.now);
        }
        self.time = time;
        self.ask(|mind, seen, set| mind.event(event, seen, set));
        self.live();
        self.think_at = self.mind.quiet_until(&self.set);
    }

    /// `dt` seconds after the last time.
    pub fn step(&mut self, dt: f32, time: Time, pointer: V2) {
        (self.time, self.pointer) = (time, pointer);
        let mood = self.mind.mood();
        self.body.feel = Feel { joy: mood.joy, sleepy: if self.over_bed() { 1.0 } else { mood.sleepy } };
        self.body.watches = self.set.does.watch;
        self.body.clumsy = self.set.does.slip as u8 as f32;
        self.body.thick = thick(&self.set.look);
        self.body.chute = self.set.look.clothes.chute.kind;
        self.body.size = self.size();
        self.body.step(dt, &self.world, pointer);
        let mut free = false;
        let all = self.body.felt();
        self.listen(&all);
        self.pins();
        for felt in all {
            free |= felt == Felt::Done;
            self.ask(|mind, seen, set| mind.felt(felt, seen, set));
        }
        if free || time.now >= self.think_at {
            self.ask(|mind, seen, set| mind.step(seen, set));
            self.think_at = self.mind.quiet_until(&self.set).max(time.now + 1.0);
        }
        self.live();
        self.think(dt.min(0.1));
    }

    /// For how many seconds nothing happens that anybody could see.
    pub fn rest(&self) -> f64 {
        let think = (self.think_at - self.time.now).max(0.0);
        // A cloud comes and goes softly, also while everything else sleeps.
        let comes = self.bubble.is_some_and(|b| b.shown < 1.0 || self.mind.thought() != Some(b.what));
        let think = if comes { think.min(FRAME * 2.0) } else { think };
        think.min(match self.body.pace() {
            // In your hand it is as smooth as ever.
            Pace::Fast if self.mind.saves(&self.set) && !self.is_held() => FRAME * 2.0,
            Pace::Fast => FRAME,
            Pace::Gentle if self.mind.saves(&self.set) => FRAME * 3.0,
            Pace::Gentle => FRAME * 2.0,
            Pace::Slow(secs) => secs as f64,
            Pace::Never => f64::INFINITY,
        })
    }

    /// Whether the mind has something to do: it has to know the desktop then.
    pub fn is_due(&self, now: f64) -> bool {
        now >= self.think_at
    }

    /// None when it is out of sight.
    pub fn sight(&self) -> Option<Sight> {
        self.body.sight(&self.world)
    }
}

/// What is heard when it takes off, and when it hits something.
fn thuds(show: Show) -> Vec<(f32, Sound)> {
    let first = match show {
        Show::Stunt(stunt, _) => (stunts::flight(stunt).0, Sound::Hop),
        Show::Slip(_) => (0.06, Sound::Chirp),
        Show::Joy => (0.18, Sound::Hop),
        _ => return Vec::new(),
    };
    let hard = matches!(show, Show::Slip(true)) || matches!(show, Show::Stunt(_, lands) if lands != Lands::Feet);
    let hits = stunts::hits(show).into_iter().filter(|(at, _)| *at > 0.0).map(|(at, _)| (at, if hard { Sound::Thud } else { Sound::Hop }));
    // It is proud, or laughs at itself.
    let after = match show {
        Show::Stunt(stunt, Lands::Feet) => Some((stunts::flight(stunt).1 + 0.45, Sound::Chirp)),
        Show::Stunt(stunt, Lands::Head) => Some((stunts::flight(stunt).1 + 2.3, Sound::Giggle)),
        _ => None,
    };
    [first].into_iter().chain(hits).chain(after).collect()
}

/// What is heard in something it shows, and when.
fn voices(show: Show) -> &'static [(f32, Sound)] {
    match show {
        Show::Wave | Show::Kiss => &[(0.2, Sound::Chirp)],
        Show::Yawn => &[(0.4, Sound::Yawn)],
        Show::Laugh => &[(0.1, Sound::Giggle)],
        Show::Knock => &[(KNOCKS[0], Sound::Knock), (KNOCKS[1], Sound::Knock), (KNOCKS[2], Sound::Knock)],
        Show::Eat(_) => &[(0.4, Sound::Munch), (1.3, Sound::Munch), (2.2, Sound::Munch)],
        Show::Love => &[(0.1, Sound::Purr)],
        Show::Hop | Show::Flip => &[(0.02, Sound::Hop)],
        Show::PushUps => &[(3.10, Sound::Thud)],
        Show::Sneeze => &[(1.16, Sound::Chirp)],
        Show::Ball | Show::Wash => &[(0.5, Sound::Hum), (2.4, Sound::Hum)],
        Show::Trim => &[(0.55, Sound::Comb), (1.27, Sound::Comb), (1.99, Sound::Comb), (3.05, Sound::Buzz), (4.20, Sound::Buzz), (5.80, Sound::Snip), (6.19, Sound::Snip), (6.57, Sound::Snip), (6.96, Sound::Snip), (7.34, Sound::Snip), (8.1, Sound::Chirp)],
        Show::Blow => &[(0.60, Sound::Puff), (1.45, Sound::Puff)],
        Show::Bubbles => &[(0.60, Sound::Puff), (2.95, Sound::Puff), (4.9, Sound::Chirp)],
        Show::Dust => &[(0.35, Sound::Comb), (0.98, Sound::Comb), (1.61, Sound::Comb)],
        Show::Peekaboo => &[(1.45, Sound::Giggle), (3.35, Sound::Giggle)],
        Show::Drum => &[(0.3, Sound::Hum), (1.8, Sound::Hum)],
        Show::Butterfly => &[(5.5, Sound::Chirp)],
        Show::Juggle => &[(4.9, Sound::Chirp)],
        Show::Ache => &[(0.7, Sound::Groan)],
        Show::Snow => &[(1.75, Sound::Comb), (HITS[0], Sound::Puff), (HITS[1], Sound::Puff), (6.0, Sound::Giggle)],
        Show::Shiver => &[(0.65, Sound::Puff), (1.85, Sound::Puff)],
        Show::Fire => &[(LOGS[0], Sound::Knock), (LOGS[1], Sound::Knock), (LOGS[2], Sound::Knock), (2.3, Sound::Puff), (5.2, Sound::Purr), (9.8, Sound::Hum)],
        Show::Note(_) => &[(0.15, Sound::Rustle), (1.2, Sound::Comb), (2.3, Sound::Comb), (3.5, Sound::Comb), (4.7, Sound::Comb), (6.8, Sound::Rustle), (7.5, Sound::Chirp), (note::STICKS, Sound::Knock), (12.9, Sound::Hum)],
        Show::Rummage(_) => &[(0.95, Sound::Rustle), (1.75, Sound::Rustle), (2.6, Sound::Rustle), (3.2, Sound::Rustle)],
        Show::Fold(_) => &[(0.45, Sound::Rustle), (1.05, Sound::Rustle), (1.65, Sound::Rustle)],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Dice;
    use crate::world::tests::{desk, screen};
    use crate::world::{rect, Pane, Place};
    use std::collections::BTreeMap;

    const DT: f32 = 1.0 / 60.0;

    struct Run {
        life: Life,
        now: f64,
        pointer: V2,
        /// How long it did what, in seconds.
        did: BTreeMap<String, f32>,
        drawn: u32,
    }

    impl Run {
        fn new(world: World, set: Settings) -> Run {
            let mut life = Life::new(set, State::default(), 11);
            life.look(world);
            Run { life, now: 10.0, pointer: v(400.0, 400.0), did: BTreeMap::new(), drawn: 0 }
        }

        fn time(&self) -> Time {
            Time { now: self.now, clock: 1_800_000_000 + self.now as i64, hour: ((10.0 + self.now / 3600.0) % 24.0) as f32 }
        }

        /// As the windows do it: a step whenever it wants one.
        fn go(&mut self, secs: f64, mut change: impl FnMut(&mut Life, f64)) {
            let end = self.now + secs;
            while self.now < end {
                let dt = self.life.rest().clamp(0.001, 1.0).min(end - self.now + 0.001);
                self.now += dt;
                change(&mut self.life, self.now);
                self.life.step(dt as f32, self.time(), self.pointer);
                *self.did.entry(self.life.status().doing).or_default() += dt as f32;
                self.drawn += self.life.sight().is_some() as u32;
                self.check();
            }
        }

        fn check(&self) {
            let (body, world) = (&self.life.body, &self.life.world);
            assert!(body.at.x.is_finite() && body.at.y.is_finite(), "{:?} while it did {}", body.at, body.doing());
            let Some(s) = self.life.sight() else { return };
            assert!(s.pose.is_sound() && s.feet.x.is_finite() && s.feet.y.is_finite());
            if let Some(place) = body.place() {
                let y = match place {
                    Place::Floor(i) => world.screens[i].floor,
                    Place::Pane(id) => world.pane(id).expect("it is there").at.top,
                };
                assert!((body.at.y - y).abs() < 1.0, "its feet are on it: {} and {y}", body.at.y);
            }
            if s.within.is_none() && !self.life.is_held() {
                let all = world.screens.iter().fold((f32::MAX, f32::MIN), |(a, b), s| (a.min(s.all.left), b.max(s.all.right)));
                assert!(body.at.x > all.0 - 40.0 && body.at.x < all.1 + 40.0, "{:?} while it did {}", body.at, body.doing());
            }
        }
    }

    fn lively() -> Settings {
        Settings { activity: 100, ..Settings::default() }
    }

    #[test]
    fn it_lives_for_hours_among_windows_that_come_and_go() {
        let mut world = desk(&[(1, rect(1500.0, 700.0, 2300.0, 1250.0)), (2, rect(300.0, 1000.0, 1200.0, 1340.0))]);
        world.screens.push(screen("two", rect(2560.0, -200.0, 4480.0, 880.0), 1.5));
        let mut run = Run::new(world.clone(), lively());
        // High up on the left, where most have it.
        run.life.bins(Bins { bin: Some(rect(14.0, 10.0, 62.0, 58.0)), folders: vec![rect(2400.0, 1200.0, 2448.0, 1248.0)] });
        let mut dice = Dice::new(4);
        let mut next = 60.0;
        run.go(3.0 * 3600.0, |life, now| {
            if now < next {
                return;
            }
            next = now + dice.between(2.0, 60.0) as f64;
            let mut to = world.clone();
            to.panes.retain(|_| dice.roll() < 0.8);
            for p in &mut to.panes {
                let by = v(dice.about() * 500.0, dice.about() * 200.0);
                p.at = rect(p.at.left + by.x, p.at.top + by.y, p.at.right + by.x, p.at.bottom + by.y);
            }
            if dice.roll() < 0.3 {
                to.panes.insert(0, Pane { id: 3, at: rect(2600.0, 100.0, 3600.0, 700.0) });
            }
            if let (Some(id), true) = (life.clings_to(), dice.roll() < 0.5) {
                life.moved(id, None);
            }
            life.look(to);
        });
        let secs = |what: &str| run.did.get(what).copied().unwrap_or(0.0);
        for what in ["stand", "sit", "walk", "climb", "fall", "show", "leap", "soar", "glide"] {
            assert!(secs(what) > 1.0, "{what}: {:?}", run.did);
        }
        assert!(secs("sit") > secs("walk"), "it isn't restless all the time: {:?}", run.did);
    }

    #[test]
    fn it_is_put_to_bed_and_taken_out_again() {
        let world = desk(&[]);
        let bed = rect(1200.0, 20.0, 1340.0, 86.0);
        let mut run = Run::new(world.clone(), Settings::default());
        run.life = Life::new(Settings::default(), State { needs: Needs { energy: 0.2, ..Needs::default() }, ..State::default() }, 11);
        run.life.look(world);
        run.go(12.0, |_, _| {});
        let take = |run: &mut Run, to: V2| {
            let u = run.life.unit();
            let from = run.life.feet() - v(0.0, 60.0 * u);
            run.life.press(from);
            for k in 1..=20 {
                run.pointer = from.to(to, k as f32 / 20.0);
                let at = run.pointer;
                run.go(0.03, |life, _| life.drag(at));
            }
            run.life.release();
        };
        // There is a bed only as long as one can see it.
        take(&mut run, v(1270.0, 50.0));
        assert!(!run.life.is_in_bed());
        run.go(12.0, |_, _| {});
        run.life.bed(Some(bed));
        take(&mut run, v(700.0, 700.0));
        assert!(!run.life.is_in_bed(), "somewhere else it just falls");
        run.go(12.0, |_, _| {});
        take(&mut run, v(1270.0, 40.0));
        let s = run.life.status();
        assert!(s.in_bed && s.asleep && s.doing == "bed" && s.screen.is_none() && run.life.sight().is_none());
        assert_eq!(run.life.rest(), f64::INFINITY, "nothing runs anymore");

        // The room closes, there is music, a message, a game: it sleeps on.
        run.life.bed(None);
        run.now += 1800.0;
        for event in [Event::Music { playing: true, tempo: None }, Event::Notification, Event::FullScreen { screen: Some("one".into()), game: true }, Event::FullScreen { screen: None, game: false }, Event::Music { playing: false, tempo: None }] {
            run.life.event(&event, run.time());
        }
        run.life.set(Settings { size: 200, ..Settings::default() });
        assert!(run.life.is_in_bed() && !run.life.is_due(run.now) && run.life.rest() == f64::INFINITY);
        run.life.pass(run.time());
        assert!((0.8..1.0).contains(&run.life.status().needs.energy), "it has slept for half an hour");

        // With the button down it is in the hand at once, and else it hops out.
        run.life.out_of_bed(v(900.0, 400.0), true, run.time());
        run.pointer = v(900.0, 400.0);
        assert!(run.life.is_held() && !run.life.is_in_bed() && run.life.status().doing == "held");
        run.go(0.5, |life, _| life.drag(v(900.0, 400.0)));
        assert!(run.life.is_held() && !run.life.status().asleep);
        run.life.release();
        run.go(15.0, |_, _| {});
        assert!(run.life.body.place().is_some(), "it is down again: {}", run.life.status().doing);
        run.life.bed(Some(bed));
        take(&mut run, v(1270.0, 40.0));
        assert!(run.life.is_in_bed());
        run.life.out_of_bed(v(1270.0, 90.0), false, run.time());
        assert_eq!(run.life.status().doing, "fall");
        run.go(15.0, |_, _| {});
        assert!(run.life.body.place().is_some() && !run.life.is_in_bed());
    }

    #[test]
    fn its_fur_gets_shorter_below_the_scissors_and_clean_in_the_bath() {
        let state = State { hair: 1.0, needs: Needs { clean: 0.1, ..Needs::default() }, ..State::default() };
        let mut run = Run::new(desk(&[]), Settings::default());
        run.life = Life::new(Settings::default(), state, 5);
        run.life.look(desk(&[]));
        run.go(12.0, |_, _| {});
        assert_eq!((run.life.looks().lived.hair, run.life.looks().lived.dirt), (12, 12));
        for (event, show) in [(Event::Cut, Show::Trim), (Event::Wash, Show::Wash)] {
            let time = run.time();
            run.life.event(&event, time);
            let of = |life: &Life| if event == Event::Cut { life.looks().lived.hair } else { life.looks().lived.dirt };
            assert_eq!(of(&run.life), 12, "not before it has begun");
            let mut all = vec![12];
            let mut seen = false;
            run.go(12.0, |life, _| {
                seen |= life.body.showing().is_some_and(|(s, _)| s == show);
                all.push(of(life));
            });
            all.dedup();
            assert!(seen && all.len() > 8 && *all.last().unwrap() == 0 && all.windows(2).all(|w| w[1] < w[0]), "{all:?}");
        }
        assert!(run.life.sounds().iter().any(|s| *s == Sound::Snip));
    }

    #[test]
    fn when_it_is_tired_it_goes_to_bed_and_gets_up_again() {
        let bed = rect(1200.0, 0.0, 1340.0, 36.0);
        let tired = |energy: f32| {
            let mut run = Run::new(desk(&[]), Settings::default());
            run.life = Life::new(Settings::default(), State { needs: Needs { energy, ..Needs::default() }, ..State::default() }, 11);
            run.life.look(desk(&[]));
            run.life.bed(Some(bed));
            run
        };
        let mut run = tired(0.15);
        run.go(900.0, |_, _| {});
        let s = run.life.status();
        assert!(s.in_bed && s.asleep && run.life.state().by_itself && run.life.sight().is_none(), "{:?}", run.did);
        assert!(run.did["soar"] > 3.0, "with its balloon: {:?}", run.did);
        // Until it has slept enough nothing runs.
        let rest = run.life.rest();
        assert!((600.0..2700.0).contains(&rest), "{rest}");
        run.life.event(&Event::Notification, run.time());
        assert!(run.life.is_in_bed() && (run.life.rest() - rest).abs() < 5.0);
        run.now += rest;
        run.life.step(rest as f32, run.time(), run.pointer);
        assert!(!run.life.is_in_bed() && !run.life.status().asleep && run.life.state().needs.energy > 0.97);
        run.go(0.2, |_, _| {});
        assert!(run.life.feet().y < 200.0 && (run.life.feet().x - 1270.0).abs() < 60.0, "it comes out of there: {:?}", run.life.feet());
        run.go(20.0, |_, _| {});
        assert!(run.life.body.place().is_some() && !run.life.is_in_bed());

        // Whoever takes it out and puts it back means that: there it stays.
        let mut run = tired(0.15);
        run.go(900.0, |_, _| {});
        run.life.out_of_bed(v(1270.0, 200.0), true, run.time());
        for k in 1..=10 {
            run.go(0.05, |life, _| life.drag(v(1270.0, 200.0 - 18.0 * k as f32)));
        }
        run.life.release();
        assert!(run.life.is_in_bed() && !run.life.state().by_itself && run.life.rest() == f64::INFINITY);

        // A game that has the screen lets it sleep on, and after that it is up.
        let mut run = tired(0.15);
        run.go(900.0, |_, _| {});
        run.life.event(&Event::FullScreen { screen: Some("one".into()), game: true }, run.time());
        assert_eq!(run.life.rest(), f64::INFINITY);
        run.now += 7200.0;
        run.life.event(&Event::FullScreen { screen: None, game: false }, run.time());
        assert!(run.life.is_due(run.now));
        run.go(20.0, |_, _| {});
        assert!(!run.life.is_in_bed() && run.life.body.place().is_some());

        // The same after a restart, before anybody has told where the bed is.
        let state: State = serde_json::from_str(r#"{ "inBed": true, "byItself": true, "born": 20000, "at": 1799900000 }"#).unwrap();
        let mut run = Run::new(desk(&[]), Settings::default());
        run.life = Life::new(Settings::default(), state, 5);
        run.life.look(desk(&[]));
        run.go(20.0, |_, _| {});
        assert!(!run.life.is_in_bed() && run.life.body.place().is_some());

        // Without a bed it sleeps where it is.
        let mut run = tired(0.15);
        run.life.bed(None);
        run.go(900.0, |_, _| {});
        assert!(run.life.status().asleep && !run.life.is_in_bed() && run.life.body.place().is_some());
    }

    #[test]
    fn its_bed_may_be_on_another_screen() {
        let mut world = desk(&[]);
        world.screens.push(screen("two", rect(2560.0, 0.0, 5120.0, 1440.0), 1.0));
        let mut run = Run::new(world.clone(), Settings::default());
        run.life = Life::new(Settings { screen: "one".into(), ..Settings::default() }, State { needs: Needs { energy: 0.15, ..Needs::default() }, ..State::default() }, 11);
        run.life.look(world);
        run.life.bed(Some(rect(3700.0, 0.0, 3900.0, 36.0)));
        run.go(900.0, |_, _| {});
        assert!(run.life.is_in_bed() && !run.did.contains_key("soar"), "{:?}", run.did);
        let rest = run.life.rest();
        run.go(rest + 20.0, |_, _| {});
        assert!(!run.life.is_in_bed() && run.life.status().screen.as_deref() == Some("one"));
    }

    #[test]
    fn its_bed_is_still_its_bed_after_a_restart() {
        let state: State = serde_json::from_str(r#"{ "inBed": true, "born": 20000, "at": 1799900000 }"#).unwrap();
        let start = || { let mut run = Run::new(desk(&[]), Settings::default()); run.life = Life::new(Settings::default(), state.clone(), 5); run.life.look(desk(&[])); run };
        let mut run = start();
        assert!(run.life.is_in_bed());
        run.go(120.0, |_, _| {});
        assert!(run.life.status().in_bed && run.life.status().asleep && run.drawn == 0 && run.life.rest() == f64::INFINITY);
        assert!(serde_json::to_string(run.life.state()).unwrap().contains(r#""inBed":true"#));
        // Whoever calls it gets it out, also where nobody has a bed for it.
        run.life.event(&Event::Call { at: None }, run.time());
        assert!(run.life.is_due(run.now));
        run.go(5.0, |_, _| {});
        assert!(!run.life.is_in_bed() && !run.life.status().asleep && run.life.body.place().is_some());
        // Taken out before anything else has happened.
        let mut run = start();
        run.life.out_of_bed(v(600.0, 300.0), true, run.time());
        run.go(1.0, |life, _| life.drag(v(600.0, 300.0)));
        assert!(run.life.is_held() && !run.life.status().asleep);
    }

    #[test]
    fn called_to_another_screen_it_gets_there() {
        let mut world = desk(&[]);
        world.screens.push(crate::world::tests::screen("above", crate::world::rect(200.0, -1235.0, 2300.0, 0.0), 1.0));
        let mut run = Run::new(world, Settings::default());
        run.go(5.0, |_, _| {});
        for (x, y, screen) in [(1800, -900, 1), (700, 90, 0), (400, -30, 1), (2200, 1300, 0)] {
            run.life.event(&Event::Call { at: Some([x, y]) }, run.time());
            let mut there = false;
            run.go(30.0, |life, _| there |= life.body.place() == Some(crate::world::Place::Floor(screen)) && (life.body.at.x - x as f32).abs() < 4.0);
            assert!(there, "{x} {y}: {:?} {:?}", run.life.body.place(), run.life.body.at);
        }
    }

    #[test]
    fn at_rest_it_is_hardly_drawn() {
        let mut run = Run::new(desk(&[]), Settings { activity: 0, ..Settings::default() });
        run.go(20.0, |_, _| {});
        let (from, sat) = (run.drawn, run.did.get("sit").copied().unwrap_or(0.0));
        let mut count: BTreeMap<String, u32> = BTreeMap::new();
        run.go(600.0, |life, _| *count.entry(format!("{} {:?}", life.body.doing(), life.body.pace())).or_default() += 1);
        for (k, n) in count.iter().filter(|(_, n)| **n > 60) { println!("{n:6} {k}"); }
        let each = (run.drawn - from) as f32 / 600.0;
        assert!(run.did["sit"] - sat > 300.0, "{:?}", run.did);
        assert!(each < 12.0, "{each} pictures a second");
        run.life.event(&Event::Sleep, run.time());
        run.go(20.0, |_, _| {});
        let from = run.drawn;
        run.go(200.0, |_, _| {});
        assert!(((run.drawn - from) as f32) < 200.0 * 4.6, "{} while it slept", run.drawn - from);
    }

    #[test]
    fn during_a_game_nothing_runs_but_for_a_look_now_and_then() {
        let game = Event::FullScreen { screen: Some("one".into()), game: true };
        let mut run = Run::new(desk(&[]), Settings::default());
        run.go(5.0, |_, _| {});
        assert!(!run.life.is_away());
        run.life.event(&game, run.time());
        run.go(3.0, |_, _| {});
        assert!(run.life.is_away() && run.life.rest() > 7.0 * 60.0, "it sleeps for {} s", run.life.rest());
        let from = run.drawn;
        // Songs, messages and beats don't wake it.
        run.life.event(&Event::Notification, run.time());
        run.life.event(&Event::Beat { strength: 1.0 }, run.time());
        assert!(run.life.rest() > 7.0 * 60.0);
        run.go(40.0 * 60.0, |_, _| {});
        let secs = run.did.get("peek").copied().unwrap_or(0.0);
        assert!(secs > 3.0 && secs < 25.0 && run.life.is_away(), "{:?}", run.did);
        assert!(run.drawn - from < 60 * 25, "{}", run.drawn - from);
        run.life.event(&Event::FullScreen { screen: None, game: false }, run.time());
        run.go(3.0, |_, _| {});
        assert!(!run.life.is_away(), "it is back");

        let mut run = Run::new(desk(&[]), Settings { does: crate::settings::Does { peek: false, ..Default::default() }, ..Settings::default() });
        run.go(5.0, |_, _| {});
        run.life.event(&game, run.time());
        run.go(3.0, |_, _| {});
        assert_eq!(run.life.rest(), f64::INFINITY, "without the looks it does nothing at all");
    }

    #[test]
    fn it_can_be_carried_thrown_and_stroked_by_hand() {
        let mut run = Run::new(desk(&[]), Settings::default());
        run.go(8.0, |_, _| {});
        let at = run.life.body.at - v(0.0, 60.0 * run.life.unit());
        run.life.press(at);
        for i in 0..40 {
            run.life.drag(at + v(i as f32 * 14.0, i as f32 * -14.0));
            run.go(DT as f64, |_, _| {});
        }
        assert!(run.life.is_held());
        let hand = at + v(39.0 * 14.0, 39.0 * -14.0);
        assert!((run.life.feet() - hand).len() < 160.0 * run.life.unit(), "it hangs at the hand");
        run.life.release();
        // It may take its shorts to come down.
        run.go(11.0, |_, _| {});
        assert_eq!(run.life.body.place(), Some(Place::Floor(0)));
        assert_eq!(run.life.state().day.flights, 1);
        let at = run.life.body.at;
        run.go(3.0, |life, now| life.touch(Some(at + v(30.0 * (now as f32 * 9.0).sin(), -100.0))));
        assert!(run.life.state().day.strokes > 0, "it felt that");
    }

    #[test]
    fn a_dream_comes_and_goes_softly_above_it() {
        let mut run = Run::new(desk(&[]), Settings::default());
        run.go(5.0, |_, _| {});
        run.life.event(&Event::Prayer { name: String::new() }, run.time());
        assert!(run.life.rest() < 0.05);
        run.go(0.2, |_, _| {});
        let b = run.life.bubble().unwrap();
        assert!(b.what == Thought::Mosque && b.shown > 0.05 && b.shown < 0.8 && b.at.y < -40.0, "{b:?}");
        run.go(1.0, |_, _| {});
        assert_eq!(run.life.bubble().unwrap().shown, 1.0);
        run.go(30.0, |_, _| {});
        assert_eq!(run.life.bubble(), None);
        // Right below the upper end of the screen it is beside it.
        let mut run = Run::new(desk(&[]), Settings { size: 400, ..Settings::default() });
        run.life.world.screens[0].floor = 460.0;
        run.go(5.0, |_, _| {});
        run.life.event(&Event::Prayer { name: String::new() }, run.time());
        run.go(0.5, |_, _| {});
        assert!(run.life.bubble().unwrap().at.y > -20.0);
    }

    #[test]
    fn on_the_battery_it_takes_half_as_many_pictures() {
        let drawn = |saves: bool, charging: bool| {
            let mut run = Run::new(desk(&[]), Settings { saves, ..Settings::default() });
            run.go(5.0, |_, _| {});
            run.life.event(&Event::Battery { percent: 60, charging }, run.time());
            run.life.wish(Wish::Dance { tempo: 110.0 });
            run.go(1.0, |_, _| {});
            run.drawn = 0;
            run.go(4.0, |_, _| {});
            run.drawn
        };
        let (saves, plugged, asked_not_to) = (drawn(true, false), drawn(true, true), drawn(false, false));
        assert!(plugged > 220 && asked_not_to == plugged && (100..=125).contains(&saves), "{saves} {plugged} {asked_not_to}");
    }

    #[test]
    fn on_a_screen_right_above_another_one_it_stays() {
        let mut world = desk(&[]);
        let mut above = screen("above", rect(0.0, -1080.0, 1920.0, 0.0), 1.0);
        above.floor = 0.0;
        world.screens.push(above);
        let mut run = Run::new(world, Settings { does: crate::settings::Does { walk: false, ..Default::default() }, ..Settings::default() });
        run.go(5.0, |_, _| {});
        run.life.wish(Wish::Leave);
        run.life.wish(Wish::Come { screen: 1, x: 900.0 });
        run.go(3.0, |_, _| {});
        assert_eq!(run.life.status().screen.as_deref(), Some("above"));
        run.did.clear();
        run.go(120.0, |_, _| {});
        assert!(!run.did.contains_key("leave") && run.life.status().screen.as_deref() == Some("above"), "{:?}", run.did);
    }

    #[test]
    fn what_is_heard_goes_with_what_it_does() {
        let mut run = Run::new(desk(&[]), Settings::default());
        run.go(8.0, |_, _| {});
        run.life.sounds();
        run.life.event(&Event::Feed { food: Default::default() }, run.time());
        run.go(3.6, |_, _| {});
        assert_eq!(run.life.sounds(), [Sound::Munch; 3]);
        run.go(2.0, |_, _| {});
        run.life.sounds();
        run.life.event(&Event::Notification, run.time());
        run.go(2.8, |_, _| {});
        assert_eq!(run.life.sounds(), [Sound::Knock; 3]);
        // Up to the bin with a balloon, that bursts, and down by its shorts.
        run.life.bins(Bins { bin: Some(rect(14.0, 10.0, 62.0, 58.0)), folders: Vec::new() });
        run.go(2.0, |_, _| {});
        run.life.event(&Event::Papers, run.time());
        run.go(60.0, |_, _| {});
        let heard = run.life.sounds();
        let many = |what: Sound| heard.iter().filter(|s| **s == what).count();
        assert!(many(Sound::Pop) == 1 && many(Sound::Flap) == 1 && many(Sound::Rustle) >= 7, "{heard:?} {:?}", run.did);
    }

    #[test]
    fn on_a_screen_with_another_scale_it_is_as_large() {
        let mut world = desk(&[]);
        world.screens.push(screen("two", rect(2560.0, 0.0, 6400.0, 2160.0), 2.0));
        let mut run = Run::new(world, Settings { screen: "main".into(), ..lively() });
        run.go(6.0, |_, _| {});
        let one = run.life.unit();
        run.life.set(Settings { screen: "two".into(), ..lively() });
        run.go(15.0, |_, _| {});
        assert_eq!(run.life.status().screen.as_deref(), Some("two"));
        assert!((run.life.unit() / one - 2.0).abs() < 0.02);
        run.life.set(Settings { screen: "two".into(), size: 280, ..lively() });
        run.go(3.0, |_, _| {});
        assert!((run.life.unit() / one - 4.0).abs() < 0.05, "and as large as is wished");
    }
}
