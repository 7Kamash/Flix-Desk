use super::*;
use crate::geom::v;
use crate::settings::Does;
use crate::world::{rect, Pane, Screen};

/// A body that does what it is told, and takes a likely time for it.
struct Life {
    mind: Mind,
    set: Settings,
    world: World,
    place: Option<Place>,
    at: V2,
    busy_until: f64,
    held: bool,
    bed: Option<crate::world::Rect>,
    now: f64,
    hour: f64,
    did: Vec<(f64, Wish)>,
    thoughts: Vec<Thought>,
}

impl Life {
    fn new(state: State, set: Settings, seed: u64) -> Life {
        let screen = |name: &str, left: f32| Screen { name: name.into(), all: rect(left, 0.0, left + 2560.0, 1440.0), floor: 1392.0, scale: 1.0, main: left == 0.0 };
        let world = World { screens: vec![screen("one", 0.0), screen("two", 2560.0)], panes: vec![Pane { id: 7, at: rect(600.0, 700.0, 1600.0, 1200.0) }], bins: Default::default() };
        Life { mind: Mind::new(state, seed), set, world, place: None, at: v(500.0, 1392.0), busy_until: 0.0, held: false, bed: None, now: 50.0, hour: 10.0, did: Vec::new(), thoughts: Vec::new() }
    }

    fn with<T>(&mut self, ask: impl FnOnce(&mut Mind, &Seen, &Settings) -> T) -> T {
        let ledges = self.world.ledges(|_| 150.0);
        let seen = Seen {
            world: &self.world,
            ledges: &ledges,
            place: self.place,
            at: self.at,
            unit: 1.4,
            busy: self.now < self.busy_until,
            held: self.held,
            pointer: v(1000.0, 300.0),
            bed: self.bed,
            now: self.now,
            clock: 1_800_000_000 + self.now as i64,
            hour: ((self.hour + self.now / 3600.0) % 24.0) as f32,
        };
        ask(&mut self.mind, &seen, &self.set)
    }

    fn doing(&mut self, wish: Option<Wish>) -> Option<Wish> {
        let wish = wish?;
        self.did.push((self.now, wish));
        let secs = match wish {
            Wish::Stand { secs } | Wish::Sit { secs } => secs,
            Wish::Go { place, x, .. } => {
                let ledge = self.world.ledges(|_| 150.0).into_iter().find(|l| l.place == place && l.has(x)).expect("a place that is there");
                (self.place, self.at) = (Some(place), v(x, ledge.y));
                8.0
            }
            Wish::Come { screen, x } => {
                (self.place, self.at) = (Some(Place::Floor(screen)), v(x, self.world.screens[screen].floor));
                2.0
            }
            Wish::Leave | Wish::Bed { .. } => {
                self.place = None;
                2.0
            }
            Wish::Out { .. } => {
                self.place = Some(Place::Floor(0));
                2.0
            }
            Wish::Dance { .. } | Wish::Sleep => 0.0,
            Wish::Show(_) | Wish::Peek { .. } => 3.0,
            Wish::Dive => 20.0,
        };
        self.busy_until = self.now + secs as f64;
        Some(wish)
    }

    fn event(&mut self, event: Event) -> Option<Wish> {
        let wish = self.with(|m, s, set| m.event(&event, s, set));
        self.doing(wish)
    }

    fn felt(&mut self, felt: Felt) -> Option<Wish> {
        let wish = self.with(|m, s, set| m.felt(felt, s, set));
        self.doing(wish)
    }

    fn step(&mut self) -> Option<Wish> {
        let wish = self.with(|m, s, set| m.step(s, set));
        self.doing(wish)
    }

    /// Lives on for so many hours, and gives what it did.
    fn live(&mut self, hours: f64) -> Vec<Wish> {
        let (end, from) = (self.now + hours * 3600.0, self.did.len());
        while self.now < end {
            if self.now >= self.busy_until && self.busy_until > 0.0 {
                self.busy_until = 0.0;
                self.felt(Felt::Done);
            }
            self.step();
            if let Some(t) = self.mind.thought().filter(|t| self.thoughts.last() != Some(t)) {
                self.thoughts.push(t);
            }
            self.now += if self.did.last().is_some_and(|(_, w)| *w == Wish::Sleep) { 5.0 } else { 1.0 };
        }
        self.did[from..].iter().map(|(_, wish)| *wish).collect()
    }

    /// Past its arrival.
    fn there(state: State, set: Settings, seed: u64) -> Life {
        let mut life = Life::new(state, set, seed);
        life.live(0.02);
        life
    }
}

fn usual(seed: u64) -> Life {
    Life::there(State::default(), Settings::default(), seed)
}

#[test]
fn it_comes_and_says_hello() {
    let mut life = Life::new(State::default(), Settings::default(), 1);
    let did = life.live(0.01);
    assert!(matches!(did[..2], [Wish::Come { screen: 0, .. }, Wish::Show(Show::Wave)]), "{did:?}");
}

#[test]
fn a_day_has_a_bit_of_everything() {
    let mut life = usual(2);
    let did = life.live(13.0);
    for (what, there) in [
        ("sit", did.iter().any(|w| matches!(w, Wish::Sit { .. }))),
        ("walk", did.iter().any(|w| matches!(w, Wish::Go { place: Place::Floor(0), .. }))),
        ("climb", did.iter().any(|w| matches!(w, Wish::Go { place: Place::Pane(7), .. }))),
        ("sleep", did.contains(&Wish::Sleep)),
        ("wake", did.contains(&Wish::Show(Show::Stretch))),
        ("think", did.contains(&Wish::Show(Show::Think))),
        ("dream", !life.thoughts.is_empty()),
        ("nothing it has not learnt", !did.iter().any(|w| matches!(w, Wish::Show(Show::Flip | Show::Kiss)))),
    ] {
        assert!(there, "{what}");
    }
    let walks = did.iter().filter(|w| matches!(w, Wish::Go { .. })).count();
    assert!((40..500).contains(&walks), "mostly it rests: {walks}");
}

#[test]
fn two_weeks_alone_do_it_no_harm_and_it_does_not_beg() {
    let mut life = usual(3);
    let did = life.live(24.0 * 14.0);
    let needs = life.mind.state().needs;
    assert!(needs.food >= 0.05 && needs.clean >= 0.1 && needs.joy > 0.2, "{needs:?}");
    let asked = life.thoughts.iter().filter(|t| matches!(t, Thought::Food(_) | Thought::Bath | Thought::Scissors | Thought::Ball)).count();
    assert!((5..14 * 24).contains(&asked), "{asked}");
    assert!(did.contains(&Wish::Sleep) && life.mind.age() == 15 && life.mind.grown() > 0.5);
}

#[test]
fn at_night_it_sleeps() {
    let mut life = usual(4);
    life.hour = 22.0;
    life.live(3.5);
    assert!(life.mind.state().asleep);
    life.live(4.0);
    assert!(life.mind.state().asleep, "it does not get up at five");
    life.live(3.0);
    assert!(!life.mind.state().asleep, "but it does at eight");
}

#[test]
fn at_night_it_sleeps_in_its_bed_until_the_morning() {
    let mut life = usual(4);
    life.bed = Some(rect(1200.0, 0.0, 1340.0, 36.0));
    life.hour = 22.0;
    life.live(3.5);
    let state = life.mind.state();
    assert!(state.in_bed && state.by_itself && state.asleep);
    // It is after half past one, and it gets up at seven.
    let rises = life.mind.quiet_until(&life.set) / 3600.0;
    assert!(((life.hour + rises) % 24.0 - 7.0).abs() < 0.05, "{rises}");
    life.live(7.0);
    let state = life.mind.state();
    assert!(!state.in_bed && !state.by_itself && !state.asleep);
    assert!(life.did.iter().any(|(_, w)| matches!(w, Wish::Out { .. })));
    // Who may not sleep gets up at once.
    life.hour += 12.0;
    life.live(4.0);
    assert!(life.mind.state().in_bed);
    life.set.does.sleep = false;
    life.live(0.002);
    assert!(!life.mind.state().in_bed);
}

#[test]
fn who_comes_back_finds_it_well() {
    let old = State { needs: Needs { food: 0.7, energy: 0.1, clean: 0.8, joy: 0.6 }, born: 1, at: 1_700_000_000, asleep: true, ..State::default() };
    let life = Life::there(old, Settings::default(), 5);
    let state = life.mind.state();
    assert!((state.needs.food - 0.4).abs() < 0.02 && state.needs.energy > 0.98 && (state.needs.clean - 0.1).abs() < 0.02 && state.hair == 1.0 && !state.asleep, "{state:?}");
    assert_eq!(life.mind.grown(), 1.0);
    let low = State { needs: Needs { food: 0.2, ..Needs::default() }, at: 1_700_000_000, ..State::default() };
    assert_eq!(low.back(1_800_000_000, 20_833).0.needs.food, 0.2, "nor is it better for having been left");
}

#[test]
fn a_file_with_anything_in_it_is_read() {
    let state: State = serde_json::from_str(r#"{ "needs": { "food": 40, "energy": -3 }, "care": 25, "born": 99999999 }"#).unwrap();
    let life = Life::there(state, Settings::default(), 6);
    let state = life.mind.state();
    assert!(state.needs.food > 0.98 && state.needs.energy < 0.02 && life.mind.age() == 1);
    assert_eq!(state.tricks().collect::<Vec<_>>(), [Show::Bow, Show::Clap]);
    assert_eq!(serde_json::from_str::<State>(&serde_json::to_string(state).unwrap()).unwrap(), *state);
}

#[test]
fn a_message_brings_it_to_the_glass_once() {
    let mut life = usual(7);
    assert_eq!(life.event(Event::Notification), Some(Wish::Show(Show::Knock)));
    life.now += 5.0;
    assert_eq!(life.event(Event::Notification), None);
    life.now += 60.0;
    assert_eq!(life.event(Event::Notification), Some(Wish::Show(Show::Knock)));
    life.now += 60.0;
    life.set.does.knock = false;
    assert_eq!(life.event(Event::Notification), None);
    assert_eq!(life.mind.state().day.notices, 4);
}

#[test]
fn a_game_has_the_screen_to_itself() {
    let mut life = usual(8);
    assert_eq!(life.event(Event::FullScreen { screen: Some("one".into()), game: true }), Some(Wish::Leave));
    let did = life.live(6.0);
    assert!(did.iter().all(|w| matches!(w, Wish::Peek { screen: 0, .. })), "{did:?}");
    assert!((14..=45).contains(&did.len()), "{}", did.len());
    assert!(life.with(|m, s, set| m.quiet_until(set) > s.now));
    for event in [Event::Notification, Event::Music { playing: true, tempo: None }, Event::Prayer { name: String::new() }, Event::Feed { food: Food::Milk }, Event::Call { at: None }, Event::Battery { percent: 3, charging: false }] {
        assert_eq!(life.event(event.clone()), None, "{event:?}");
    }
    assert_eq!(life.event(Event::Music { playing: false, tempo: None }), None);
    life.event(Event::FullScreen { screen: None, game: false });
    life.busy_until = 0.0;
    assert!(matches!(life.step(), Some(Wish::Come { screen: 0, .. })));
}

#[test]
fn it_comes_to_the_point_it_is_called_to() {
    let mut life = usual(8);
    for x in [420, 1500, 900] {
        // Wherever the pointer is by now.
        let wish = life.event(Event::Call { at: Some([x, 1390]) });
        assert!(matches!(wish, Some(Wish::Go { place: Place::Floor(0), x: to, fast: true }) if to == x as f32), "{wish:?}");
    }
}

#[test]
fn it_comes_to_the_screen_it_is_called_to() {
    let mut life = usual(8);
    // The second screen stands on top of the first.
    life.world.screens[1].all = rect(1500.0, -1235.0, 3700.0, 0.0);
    life.world.screens[1].floor = -48.0;
    life.world.panes.clear();
    (life.place, life.at) = (Some(Place::Floor(1)), v(2000.0, -48.0));
    let wish = life.event(Event::Call { at: Some([1700, 60]) });
    assert!(matches!(wish, Some(Wish::Go { place: Place::Floor(0), x, .. }) if x == 1700.0), "{wish:?}");
    let wish = life.event(Event::Call { at: Some([1900, -700]) });
    assert!(matches!(wish, Some(Wish::Go { place: Place::Floor(1), x, .. }) if x == 1900.0), "{wish:?}");
}

#[test]
fn without_looking_in_there_is_nothing_to_wait_for() {
    let mut life = usual(9);
    life.set.does.peek = false;
    life.event(Event::FullScreen { screen: Some("one".into()), game: false });
    assert!(life.live(5.0).is_empty());
    assert_eq!(life.with(|m, _, set| m.quiet_until(set)), f64::INFINITY);
}

#[test]
fn a_film_on_the_other_screen_does_not_send_it_away() {
    let mut life = usual(10);
    assert_eq!(life.event(Event::FullScreen { screen: Some("two".into()), game: false }), None);
    let did = life.live(5.0);
    assert!(!did.iter().any(|w| matches!(w, Wish::Leave | Wish::Go { place: Place::Floor(1), .. })), "and it does not walk into it");
    assert_eq!(life.event(Event::FullScreen { screen: Some("two".into()), game: true }), Some(Wish::Leave), "a game does");
}

#[test]
fn it_dances_while_music_plays() {
    let mut life = usual(11);
    assert_eq!(life.event(Event::Music { playing: true, tempo: Some(96.0) }), Some(Wish::Dance { tempo: 96.0 }));
    let did = life.live(0.2);
    assert!(did.iter().all(|w| matches!(w, Wish::Dance { .. } | Wish::Sit { .. })) && did.len() > 4, "with a rest now and then: {did:?}");
    while !matches!(life.did.last(), Some((_, Wish::Dance { .. }))) {
        life.live(0.001);
    }
    assert!(matches!(life.event(Event::Music { playing: false, tempo: None }), Some(Wish::Stand { .. })));
    assert_eq!(life.mind.state().day.songs, 1);
}

#[test]
fn it_hears_how_fast_a_song_is() {
    let mut life = usual(12);
    life.event(Event::Music { playing: true, tempo: None });
    let mut tempo = 0.0;
    for _ in 0..20 {
        life.now += 60.0 / 92.0;
        if let Some(Wish::Dance { tempo: t }) = life.event(Event::Beat { strength: 0.8 }) {
            tempo = t;
        }
    }
    assert!((tempo - 92.0).abs() < 2.0, "{tempo}");
}

#[test]
fn the_hand_comes_before_everything() {
    let mut life = usual(13);
    assert_eq!(life.event(Event::Sleep), Some(Wish::Sleep));
    life.felt(Felt::Lifted);
    life.held = true;
    assert!(!life.mind.state().asleep);
    assert_eq!((life.event(Event::Notification), life.step()), (None, None));
    life.held = false;
    life.felt(Felt::Thrown);
    assert_eq!(life.felt(Felt::Landed { hard: true }), Some(Wish::Show(Show::Shake)));
    assert_eq!(life.mind.state().day.flights, 1);
}

#[test]
fn it_likes_to_be_stroked_and_not_to_be_poked_for_ever() {
    let mut life = usual(14);
    let said: Vec<Wish> = (1..100).filter_map(|n| life.felt(Felt::Stroked { secs: n as f32 * 0.1 })).collect();
    assert_eq!(said, [Wish::Show(Show::Love)]);
    let pokes: Vec<Wish> = (0..7).filter_map(|_| life.felt(Felt::Poked)).collect();
    assert_eq!((pokes.len(), pokes[6]), (7, Wish::Show(Show::Sulk)));
}

#[test]
fn it_stays_where_it_is_sent() {
    let mut life = Life::there(State::default(), Settings { screen: "two".into(), ..Settings::default() }, 15);
    assert!(life.live(10.0).iter().all(|w| !matches!(w, Wish::Go { place: Place::Floor(0) | Place::Pane(_), .. })));
    life.set.screen = "main".into();
    let did = life.live(0.1);
    assert!(did.contains(&Wish::Leave) && did.iter().any(|w| matches!(w, Wish::Come { screen: 0, .. })), "{did:?}");
}

#[test]
fn what_it_may_not_do_it_does_not() {
    let none = Does { walk: false, climb: false, watch: false, knock: false, dance: false, peek: false, sleep: false, dream: false, think: false, remind: false, bring: false, paper: false, tricks: false, slip: false, note: false };
    let mut life = Life::there(State::default(), Settings { does: none, ..Settings::default() }, 16);
    for event in [Event::Notification, Event::Music { playing: true, tempo: None }, Event::Prayer { name: String::new() }, Event::Battery { percent: 5, charging: false }] {
        assert_eq!(life.event(event), None);
    }
    let did = life.live(30.0);
    assert!(did.iter().all(|w| matches!(w, Wish::Stand { .. } | Wish::Sit { .. } | Wish::Show(_)) && !matches!(w, Wish::Show(Show::Think | Show::Rummage(_) | Show::Fold(_)))));
    assert!(life.thoughts.is_empty());
}

#[test]
fn what_is_switched_off_ends_at_once() {
    let mut life = usual(31);
    life.live(0.002);
    life.mind.state.needs.energy = 0.4;
    life.event(Event::Sleep);
    life.live(0.05);
    assert!(life.mind.state().asleep);
    life.set.does.sleep = false;
    assert_eq!(life.live(0.001).first(), Some(&Wish::Show(Show::Stretch)));
    assert!(!life.mind.state().asleep);
    // Whoever puts it to sleep by hand means that, all the same.
    life.event(Event::Sleep);
    life.live(0.05);
    assert!(life.mind.state().asleep);
    life.event(Event::Wake);

    (life.place, life.at) = (Some(Place::Pane(7)), v(900.0, 700.0));
    life.live(0.0005);
    (life.place, life.at) = (Some(Place::Pane(7)), v(900.0, 700.0));
    life.busy_until = life.now + 90.0;
    life.set.does.climb = false;
    assert!(matches!(life.live(0.001).first(), Some(Wish::Go { place: Place::Floor(0), .. })));

    life.live(0.005);
    life.event(Event::Papers);
    assert!(matches!(life.live(0.001).last(), Some(Wish::Show(Show::Rummage(_)))));
    life.set.does.paper = false;
    assert!(!life.live(0.02).iter().any(|w| matches!(w, Wish::Show(Show::Fold(_)))));
}

#[test]
fn where_there_is_no_way_it_does_not_try_again_at_once() {
    let mut life = usual(17);
    life.set.activity = 100;
    let to = |w: &Wish| matches!(w, Wish::Go { place: Place::Pane(7), .. });
    while !life.did.last().is_some_and(|(_, w)| to(w)) {
        life.live(0.002);
    }
    life.felt(Felt::Failed);
    life.place = Some(Place::Floor(0));
    life.at = v(500.0, 1392.0);
    assert!(!life.live(0.045).iter().any(to));
    assert!(life.live(2.0).iter().any(to));
}

#[test]
fn it_goes_to_the_bin_for_paper_and_folds_something() {
    let mut life = usual(22);
    life.world.bins.bin = Some(rect(2500.0, 1266.0, 2530.0, 1296.0));
    assert!(!life.with(|m, s, set| m.wants_bins(s.now, set)), "nobody has to know that yet");
    assert!(matches!(life.event(Event::Papers), Some(Wish::Stand { .. })));
    assert!(life.with(|m, s, set| m.wants_bins(s.now, set)));
    let did = life.live(0.02);
    let from = did.iter().position(|w| matches!(w, Wish::Go { .. })).unwrap();
    assert!(matches!(did[from..from + 3], [Wish::Go { place: Place::Floor(0), x, fast: true }, Wish::Show(Show::Rummage(Bin::There)), Wish::Show(Show::Fold(_))] if (2440.0..2490.0).contains(&x)), "{did:?}");
    let finds = |life: &mut Life| {
        life.busy_until = 0.0;
        life.event(Event::Papers);
        let did = life.live(0.02);
        did.iter().rev().find_map(|w| if let Wish::Show(Show::Rummage(bin)) = w { Some(*bin) } else { None }).expect("it looks for paper")
    };
    // Behind a window it is of no use, but any folder does as well.
    life.world.panes.push(Pane { id: 8, at: rect(2300.0, 900.0, 2560.0, 1392.0) });
    assert_eq!(finds(&mut life), Bin::Own);
    life.world.bins.folders = vec![rect(2400.0, 1000.0, 2448.0, 1048.0), rect(20.0, 90.0, 68.0, 138.0)];
    assert_eq!(finds(&mut life), Bin::Folder(1), "one that can be seen");
    // On most desktops the bin is high up on the left.
    life.world.bins.bin = Some(rect(20.0, 10.0, 68.0, 58.0));
    assert_eq!(finds(&mut life), Bin::There);
    life.set.does.climb = false;
    assert_eq!(finds(&mut life), Bin::Own, "without climbing it stays below");
}

#[test]
fn now_and_then_it_plays_with_paper_and_never_folds_the_same_twice() {
    let mut life = usual(23);
    life.set.look.clothes = crate::clothes::Outfit::Winter.clothes();
    let did = life.live(9.0);
    let bins = did.iter().filter(|w| matches!(w, Wish::Show(Show::Rummage(_)))).count();
    assert!((10..70).contains(&bins), "{bins} times");
    let folded: Vec<Paper> = did.iter().filter_map(|w| if let Wish::Show(Show::Fold(paper)) = w { Some(*paper) } else { None }).collect();
    assert!(folded.windows(2).all(|two| two[0] != two[1]));
    let missing: Vec<Paper> = Paper::ALL.into_iter().filter(|p| !folded.contains(p)).collect();
    assert_eq!(missing, [Paper::Hat], "it has a hat on already");
}

#[test]
fn it_looks_in_from_the_side_when_it_is_asked_to() {
    let mut life = usual(24);
    assert!(matches!(life.event(Event::Peek), Some(Wish::Peek { screen: 0, .. })));
    let did = life.live(0.01);
    assert!(matches!(did[0], Wish::Come { screen: 0, .. }), "and it is back: {did:?}");
    life.event(Event::FullScreen { screen: Some("one".into()), game: true });
    life.live(0.01);
    assert_eq!(life.event(Event::Peek), None);
    assert!(matches!(life.step(), Some(Wish::Peek { .. })), "in a game it does so at the next step");
}

#[test]
fn it_learns_by_care_and_not_by_too_much_of_it() {
    let mut state = State::default();
    for _ in 0..50 {
        state.eat(Food::Cookie);
        state.wash();
    }
    assert!(state.care <= 6 && state.day.meals.len() == 12, "{}", state.care);
}

#[test]
fn lively_or_not() {
    let walks = |activity| Life::there(State::default(), Settings { activity, ..Settings::default() }, 18).live(10.0).iter().filter(|w| matches!(w, Wish::Go { .. })).count();
    let (calm, lively) = (walks(0), walks(100));
    assert!(calm > 2 && lively > calm * 4, "{calm} {lively}");
}

#[test]
fn it_dreams_of_its_day() {
    let day = Day { meals: vec![Food::Candy; 3], songs: 4, ..Day::default() };
    let (mut dice, mut last, mut seen) = (Dice::new(19), None, Vec::new());
    for _ in 0..200 {
        let dream = thought::dream(&day, &mut dice, last);
        assert_ne!(Some(dream), last);
        last = Some(dream);
        seen.push(dream);
    }
    assert!([Thought::Food(Food::Candy), Thought::Music].iter().all(|t| seen.iter().filter(|s| *s == t).count() > 40) && !seen.contains(&Thought::Flying));
}

#[test]
fn a_game_that_begins_while_it_is_held_sends_it_away_afterwards() {
    let mut life = usual(20);
    life.felt(Felt::Lifted);
    life.held = true;
    life.event(Event::FullScreen { screen: Some("one".into()), game: true });
    life.step();
    life.held = false;
    life.felt(Felt::Fell);
    assert_eq!(life.felt(Felt::Landed { hard: false }), Some(Wish::Leave));
}

#[test]
fn who_is_picked_up_on_the_way_out_of_a_game_goes_afterwards() {
    let mut life = usual(21);
    assert_eq!(life.event(Event::FullScreen { screen: Some("one".into()), game: true }), Some(Wish::Leave));
    // Before it was gone; the body has forgotten what it wanted.
    life.felt(Felt::Lifted);
    (life.held, life.place) = (true, None);
    assert_eq!(life.step(), None);
    (life.held, life.place, life.busy_until) = (false, Some(Place::Floor(0)), 0.0);
    assert_eq!(life.felt(Felt::Landed { hard: false }), Some(Wish::Leave));
    assert!(life.live(0.05).is_empty(), "and only once");
}

fn stunts(did: &[Wish]) -> Vec<Lands> {
    did.iter().filter_map(|w| if let Wish::Show(Show::Stunt(_, lands)) = w { Some(*lands) } else { None }).collect()
}

/// As lively and glad as it is on a good day.
fn glad(seed: u64, hours: usize) -> Life {
    let mut life = usual(seed);
    for _ in 0..hours * 6 {
        life.mind.state.needs = Needs { food: 0.9, energy: 0.9, clean: 0.9, joy: 0.9 };
        life.live(1.0 / 6.0);
    }
    life
}

#[test]
fn a_somersault_works_sometimes_and_sometimes_not() {
    let life = glad(51, 12);
    let did: Vec<Wish> = life.did.iter().map(|(_, w)| *w).collect();
    let all = stunts(&did);
    let well = all.iter().filter(|l| **l == Lands::Feet).count();
    println!("{} in 12 hours, {well} on its feet, small {}", all.len(), did.iter().filter(|w| shows_off(**w)).count() - all.len());
    assert!((12..200).contains(&all.len()) && well > 3 && well < all.len() - 3, "{well} of {}", all.len());
    assert_eq!(life.mind.state().practice as usize, all.len());
}

#[test]
fn practice_and_age_make_it_better_but_never_sure() {
    let (new, old) = (State { born: 100, ..State::default() }, State { born: 100, practice: 5000, ..State::default() });
    for s in Stunt::ALL {
        assert!(new.skill(s, 100) < new.skill(s, 104) && new.skill(s, 114) < new.skill(s, 104) && new.skill(s, 100) < old.skill(s, 100), "{s:?}");
        assert!(new.skill(s, 100) >= 0.2 && old.skill(s, 200) <= 0.92, "{s:?}");
    }
}

#[test]
fn it_does_not_turn_somersaults_without_room_or_when_it_is_hungry_or_may_not() {
    for how in 0..3 {
        let mut life = usual(52);
        match how {
            0 => life.set.does.tricks = false,
            1 => life.world.screens.iter_mut().for_each(|s| s.all.top = s.floor - 120.0),
            _ => {}
        }
        for _ in 0..60 {
            life.mind.state.needs = Needs { food: if how == 2 { 0.35 } else { 0.9 }, energy: 0.9, clean: 0.9, joy: 0.9 };
            life.live(0.1);
        }
        let did: Vec<Wish> = life.did.iter().map(|(_, w)| *w).collect();
        assert!(stunts(&did).is_empty(), "{how}");
        assert!(how != 0 || !did.iter().any(|w| shows_off(*w)), "{:?}", did.iter().filter(|w| shows_off(**w)).collect::<Vec<_>>());
    }
}

#[test]
fn without_tricks_it_ends_the_one_it_is_at() {
    let mut life = usual(53);
    life.live(0.002);
    life.mind.doing = Some(Wish::Show(Show::PushUps));
    life.busy_until = life.now + 5.0;
    life.set.does.tricks = false;
    assert_eq!(life.step(), Some(Wish::Stand { secs: 2.0 }));
}

#[test]
fn after_two_or_three_days_it_wants_a_bath_and_its_fur_cut_and_again_after_that() {
    let mut life = usual(61);
    for round in 0..3 {
        let from = life.thoughts.len();
        for _ in 0..40 {
            life.event(Event::Feed { food: Food::Apricot });
            life.live(1.0);
        }
        assert!(!life.thoughts[from..].iter().any(|t| matches!(t, Thought::Bath | Thought::Scissors)), "{round}: not that soon");
        for _ in 0..32 {
            life.event(Event::Feed { food: Food::Apricot });
            life.live(1.0);
        }
        let asked = &life.thoughts[from..];
        assert!(asked.contains(&Thought::Bath) && asked.contains(&Thought::Scissors), "{round}: {asked:?}");
        let state = life.mind.state();
        assert!(state.hair > 0.95 && state.needs.dirt() > 0.9, "{state:?}");
        life.busy_until = 0.0;
        assert_eq!(life.event(Event::Cut), Some(Wish::Show(Show::Trim)));
        assert_eq!(life.event(Event::Wash), Some(Wish::Show(Show::Wash)));
        let state = life.mind.state();
        assert!(state.hair == 0.0 && state.needs.dirt() == 0.0);
    }
}

#[test]
fn it_is_old_after_two_weeks_and_stays_so_until_it_begins_anew() {
    let state = State { born: 100, ..State::default() };
    assert_eq!([100, 104, 114, 400].map(|d| state.old(d)), [0.0, 0.0, 1.0, 1.0]);
    assert!((1..14).all(|d| state.old(100 + d) <= state.old(101 + d)) && state.grown(104) == 1.0);
    let did = |age: i64| {
        let mut life = usual(62);
        life.mind.state.born = life.mind.day - age;
        let mut goes = (0, 0, 0);
        for _ in 0..60 {
            life.mind.state.needs = Needs { food: 0.9, energy: 0.9, clean: 0.9, joy: 0.9 };
            for wish in life.live(0.1) {
                goes.0 += matches!(wish, Wish::Go { .. }) as u32;
                goes.1 += shows_off(wish) as u32;
                goes.2 += (wish == Wish::Show(Show::Ache)) as u32;
            }
        }
        goes
    };
    let (young, old) = (did(4), did(20));
    assert!(old.0 * 3 < young.0 * 2 && old.1 * 3 < young.1 && young.2 == 0 && old.2 > 3, "{young:?} {old:?}");

    let mut life = usual(63);
    (life.mind.state.born, life.mind.state.care) = (life.mind.day - 20, 200);
    assert!(life.mind.age() == 21 && life.mind.old() == 1.0);
    assert!(life.event(Event::Anew).is_some());
    assert!(life.mind.age() == 1 && life.mind.old() == 0.0 && life.mind.grown() == 0.0 && life.mind.state().care == 0);
    // In its bed it stays there.
    life.with(|m, s, _| { m.to_bed(s); None::<Wish> });
    assert_eq!(life.event(Event::Anew), None);
    assert!(life.mind.state().in_bed && life.mind.state().asleep);
}

#[test]
fn it_plays_with_the_snow_and_warms_itself_when_there_is_much() {
    let snow = |at: Option<[i32; 2]>, much: f32| Event::Snow { at, much };
    let count = |did: &[Wish], show: Show| did.iter().filter(|w| **w == Wish::Show(show)).count();
    let mut life = Life::there(State::default(), Settings::default(), 3);
    assert_eq!(life.event(snow(Some([1500, 1390]), 0.2)), None, "it isn't disturbed by it");
    let mut did = Vec::new();
    for _ in 0..180 {
        // Said again and again.
        assert_eq!(life.event(snow(Some([1500, 1390]), 0.2)), None);
        did.extend(life.live(5.0 / 3600.0));
    }
    let first = did.iter().position(|w| *w == Wish::Show(Show::Snow)).expect("it plays with it");
    assert!(did[..first].iter().any(|w| matches!(w, Wish::Go { place: Place::Floor(0), x, .. } if (x - 1500.0).abs() < 1.0)), "it goes there first");
    assert!((2..=16).contains(&count(&did, Show::Snow)), "{}", count(&did, Show::Snow));
    assert_eq!(count(&did, Show::Fire) + count(&did, Show::Shiver), 0, "it isn't cold yet");

    let mut did = Vec::new();
    for _ in 0..180 {
        life.event(snow(Some([1500, 1390]), 0.8));
        did.extend(life.live(5.0 / 3600.0));
    }
    let cold = did.iter().position(|w| *w == Wish::Show(Show::Shiver)).expect("it gets cold");
    assert_eq!(did[cold + 1], Wish::Show(Show::Fire));
    assert!((1..=4).contains(&count(&did, Show::Fire)));

    // It is gone, and so is what it wanted with it.
    life.mind.plan = vec![Wish::Show(Show::Snow), Wish::Show(Show::Fire)];
    life.event(snow(None, 0.0));
    assert!(life.mind.plan.is_empty());
    let did = life.live(0.4);
    assert_eq!(count(&did, Show::Snow) + count(&did, Show::Fire), 0);
}

#[test]
fn snow_does_not_wake_it_and_is_nothing_where_it_may_not_walk() {
    let mut life = Life::there(State::default(), Settings::default(), 5);
    life.event(Event::Sleep);
    assert!(life.mind.state().asleep);
    assert_eq!(life.event(Event::Snow { at: Some([700, 1390]), much: 0.9 }), None);
    assert!(life.mind.state().asleep);
    let set = Settings { does: Does { walk: false, ..Does::default() }, ..Settings::default() };
    let mut life = Life::there(State::default(), set, 5);
    let far = if life.at.x > 1280.0 { 200 } else { 2300 };
    life.event(Event::Snow { at: Some([far, 1390]), much: 0.3 });
    assert!(!life.live(0.3).iter().any(|w| matches!(w, Wish::Go { .. } | Wish::Show(Show::Snow))));
}

#[test]
fn it_writes_as_often_as_was_said_and_never_the_same_soon() {
    let notes = |did: &[Wish]| did.iter().filter_map(|w| if let Wish::Show(Show::Note(n)) = w { Some(*n) } else { None }).collect::<Vec<_>>();
    let set = |every, note| Settings { language: crate::settings::Language::Ar, notes: crate::settings::Notes { stays: 60, every, ..Default::default() }, does: Does { note, sleep: false, ..Does::default() }, ..Settings::default() };
    let mut life = Life::there(State::default(), set(20, true), 11);
    let did = life.live(8.0);
    let all = notes(&did);
    // About 24 in eight hours; other things come between.
    assert!((14..=30).contains(&all.len()), "{}", all.len());
    for (i, n) in all.iter().enumerate() {
        assert!(!all[..i].contains(n) && crate::sayings::get(*n).arabic, "{all:?}");
    }
    // It steps out from behind it.
    let at = did.iter().position(|w| matches!(w, Wish::Show(Show::Note(_)))).unwrap();
    assert!(matches!(did.get(at + 1), Some(Wish::Go { .. })), "{:?}", did.get(at + 1));
    assert!(notes(&Life::there(State::default(), set(20, false), 11).live(4.0)).is_empty());
    // Asked for, it writes one all the same.
    let mut life = Life::there(State::default(), set(20, false), 11);
    let first = life.event(Event::Note);
    let mut did: Vec<Wish> = first.into_iter().collect();
    did.extend(life.live(0.05));
    assert_eq!(notes(&did).len(), 1);
}

#[test]
fn what_it_writes_is_of_the_kinds_that_were_chosen() {
    use crate::sayings::{get, Kind};
    use crate::settings::{Kinds, Notes};
    let none = Kinds { verse: false, hadith: false, prayer: false, wisdom: false, proverb: false };
    let kinds = |kinds: Kinds| {
        let set = Settings { notes: Notes { stays: 60, every: 10, kinds, ..Default::default() }, does: Does { sleep: false, ..Does::default() }, ..Settings::default() };
        let all: Vec<Kind> = Life::there(State::default(), set, 4).live(8.0).iter().filter_map(|w| if let Wish::Show(Show::Note(n)) = w { Some(get(*n).kind) } else { None }).collect();
        assert!(all.len() > 15, "{}", all.len());
        all
    };
    // One kind goes on, even when all of it was there once.
    assert!(kinds(Kinds { verse: true, ..none }).iter().all(|k| *k == Kind::Verse));
    let two = kinds(Kinds { prayer: true, proverb: true, ..none });
    assert!(two.iter().all(|k| matches!(k, Kind::Prayer | Kind::Proverb)) && two.contains(&Kind::Prayer) && two.contains(&Kind::Proverb));
    for all in [kinds(none), kinds(Kinds::default())] {
        assert!([Kind::Verse, Kind::Hadith, Kind::Prayer, Kind::Wisdom, Kind::Proverb].iter().all(|k| all.contains(k)), "{all:?}");
    }
}
