//! What it keeps from one day to the next: how it is, how old it is, what it
//! has learnt, and what its day was like. It never dies and is never ill, and
//! being away for a week does it no harm: then its fur is long and dirty, and
//! waits for somebody.
use crate::geom::smooth;
use crate::wish::{Food, Show, Stunt};
use serde::{Deserialize, Serialize};

pub const HOUR: f32 = 3600.0;
/// In so many hours its fur has grown as long as it gets, or is as dirty as it
/// gets, whether the program runs or not.
const GROWS: f32 = 72.0;
/// The days until it is grown up, until it gets old, and until it is as old as
/// it gets. There it stays, until somebody lets it begin anew.
const AGES: [f32; 3] = [4.0, 4.0, 14.0];

/// What it learns, each with the care it takes: about a week for the last.
pub const TRICKS: [(Show, u32); 5] = [(Show::Bow, 10), (Show::Clap, 25), (Show::Spin, 50), (Show::Flip, 90), (Show::Kiss, 140)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Food,
    Sleep,
    Wash,
    /// Its fur is too long.
    Cut,
    Play,
}

/// Each from 0 to 1, and 1 is good.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Needs {
    pub food: f32,
    pub energy: f32,
    pub clean: f32,
    pub joy: f32,
}

/// What happened since it last slept long; its dreams are made of it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Day {
    pub meals: Vec<Food>,
    pub songs: u32,
    pub flights: u32,
    pub climbs: u32,
    pub games: u32,
    pub strokes: u32,
    pub plays: u32,
    pub notices: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct State {
    pub needs: Needs,
    /// How much its fur has grown since it was cut, from 0 to 1.
    pub hair: f32,
    /// The local day, counted since 1970, on which it came. 0: not yet.
    pub born: i64,
    /// Seconds since 1970, when this was last right.
    pub at: i64,
    /// What it got from the person, in small points.
    pub care: u32,
    pub asleep: bool,
    /// The person has put it to bed, in a window of another part. It stays
    /// there until somebody gets it out, also over a restart.
    pub in_bed: bool,
    /// It went there by itself, and gets up by itself.
    pub by_itself: bool,
    pub day: Day,
    /// How often it has tried a somersault or a wheel.
    pub practice: u32,
}

impl Default for Needs {
    fn default() -> Self {
        Self { food: 0.8, energy: 0.9, clean: 1.0, joy: 0.8 }
    }
}

impl Default for State {
    fn default() -> Self {
        Self { needs: Needs::default(), hair: 0.0, born: 0, at: 0, care: 0, asleep: false, in_bed: false, by_itself: false, day: Day::default(), practice: 0 }
    }
}

/// Goes down with time, but not below `low`; what is below already stays.
fn sink(value: &mut f32, by: f32, low: f32) {
    *value = (*value - by).max(value.min(low));
}

fn rise(value: &mut f32, by: f32) {
    *value = (*value + by).clamp(0.0, 1.0);
}

impl Needs {
    fn whole(mut self) -> Self {
        for value in [&mut self.food, &mut self.energy, &mut self.clean, &mut self.joy] {
            *value = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.8 };
        }
        self
    }

    /// Time goes by while the program runs.
    fn pass(&mut self, seconds: f32, asleep: bool, old: f32) {
        let hours = seconds / HOUR;
        sink(&mut self.food, hours / if asleep { 24.0 } else { 10.0 }, 0.1);
        sink(&mut self.clean, hours / GROWS, 0.1);
        if asleep {
            rise(&mut self.energy, hours / 0.75);
        } else {
            sink(&mut self.energy, hours / 5.0 * (1.0 + 1.5 * old), 0.05);
        }
        // Its mood goes slowly to where the rest of it is.
        let to = 0.35 + 0.4 * self.food.min(self.clean).min(0.8) + 0.2 * self.energy;
        self.joy += (to - self.joy) * (1.0 - (-hours / 3.0).exp());
    }

    /// How dirty it looks, from 0 to 1.
    pub fn dirt(&self) -> f32 {
        smooth(0.80, 0.15, self.clean)
    }
}

impl State {
    /// As it is when the program starts, `now` in seconds since 1970, on the
    /// local day `day`. The time it was alone it slept.
    pub fn back(mut self, now: i64, day: i64) -> (State, i64) {
        self.needs = self.needs.whole();
        if self.born <= 0 || self.born > day {
            self.born = day;
        }
        let away = if self.at > 0 { (now - self.at).max(0) } else { 0 };
        let hours = away as f32 / HOUR;
        sink(&mut self.needs.food, hours / 24.0, 0.4);
        sink(&mut self.needs.clean, hours / GROWS, 0.1);
        self.hair = if self.hair.is_finite() { (self.hair + hours / GROWS).clamp(0.0, 1.0) } else { 0.0 };
        rise(&mut self.needs.energy, hours / 0.75);
        self.asleep = self.in_bed || self.asleep && away as f32 <= 6.0 * HOUR;
        self.at = now;
        (self, away)
    }

    /// The clock may have been put back, or the computer have slept.
    pub fn pass(&mut self, now: i64, resting: bool, day: i64) {
        let seconds = (now - self.at).clamp(0, 8 * 3600);
        self.at = now;
        rise(&mut self.hair, seconds as f32 / HOUR / GROWS);
        self.needs.pass(seconds as f32, resting, self.old(day));
    }

    /// What it is short of, the worst first.
    pub fn short(&self) -> Vec<Need> {
        let n = &self.needs;
        let mut all = vec![(Need::Food, n.food), (Need::Sleep, n.energy), (Need::Wash, n.clean), (Need::Cut, 1.0 - self.hair), (Need::Play, n.joy)];
        all.retain(|(_, value)| *value < 0.3);
        all.sort_by(|a, b| a.1.total_cmp(&b.1));
        all.into_iter().map(|(need, _)| need).collect()
    }

    pub fn eat(&mut self, food: Food) {
        // A full one takes a bite out of politeness, and learns nothing by it.
        self.care += (self.needs.food < 0.85) as u32 * 2;
        rise(&mut self.needs.food, 0.3);
        rise(&mut self.needs.joy, 0.08);
        self.day.meals.push(food);
        if self.day.meals.len() > 12 {
            self.day.meals.remove(0);
        }
    }

    pub fn wash(&mut self) {
        self.care += (self.needs.clean < 0.8) as u32 * 3;
        self.needs.clean = 1.0;
        rise(&mut self.needs.joy, 0.05);
    }

    pub fn cut(&mut self) {
        self.care += (self.hair > 0.3) as u32 * 3;
        self.hair = 0.0;
        rise(&mut self.needs.joy, 0.08);
    }

    /// Its first day once more. Who is in bed stays there.
    pub fn anew(&self, day: i64) -> State {
        State { born: day, at: self.at, asleep: self.in_bed, in_bed: self.in_bed, by_itself: self.by_itself, ..State::default() }
    }

    pub fn play(&mut self) {
        self.care += (self.needs.joy < 0.95) as u32 * 2;
        self.day.plays += 1;
        rise(&mut self.needs.joy, 0.2);
        sink(&mut self.needs.energy, 0.04, 0.05);
    }

    /// In the snow, by itself.
    pub fn romp(&mut self) {
        rise(&mut self.needs.joy, 0.06);
        sink(&mut self.needs.energy, 0.01, 0.05);
    }

    pub fn stroke(&mut self) {
        self.care += (self.day.strokes % 5 == 0) as u32;
        self.day.strokes += 1;
        rise(&mut self.needs.joy, 0.06);
    }

    /// Days with you, and the first is 1.
    pub fn age(&self, day: i64) -> u32 {
        (day - self.born).clamp(0, 100_000) as u32 + 1
    }

    /// 0 when it is new, 1 after a few days.
    pub fn grown(&self, day: i64) -> f32 {
        ((self.age(day) - 1) as f32 / AGES[0]).min(1.0)
    }

    /// How old it feels: 0 while it is young, and 1 after two weeks.
    pub fn old(&self, day: i64) -> f32 {
        (((self.age(day) - 1) as f32 - AGES[1]) / (AGES[2] - AGES[1])).clamp(0.0, 1.0)
    }

    /// How likely it is that this one works: grown up and with practice more
    /// than at first, but never for certain, and less when it is old.
    pub fn skill(&self, stunt: Stunt, day: i64) -> f32 {
        let hard = match stunt { Stunt::Roll => -0.12, Stunt::Wheel => 0.0, Stunt::Front => 0.04, Stunt::Back => 0.10 };
        let tries = self.practice as f32;
        (0.40 + 0.20 * self.grown(day) + 0.28 * tries / (tries + 30.0) - 0.25 * self.old(day) - hard).clamp(0.2, 0.92)
    }

    /// It has tried one, and is proud if that went well.
    pub fn tried(&mut self, well: bool) {
        self.practice = self.practice.saturating_add(1);
        rise(&mut self.needs.joy, if well { 0.01 } else { 0.0 });
    }

    pub fn tricks(&self) -> impl Iterator<Item = Show> + '_ {
        TRICKS.into_iter().filter(|(_, care)| self.care >= *care).map(|(trick, _)| trick)
    }
}
