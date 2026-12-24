//! What was changed while things are arranged on the desktop: each step can be
//! taken back and done again, and the way it looked before can be seen.

use crate::settings::{Desk, Dock, Settings};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

type Look = (Desk, Dock);

/// One hand movement on a slider or the wheel is one step.
const SAME: Duration = Duration::from_millis(900);
const MOST: usize = 200;

#[derive(Default)]
pub struct Edit {
    first: Option<Look>,
    past: Vec<Look>,
    future: Vec<Look>,
    last: Option<(String, Instant)>,
    /// The first look is on the screen; nothing of it is saved.
    pub before: bool,
}

fn look(s: &Settings) -> Look {
    (s.desk.clone(), s.dock.clone())
}

/// The icons of the dock are no part of how it looks.
fn wear(s: &mut Settings, (desk, mut dock): Look) {
    dock.items = std::mem::take(&mut s.dock.items);
    dock.locked = s.dock.locked;
    (s.desk, s.dock) = (desk, dock);
}

impl Edit {
    pub fn begin(&mut self, now: &Settings) {
        *self = Self { first: Some(look(now)), ..Self::default() };
    }

    pub fn end(&mut self) {
        *self = Self::default();
    }

    pub fn on(&self) -> bool {
        self.first.is_some()
    }

    /// Before a change; `what` tells one thing from another.
    pub fn step(&mut self, what: &str, now: &Settings) {
        if !self.on() {
            return;
        }
        self.before = false;
        let same = self.last.take().is_some_and(|(last, at)| last == what && at.elapsed() < SAME);
        self.last = Some((what.to_owned(), Instant::now()));
        self.future.clear();
        if !same || self.past.is_empty() {
            self.past.push(look(now));
            if self.past.len() > MOST {
                self.past.remove(0);
            }
        }
    }

    /// The look one step back, or one forward again.
    pub fn walk(&mut self, back: bool, now: &mut Settings) -> bool {
        let (from, to) = if back { (&mut self.past, &mut self.future) } else { (&mut self.future, &mut self.past) };
        let Some(next) = from.pop() else { return false };
        to.push(look(now));
        (self.last, self.before) = (None, false);
        wear(now, next);
        true
    }

    /// These settings with the first look.
    pub fn first(&self, mut now: Settings) -> Settings {
        if let Some(first) = self.first.clone() {
            wear(&mut now, first);
        }
        now
    }

    pub fn state(&self) -> Value {
        json!({ "back": !self.past.is_empty(), "again": !self.future.is_empty(), "before": self.before })
    }
}

/// `with` over `value`; null takes something away.
fn patch(value: &mut Value, with: Value) {
    match (value, with) {
        (Value::Object(old), Value::Object(new)) => {
            for (key, v) in new {
                if v.is_null() {
                    old.remove(&key);
                } else {
                    patch(old.entry(key).or_insert(Value::Null), v);
                }
            }
        }
        (old, Value::Object(new)) => {
            *old = json!({});
            patch(old, Value::Object(new));
        }
        (old, new) => *old = new,
    }
}

/// The settings with these changes to the desktop and the dock, in range.
pub fn changed(now: &Settings, mut desk: Value, mut dock: Value) -> Result<Settings, String> {
    // The page has no business with the programs in the dock.
    if let Some(dock) = dock.as_object_mut() {
        dock.remove("items");
    }
    let mut all = serde_json::to_value(now).map_err(|e| e.to_string())?;
    for (part, new) in [("desk", desk.take()), ("dock", dock.take())] {
        if new.is_object() {
            patch(&mut all[part], new);
        }
    }
    Settings::from_value(all)
}

/// Everything in its first place, in its first size.
pub fn reset(now: &Settings) -> Settings {
    let (mut s, first) = (now.clone(), Settings::defaults());
    s.desk.places.clear();
    let (d, f) = (&mut s.desk, &first.desk);
    for (item, own) in [(&mut d.clock, &f.clock), (&mut d.date, &f.date), (&mut d.prayers, &f.prayers), (&mut d.reminders, &f.reminders), (&mut d.verse, &f.verse), (&mut d.hadith, &f.hadith)] {
        item.scale = own.scale;
    }
    s.dock.places.clear();
    s.dock.sides.clear();
    (s.dock.edge, s.dock.offset, s.dock.side_offset, s.dock.size) = (first.dock.edge, first.dock.offset, first.dock.side_offset, first.dock.size);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_back_and_forward() {
        let (mut edit, mut s) = (Edit::default(), Settings::defaults());
        let first = s.dock.size;
        edit.step("size", &s);
        assert!(!edit.walk(true, &mut s));
        edit.begin(&s);
        // Two turns of the wheel are one step; another thing is one more.
        for (what, size) in [("size", 40), ("size", 42), ("edge", 42)] {
            edit.step(what, &s);
            s.dock.size = size;
        }
        s.dock.edge = "left".into();
        // An icon that came meanwhile stays.
        s.dock.items.clear();
        assert_eq!(edit.first(s.clone()).dock.size, first);
        assert!(edit.walk(true, &mut s));
        assert_eq!((s.dock.size, s.dock.edge.as_str(), s.dock.items.len()), (42, "bottom", 0));
        assert!(edit.walk(true, &mut s) && !edit.walk(true, &mut s));
        assert_eq!(s.dock.size, first);
        assert!(edit.walk(false, &mut s) && edit.walk(false, &mut s) && !edit.walk(false, &mut s));
        assert_eq!(s.dock.edge, "left");
        assert_eq!(edit.state(), json!({ "back": true, "again": false, "before": false }));
    }

    #[test]
    fn changes_only_what_is_named() {
        let s = Settings::defaults();
        let one = changed(&s, json!({ "clock": { "scale": 9000 }, "places": { "A": { "clock": [0.5, 0.1], "date": [0.1, 0.2] } } }), json!({ "items": [], "edge": "right", "sides": { "A": "left" } })).unwrap();
        assert_eq!((one.desk.clock.scale, one.desk.clock.opacity), (400, s.desk.clock.opacity));
        assert_eq!((one.dock.items.len(), one.dock.side("A"), one.dock.side("B")), (s.dock.items.len(), Some("left"), Some("right")));
        let two = changed(&one, json!({ "places": { "A": { "clock": null } } }), json!({ "edge": "middle" })).unwrap();
        assert_eq!((two.desk.places["A"].len(), two.dock.edge.as_str()), (1, "bottom"));
        let three = reset(&two);
        assert!(three.desk.places.is_empty() && three.dock.sides.is_empty());
        assert_eq!(three.desk.clock.scale, s.desk.clock.scale);
    }
}
