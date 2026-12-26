//! What the person can choose. A file may leave out anything, and one value
//! that can't be read doesn't spoil the others.
use crate::look::Look;
use crate::sayings::Kind;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    /// The one of Windows.
    #[default]
    Auto,
    Ar,
    En,
}

/// Each thing it does by itself, and whether it may.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Does {
    pub walk: bool,
    /// Onto windows; without it, it stays on the taskbar.
    pub climb: bool,
    /// Its eyes follow the pointer.
    pub watch: bool,
    /// Knocks on the glass when a notification comes.
    pub knock: bool,
    pub dance: bool,
    /// Looks in now and then while a game or a film has the screen.
    pub peek: bool,
    pub sleep: bool,
    /// Small pictures above it while it sleeps.
    pub dream: bool,
    /// And, rarely, while it is awake.
    pub think: bool,
    /// Tells when it is time to pray, and when the battery is low.
    pub remind: bool,
    /// Brings what the person wanted to be reminded of on a yellow sheet, and
    /// pins it to the screen.
    pub bring: bool,
    /// Takes paper out of the bin on the desktop, or out of a basket of its
    /// own, and folds something. What is really in the bin stays there.
    pub paper: bool,
    /// Somersaults, wheels and other things nobody has asked for. Not all of
    /// them work.
    pub tricks: bool,
    /// Now and then a foot slides away, or what carries it down closes.
    pub slip: bool,
    /// Writes a saying on a yellow sheet now and then, and pins it to the
    /// screen.
    pub note: bool,
}

/// The sheet it pins to the screen.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Notes {
    /// For how many seconds it hangs there; 0 is until somebody takes it down.
    pub stays: u32,
    /// The same for those the person writes, from when they are pinned.
    pub own: u32,
    /// After how many minutes there is another one, about.
    pub every: u32,
    /// What may be on it. If that is several, it is one of them by chance.
    pub kinds: Kinds,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Kinds {
    pub verse: bool,
    pub hadith: bool,
    pub prayer: bool,
    pub wisdom: bool,
    pub proverb: bool,
}

impl Default for Kinds {
    fn default() -> Self {
        Self { verse: true, hadith: true, prayer: true, wisdom: true, proverb: true }
    }
}

impl Kinds {
    /// Those that were chosen; without any it is as if all of them were.
    pub fn chosen(&self) -> Vec<Kind> {
        let all = [(Kind::Verse, self.verse), (Kind::Hadith, self.hadith), (Kind::Prayer, self.prayer), (Kind::Wisdom, self.wisdom), (Kind::Proverb, self.proverb)];
        let none = all.iter().all(|(_, on)| !on);
        all.into_iter().filter(|(_, on)| *on || none).map(|(kind, _)| kind).collect()
    }
}

impl Default for Notes {
    fn default() -> Self {
        Self { stays: 180, own: 0, every: 60, kinds: Kinds::default() }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub name: String,
    /// How high it is, in pixels at 100%.
    pub size: u32,
    pub look: Look,
    /// Where it lives: empty is anywhere, `main` the main screen, or the name
    /// of one, as in `\\.\DISPLAY1`.
    pub screen: String,
    /// 0 hardly moves, 100 is hardly ever still.
    pub activity: u32,
    pub sound: bool,
    /// In percent.
    pub volume: u32,
    pub language: Language,
    pub does: Does,
    pub notes: Notes,
}

impl Default for Does {
    fn default() -> Self {
        Self { walk: true, climb: true, watch: true, knock: true, dance: true, peek: true, sleep: true, dream: true, think: true, remind: true, bring: true, paper: true, tricks: true, slip: true, note: true }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self { name: "مشمش".into(), size: 140, look: Look::default(), screen: String::new(), activity: 50, sound: false, volume: 40, language: Language::Auto, does: Does::default(), notes: Notes::default() }
    }
}

impl Settings {
    /// Takes what it understands of a text and leaves the rest as it is by
    /// default.
    pub fn read(text: &str) -> Settings {
        read_over(&Settings::default(), text)
    }

    pub fn high(&self) -> f32 {
        self.size.clamp(60, 400) as f32
    }
}

/// What `text` says, on top of `base`: value by value, so that a bad one is
/// only itself lost.
pub fn read_over<T: Serialize + for<'a> Deserialize<'a> + Clone>(base: &T, text: &str) -> T {
    let (Ok(mut whole), Ok(new)) = (serde_json::to_value(base), serde_json::from_str::<Value>(text)) else { return base.clone() };
    lay::<T>(&mut whole, &mut Vec::new(), &new);
    serde_json::from_value(whole).unwrap_or_else(|_| base.clone())
}

fn lay<T: for<'a> Deserialize<'a>>(whole: &mut Value, path: &mut Vec<String>, new: &Value) {
    let Value::Object(new) = new else { return };
    for (key, value) in new {
        path.push(key.clone());
        let place = "/".to_string() + &path.join("/");
        if let Some(old) = whole.pointer(&place).cloned() {
            if old.is_object() && value.is_object() {
                lay::<T>(whole, path, value);
            } else {
                *whole.pointer_mut(&place).unwrap() = value.clone();
                if T::deserialize(&*whole).is_err() {
                    *whole.pointer_mut(&place).unwrap() = old;
                }
            }
        }
        path.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_left_out_or_wrong_is_as_by_default() {
        assert_eq!(Settings::read("{}"), Settings::default());
        assert_eq!(Settings::read("not even json"), Settings::default());
        let some = Settings::read(r##"{ "name": "Mishmish", "size": "large", "activity": -4, "does": { "peek": false, "walk": "no" }, "notes": { "stays": 0, "every": "often" }, "look": { "fur": { "color": "#112233", "length": [] }, "eyes": { "shape": "square" } }, "more": 5 }"##);
        assert_eq!((some.name.as_str(), some.size, some.activity), ("Mishmish", 140, 50));
        assert_eq!((some.does.peek, some.does.walk), (false, true));
        assert_eq!(some.notes, Notes { stays: 0, ..Notes::default() });
        assert_eq!((some.look.fur.color.as_str(), some.look.fur.length, some.look.eyes), ("#112233", Look::default().fur.length, Look::default().eyes));
    }

    #[test]
    fn settings_come_back_from_a_file_as_they_were() {
        let set = Settings { screen: r"\\.\DISPLAY2".into(), language: Language::En, does: Does { knock: false, ..Does::default() }, ..Settings::default() };
        assert_eq!(Settings::read(&serde_json::to_string(&set).unwrap()), set);
    }
}
