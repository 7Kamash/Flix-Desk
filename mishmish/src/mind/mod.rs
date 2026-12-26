//! What it wants. The mind hears what happens (`Event`), what its body feels
//! (`Felt`) and what is around it (`Seen`), and says what it would like to do
//! (`Wish`). How that looks is the body's business.
//!
//! It has no clock and no thread of its own, and it decides nothing twice: a
//! wish stands until it is done, or something more important comes.
pub mod state;
mod tempo;
pub mod thought;

use crate::event::Event;
use crate::geom::{Dice, V2};
use crate::sayings::{self, Kind};
use crate::settings::{Does, Settings};
use crate::wish::{Bin, Felt, Food, Lands, Paper, Show, Stunt, Wish};
use crate::world::{Ledge, Place, Rect, World};
pub use state::{Day, Need, Needs, State};
use tempo::Tempo;
pub use thought::Thought;

/// What is around it at this moment.
#[derive(Clone, Copy, Debug)]
pub struct Seen<'a> {
    pub world: &'a World,
    pub ledges: &'a [Ledge],
    /// What it stands on, if it stands.
    pub place: Option<Place>,
    /// Where its feet are, in pixels of the desktop.
    pub at: V2,
    /// Pixels for one of its units; it is about 100 of them high.
    pub unit: f32,
    /// It is still at its last wish.
    pub busy: bool,
    pub held: bool,
    pub pointer: V2,
    /// Where its bed is, as long as one can see that.
    pub bed: Option<Rect>,
    /// Seconds that never jump back.
    pub now: f64,
    /// Seconds since 1970.
    pub clock: i64,
    /// The local hour, from 0 to 24.
    pub hour: f32,
}

/// For the face and the walk.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    /// From -1 to 1.
    pub joy: f32,
    /// These from 0 to 1.
    pub sleepy: f32,
    pub hungry: f32,
    pub dirty: f32,
}

/// Between two times of showing what it is short of, in seconds.
const PATIENCE: f64 = 90.0 * 60.0;
/// Between two knocks: ten messages at once are one visit.
const KNOCKS: f64 = 25.0;
/// If nobody knows how fast the song is.
const TEMPO: f32 = 112.0;

pub struct Mind {
    state: State,
    dice: Dice,
    begun: bool,
    /// The local day, counted since 1970.
    day: i64,
    /// What it is doing, as far as it was told.
    doing: Option<Wish>,
    /// What it does after that.
    plan: Vec<Wish>,
    /// When a dance or a dream is over.
    until: f64,
    music: Option<Option<f32>>,
    tempo: Tempo,
    /// The screen a game or a film has, and whether it is a game.
    full: Option<(String, bool)>,
    outside: bool,
    peek_at: f64,
    asked: f64,
    /// What it thought of then.
    wanted: Option<Need>,
    knocked: f64,
    /// It doesn't fall asleep before that.
    awake: f64,
    /// When it gets up, if it went to bed by itself.
    rises: f64,
    /// When it looks for paper again, whether somebody has asked it to, and
    /// what it folded last.
    papers_at: f64,
    papers_asked: bool,
    folded: Option<Paper>,
    /// When it wrote something for the last time, how much sooner or later than
    /// was said the next one comes, and what it wrote lately.
    noted: f64,
    noted_by: f32,
    notes: Vec<u16>,
    thought: Option<(Thought, f64)>,
    /// When it may think of something again.
    think: f64,
    dreamt: Option<Thought>,
    stroked: f32,
    pokes: Vec<f64>,
    walked: bool,
    /// The last thing it showed off with.
    stunt: Option<Show>,
    low: bool,
    /// What it was allowed to do when it was last asked.
    may: Option<Does>,
    /// Where most of the snow lies, when it plays with that, and when it is
    /// cold from it.
    snow: Option<V2>,
    romps: f64,
    freezes: f64,
    /// Where it could not get to, and until when it doesn't try again.
    avoid: Vec<(Place, f64)>,
}

pub(crate) fn pick<T: Copy>(all: &[(T, f32)], dice: &mut Dice) -> Option<T> {
    let mut left = dice.roll() * all.iter().map(|(_, weight)| weight.max(0.0)).sum::<f32>();
    for (what, weight) in all.iter().filter(|(_, weight)| *weight > 0.0) {
        left -= weight;
        if left <= 0.0 {
            return Some(*what);
        }
    }
    all.iter().rev().find(|(_, weight)| *weight > 0.0).map(|(what, _)| *what)
}

/// Something that `Does::tricks` allows.
fn shows_off(wish: Wish) -> bool {
    let Wish::Show(show) = wish else { return false };
    matches!(show, Show::Stunt(..) | Show::Joy | Show::Whirl | Show::PushUps | Show::Moonwalk | Show::Sneeze | Show::Balance | Show::Juggle) || state::TRICKS.iter().any(|(trick, _)| *trick == show)
}

/// Below the middle of its bed.
fn under(bed: &Rect) -> V2 {
    crate::geom::v((bed.left + bed.right) * 0.5, bed.bottom)
}

fn night(hour: f32) -> bool {
    !(7.0..22.5).contains(&hour)
}

impl Mind {
    pub fn new(state: State, seed: u64) -> Mind {
        Mind {
            state,
            dice: Dice::new(seed),
            begun: false,
            day: 0,
            doing: None,
            plan: Vec::new(),
            until: 0.0,
            music: None,
            tempo: Tempo::default(),
            full: None,
            outside: true,
            peek_at: f64::INFINITY,
            asked: 0.0,
            wanted: None,
            knocked: f64::NEG_INFINITY,
            awake: 0.0,
            rises: f64::INFINITY,
            papers_at: f64::INFINITY,
            papers_asked: false,
            folded: None,
            noted: f64::INFINITY,
            noted_by: 1.0,
            notes: Vec::new(),
            thought: None,
            think: 0.0,
            dreamt: None,
            stroked: 0.0,
            pokes: Vec::new(),
            walked: false,
            stunt: None,
            low: false,
            may: None,
            snow: None,
            romps: f64::INFINITY,
            freezes: f64::INFINITY,
            avoid: Vec::new(),
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn thought(&self) -> Option<Thought> {
        self.thought.map(|(thought, _)| thought)
    }

    /// 0 when it is new, 1 when it has grown up.
    pub fn grown(&self) -> f32 {
        self.state.grown(self.day)
    }

    /// How old it feels: 0 while it is young, and 1 after two weeks.
    pub fn old(&self) -> f32 {
        self.state.old(self.day)
    }

    /// What it shows, or is about to.
    pub fn shows(&self, show: Show) -> bool {
        self.doing == Some(Wish::Show(show))
    }

    /// Days with you; the first is 1.
    pub fn age(&self) -> u32 {
        self.state.age(self.day)
    }

    pub fn mood(&self) -> Mood {
        let needs = &self.state.needs;
        let short = |value: f32| ((0.4 - value) / 0.35).clamp(0.0, 1.0);
        Mood { joy: ((needs.joy - 0.45) * 2.2).clamp(-1.0, 1.0), sleepy: short(needs.energy), hungry: short(needs.food), dirty: short(needs.clean) }
    }

    /// Up to when `step` has nothing to say, whatever the clock does: nobody
    /// has to ask before, unless something happens.
    pub fn quiet_until(&self, set: &Settings) -> f64 {
        match self.outside && self.full.is_some() {
            _ if self.state.in_bed => self.rises,
            true if set.does.peek => self.peek_at,
            true => f64::INFINITY,
            false => 0.0,
        }
    }

    /// Time went by.
    pub fn pass(&mut self, seen: &Seen) {
        // Midnight here, to the nearest day of the world's clock.
        self.day = ((seen.clock as f64 - seen.hour as f64 * 3600.0) / 86400.0).round() as i64;
        if !self.begun {
            self.begun = true;
            let (state, away) = std::mem::take(&mut self.state).back(seen.clock, self.day);
            self.state = state;
            if !self.state.asleep && (away == 0 || away > 3600) {
                self.plan.push(Wish::Show(Show::Wave));
            }
            self.asked = seen.now - PATIENCE / 2.0;
            self.awake = seen.now + 600.0;
            self.think = seen.now + 300.0;
            self.papers_at = seen.now + self.dice.between(240.0, 480.0) as f64;
            // The first one doesn't take as long.
            (self.noted, self.noted_by) = (seen.now, 0.25);
        }
        self.state.pass(seen.clock, self.state.asleep || self.outside, self.day);
        if self.thought.is_some_and(|(_, until)| seen.now >= until) {
            self.thought = None;
        }
        self.avoid.retain(|(_, until)| *until > seen.now);
        self.pokes.retain(|at| seen.now - at < 8.0);
    }

    fn say(&mut self, wish: Wish) -> Option<Wish> {
        self.doing = Some(wish);
        Some(wish)
    }

    fn show(&mut self, show: Show) -> Option<Wish> {
        self.say(Wish::Show(show))
    }

    fn rouse(&mut self, seen: &Seen) {
        if self.state.asleep {
            self.state.asleep = false;
            self.thought = None;
            self.awake = seen.now + 300.0;
        }
    }

    /// The person has let go of it over its bed: there it sleeps, and wants
    /// nothing.
    pub fn to_bed(&mut self, seen: &Seen) {
        self.pass(seen);
        self.plan.clear();
        (self.doing, self.thought, self.papers_asked) = (None, None, false);
        (self.state.in_bed, self.state.asleep) = (true, true);
        (self.state.by_itself, self.rises) = (false, f64::INFINITY);
    }

    /// The same, but it went there because it was tired.
    fn turn_in(&mut self, seen: &Seen, set: &Settings) {
        self.to_bed(seen);
        self.state.by_itself = true;
        self.rises = self.rise_at(seen, set);
    }

    /// When it has slept enough, and it is morning. Nobody has to ask before.
    fn rise_at(&self, seen: &Seen, set: &Settings) -> f64 {
        if !self.state.by_itself || self.hidden(seen, set) {
            return f64::INFINITY;
        }
        if !set.does.sleep {
            return seen.now;
        }
        let hours = (0.98 - self.state.needs.energy).max(0.0) * 0.75;
        let then = (seen.hour + hours).rem_euclid(24.0);
        let hours = hours + if night(then) { (7.0 - then).rem_euclid(24.0) } else { 0.0 };
        seen.now + if hours > 0.0 { hours as f64 * 3600.0 + 1.0 } else { 0.0 }
    }

    /// In its bed: whether it gets up.
    fn rise(&mut self, seen: &Seen, set: &Settings) -> Option<Wish> {
        self.rises = self.rise_at(seen, set);
        if seen.now < self.rises {
            return None;
        }
        self.out_of_bed(seen);
        self.awake = seen.now + 40.0 * 60.0;
        self.plan = vec![Wish::Show(Show::Stretch)];
        let on = |b: &Rect| set.screen.is_empty() || seen.world.screen_at(under(b)) == self.home(seen, set);
        if let Some(from) = seen.bed.as_ref().filter(|b| on(b)).map(under) {
            return self.say(Wish::Out { x: from.x, y: from.y });
        }
        // Nobody can see it: it comes as it does at first.
        self.outside = true;
        None
    }

    pub fn out_of_bed(&mut self, seen: &Seen) {
        self.pass(seen);
        if self.state.needs.energy >= 0.98 {
            // It has slept enough: this is a new day.
            self.state.day = Day::default();
        }
        (self.state.in_bed, self.state.by_itself, self.rises) = (false, false, f64::INFINITY);
        self.outside = false;
        self.rouse(seen);
    }

    /// Whether a game or a film is where it lives.
    fn hidden(&self, seen: &Seen, set: &Settings) -> bool {
        let Some((name, game)) = &self.full else { return false };
        *game || seen.world.screens.len() < 2 || seen.world.screens.get(self.home(seen, set)).is_none_or(|s| s.name == *name)
    }

    /// The screen it belongs on now.
    fn home(&self, seen: &Seen, set: &Settings) -> usize {
        let screens = &seen.world.screens;
        let main = screens.iter().position(|s| s.main).unwrap_or(0);
        match set.screen.as_str() {
            "" if self.outside && seen.place.is_none() => main,
            // On the border of two screens its feet are on the upper one.
            "" => seen.world.screen_at(seen.at - crate::geom::v(0.0, 2.0)),
            "main" => main,
            name => screens.iter().position(|s| s.name == name).unwrap_or(main),
        }
    }

    /// How it is with the snow now. It wants nothing of it at once.
    pub fn snow(&mut self, at: Option<[i32; 2]>, much: f32, now: f64) {
        self.snow = at.map(|[x, y]| crate::geom::v(x as f32, y as f32));
        if self.snow.is_none() {
            (self.romps, self.freezes) = (f64::INFINITY, f64::INFINITY);
            self.plan.retain(|w| !matches!(w, Wish::Show(Show::Snow | Show::Shiver | Show::Fire)));
            return;
        }
        if self.romps == f64::INFINITY {
            self.romps = now + self.dice.between(10.0, 25.0) as f64;
        }
        if much > 0.55 && self.freezes == f64::INFINITY {
            self.freezes = now + self.dice.between(40.0, 90.0) as f64;
        } else if much < 0.45 {
            self.freezes = f64::INFINITY;
        }
    }

    /// It plays with the snow, or warms itself when there is much of it.
    fn snowy(&mut self, seen: &Seen, set: &Settings) -> Option<Wish> {
        let to_be = self.snow?;
        let here = seen.ledges.iter().find(|l| Some(l.place) == seen.place)?;
        // Beside it, to the right, there has to be room for what it does.
        let room = |l: &Ledge, x: f32| l.within(x.min((l.right - 82.0 * seen.unit).max(l.left)), 40.0 * seen.unit);
        if seen.now >= self.freezes {
            self.freezes = seen.now + self.dice.between(240.0, 480.0) as f64;
            // Not at once out into the cold again.
            self.romps = self.romps.max(seen.now + 60.0);
            self.plan = vec![Wish::Show(Show::Shiver), Wish::Show(Show::Fire), Wish::Sit { secs: self.dice.between(12.0, 30.0) }];
            let x = room(here, seen.at.x);
            let away = set.does.walk && seen.at.x - x > 4.0 * seen.unit;
            return Some(if away { Wish::Go { place: here.place, x, fast: false } } else { self.plan.remove(0) });
        }
        if seen.now < self.romps || self.state.needs.energy < 0.2 {
            return None;
        }
        self.romps = seen.now + self.dice.between(90.0, 300.0) as f64;
        let u = seen.unit;
        let on = self.home(seen, set);
        let far = |l: &Ledge| (crate::geom::v(l.within(to_be.x, 0.0), l.y) - to_be).len();
        let to = seen
            .ledges
            .iter()
            .filter(|l| l.wide() > 80.0 * u && (set.screen.is_empty() || l.screen == on))
            .filter(|l| Some(l.place) == seen.place || set.does.climb || matches!(l.place, Place::Floor(_)))
            .filter(|l| !self.avoid.iter().any(|(place, _)| *place == l.place))
            .filter(|l| self.full.as_ref().is_none_or(|(name, _)| seen.world.screens.get(l.screen).is_none_or(|s| s.name != *name)))
            .min_by(|a, b| far(a).total_cmp(&far(b)))?;
        let x = room(to, to_be.x);
        let there = Some(to.place) == seen.place && (x - seen.at.x).abs() < 30.0 * u;
        // Only where the snow is.
        if far(to) > 60.0 * u || !there && !set.does.walk {
            return None;
        }
        let place = to.place;
        self.state.romp();
        self.plan = vec![Wish::Show(Show::Snow); if self.dice.roll() < 0.4 { 2 } else { 1 }];
        Some(if there { self.plan.remove(0) } else { Wish::Go { place, x, fast: self.old() < 0.5 } })
    }

    pub fn event(&mut self, event: &Event, seen: &Seen, set: &Settings) -> Option<Wish> {
        if let Event::Snow { at, much } = event {
            self.snow(*at, *much, seen.now);
            return None;
        }
        self.pass(seen);
        // Whatever happens is noted; whether it does something about it is
        // another question.
        match event {
            Event::Notification => self.state.day.notices += 1,
            Event::Music { playing: true, .. } if self.music.is_none() => self.state.day.songs += 1,
            Event::Feed { food } => self.state.eat(*food),
            Event::Wash => self.state.wash(),
            Event::Cut => self.state.cut(),
            Event::Anew => {
                self.state = self.state.anew(self.day);
                (self.thought, self.stunt, self.wanted, self.folded) = (None, None, None, None);
                self.plan.clear();
                self.asked = seen.now;
            }
            Event::Play => self.state.play(),
            _ => {}
        }
        match event {
            Event::Music { playing: true, tempo } => {
                if self.music != Some(*tempo) || tempo.is_none() {
                    self.tempo.clear();
                }
                self.music = Some(tempo.filter(|t| (30.0..300.0).contains(t)));
            }
            Event::Music { .. } => {
                self.music = None;
                self.tempo.clear();
            }
            Event::FullScreen { screen, game } => {
                self.state.day.games += (self.full.is_none() && screen.is_some()) as u32;
                self.full = screen.clone().map(|name| (name, *game));
            }
            _ => {}
        }
        if self.state.in_bed {
            // It has its peace there, unless it is called: then it comes as
            // it does at first.
            if matches!(event, Event::Wake | Event::Call { .. }) {
                self.out_of_bed(seen);
                self.outside = true;
            } else {
                // After a game it may be time to get up.
                self.rises = self.rise_at(seen, set);
            }
            return None;
        }
        let hidden = self.outside || self.hidden(seen, set);
        if seen.held {
            return None;
        }
        if let Event::FullScreen { .. } = event {
            return if hidden { self.behind(seen, set) } else { None };
        }
        if hidden {
            if *event == Event::Peek && self.full.is_some() {
                self.peek_at = seen.now;
            }
            return None;
        }
        match event {
            Event::Notification => {
                let tired = self.state.asleep && self.state.needs.energy < 0.4;
                if !set.does.knock || tired || seen.now - self.knocked < KNOCKS {
                    return None;
                }
                self.knocked = seen.now;
                self.rouse(seen);
                self.show(Show::Knock)
            }
            Event::Music { playing: true, .. } if self.dances(set) && !self.calm() => self.dance(seen),
            Event::Music { playing: false, .. } if matches!(self.doing, Some(Wish::Dance { .. })) => self.say(Wish::Stand { secs: 2.0 }),
            Event::Beat { .. } => {
                let heard = self.tempo.beat(seen.now)?;
                let Some(None) = self.music else { return None };
                match self.doing {
                    // Only a real change is worth another step.
                    Some(Wish::Dance { tempo }) if (heard / tempo - 1.0).abs() > 0.06 => self.say(Wish::Dance { tempo: heard }),
                    _ => None,
                }
            }
            Event::Prayer { .. } if set.does.remind => {
                self.rouse(seen);
                self.plan = vec![Wish::Sit { secs: 14.0 }];
                self.thought = Some((Thought::Mosque, seen.now + 20.0));
                self.show(Show::Think)
            }
            Event::Remind { text } if set.does.bring => {
                let n = sayings::tell(text)?;
                self.rouse(seen);
                self.stick(n, seen, set)
            }
            Event::Battery { percent, charging } => {
                let low = !charging && *percent <= 15;
                let new = low && !self.low;
                self.low = low;
                if !new || !set.does.remind || self.state.asleep {
                    return None;
                }
                self.thought = Some((Thought::Battery, seen.now + 12.0));
                self.show(Show::Yawn)
            }
            Event::Feed { food } => {
                self.rouse(seen);
                self.show(Show::Eat(*food))
            }
            Event::Wash => {
                self.rouse(seen);
                self.plan = vec![Wish::Show(Show::Shake)];
                self.show(Show::Wash)
            }
            Event::Cut => {
                self.rouse(seen);
                if matches!(self.thought, Some((Thought::Scissors, _))) {
                    self.thought = None;
                }
                self.plan = vec![Wish::Show(Show::Shake)];
                self.show(Show::Trim)
            }
            Event::Anew => {
                self.plan = vec![Wish::Show(Show::Hop), Wish::Show(Show::Wave)];
                self.show(Show::Look)
            }
            Event::Play => {
                self.rouse(seen);
                self.show(Show::Ball)
            }
            Event::Call { at } => {
                let to_be = at.map_or(seen.pointer, |[x, y]| crate::geom::v(x as f32, y as f32));
                self.rouse(seen);
                let far = |l: &Ledge| (crate::geom::v(l.within(to_be.x, 0.0), l.y) - to_be).len();
                // On the screen of that point, even if the floor of the one above is nearer.
                let screen = seen.world.screen_at(to_be);
                let to = seen.ledges.iter().filter(|l| l.wide() > 80.0 * seen.unit).min_by(|a, b| (a.screen != screen).cmp(&(b.screen != screen)).then(far(a).total_cmp(&far(b))))?;
                self.plan = vec![Wish::Show(Show::Look)];
                self.say(Wish::Go { place: to.place, x: to.within(to_be.x, 40.0 * seen.unit), fast: true })
            }
            Event::Papers => {
                self.rouse(seen);
                self.plan.clear();
                // Until then somebody can find out where the bin is.
                (self.papers_at, self.papers_asked) = (seen.now + 1.0, true);
                self.say(Wish::Stand { secs: 1.1 })
            }
            Event::Note => {
                self.rouse(seen);
                self.note(seen, set)
            }
            Event::Dive => {
                self.rouse(seen);
                self.plan.clear();
                self.say(Wish::Dive)
            }
            Event::Peek => {
                self.rouse(seen);
                self.plan.clear();
                self.outside = true;
                let screen = self.home(seen, set);
                self.look_in(screen)
            }
            Event::Sleep => {
                self.state.asleep = true;
                self.plan.clear();
                self.doze(seen)
            }
            Event::Wake if self.state.asleep => {
                self.rouse(seen);
                self.show(Show::Stretch)
            }
            _ => None,
        }
    }

    pub fn felt(&mut self, felt: Felt, seen: &Seen, set: &Settings) -> Option<Wish> {
        self.pass(seen);
        match felt {
            Felt::Stroked { secs } => {
                // Longer strokes come as one that gets longer.
                let before = if secs < self.stroked { 0.0 } else { self.stroked };
                self.stroked = secs;
                let passed = |at: f32| before < at && secs >= at;
                if passed(1.0) || (secs / 6.0) as u32 > (before / 6.0) as u32 {
                    self.state.stroke();
                }
                (passed(1.0) && !self.state.asleep && !seen.held).then(|| self.show(Show::Love))?
            }
            Felt::Poked => {
                self.pokes.push(seen.now);
                let many = self.pokes.len();
                if self.state.asleep {
                    // It turns over at the first one, and is up at the third.
                    if many < 3 {
                        return None;
                    }
                    self.rouse(seen);
                    return self.show(Show::Yawn);
                }
                if many > 6 {
                    self.pokes.clear();
                    self.state.needs.joy *= 0.96;
                    return self.show(Show::Sulk);
                }
                let show = pick(&[(Show::Laugh, 2.0), (Show::Hop, 1.0), (Show::Wave, 0.8), (Show::Look, 0.6)], &mut self.dice)?;
                self.show(show)
            }
            Felt::Lifted | Felt::Fell | Felt::Shaken => {
                self.rouse(seen);
                self.plan.clear();
                self.doing = None;
                None
            }
            Felt::Thrown => {
                self.state.day.flights += 1;
                self.doing = None;
                None
            }
            Felt::Landed { hard } => {
                self.doing = None;
                if self.hidden(seen, set) {
                    return self.behind(seen, set);
                }
                hard.then(|| self.show(Show::Shake))?
            }
            Felt::Done if matches!(self.doing, Some(Wish::Bed { .. })) => {
                self.turn_in(seen, set);
                None
            }
            Felt::Done => {
                if !matches!(self.doing, Some(Wish::Dance { .. } | Wish::Sleep)) {
                    self.doing = None;
                }
                None
            }
            Felt::Failed => {
                if let Some(Wish::Go { place, .. }) = self.doing {
                    self.avoid.push((place, seen.now + 180.0));
                }
                if let Some(Wish::Bed { .. }) = self.doing {
                    // Then right here.
                    self.state.asleep = true;
                }
                self.doing = None;
                self.plan.clear();
                None
            }
        }
    }

    /// Asked when a wish is done, and else about once a second.
    pub fn step(&mut self, seen: &Seen, set: &Settings) -> Option<Wish> {
        self.pass(seen);
        if seen.held || seen.world.screens.is_empty() {
            return None;
        }
        if self.state.in_bed {
            return self.rise(seen, set);
        }
        if self.full.is_some() && self.hidden(seen, set) {
            return self.behind(seen, set);
        }
        let on = self.home(seen, set);
        if self.outside {
            if seen.busy {
                return None;
            }
            self.outside = false;
            let floor = seen.world.floor(on)?;
            let x = floor.within(floor.left + floor.wide() * self.dice.between(0.15, 0.85), 60.0 * seen.unit);
            return self.say(Wish::Come { screen: on, x });
        }
        // It was sent to live on another screen, or carried away from its own:
        // whatever it is doing can wait.
        if seen.place.is_some() && seen.world.screen_at(seen.at - crate::geom::v(0.0, 2.0)) != on {
            self.rouse(seen);
            self.plan.clear();
            self.outside = true;
            return self.say(Wish::Leave);
        }
        // What it may not do any longer, it ends at once.
        let before = self.may.replace(set.does.clone());
        let off = |what: fn(&Does) -> bool| before.as_ref().is_some_and(what) && !what(&set.does);
        if off(|d| d.think) || off(|d| d.remind) {
            self.thought = None;
        }
        if off(|d| d.paper) {
            self.plan.retain(|w| !matches!(w, Wish::Show(Show::Rummage(_) | Show::Fold(_))));
        }
        if off(|d| d.note) {
            let own = |w: &Wish| matches!(w, Wish::Show(Show::Note(n)) if !sayings::is_told(*n));
            self.plan.retain(|w| !own(w));
            if self.doing.as_ref().is_some_and(own) {
                return self.say(Wish::Stand { secs: 2.0 });
            }
        }
        if off(|d| d.bring) {
            let told = |w: &Wish| matches!(w, Wish::Show(Show::Note(n)) if sayings::is_told(*n));
            self.plan.retain(|w| !told(w));
            if self.doing.as_ref().is_some_and(told) {
                return self.say(Wish::Stand { secs: 2.0 });
            }
        }
        // In the air it comes down first: that is its body's business.
        if off(|d| d.tricks) && seen.busy && self.doing.is_some_and(shows_off) {
            return self.say(Wish::Stand { secs: 2.0 });
        }
        if self.state.asleep {
            if off(|d| d.sleep) {
                self.rouse(seen);
                return self.show(Show::Stretch);
            }
            return self.sleeping(seen, set);
        }
        let up = |place: Option<Place>| matches!(place, Some(Place::Pane(_)));
        if off(|d| d.climb) && set.does.walk && (up(seen.place) || up(self.doing.and_then(|w| if let Wish::Go { place, .. } = w { Some(place) } else { None }))) {
            let floor = seen.world.floor(on)?;
            self.plan.clear();
            return self.say(Wish::Go { place: floor.place, x: floor.within(seen.at.x, 60.0 * seen.unit), fast: false });
        }
        if let Some(Wish::Dance { .. }) = self.doing {
            if self.music.is_none() || !set.does.dance || seen.now >= self.until {
                let secs = self.dice.between(3.0, 7.0);
                return self.say(Wish::Sit { secs });
            }
            return None;
        }
        if seen.busy {
            return None;
        }
        if !self.plan.is_empty() {
            let next = self.plan.remove(0);
            if let (Wish::Bed { .. }, None) = (next, seen.bed) {
                // It is gone in the meantime.
                self.state.asleep = true;
                return self.sleeping(seen, set);
            }
            return self.say(next);
        }
        if self.papers_asked && seen.now >= self.papers_at {
            return self.papers(seen, set);
        }
        if self.dances(set) {
            return self.dance(seen);
        }
        if self.tired(seen, set) {
            self.plan.clear();
            // In its bed if there is one, and else where it is.
            match seen.bed.as_ref().map(under) {
                Some(to) => self.plan.push(Wish::Bed { x: to.x, y: to.y }),
                None => self.state.asleep = true,
            }
            return self.show(Show::Yawn);
        }
        if let Some(wish) = self.short_of(seen, set) {
            return self.say(wish);
        }
        if let Some(wish) = self.snowy(seen, set) {
            return self.say(wish);
        }
        if set.does.note && self.note_at(set) <= seen.now {
            return self.note(seen, set);
        }
        if set.does.paper && seen.now >= self.papers_at && self.state.needs.energy > 0.25 {
            return self.papers(seen, set);
        }
        let wish = self.idle(seen, set);
        self.say(wish)
    }

    fn dances(&self, set: &Settings) -> bool {
        self.music.is_some() && set.does.dance && !self.state.asleep && self.state.needs.energy > 0.12
    }

    /// Something it is not taken away from by a song.
    fn calm(&self) -> bool {
        matches!(self.thought, Some((Thought::Mosque, _))) || matches!(self.doing, Some(Wish::Show(Show::Knock | Show::Eat(_) | Show::Wash | Show::Trim | Show::Rummage(_) | Show::Fold(_) | Show::Note(_) | Show::Snow | Show::Shiver | Show::Fire)))
    }

    fn dance(&mut self, seen: &Seen) -> Option<Wish> {
        self.until = seen.now + self.dice.between(25.0, 60.0) as f64;
        let tempo = self.music.flatten().unwrap_or(TEMPO);
        self.say(Wish::Dance { tempo })
    }

    /// Something has its screen: it goes, and looks in from time to time.
    fn behind(&mut self, seen: &Seen, set: &Settings) -> Option<Wish> {
        self.plan.clear();
        self.thought = None;
        if !self.outside || self.peek_at == f64::INFINITY {
            let gone = std::mem::replace(&mut self.outside, true);
            self.peek_at = seen.now + self.dice.between(8.0 * 60.0, 25.0 * 60.0) as f64;
            return if gone { None } else { self.say(Wish::Leave) };
        }
        // It wanted to go, and a hand or a window that closed came between.
        if seen.place.is_some() && !seen.busy {
            return self.say(Wish::Leave);
        }
        if seen.busy || !set.does.peek || seen.now < self.peek_at {
            return None;
        }
        self.peek_at = seen.now + self.dice.between(8.0 * 60.0, 25.0 * 60.0) as f64;
        let name = self.full.as_ref().map(|(name, _)| name.as_str()).unwrap_or_default();
        let screen = seen.world.screens.iter().position(|s| s.name == name).unwrap_or_else(|| self.home(seen, set));
        self.look_in(screen)
    }

    fn look_in(&mut self, screen: usize) -> Option<Wish> {
        let side = if self.dice.roll() < 0.5 { -1.0 } else { 1.0 };
        self.say(Wish::Peek { screen, side })
    }

    /// Whether it will soon look for paper: somebody should have found out by
    /// then where the bin is.
    pub fn wants_bins(&self, now: f64, set: &Settings) -> bool {
        (set.does.paper || self.papers_asked) && now > self.papers_at - 15.0 && !self.state.asleep && !self.outside && !matches!(self.doing, Some(Wish::Dance { .. }))
    }

    /// Where it stands to look into something on the desktop, if it can.
    fn beside(&self, at: Rect, seen: &Seen, set: &Settings) -> Option<(Place, f32)> {
        let u = seen.unit;
        let middle = crate::geom::v((at.left + at.right) / 2.0, (at.top + at.bottom) / 2.0);
        let on = seen.world.screen_at(middle);
        let (screen, place) = (seen.world.screens.get(on)?, Place::Floor(on));
        let high = (screen.floor - at.top) / u;
        // Not one that is behind a window.
        let covered = seen.world.panes.iter().any(|p| p.at.left < at.right && p.at.right > at.left && p.at.top < at.bottom && p.at.bottom > at.top);
        if covered || on != self.home(seen, set) || high < 24.0 || high > Bin::LEAPS && !set.does.climb {
            return None;
        }
        let side = if middle.x - screen.all.left > screen.all.right - middle.x { -1.0 } else { 1.0 };
        // So far that its belly does not hide a small one.
        let x = middle.x + side * (at.wide() / 2.0 / u + 14.0).clamp(37.0, 52.0) * u;
        (set.does.walk || seen.place == Some(place) && (x - seen.at.x).abs() < 30.0 * u).then_some((place, x))
    }

    /// Where it finds paper: in the bin on the desktop, in some folder if there
    /// is none, or in a basket that it has itself.
    fn bin(&mut self, seen: &Seen, set: &Settings) -> (Bin, Option<(Place, f32)>) {
        let bins = &seen.world.bins;
        if let Some(there) = bins.bin.and_then(|at| self.beside(at, seen, set)) {
            return (Bin::There, Some(there));
        }
        // Rather one that is near.
        let far = |x: f32| (x - seen.at.x).abs() / (600.0 * seen.unit);
        let all: Vec<_> = (0u8..).zip(&bins.folders).filter_map(|(n, at)| self.beside(*at, seen, set).map(|to| ((Bin::Folder(n), Some(to)), 1.0 / (1.0 + far(to.1))))).collect();
        pick(&all, &mut self.dice).unwrap_or((Bin::Own, None))
    }

    /// It gets some paper, and folds one thing or a few of it.
    fn papers(&mut self, seen: &Seen, set: &Settings) -> Option<Wish> {
        let lively = set.activity.min(100) as f32 / 100.0;
        self.papers_at = seen.now + (self.dice.between(9.0, 18.0) * (1.5 - lively) * 60.0) as f64;
        self.papers_asked = false;
        self.plan.clear();
        let (bin, to) = self.bin(seen, set);
        if let Some((place, x)) = to {
            self.plan.push(Wish::Go { place, x, fast: (x - seen.at.x).abs() > 1000.0 * seen.unit });
        }
        self.plan.push(Wish::Show(Show::Rummage(bin)));
        let has_hat = set.look.clothes.hat.is_on();
        for _ in 0..pick(&[(1, 1.0), (2, 1.5), (3, 0.7)], &mut self.dice)? {
            let all = Paper::ALL.map(|p| {
                let no = Some(p) == self.folded || has_hat && p == Paper::Hat;
                (p, if no { 0.0 } else if matches!(p, Paper::Plane | Paper::Flower) { 1.6 } else { 1.0 })
            });
            self.folded = pick(&all, &mut self.dice);
            self.plan.push(Wish::Show(Show::Fold(self.folded?)));
        }
        let first = self.plan.remove(0);
        self.say(first)
    }

    /// When it writes the next one, if nobody asks before.
    fn note_at(&self, set: &Settings) -> f64 {
        self.noted + (set.notes.every.clamp(1, 7 * 24 * 60) as f32 * 60.0 * self.noted_by) as f64
    }

    /// It writes something.
    fn note(&mut self, seen: &Seen, set: &Settings) -> Option<Wish> {
        (self.noted, self.noted_by) = (seen.now, self.dice.between(0.85, 1.15));
        let arabic = crate::desk::menu::is_arabic(set.language);
        // First which kind, so that one with many of them doesn't come more often.
        let kinds: Vec<(Kind, f32)> = set.notes.kinds.chosen().into_iter().map(|k| (k, 1.0)).collect();
        let kind = pick(&kinds, &mut self.dice)?;
        let all: Vec<u16> = (0u16..).zip(sayings::ALL).filter(|(_, s)| s.arabic == arabic && s.kind == kind).map(|(n, _)| n).collect();
        // Each of them once, before one comes again; and then not the last one.
        if all.iter().all(|n| self.notes.contains(n)) {
            let last = self.notes.iter().rev().copied().find(|n| all.contains(n)).filter(|_| all.len() > 1);
            self.notes.retain(|n| !all.contains(n) || Some(*n) == last);
        }
        let new: Vec<(u16, f32)> = all.iter().filter(|n| !self.notes.contains(n)).map(|n| (*n, 1.0)).collect();
        let n = pick(&new, &mut self.dice)?;
        self.notes.push(n);
        self.stick(n, seen, set)
    }

    /// This on a sheet, where that has room on the screen; and then it steps out
    /// from behind it.
    fn stick(&mut self, n: u16, seen: &Seen, set: &Settings) -> Option<Wish> {
        self.plan.clear();
        let u = seen.unit;
        let here = seen.ledges.iter().find(|l| Some(l.place) == seen.place);
        let fits = |l: &&Ledge| seen.world.screens.get(l.screen).is_some_and(|s| l.y - s.all.top > 170.0 * u);
        let to = here.filter(fits).cloned().or_else(|| seen.world.floor(self.home(seen, set))).map(|l| (l.place, l.within(seen.at.x, 84.0 * u), l));
        if let (Some((place, x, ledge)), true) = (to, set.does.walk) {
            if Some(place) != seen.place || (x - seen.at.x).abs() > 6.0 * u {
                self.plan.push(Wish::Go { place, x, fast: false });
            }
            self.plan.push(Wish::Show(Show::Note(n)));
            // To the side that has more room.
            let side = if x - ledge.left > ledge.right - x { -1.0 } else { 1.0 };
            self.plan.push(Wish::Go { place, x: ledge.within(x + side * self.dice.between(125.0, 220.0) * u, 30.0 * u), fast: false });
        } else {
            self.plan.push(Wish::Show(Show::Note(n)));
        }
        let first = self.plan.remove(0);
        self.say(first)
    }

    fn doze(&mut self, seen: &Seen) -> Option<Wish> {
        self.until = seen.now + self.dice.between(40.0, 90.0) as f64;
        self.thought = None;
        self.say(Wish::Sleep)
    }

    fn sleeping(&mut self, seen: &Seen, set: &Settings) -> Option<Wish> {
        if self.doing != Some(Wish::Sleep) {
            return if seen.busy { None } else { self.doze(seen) };
        }
        // At night it sleeps on, and is up with the morning.
        if self.state.needs.energy >= 0.98 && !night(seen.hour) {
            self.state.asleep = false;
            self.state.day = Day::default();
            (self.thought, self.dreamt) = (None, None);
            self.awake = seen.now + 40.0 * 60.0;
            return self.show(Show::Stretch);
        }
        // Dreams come and go, and most of its sleep has none.
        if !set.does.dream {
            self.thought = None;
        } else if seen.now >= self.until {
            let dream = thought::dream(&self.state.day, &mut self.dice, self.dreamt);
            let ends = seen.now + self.dice.between(12.0, 20.0) as f64;
            (self.dreamt, self.thought) = (Some(dream), Some((dream, ends)));
            self.until = ends + self.dice.between(60.0, 200.0) as f64;
        }
        None
    }

    fn tired(&self, seen: &Seen, set: &Settings) -> bool {
        set.does.sleep && seen.now >= self.awake && self.state.needs.energy < if night(seen.hour) { 0.75 } else { 0.22 }
    }

    /// Thinks of what it would like, for a short while, and seldom.
    fn short_of(&mut self, seen: &Seen, set: &Settings) -> Option<Wish> {
        if !set.does.think {
            return None;
        }
        let short = self.state.short();
        // For its fur nobody else can do anything: it asks more often.
        let patience = if short.iter().any(|n| matches!(n, Need::Wash | Need::Cut)) { PATIENCE / 2.0 } else { PATIENCE };
        if seen.now - self.asked > patience {
            // One after the other, not only the worst of them.
            let last = short.iter().position(|n| Some(*n) == self.wanted).map_or(0, |n| n + 1);
            let need = (0..short.len()).map(|n| short[(last + n) % short.len()]).find(|n| *n != Need::Sleep);
            let thought = match need {
                Some(Need::Food) => Some(Thought::Food(self.state.day.meals.last().copied().unwrap_or(Food::Apricot))),
                Some(Need::Wash) => Some(Thought::Bath),
                Some(Need::Cut) => Some(Thought::Scissors),
                Some(Need::Play) => Some(Thought::Ball),
                Some(Need::Sleep) | None => None,
            };
            if let Some(thought) = thought {
                (self.asked, self.wanted) = (seen.now, need);
                self.thought = Some((thought, seen.now + 8.0));
                return Some(Wish::Show(Show::Think));
            }
        }
        if seen.now < self.think || self.dice.roll() > 0.2 {
            return None;
        }
        self.think = seen.now + self.dice.between(12.0 * 60.0, 35.0 * 60.0) as f64;
        let thought = if night(seen.hour) { Thought::Moon } else { thought::dream(&self.state.day, &mut self.dice, Some(Thought::Sheep)) };
        self.thought = Some((thought, seen.now + 7.0));
        Some(Wish::Show(Show::Think))
    }

    fn idle(&mut self, seen: &Seen, set: &Settings) -> Wish {
        let lively = set.activity.min(100) as f32 / 100.0;
        let needs = self.state.needs;
        // Tired it does less, and glad it does more.
        // Old it does much less.
        let old = self.old();
        let go = (1.0 - 0.6 * old) * (0.25 + 1.5 * lively) * (0.4 + 0.6 * needs.energy) * (0.6 + 0.4 * needs.joy) * set.does.walk as u8 as f32;
        let rest = (2.4 - 1.9 * lively) * (1.0 + 0.8 * old);
        let sit = self.dice.between(25.0, 90.0) * rest;
        let stand = self.dice.between(6.0, 16.0);
        let near = (seen.pointer - seen.at).len() < 600.0 * seen.unit;
        let mut all: Vec<(Wish, f32)> = vec![
            (Wish::Sit { secs: sit }, 3.4 * rest),
            (Wish::Stand { secs: stand }, if near { 1.6 } else { 0.8 } * rest),
            (Wish::Show(Show::Look), 0.8),
            (Wish::Show(Show::Stretch), 0.3),
            (Wish::Show(Show::Scratch), if needs.clean < 0.4 { 1.4 } else { 0.2 }),
            (Wish::Show(Show::Yawn), if needs.energy < 0.35 { 0.9 } else { 0.35 * old }),
            (Wish::Show(Show::Ache), 0.9 * old),
            (Wish::Show(Show::Hop), if needs.joy > 0.75 { 0.4 * go * (1.0 - old) } else { 0.0 }),
            // What long or dirty fur makes it do.
            (Wish::Show(Show::Blow), if self.state.hair > 0.4 { 1.3 * self.state.hair } else { 0.0 }),
            (Wish::Show(Show::Groom), if needs.clean < 0.7 { 0.7 } else { 0.25 }),
            (Wish::Show(Show::Dust), if needs.clean < 0.5 { 1.0 } else { 0.0 }),
            (Wish::Show(Show::Peekaboo), if near && needs.joy > 0.5 { 0.30 } else { 0.0 }),
            (Wish::Show(Show::Drum), if needs.food > 0.6 { 0.18 } else { 0.0 }),
            (Wish::Show(Show::Butterfly), if night(seen.hour) { 0.0 } else { 0.22 }),
            (Wish::Show(Show::Bubbles), if needs.joy > 0.5 { 0.20 } else { 0.0 }),
            (Wish::Show(Show::Wave), if near && needs.joy > 0.6 { 0.25 } else { 0.0 }),
        ];
        // What it has learnt it shows on its own, now and then.
        let known: Vec<Show> = if set.does.tricks && needs.joy > 0.55 && needs.energy > 0.3 { self.state.tricks().collect() } else { Vec::new() };
        all.extend(known.iter().map(|show| (Wish::Show(*show), 0.4 * go / known.len() as f32)));
        if set.does.tricks && needs.joy > 0.55 && needs.energy > 0.4 && needs.food > 0.4 {
            self.stunts(seen, go * (1.0 - 0.9 * old), &mut all);
        }
        // It has just been walking.
        if go > 0.0 && !self.walked {
            self.ways(seen, set, go, &mut all);
        }
        let mut wish = pick(&all, &mut self.dice).unwrap_or(Wish::Sit { secs: 30.0 });
        if shows_off(wish) {
            self.stunt = if let Wish::Show(show) = wish { Some(show) } else { None };
        }
        if let Wish::Show(Show::Stunt(stunt, _)) = wish {
            wish = Wish::Show(Show::Stunt(stunt, self.lands(stunt)));
        }
        self.walked = matches!(wish, Wish::Go { .. });
        self.state.day.climbs += matches!(wish, Wish::Go { place, .. } if matches!(place, Place::Pane(_)) && Some(place) != seen.place) as u32;
        wish
    }

    /// What it could show off with where it is, but not the same twice.
    fn stunts(&self, seen: &Seen, go: f32, all: &mut Vec<(Wish, f32)>) {
        let Some(l) = seen.ledges.iter().find(|l| Some(l.place) == seen.place && l.has(seen.at.x)) else { return };
        let aside = (l.right - seen.at.x).max(seen.at.x - l.left) / seen.unit;
        let above = seen.world.screens.get(l.screen).map_or(0.0, |s| l.y - s.all.top) / seen.unit;
        let fits = |s: &Stunt| aside >= s.room().0 && above >= s.room().1;
        let big = Stunt::ALL.into_iter().filter(fits).map(|s| (Show::Stunt(s, Lands::Feet), 0.225));
        let small = [Show::Joy, Show::Whirl, Show::PushUps, Show::Moonwalk, Show::Balance, Show::Juggle].map(|s| (s, 0.14));
        let new = big.chain(small).chain([(Show::Sneeze, 0.10)]).filter(|(show, _)| self.stunt != Some(*show));
        all.extend(new.map(|(show, weight)| (Wish::Show(show), weight * go)));
    }

    /// Whether it works this time, and on what it comes down if not.
    fn lands(&mut self, stunt: Stunt) -> Lands {
        let well = self.dice.roll() < self.state.skill(stunt, self.day);
        self.state.tried(well);
        if well { Lands::Feet } else { pick(&[(Lands::Seat, 1.0), (Lands::Belly, 0.8), (Lands::Head, 0.8)], &mut self.dice).unwrap_or(Lands::Seat) }
    }

    /// Where it could go, near places being more likely than far ones.
    fn ways(&mut self, seen: &Seen, set: &Settings, go: f32, all: &mut Vec<(Wish, f32)>) {
        let (high, off) = (100.0 * seen.unit, 40.0 * seen.unit);
        let on = self.home(seen, set);
        let there: Vec<&Ledge> = seen
            .ledges
            .iter()
            .filter(|l| l.wide() > 1.2 * high && (set.screen.is_empty() || l.screen == on))
            .filter(|l| set.does.climb || matches!(l.place, Place::Floor(_)))
            .filter(|l| !self.avoid.iter().any(|(place, _)| *place == l.place))
            .filter(|l| self.full.as_ref().is_none_or(|(name, _)| seen.world.screens.get(l.screen).is_none_or(|s| s.name != *name)))
            .collect();
        let many = (there.len().max(1) as f32).sqrt();
        for l in there {
            let here = Some(l.place) == seen.place && l.has(seen.at.x);
            let x = if here {
                // Along where it is, up to about eight steps of its height.
                let by = self.dice.between(1.0, 8.0) * high * if self.dice.roll() < 0.5 { -1.0 } else { 1.0 };
                l.within(seen.at.x + by, off)
            } else {
                l.within(seen.at.x + self.dice.about() * 4.0 * high, off)
            };
            let far = (crate::geom::v(x, l.y) - seen.at).len() / high;
            if here && far < 0.6 {
                continue;
            }
            // Up a window is hard for who is old.
            let hard = if !here && matches!(l.place, Place::Pane(_)) { 1.0 - 0.7 * self.old() } else { 1.0 };
            let weight = hard * if here { 1.6 } else { 1.8 / (1.0 + far * 0.12) / many };
            all.push((Wish::Go { place: l.place, x, fast: false }, weight * go));
        }
    }
}

#[cfg(test)]
mod tests;
