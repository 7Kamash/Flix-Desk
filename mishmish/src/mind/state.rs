//! What it keeps from one day to the next: how it is, how old it is, what it
//! has learnt, and what its day was like. It never dies and is never ill, and
//! being away for a week does it no harm.
use crate::wish::{Food, Show, Stunt};
use serde::{Deserialize, Serialize};

pub const HOUR: f32 = 3600.0;

/// What it learns, each with the care it takes: about a week for the last.
pub const TRICKS: [(Show, u32); 5] = [(Show::Bow, 10), (Show::Clap, 25), (Show::Spin, 50), (Show::Flip, 90), (Show::Kiss, 140)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Food,
    Sleep,
    Wash,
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
        Self { needs: Needs::default(), born: 0, at: 0, care: 0, asleep: false, in_bed: false, by_itself: false, day: Day::default(), practice: 0 }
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
    fn pass(&mut self, seconds: f32, asleep: bool) {
        let hours = seconds / HOUR;
        sink(&mut self.food, hours / if asleep { 24.0 } else { 10.0 }, 0.1);
        sink(&mut self.clean, hours / 60.0, 0.15);
        if asleep {
            rise(&mut self.energy, hours / 0.75);
        } else {
            sink(&mut self.energy, hours / 5.0, 0.05);
        }
        // Its mood goes slowly to where the rest of it is.
        let to = 0.35 + 0.4 * self.food.min(self.clean).min(0.8) + 0.2 * self.energy;
        self.joy += (to - self.joy) * (1.0 - (-hours / 3.0).exp());
    }

    /// What it is short of most, if it is short of anything.
    pub fn worst(&self) -> Option<Need> {
        [(Need::Food, self.food), (Need::Sleep, self.energy), (Need::Wash, self.clean), (Need::Play, self.joy)]
            .into_iter()
            .filter(|(_, value)| *value < 0.3)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(need, _)| need)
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
        sink(&mut self.needs.clean, hours / 120.0, 0.5);
        rise(&mut self.needs.energy, hours / 0.75);
        self.asleep = self.in_bed || self.asleep && away as f32 <= 6.0 * HOUR;
        self.at = now;
        (self, away)
    }

    /// The clock may have been put back, or the computer have slept.
    pub fn pass(&mut self, now: i64, resting: bool) {
        let seconds = (now - self.at).clamp(0, 8 * 3600);
        self.at = now;
        self.needs.pass(seconds as f32, resting);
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

    pub fn play(&mut self) {
        self.care += (self.needs.joy < 0.95) as u32 * 2;
        self.day.plays += 1;
        rise(&mut self.needs.joy, 0.2);
        sink(&mut self.needs.energy, 0.04, 0.05);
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

    /// 0 when it is new, 1 after three weeks.
    pub fn grown(&self, day: i64) -> f32 {
        ((self.age(day) - 1) as f32 / 21.0).min(1.0)
    }

    /// How likely it is that this one works: with age and practice more than
    /// at first, but never for certain.
    pub fn skill(&self, stunt: Stunt, day: i64) -> f32 {
        let hard = match stunt { Stunt::Roll => -0.12, Stunt::Wheel => 0.0, Stunt::Front => 0.04, Stunt::Back => 0.10 };
        let tries = self.practice as f32;
        (0.40 + 0.20 * self.grown(day) + 0.28 * tries / (tries + 30.0) - hard).clamp(0.2, 0.92)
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
