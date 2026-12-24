//! The prayer times, worked out here from the sun (the method of
//! PrayTimes.org) or as AlAdhan has them, for a month at a time. The same
//! reckoning as in ui/desk/prayer.js, for what is drawn without a page.
use crate::calendar::{self, Kind, Moment};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;

pub const ORDER: [&str; 6] = ["fajr", "sunrise", "dhuhr", "asr", "maghrib", "isha"];
const MINUTE: f64 = 60e3;

#[derive(Clone, Copy)]
enum Isha {
    Angle(f64),
    /// Minutes after maghrib, and in Ramadan.
    After(f64, f64),
}

struct Method {
    key: &'static str,
    id: u32,
    fajr: f64,
    isha: Isha,
    /// The authority's own minutes for each of the six.
    tune: [f64; 6],
}

const fn method(key: &'static str, id: u32, fajr: f64, isha: Isha, tune: [f64; 6]) -> Method {
    Method { key, id, fajr, isha, tune }
}
use Isha::*;
const METHODS: [Method; 13] = [
    method("mwl", 3, 18.0, Angle(17.0), [0.0; 6]),
    method("makkah", 4, 18.5, After(90.0, 120.0), [0.0; 6]),
    method("jordan", 23, 18.0, Angle(18.0), [0.0, 0.0, 0.0, 0.0, 5.0, 0.0]),
    method("egypt", 5, 19.5, Angle(17.5), [0.0; 6]),
    method("karachi", 1, 18.0, Angle(18.0), [0.0; 6]),
    method("isna", 2, 15.0, Angle(15.0), [0.0; 6]),
    method("dubai", 16, 18.2, Angle(18.2), [0.0, 0.0, 3.0, 1.0, 3.0, 0.0]),
    method("kuwait", 9, 18.0, Angle(17.5), [0.0; 6]),
    method("qatar", 10, 18.0, After(90.0, 90.0), [0.0; 6]),
    method("turkey", 13, 18.0, Angle(17.0), [0.0, -7.0, 5.0, 4.0, 7.0, 0.0]),
    method("morocco", 21, 19.0, Angle(17.0), [0.0, 0.0, 5.0, 0.0, 5.0, 0.0]),
    method("sea", 17, 20.0, Angle(18.0), [0.0; 6]),
    method("france", 12, 12.0, Angle(12.0), [0.0; 6]),
];

#[derive(Clone, PartialEq, Debug, Deserialize, Serialize)]
pub struct Place {
    pub ar: String,
    pub en: String,
    pub lat: f64,
    pub lng: f64,
    pub tz: String,
    #[serde(default)]
    pub method: String,
}

/// The first city of the list that has the computer's time zone.
pub fn guess() -> Option<Place> {
    let zone = calendar::own_zone();
    let list = include_str!("../ui/desk/prayer.js").lines().filter_map(|l| serde_json::from_str::<(String, String, String, f64, f64, String, String)>(l.trim().trim_end_matches(',')).ok());
    list.into_iter().find(|c| c.5 == zone).map(|(_, ar, en, lat, lng, tz, method)| Place { ar, en, lat, lng, tz, method })
}

/// The six moments of a day, in their order.
pub type Times = [Moment; 6];

fn julian(mut y: i32, mut m: i32, d: i32) -> f64 {
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = (y as f64 / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y as f64 + 4716.0)).floor() + (30.6001 * (m as f64 + 1.0)).floor() + d as f64 + b - 1524.5
}

/// The sun's declination, and the equation of time in hours.
fn sun(jd: f64) -> (f64, f64) {
    let d = jd - 2451545.0;
    let (g, q) = ((357.529 + 0.98560028 * d).rem_euclid(360.0).to_radians(), (280.459 + 0.98564736 * d).rem_euclid(360.0));
    let l = (q + 1.915 * g.sin() + 0.02 * (2.0 * g).sin()).rem_euclid(360.0).to_radians();
    let e = (23.439 - 0.00000036 * d).to_radians();
    let ra = ((e.cos() * l.sin()).atan2(l.cos()).to_degrees() / 15.0).rem_euclid(24.0);
    ((e.sin() * l.sin()).asin().to_degrees(), q / 15.0 - ra)
}

/// Midnight of a day in Greenwich.
pub fn utc(y: i32, m: i32, d: i32) -> f64 {
    (julian(y, m, d) - 2440587.5) * 864e5
}

fn reckon(place: &Place, (y, m, d): (i32, i32, i32), how: &Method) -> Times {
    let (lat, jd) = (place.lat, julian(y, m, d) - place.lng / 360.0);
    let noon = |t: f64| (12.0 - sun(jd + t).1).rem_euclid(24.0);
    let angle = |angle: f64, t: f64, before: bool| {
        let decl = sun(jd + t).0.to_radians();
        let v = (-angle.to_radians().sin() - decl.sin() * lat.to_radians().sin()) / (decl.cos() * lat.to_radians().cos());
        if v.abs() > 1.0 { f64::NAN } else { noon(t) + v.acos().to_degrees() / 15.0 * if before { -1.0 } else { 1.0 } }
    };
    let asr = |t: f64| angle(-(1.0 / (1.0 + (lat - sun(jd + t).0).abs().to_radians().tan())).atan().to_degrees(), t, false);
    let sinks = if let Angle(a) = how.isha { Some(a) } else { None };
    let mut g = [5.0, 6.0, 12.0, 13.0, 18.0, 18.0];
    let mut t = g;
    for _ in 0..2 {
        t = [angle(how.fajr, g[0] / 24.0, true), angle(0.833, g[1] / 24.0, true), noon(g[2] / 24.0), asr(g[3] / 24.0), angle(0.833, g[4] / 24.0, false), sinks.map_or(f64::NAN, |a| angle(a, g[5] / 24.0, false))];
        for (g, t) in g.iter_mut().zip(t) {
            if !t.is_nan() {
                *g = t;
            }
        }
    }
    let middle = utc(y, m, d) + 12.0 * 3600e3;
    let ahead = calendar::ahead(Some(&place.tz), middle) / 3600e3;
    t.iter_mut().for_each(|t| *t += ahead - place.lng / 15.0);
    if let After(usual, ramadan) = how.isha {
        t[5] = t[4] + if calendar::day(Some(&place.tz), Kind::Hijri, middle).month == 9 { ramadan } else { usual } / 60.0;
    }
    // Far from the equator the sun doesn't sink far enough: a share of the
    // night, by the angle.
    let night = (t[1] - t[4]).rem_euclid(24.0);
    let share = how.fajr / 60.0 * night;
    if t[0].is_nan() || t[1] - t[0] > share {
        t[0] = t[1] - share;
    }
    if let Some(a) = sinks {
        let share = a / 60.0 * night;
        if t[5].is_nan() || t[5] - t[4] > share {
            t[5] = t[4] + share;
        }
    }
    let begin = utc(y, m, d) - ahead * 3600e3;
    std::array::from_fn(|i| begin + ((t[i] * 60.0 + 0.5).floor() + how.tune[i]) * MINUTE)
}

fn key(y: i32, m: i32, d: i32) -> String {
    format!("{y}-{m:02}-{d:02}")
}

/// Today's times, which prayer comes next, and when: after isha it is
/// tomorrow's fajr.
#[derive(Clone, PartialEq, Debug)]
pub struct Today {
    pub times: Times,
    pub next: usize,
    pub at: Moment,
}

/// What the settings say about it.
#[derive(Clone, PartialEq)]
pub struct Reckoning {
    pub place: Place,
    method: &'static str,
    online: bool,
    tune: HashMap<String, i32>,
}

impl Reckoning {
    pub fn new(desk: &crate::settings::Desk) -> Option<Self> {
        let place = serde_json::from_value(desk.place.clone()).ok().or_else(guess)?;
        let of = |name: &str| METHODS.iter().find(|m| m.key == name).map(|m| m.key);
        let method = of(&desk.prayer_method).or(of(&place.method)).unwrap_or("mwl");
        Some(Self { place, method, online: desk.prayer_source == "online", tune: desk.prayer_tune.clone() })
    }

    fn method(&self) -> &'static Method {
        METHODS.iter().find(|m| m.key == self.method).unwrap_or(&METHODS[0])
    }

    /// Whose table it is: written as the pages write it.
    fn signature(&self) -> String {
        format!("{:.4},{:.4},{},{}", self.place.lat, self.place.lng, self.place.tz, self.method)
    }

    pub fn today(&self, kept: &Value, now: Moment) -> Today {
        let table = Some(&kept["prayerTable"]).filter(|t| self.online && t["sig"] == self.signature().as_str());
        let of = |at: Moment| {
            let d = calendar::day(Some(&self.place.tz), Kind::Common, at);
            let from = table.map(|t| &t["days"][key(d.year, d.month, d.day)]).and_then(|t| ORDER.iter().map(|k| t[*k].as_f64()).collect::<Option<Vec<_>>>());
            let times: Times = from.and_then(|t| t.try_into().ok()).unwrap_or_else(|| reckon(&self.place, (d.year, d.month, d.day), self.method()));
            std::array::from_fn(|i| times[i] + self.tune.get(ORDER[i]).copied().unwrap_or(0) as f64 * MINUTE)
        };
        let times: Times = of(now);
        if let Some(next) = (0..6).find(|i| *i != 1 && times[*i] > now) {
            return Today { times, next, at: times[next] };
        }
        // The middle of today and a day more is always tomorrow.
        let d = calendar::day(Some(&self.place.tz), Kind::Common, now);
        let tomorrow = utc(d.year, d.month, d.day + 1) + 12.0 * 3600e3 - calendar::ahead(Some(&self.place.tz), now);
        Today { times, next: 0, at: of(tomorrow)[0] }
    }

    pub fn name(&self, which: usize, at: Moment, english: bool) -> &'static str {
        let friday = which == 2 && calendar::day(Some(&self.place.tz), Kind::Common, at).weekday == 5;
        match (english, friday) {
            (true, true) => "Jumu'ah",
            (false, true) => "الجمعة",
            (true, false) => ["Fajr", "Sunrise", "Dhuhr", "Asr", "Maghrib", "Isha"][which],
            (false, false) => ["الفجر", "الشروق", "الظهر", "العصر", "المغرب", "العشاء"][which],
        }
    }

    /// Asks AlAdhan for the months that aren't kept yet. Gives the new table,
    /// if there is one, and whether all of it is there.
    pub fn fetch(&self, kept: &Value, now: Moment) -> (Option<Value>, bool) {
        if !self.online {
            return (None, true);
        }
        let sig = self.signature();
        let mut table = Some(kept["prayerTable"].clone()).filter(|t| t["sig"] == sig.as_str() && t["months"].is_object() && t["days"].is_object()).unwrap_or_else(|| json!({ "sig": sig, "months": {}, "days": {} }));
        let (mut new, mut all) = (false, true);
        for at in [now, now + 36.0 * 3600e3] {
            let d = calendar::day(Some(&self.place.tz), Kind::Common, at);
            let month = format!("{}-{}", d.year, d.month);
            if !table["months"][&month].is_null() {
                continue;
            }
            let Some(days) = self.month(d.year, d.month) else {
                all = false;
                continue;
            };
            table["days"].as_object_mut().unwrap().extend(days);
            table["months"][&month] = json!(now);
            new = true;
        }
        if new {
            let d = calendar::day(Some(&self.place.tz), Kind::Common, now - 3.0 * 864e5);
            let old = key(d.year, d.month, d.day);
            table["days"].as_object_mut().unwrap().retain(|k, _| *k >= old);
        }
        (new.then_some(table), all)
    }

    fn month(&self, y: i32, m: i32) -> Option<serde_json::Map<String, Value>> {
        let url = format!("https://api.aladhan.com/v1/calendar/{y}/{m}?latitude={}&longitude={}&method={}&school=0&iso8601=true&timezonestring={}", self.place.lat, self.place.lng, self.method().id, self.place.tz.replace('/', "%2F"));
        let mut all = Vec::new();
        crate::net::get(&url, |piece| {
            all.extend_from_slice(piece);
            if all.len() < 1 << 22 { Ok(()) } else { Err("too long".into()) }
        })
        .ok()?;
        read_month(&serde_json::from_slice(&all).ok()?)
    }
}

fn read_month(all: &Value) -> Option<serde_json::Map<String, Value>> {
    let mut days = serde_json::Map::new();
    for x in all["data"].as_array()? {
        let date: Vec<i32> = x["date"]["gregorian"]["date"].as_str()?.split('-').filter_map(|n| n.parse().ok()).collect();
        let times: Option<serde_json::Map<_, _>> = ORDER.iter().zip(["Fajr", "Sunrise", "Dhuhr", "Asr", "Maghrib", "Isha"]).map(|(k, name)| Some((k.to_string(), json!(moment(x["timings"][name].as_str()?)?)))).collect();
        if let (&[d, m, y], Some(times)) = (&date[..], times) {
            days.insert(key(y, m, d), times.into());
        }
    }
    (!days.is_empty()).then_some(days)
}

/// `2026-12-24T05:30:00+03:00 (+03)`
fn moment(text: &str) -> Option<Moment> {
    let number = |from: usize, to: usize| text.get(from..to)?.parse::<i32>().ok();
    let at = utc(number(0, 4)?, number(5, 7)?, number(8, 10)?) + (number(11, 13)? * 60 + number(14, 16)?) as f64 * MINUTE + number(17, 19).unwrap_or(0) as f64 * 1e3;
    let ahead = match text.get(19..20) {
        Some(sign @ ("+" | "-")) => (number(20, 22)? * 60 + number(23, 25)?) as f64 * if sign == "-" { -MINUTE } else { MINUTE },
        _ => 0.0,
    };
    Some(at - ahead)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_aladhan_writes_is_read() {
        assert_eq!(moment("1970-01-02T03:30:00+03:00 (+03)"), Some(864e5 + 30.0 * MINUTE));
        assert_eq!(moment("no"), None);
    }

    /// Against ui/desk/prayer.js: GB_TIMES is a file that node wrote with it.
    #[test]
    fn the_same_as_on_the_pages() {
        let Ok(file) = std::env::var("GB_TIMES") else { return };
        let all: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        // Windows knows of newer rules for Morocco than the browser.
        for x in all.iter().filter(|x| x["place"]["tz"] != "Africa/Casablanca") {
            let desk = crate::settings::Desk { place: x["place"].clone(), prayer_method: x["method"].as_str().unwrap().into(), ..crate::settings::Settings::defaults().desk };
            let r = Reckoning { online: false, tune: HashMap::new(), ..Reckoning::new(&desk).unwrap() };
            let now = x["now"].as_f64().unwrap();
            let got = r.today(&json!({}), now);
            assert_eq!(json!([got.times, ORDER[got.next], got.at]), json!([ORDER.map(|k| x["times"][k].as_f64()), x["next"], x["at"].as_f64()]), "{x}");
            let tz = Some(r.place.tz.as_str());
            use Kind::*;
            let words = [
                calendar::say(false, Common, "EEEEdMMMMy", tz, now), calendar::say(true, Common, "EEEEdMMMMy", tz, now), calendar::say(false, Hijri, "dMMMMy", tz, now), calendar::say(true, Hijri, "dMMMMy", tz, now),
                calendar::say(false, Common, "hhmm", tz, now), calendar::say(true, Common, "hhmm", tz, now), calendar::say(true, Common, "HHmm", tz, now), calendar::say(false, Common, "MMMMy", tz, now), calendar::say(false, Hijri, "MMMMy", tz, now),
            ];
            assert_eq!(json!(words), x["words"]);
        }
        println!("{} days", all.len());
    }
}
