//! The small pictures above it: what it dreams of, which is mostly of what its
//! day was like, and rarely what it thinks of while it is awake.
use super::state::Day;
use crate::geom::Dice;
use crate::wish::Food;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Thought {
    /// It ate that, or would like to.
    Food(Food),
    Music,
    /// It was thrown, and in the dream it can fly.
    Flying,
    /// It climbed windows: in the dream they are mountains.
    Mountain,
    Game,
    /// It was stroked.
    Heart,
    Ball,
    Letter,
    /// Nothing much happened.
    Stars,
    Sheep,
    /// It would like to be washed.
    Bath,
    /// Its fur is too long.
    Scissors,
    /// It is late.
    Moon,
    /// The battery is nearly empty.
    Battery,
    /// It is time to pray.
    Mosque,
}

pub fn dream(day: &Day, dice: &mut Dice, last: Option<Thought>) -> Thought {
    let mut all = vec![(Thought::Stars, 1.0f32), (Thought::Sheep, 1.0)];
    if !day.meals.is_empty() {
        let which = (dice.roll() * day.meals.len() as f32) as usize;
        all.push((Thought::Food(day.meals[which.min(day.meals.len() - 1)]), day.meals.len() as f32));
    }
    let seen = [
        (Thought::Music, day.songs),
        (Thought::Flying, day.flights),
        (Thought::Mountain, day.climbs),
        (Thought::Game, day.games * 2),
        (Thought::Heart, day.strokes),
        (Thought::Ball, day.plays * 2),
        (Thought::Letter, day.notices),
    ];
    // Much of one thing is not all there is to dream of.
    all.extend(seen.iter().filter(|(_, times)| *times > 0).map(|(what, times)| (*what, 1.0 + (*times as f32).min(5.0))));
    all.retain(|(what, _)| Some(*what) != last);
    super::pick(&all, dice).unwrap_or(Thought::Stars)
}
