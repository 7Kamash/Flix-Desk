//! How it gets from where it is to where it wants to be: on foot, by a leap,
//! up the side of a window, or below the screens to another one. Only the next
//! part of the way: at its end it looks again, for windows move meanwhile.
use super::motion::{Act, HALF, ROOM};
use crate::geom::{v, V2};
use crate::world::{Ledge, Place, Screen, World};

/// How high and how far it can leap, and how high to catch a window, in units.
const UP: f32 = 185.0;
const FAR: f32 = 210.0;
const CATCH: f32 = 340.0;
/// How far its middle is from the side it climbs.
pub use super::moves::ASIDE;

/// The next part of the way from `at` on `from` to `x` on `to`, `u` being the
/// pixels of a unit. None if there is no way.
pub fn route(world: &World, from: Place, at: V2, (to, x): (Place, f32), fast: bool, u: f32) -> Option<Vec<Act>> {
    let here = piece(world, from, at.x, u)?;
    let there = piece(world, to, x, u)?;
    let x = there.within(x, HALF * u * 0.6);
    let walk = |to: f32| Act::Walk { to, fast };
    if here.place == there.place && here.left == there.left {
        return Some(vec![walk(x)]);
    }
    if here.screen != there.screen {
        return across(world, &here, &there, at.x, x, u).map(|leg| leg.into_iter().map(|a| if let Act::Walk { to, .. } = a { walk(to) } else { a }).collect());
    }
    if let (Place::Pane(_), Place::Floor(_)) = (here.place, there.place) {
        return down(world, &here, at.x, x, u);
    }
    if let Some((start, end)) = leap(&here, &there, x, at.x, u) {
        return Some(vec![walk(start), Act::Leap { to: v(end, there.y), place: there.place }]);
    }
    match (here.place, there.place) {
        // Down first, and then up again.
        (Place::Pane(_), _) => down(world, &here, at.x, x, u),
        (Place::Floor(_), Place::Pane(_)) => climb(world, &here, &there, at.x, u).map(|(start, id, side)| vec![walk(start), Act::Climb { pane: id, side }]),
        _ => None,
    }
}

/// The free piece of a ledge that `x` is on, or the nearest one.
pub fn piece(world: &World, place: Place, x: f32, u: f32) -> Option<Ledge> {
    match place {
        Place::Floor(i) => world.floor(i),
        Place::Pane(_) => {
            let far = |l: &Ledge| (l.left - x).max(x - l.right).max(0.0);
            world.ledges(|_: &Screen| ROOM * u).into_iter().filter(|l| l.place == place && l.wide() > HALF * u * 1.4).min_by(|a, b| far(a).total_cmp(&far(b)))
        }
    }
}

/// Where it takes off and where it lands, if one leap is enough.
fn leap(here: &Ledge, there: &Ledge, x: f32, at: f32, u: f32) -> Option<(f32, f32)> {
    let rise = (here.y - there.y) / u;
    let off = HALF * u * 0.8;
    // Straight up or down where the two are above each other, else from the
    // nearest place to the nearest.
    let end = there.within(x.clamp(here.left.min(here.right), here.right), off);
    let end = if there.has(at) && (x - at).abs() > FAR * u { there.within(at, off) } else { end };
    let start = here.within(end, off * 0.6);
    let far = (end - start).abs() / u;
    let reach = if rise > 0.0 { FAR * (1.0 - rise / (UP * 1.6)) } else { FAR - rise * 0.35 };
    (rise <= UP && far <= reach).then_some((start, end))
}

/// From a window to the floor below it, past the nearer end or in front of it.
fn down(world: &World, here: &Ledge, at: f32, x: f32, u: f32) -> Option<Vec<Act>> {
    let floor = world.floor(here.screen)?;
    let end = if (x - here.left).abs() < (x - here.right).abs() { here.left } else { here.right };
    let side = if end == here.left { -1.0 } else { 1.0 };
    let beyond = end + side * 34.0 * u;
    let (start, land) = if (end - at).abs() < 170.0 * u && beyond > floor.left + HALF * u && beyond < floor.right - HALF * u { (end - side * 14.0 * u, beyond) } else { (at, at) };
    Some(vec![Act::Walk { to: start, fast: false }, Act::Leap { to: v(land, floor.y), place: floor.place }])
}

/// From where on the floor it can climb the window, and on which side of it:
/// -1 is left.
fn climb(world: &World, here: &Ledge, there: &Ledge, at: f32, u: f32) -> Option<(f32, isize, f32)> {
    let Place::Pane(id) = there.place else { return None };
    let p = world.pane(id)?.at;
    let feet = caught(p.bottom, here.y, u);
    if here.y - feet > CATCH * u {
        return None;
    }
    let mut sides = [-1.0, 1.0];
    if (at - p.right).abs() < (at - p.left).abs() {
        sides = [1.0, -1.0];
    }
    sides.into_iter().find_map(|side| {
        let edge = if side < 0.0 { p.left } else { p.right };
        let start = edge + side * ASIDE * u;
        let free = start - HALF * u > here.left && start + HALF * u < here.right;
        // All of the way up has to be seen, and the corner where it gets on.
        let seen = |y: f32| !world.covered(id, v(edge - side * 3.0, y));
        let up = (0..8).all(|i| seen(p.top + 2.0 + (feet - 50.0 * u - p.top).max(0.0) * i as f32 / 7.0));
        // From there it has to get to where it wants to be.
        let on = edge - side * HALF * u;
        let corner = world.edge(id, on, |_| ROOM * u).is_some_and(|l| l.left == there.left || leap(&l, there, on, on, u).is_some());
        (free && up && corner).then_some((start, id, side))
    })
}

/// Where its feet are when it has caught the side of a window that ends there.
pub fn caught(bottom: f32, floor: f32, u: f32) -> f32 {
    (bottom + 22.0 * u).min(floor - 12.0 * u)
}

/// To another screen: over the border where they lie beside each other, else
/// away below this one and up again on that one, below where it wants to be.
fn across(world: &World, here: &Ledge, there: &Ledge, at: f32, x: f32, u: f32) -> Option<Vec<Act>> {
    let Place::Floor(from) = here.place else { return down(world, here, at, at, u) };
    let floor = world.floor(there.screen)?;
    for side in [-1.0f32, 1.0] {
        let end = if side < 0.0 { here.left } else { here.right };
        let meets = world.beside(from, side, here.y - 10.0) == Some(there.screen);
        if meets && ((here.y - floor.y) / u).abs() < UP {
            return Some(vec![Act::Walk { to: end - side * 16.0 * u, fast: false }, Act::Leap { to: v(end + side * 34.0 * u, floor.y), place: floor.place }]);
        }
    }
    Some(vec![Act::Leave, Act::Come { screen: there.screen, x: floor.within(x, HALF * u) }])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::tests::{desk, screen};
    use crate::world::rect;

    const FLOOR: Place = Place::Floor(0);

    fn way(world: &World, from: Place, at: V2, to: (Place, f32)) -> Option<Vec<Act>> {
        route(world, from, at, to, false, 1.4)
    }

    #[test]
    fn on_the_same_floor_it_walks() {
        let world = desk(&[]);
        assert_eq!(way(&world, FLOOR, v(300.0, 1392.0), (FLOOR, 900.0)), Some(vec![Act::Walk { to: 900.0, fast: false }]));
        let Some(end) = way(&world, FLOOR, v(300.0, 1392.0), (FLOOR, 9000.0)) else { panic!() };
        assert!(matches!(end[0], Act::Walk { to, .. } if to < 2560.0 && to > 2500.0), "it stays on the screen: {end:?}");
    }

    #[test]
    fn onto_a_low_window_it_leaps_and_a_high_one_it_climbs() {
        let low = desk(&[(7, rect(600.0, 1180.0, 1500.0, 1380.0))]);
        let acts = way(&low, FLOOR, v(700.0, 1392.0), (Place::Pane(7), 900.0)).unwrap();
        assert!(matches!(acts[1], Act::Leap { place: Place::Pane(7), to } if to.y == 1180.0), "{acts:?}");
        let high = desk(&[(7, rect(600.0, 500.0, 1500.0, 1300.0))]);
        let acts = way(&high, FLOOR, v(700.0, 1392.0), (Place::Pane(7), 900.0)).unwrap();
        assert_eq!(acts[1], Act::Climb { pane: 7, side: -1.0 }, "the nearer side");
        let acts = way(&high, FLOOR, v(1900.0, 1392.0), (Place::Pane(7), 900.0)).unwrap();
        assert_eq!(acts[1], Act::Climb { pane: 7, side: 1.0 });
    }

    #[test]
    fn it_takes_the_side_that_is_free_or_none() {
        let window = rect(600.0, 500.0, 1500.0, 1300.0);
        let left = (1, rect(300.0, 400.0, 900.0, 900.0));
        let acts = way(&desk(&[left, (7, window)]), FLOOR, v(400.0, 1392.0), (Place::Pane(7), 1200.0)).unwrap();
        assert_eq!(acts[1], Act::Climb { pane: 7, side: 1.0 }, "the left one is covered");
        let right = (2, rect(1400.0, 400.0, 1900.0, 1200.0));
        assert_eq!(way(&desk(&[left, right, (7, window)]), FLOOR, v(400.0, 1392.0), (Place::Pane(7), 1200.0)), None);
        assert_eq!(way(&desk(&[(7, rect(600.0, 200.0, 1500.0, 600.0))]), FLOOR, v(700.0, 1392.0), (Place::Pane(7), 900.0)), None, "too high to catch");
        assert_eq!(way(&desk(&[]), FLOOR, v(700.0, 1392.0), (Place::Pane(7), 900.0)), None, "it isn't there anymore");
        // Between two that are in front of it there is a place, but no way.
        let between = desk(&[(1, rect(700.0, 300.0, 1000.0, 1000.0)), (2, rect(1700.0, 300.0, 2000.0, 1000.0)), (7, rect(500.0, 500.0, 2300.0, 1200.0))]);
        assert_eq!(way(&between, FLOOR, v(300.0, 1392.0), (Place::Pane(7), 1350.0)), None);
        assert!(way(&between, FLOOR, v(300.0, 1392.0), (Place::Pane(7), 600.0)).is_some());
    }

    #[test]
    fn down_from_a_window_it_leaps_past_the_end_or_in_front_of_it() {
        let world = desk(&[(7, rect(600.0, 500.0, 2300.0, 1300.0))]);
        let near = way(&world, Place::Pane(7), v(700.0, 500.0), (FLOOR, 100.0)).unwrap();
        assert!(matches!(near[1], Act::Leap { to, place: Place::Floor(0) } if to.x < 600.0 && to.y == 1392.0), "{near:?}");
        let middle = way(&world, Place::Pane(7), v(1400.0, 500.0), (FLOOR, 1400.0)).unwrap();
        assert!(matches!(middle[1], Act::Leap { to, .. } if (to.x - 1400.0).abs() < 1.0), "{middle:?}");
    }

    #[test]
    fn to_another_screen_over_the_border_or_below_it() {
        let mut world = desk(&[]);
        world.screens.push(screen("beside", rect(2560.0, 0.0, 5120.0, 1440.0), 1.0));
        world.screens.push(screen("above", rect(0.0, -1080.0, 1920.0, 0.0), 1.0));
        let acts = way(&world, FLOOR, v(2000.0, 1392.0), (Place::Floor(1), 3000.0)).unwrap();
        assert!(matches!(acts[1], Act::Leap { to, place: Place::Floor(1) } if to.x > 2560.0), "{acts:?}");
        assert!(matches!(way(&world, FLOOR, v(2000.0, 1392.0), (Place::Floor(2), 500.0)).unwrap()[..], [Act::Leave, Act::Come { screen: 2, x: 500.0 }]));
    }
}
