//! Mishmish, the small creature on the desktop. All of it is in the folder
//! `mishmish`; here it is started, told what goes on, and sent away again.
mod aim;
mod menu;

use crate::ink::Taste;
use crate::settings::{Friend as Chosen, Settings};
use mishmish::clothes::*;
use mishmish::settings::Language;
use mishmish::{sources, Event, Look, Mishmish, Status};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, Weak};

/// It hears of songs, notifications, games and the battery, and is dropped
/// after that.
type Alive = (sources::Listening, Arc<Mishmish>);

/// The docks it can stand on: their windows, and where their upper edge is.
type Shelf = (isize, [i32; 4]);
static SHELVES: Mutex<(Vec<Shelf>, Weak<Mishmish>)> = Mutex::new((Vec::new(), Weak::new()));

/// The dock says where it is, each time that is new.
pub fn shelves(all: Vec<Shelf>) {
    let its = {
        let mut now = SHELVES.lock().unwrap();
        if now.0 == all {
            return;
        }
        now.0 = all.clone();
        now.1.upgrade()
    };
    if let Some(its) = its {
        its.shelves(&all);
    }
}

// ================= his bed in Notchi =================
/// His name, as the person calls him.
pub fn name(all: &Settings) -> String {
    told(&all.mishmish, &all.lang).name
}

fn alive() -> Option<Arc<Mishmish>> {
    SHELVES.lock().unwrap().1.upgrade()
}

pub fn there() -> bool {
    SHELVES.lock().unwrap().1.strong_count() > 0
}

/// It brings this on a sheet, if it is there and may.
pub fn remind(text: &str) {
    if let Some(its) = alive() {
        its.event(Event::Remind { text: text.into() });
    }
}

/// Where the most snow lies, and how much there is of it, from 0 to 1.
pub fn snow(at: Option<[i32; 2]>, much: f32) {
    if let Some(its) = alive() {
        its.event(Event::Snow { at, much });
    }
}

/// Where he plays with snow at this moment.
pub fn scoops() -> Option<[i32; 2]> {
    alive()?.scoops()
}

/// Where he can be let go to sleep.
pub fn bed(place: Option<[i32; 4]>) {
    if let Some(its) = alive() {
        its.bed(place);
    }
}

pub fn in_bed() -> bool {
    alive().is_some_and(|its| its.in_bed())
}

/// The person holds him just now.
pub fn held() -> bool {
    alive().is_some_and(|its| its.state().doing == "held")
}

/// Out of the bed, at this place of the screen.
pub fn wake(at: [i32; 2]) {
    if let Some(its) = alive() {
        its.out_of_bed(at);
    }
}

/// How he looks at this moment: his fur grows, gets dirty, and grey.
fn look() -> Option<Look> {
    let look = LOOK.lock().unwrap().clone()?;
    Some(Look { lived: alive().map_or(look.lived, |its| its.state().lived), ..look })
}

/// One breath of him asleep: width, height and pixels of each picture.
pub fn asleep(high: u32) -> Vec<(u32, u32, Vec<u8>)> {
    let Some(look) = look() else { return Vec::new() };
    mishmish::asleep(&look, high, 16).map(|all| all.into_iter().map(|p| (p.width, p.height, p.pixels)).collect()).unwrap_or_default()
}

/// What his menu needs of the settings.
#[derive(Clone, Default)]
struct Card {
    name: String,
    accent: String,
    taste: Taste,
}
static CARD: Mutex<Option<Card>> = Mutex::new(None);

/// How he looks now, for his pictures.
static LOOK: Mutex<Option<Look>> = Mutex::new(None);

#[derive(Default)]
struct Shared {
    wanted: Mutex<Option<mishmish::Settings>>,
    its: Mutex<Option<Alive>>,
    failed: Mutex<bool>,
    /// Notchi is there, with his bed in it.
    bed: Mutex<bool>,
}

#[derive(Clone, Default)]
pub struct Friend(Arc<Shared>);

/// As the library reads it: with its own name, and in the program's language.
fn told(chosen: &Chosen, lang: &str) -> mishmish::Settings {
    let mut set = chosen.own.clone();
    let arabic = lang == "ar";
    set.language = if arabic { Language::Ar } else { Language::En };
    if set.name.trim().is_empty() {
        set.name = if arabic { "مشمش" } else { "Mishmish" }.into();
    }
    set
}

impl Friend {
    pub fn start(settings: &Settings) -> Self {
        let friend = Self::default();
        let _ = mishmish::desk::menu::OWN.set(menu::ask);
        friend.apply(settings);
        friend
    }

    pub fn apply(&self, settings: &Settings) {
        *CARD.lock().unwrap() = Some(Card { name: name(settings), accent: settings.accent.clone(), taste: Taste { font: settings.text.font.clone(), weight: settings.text.weight } });
        *self.0.bed.lock().unwrap() = settings.notch.on;
        self.0.up();
        let new = settings.mishmish.on.then(|| told(&settings.mishmish, &settings.lang));
        {
            let mut wanted = self.0.wanted.lock().unwrap();
            if *wanted == new && !*self.0.failed.lock().unwrap() {
                return;
            }
            *LOOK.lock().unwrap() = new.as_ref().map(|s| s.look.clone());
            *wanted = new;
        }
        // Coming and going takes a moment, and nobody waits for that.
        let all = self.0.clone();
        std::thread::spawn(move || all.follow());
    }

    pub fn status(&self) -> &'static str {
        if self.0.wanted.lock().unwrap().is_none() {
            "off"
        } else if *self.0.failed.lock().unwrap() {
            "failed"
        } else {
            // While it comes the lock is held.
            match self.0.its.try_lock() {
                Ok(its) if its.is_some() => "on",
                _ => "starting",
            }
        }
    }

    fn its(&self) -> Option<Arc<Mishmish>> {
        self.0.its.try_lock().ok()?.as_ref().map(|(_, its)| its.clone())
    }

    /// How it is just now, if it is there.
    pub fn state(&self) -> Option<Status> {
        self.its().map(|its| its.state())
    }

    pub fn event(&self, event: Event) {
        if let Some(its) = self.its() {
            its.event(event);
        }
    }

    /// Writes down how it is, before the program ends.
    pub fn stop(&self) {
        *self.0.wanted.lock().unwrap() = None;
        self.0.follow();
    }
}

impl Shared {
    /// Makes it as it is wanted now, whoever asked for what in the meantime.
    fn follow(&self) {
        let mut its = self.its.lock().unwrap();
        let wanted = self.wanted.lock().unwrap().clone();
        let mut failed = false;
        match (wanted, its.as_ref()) {
            (None, _) => *its = None,
            (Some(set), Some((_, alive))) => alive.set(set),
            (Some(set), None) => match mishmish::start(set, Some(crate::setup::dir().join("mishmish"))) {
                Ok(new) => {
                    let new = Arc::new(new);
                    let all = {
                        let mut now = SHELVES.lock().unwrap();
                        now.1 = Arc::downgrade(&new);
                        now.0.clone()
                    };
                    new.shelves(&all);
                    let to = new.clone();
                    *its = Some((sources::listen(move |event| to.event(event)), new));
                }
                Err(_) => failed = true,
            },
        }
        *self.failed.lock().unwrap() = failed;
        drop(its);
        self.up();
    }

    /// Without his room nobody could find him in his bed.
    fn up(&self) {
        let bed = *self.bed.lock().unwrap();
        if let Some((_, its)) = self.its.try_lock().ok().as_ref().and_then(|its| its.as_ref()).filter(|(_, its)| !bed && its.in_bed()) {
            its.event(Event::Wake);
        }
    }
}

/// How it looks with each of these, or as it falls with what carries it, as
/// files one after the other: each has its length before it, in four bytes.
/// Many at once are much faster than one by one. Nothing if one can't be drawn.
pub fn pictures(looks: &[Look], width: u32, height: u32, falling: bool) -> Vec<u8> {
    let draw = if falling { mishmish::portraits_falling } else { mishmish::portraits };
    let all = draw(looks, width.clamp(32, 1200), height.clamp(32, 1200)).unwrap_or_default();
    all.iter().map_while(|p| p.png().ok()).flat_map(|file| [(file.len() as u32).to_le_bytes().to_vec(), file].concat()).collect()
}

/// Its name in the settings.
fn word(of: &impl serde::Serialize) -> String {
    json!(of).as_str().unwrap_or_default().into()
}

/// All it can wear, each kind with its usual colors, and whole outfits.
pub fn wardrobe() -> Value {
    let outfits: Vec<Value> = Outfit::ALL.iter().map(|o| json!({ "key": word(o), "names": o.names(), "clothes": o.clothes() })).collect();
    json!({ "pieces": mishmish::clothes::wardrobe(), "outfits": outfits })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_a_name_in_both_languages() {
        let mut s = Settings::defaults();
        assert!(!s.mishmish.on && s.mishmish.own.name.is_empty());
        assert_eq!((told(&s.mishmish, "ar").name.as_str(), told(&s.mishmish, "en").name.as_str()), ("مشمش", "Mishmish"));
        s.mishmish.own.name = "Lulu".into();
        assert_eq!(told(&s.mishmish, "ar").name, "Lulu");
    }

    #[test]
    fn all_it_can_wear_has_a_place_in_the_settings() {
        let (all, bare) = (wardrobe(), json!(Clothes::default()));
        let list = |v: &Value| v.as_array().unwrap().clone();
        let mut keys: Vec<String> = list(&all["pieces"]).iter().map(|p| p["key"].as_str().unwrap().into()).collect();
        let mut own: Vec<String> = bare.as_object().unwrap().keys().cloned().collect();
        (keys.sort(), own.sort());
        assert_eq!(keys, own);
        assert_eq!((&all["outfits"][0]["key"], &all["outfits"][0]["clothes"]), (&json!("bare"), &bare));
        let settings = json!(Settings::defaults().mishmish.own.look.clothes);
        assert!(keys.iter().all(|k| settings[k]["kind"] == "none"), "all of them are in the settings at first");
        if let Ok(to) = std::env::var("GB_OUT") {
            std::fs::write(format!("{to}/wardrobe.json"), all.to_string()).unwrap();
            let save = |name: String, clothes: &Value, falling| {
                let look = Look { clothes: serde_json::from_value(clothes.clone()).unwrap(), ..Look::default() };
                std::fs::write(format!("{to}/{name}.png"), &pictures(&[look], 300, 336, falling)[4..]).unwrap();
            };
            for outfit in list(&all["outfits"]) {
                save(format!("wear-{}", outfit["key"].as_str().unwrap()), &outfit["clothes"], false);
            }
            for piece in list(&all["pieces"]) {
                let key = piece["key"].as_str().unwrap();
                for kind in list(&piece["kinds"]) {
                    let kind = kind["key"].as_str().unwrap();
                    save(format!("one-{key}-{kind}"), &json!({ key: { "kind": kind } }), key == "chute");
                }
            }
        }
    }

    #[test]
    fn it_can_be_drawn_for_its_page() {
        let two = pictures(&[Look::default(), Look::default()], 300, 340, false);
        let long = u32::from_le_bytes(two[..4].try_into().unwrap()) as usize;
        let file = &two[4..4 + long];
        assert_eq!(two.len(), 2 * (4 + long));
        assert!(file.starts_with(b"\x89PNG") && file.len() > 8000);
        if let Ok(to) = std::env::var("GB_OUT") {
            std::fs::write(format!("{to}/friend.png"), file).unwrap();
        }
    }
}
