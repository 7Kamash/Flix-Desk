//! A look: the part of the settings that can be given to someone else. It says
//! how things are drawn, and nothing about the person or their computer.
use crate::settings::{merge, Settings};
use serde_json::{json, Map, Value};

/// Lets editors, and whoever else writes such a file, know what can be in it.
const SCHEMA: &str = "https://raw.githubusercontent.com/Sattout-Flix/Flix-Desk/main/docs/look.schema.json";

/// What belongs to a look; with no names, all of that part does, and with a dot
/// it is one thing further in. Only what is named here ever leaves, so a new setting stays private until it is added.
const PARTS: &[(&str, &[&str])] = &[
    ("accent", &[]),
    ("theme", &[]),
    ("text", &[]),
    ("taskbar", &[]),
    ("glass", &[]),
    ("logo", &[]),
    ("start", &[]),
    ("menu", &[]),
    ("notify", &[]),
    ("settingsApp", &[]),
    ("explorer", &[]),
    ("battery", &["on", "icons", "percent", "look", "bar", "glow", "scale", "spacing", "font", "color", "laptopColor", "mouseColor", "keyboardColor", "headsetColor", "controllerColor", "otherColor", "lowColor", "textColor"]),
    ("desk", &["on", "color", "accent", "tint", "clock", "date", "prayers", "reminders", "verse", "hadith", "clockStyle", "dateStyle", "dateKind", "prayerView", "verseFont", "verseInfo", "verseButtons"]),
    ("dock", &["on", "edge", "offset", "sideOffset", "size", "gap", "grow", "spread", "labels", "font", "fontSize", "labelColor", "back", "fill", "blur", "radius", "pad", "border", "borderColor", "lineStyle", "lineColor", "lineFill", "lineLength", "lineWidth", "dots", "dotColor", "bounce", "hide"]),
    ("control", &["on", "color", "fill", "blur", "panel", "cover", "scale"]),
    ("notch", &["on", "scale", "eyes", "look", "border", "small", "weather.effect", "weather.sky", "weather.every", "weather.snow"]),
    // Its name, its screen and its habits stay with the person, and so does its age.
    ("mishmish", &["on", "size", "look"]),
];

/// What has one of these names.
fn some(from: &Map<String, Value>, names: &[&str]) -> Map<String, Value> {
    let mut out = Map::new();
    for (key, value) in from {
        let within: Vec<&str> = names.iter().filter_map(|n| n.strip_prefix(key.as_str())?.strip_prefix('.')).collect();
        match value {
            Value::Object(value) if !within.is_empty() => drop(out.insert(key.clone(), some(value, &within).into())),
            _ if !within.is_empty() || names.contains(&key.as_str()) => drop(out.insert(key.clone(), value.clone())),
            _ => {}
        }
    }
    out
}

/// Only what belongs to a look, out of a look or of a whole copy of settings.
fn only(all: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    for (part, names) in PARTS {
        match all.get(part) {
            Some(Value::Object(from)) if !names.is_empty() => {
                out.insert((*part).into(), some(from, names).into());
            }
            // Of another kind than it should be: from_value says so.
            Some(whole) => drop(out.insert((*part).into(), whole.clone())),
            None => {}
        }
    }
    out
}

/// Was this file saved as a look, and not as a copy of all settings?
pub fn is_look(file: &Value) -> bool {
    file.get("look").is_some_and(Value::is_object)
}

/// The file with these settings' look.
pub fn save(settings: &Settings, name: &str) -> Result<Value, String> {
    let mut out = Map::from_iter([("$schema".into(), SCHEMA.into()), ("look".into(), json!({ "name": name }))]);
    out.extend(only(&serde_json::to_value(settings).map_err(|e| e.to_string())?));
    Ok(out.into())
}

/// These settings with the look from a file. What the file leaves out stays as
/// it is, so it can be as short as one color.
pub fn wear(settings: &Settings, file: &Value) -> Result<Settings, String> {
    let look = only(file);
    if look.is_empty() {
        return Err("not a Flix Desk file".into());
    }
    let mut all = serde_json::to_value(settings).map_err(|e| e.to_string())?;
    merge(&mut all, look.into());
    Settings::from_value(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mine() -> Settings {
        Settings::from_value(json!({
            "lang": "en",
            "battery": {"seats": {"A": {"anchor": "tray", "offsetX": 4, "offsetY": 0}}},
            "desk": {"place": {"en": "Secret City"}, "places": {"A": {"clock": [0.5, 0.1]}}},
            "dock": {"items": [{"name": "Mine", "path": "C:\\Users\\Secret\\a.exe"}], "places": {"A": [0.5, 0.9]}, "sides": {"A": "left"}},
            "notch": {"prayer": {"file": "C:\\Users\\Secret\\adhan.mp3"}, "weather": {"fahrenheit": true, "wind": "ms", "sky": "snow"}},
            "mishmish": {"on": true, "name": "Secret", "screen": "Secret", "size": 180, "look": {"tail": "puff"}}
        }))
        .unwrap()
    }

    #[test]
    fn a_look_says_nothing_about_the_person() {
        let look = save(&mine(), "Mine").unwrap();
        assert!(is_look(&look) && !look.to_string().contains("Secret"));
        for private in ["/lang", "/desk/place", "/desk/places", "/dock/items", "/dock/places", "/dock/sides", "/battery/seats", "/notch/prayer", "/notch/keys", "/notch/weather/fahrenheit", "/notch/weather/wind", "/mishmish/name", "/mishmish/screen", "/mishmish/does", "/mishmish/notes"] {
            assert!(look.pointer(private).is_none(), "{private}");
        }
    }

    #[test]
    fn everything_a_look_names_exists() {
        let all = serde_json::to_value(Settings::defaults()).unwrap();
        for (part, names) in PARTS {
            assert!(all.get(part).is_some(), "{part}");
            for name in *names {
                assert!(all[part].pointer(&format!("/{}", name.replace('.', "/"))).is_some(), "{part}.{name}");
            }
        }
    }

    #[test]
    fn a_look_leaves_the_rest_alone() {
        // A whole copy of someone else's settings, too: only its look is taken.
        let theirs = json!({"lang": "ar", "accent": "#ffffff", "desk": {"color": "#D9D9D9", "place": null},
            "dock": {"fill": 0, "items": [{"name": "Theirs", "path": "calc.exe"}]}});
        let s = wear(&mine(), &theirs).unwrap();
        assert_eq!((s.lang.as_str(), s.accent.as_str(), s.desk.color.as_str(), s.dock.fill), ("en", "#ffffff", "#D9D9D9", 0));
        assert_eq!((s.dock.items.len(), s.dock.items[0].name.as_str(), s.desk.place["en"].as_str()), (1, "Mine", Some("Secret City")));
        assert_eq!((s.battery.seats.len(), s.desk.places.len()), (1, 1));
    }

    #[test]
    fn mishmish_is_dressed_by_a_look_and_stays_who_it_is() {
        let look = save(&mine(), "Mine").unwrap();
        assert_eq!((&look["mishmish"]["size"], &look["mishmish"]["look"]["tail"], &look["notch"]["weather"]["sky"]), (&json!(180), &json!("puff"), &json!("snow")));
        let theirs = json!({"mishmish": {"name": "Theirs", "screen": "main", "look": {"clothes": {"hat": {"kind": "beanie"}}}}, "notch": {"weather": {"sky": "rain", "fahrenheit": false}}});
        let s = serde_json::to_value(wear(&mine(), &theirs).unwrap()).unwrap();
        assert_eq!((&s["mishmish"]["name"], &s["mishmish"]["screen"], &s["mishmish"]["look"]["clothes"]["hat"]["kind"], &s["mishmish"]["look"]["tail"]), (&json!("Secret"), &json!("Secret"), &json!("beanie"), &json!("puff")));
        assert_eq!((&s["notch"]["weather"]["sky"], &s["notch"]["weather"]["fahrenheit"]), (&json!("rain"), &json!(true)));
    }

    #[test]
    fn a_look_comes_back_the_same() {
        let look = save(&mine(), "Mine").unwrap();
        assert_eq!(save(&wear(&Settings::defaults(), &look).unwrap(), "Mine").unwrap(), look);
    }

    #[test]
    fn what_is_no_look_changes_nothing() {
        for file in [json!({}), json!([]), json!(7), json!({"lang": "en"}), json!({"dock": 7}), json!({"dock": {"fill": "much"}})] {
            assert!(wear(&mine(), &file).is_err(), "{file}");
        }
    }

    /// The schema is what people write their files by.
    #[test]
    fn the_schema_knows_every_setting() {
        fn check(schema: &Value, root: &Value, value: &Value, at: &str) {
            let schema = match schema["$ref"].as_str() {
                Some(r) => root.pointer(&r[1..]).unwrap_or_else(|| panic!("{r}")),
                None => schema,
            };
            if let Value::Object(value) = value {
                for (key, value) in value.iter() {
                    let next = &schema["properties"][key];
                    assert!(next.is_object(), "{at}.{key} is not in docs/look.schema.json");
                    check(next, root, value, &format!("{at}.{key}"));
                }
            }
        }
        let schema: Value = serde_json::from_str(include_str!("../docs/look.schema.json")).unwrap();
        check(&schema, &schema, &save(&Settings::defaults(), "").unwrap(), "");
        // And all that Mishmish can wear.
        for piece in crate::friend::wardrobe()["pieces"].as_array().unwrap() {
            let known = &schema["$defs"]["clothes"]["properties"][piece["key"].as_str().unwrap()]["properties"]["kind"]["enum"];
            for kind in piece["kinds"].as_array().unwrap() {
                assert!(known.as_array().is_some_and(|all| all.contains(&kind["key"])), "{}: {} is not in docs/look.schema.json", piece["key"], kind["key"]);
            }
        }
    }

    #[test]
    fn the_example_can_be_worn() {
        let file: Value = serde_json::from_str(include_str!("../docs/looks/Basic black.json")).unwrap();
        assert!(is_look(&file));
        let s = wear(&mine(), &file).unwrap();
        assert_eq!((s.accent.as_str(), s.text.weight, s.dock.items.len()), ("#d9d9d9", 300, 1));
    }
}
