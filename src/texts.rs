//! The Quran and the hadiths, from the files of the pages. They are read when
//! one is wanted, and only that one stays in memory.
use serde_json::{json, Value};

/// Reads a file of the pages, such as `desk/quran.js`.
pub type Reads<'a> = &'a dyn Fn(&str) -> Option<String>;

pub const VERSES: usize = 6236;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Verse {
    /// Which one of all, from 0.
    pub index: usize,
    pub text: String,
    pub english: String,
    /// The surah from 0, its names, how many verses it has, and whether it is
    /// from Medina.
    pub surah: usize,
    pub names: [String; 3],
    pub of: usize,
    pub medinan: bool,
    /// From 1.
    pub ayah: usize,
}

/// The value after `name` in a file that a page runs.
fn after(text: &str, name: &str) -> Option<Value> {
    let rest = &text[text.find(name)? + name.len()..];
    serde_json::Deserializer::from_str(rest).into_iter::<Value>().next()?.ok()
}

/// Every surah: its names, how many verses it has, and where they begin.
fn surahs(file: &str) -> Option<Vec<(usize, Value)>> {
    let mut at = 0;
    let list = after(file, "surahs:")?;
    Some(list.as_array()?.iter().map(|s| {
        let begins = at;
        at += s[3].as_u64().unwrap_or(0) as usize;
        (begins, s.clone())
    }).collect())
}

/// Which verse of all each surah begins with.
pub fn starts(reads: Reads) -> Option<Vec<usize>> {
    Some(surahs(&reads("desk/quran.js")?)?.iter().map(|s| s.0).collect())
}

/// One of the list in ui/desk/looks.js, or its first: the key, and the folder
/// or the bit rate.
pub fn reciter(reads: Reads, key: &str) -> Option<(String, Value)> {
    let file = reads("desk/looks.js")?;
    let list = &file[file.find("RECITERS = [")?..];
    let of = |key: &str| {
        let one: Value = serde_json::Deserializer::from_str(&list[list.find(&format!("[{}", json!(key)))?..]).into_iter().next()?.ok()?;
        Some((one[0].as_str()?.to_owned(), one[1].clone()))
    };
    of(key).or_else(|| of("ar.alafasy"))
}

pub fn verse(reads: Reads, index: usize, english: bool) -> Option<Verse> {
    let index = index.min(VERSES - 1);
    let file = reads("desk/quran.js")?;
    let all = after(&file, "\nar:")?;
    let list = surahs(&file)?;
    let (surah, (begins, s)) = list.iter().enumerate().rev().find(|(_, s)| s.0 <= index)?;
    let name = |i: usize| s[i].as_str().unwrap_or_default().to_owned();
    let english = if english { after(&reads("desk/en.js")?, "MonQuranEN =").and_then(|t| Some(t.as_str()?.lines().nth(index)?.to_owned())) } else { None };
    Some(Verse { index, text: all.as_str()?.lines().nth(index)?.into(), english: english.unwrap_or_default(), surah, names: [name(0), name(1), name(2)], of: s[3].as_u64()? as usize, medinan: s[4] == 1, ayah: index - begins + 1 })
}

/// Short and medium verses read well; the shortest pieces, letters alone, are
/// left out.
pub fn short_ones(reads: Reads) -> Vec<usize> {
    let file = reads("desk/quran.js").unwrap_or_default();
    let all = after(&file, "\nar:").unwrap_or_default();
    all.as_str().unwrap_or_default().lines().enumerate().filter(|(_, v)| (40..=240).contains(&v.encode_utf16().count())).map(|(i, _)| i).collect()
}

/// Which one the day has: the same on every computer.
pub fn of_day(turn: i64, n: usize) -> usize {
    ((turn as i32).wrapping_add(1).wrapping_mul(2654435761u32 as i32) as u32 as usize).checked_rem(n).unwrap_or(0)
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Hadith {
    /// Its place in the list, how many there are, and its number.
    pub index: usize,
    pub of: usize,
    pub id: i64,
    pub text: String,
    pub from: String,
    /// The same in English, if that was asked for.
    pub english: String,
    pub english_from: String,
}

/// The one with that number, or the first one, and how many further on.
pub fn hadith(reads: Reads, id: i64, further: i64, english: bool) -> Option<Hadith> {
    let all = after(&reads("desk/hadith.js")?, "DeskHadith =")?;
    let all = all.as_array()?;
    let of = all.len();
    let index = all.iter().position(|x| x["i"] == id).unwrap_or(0) as i64 + further;
    let index = index.rem_euclid(of as i64) as usize;
    let text = |x: &Value, k: &str| x[k].as_str().unwrap_or_default().to_owned();
    let x = &all[index];
    let other = if english { after(&reads("desk/hadith-en.js")?, "DeskHadithEn =").and_then(|l| l.as_array()?.iter().find(|e| e["i"] == x["i"]).cloned()) } else { None }.unwrap_or_default();
    Some(Hadith { index, of, id: x["i"].as_i64()?, text: text(x, "t"), from: text(x, "a"), english: text(&other, "t"), english_from: text(&other, "a") })
}

#[cfg(test)]
pub fn from_folder(name: &str) -> Option<String> {
    std::fs::read_to_string(format!("ui/{name}")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verses_are_where_they_belong() {
        let v = verse(&from_folder, 0, true).unwrap();
        assert_eq!((v.surah, v.ayah, v.of, v.medinan, v.names[1].as_str()), (0, 1, 7, false, "Al-Faatiha"));
        assert!(v.english.starts_with("In the name of Allah"));
        let v = verse(&from_folder, 261, false).unwrap();
        assert_eq!((v.surah, v.ayah, v.of, v.medinan), (1, 255, 286, true));
        assert!(v.english.is_empty());
        let v = verse(&from_folder, VERSES - 1, false).unwrap();
        assert_eq!((v.surah, v.ayah), (113, 6));
        let short = short_ones(&from_folder);
        assert!(short.len() > 2000 && short.iter().all(|i| *i < VERSES));
    }

    #[test]
    fn reciters_are_found() {
        assert_eq!(reciter(&from_folder, "ar.alafasy").unwrap().1, 128);
        assert_eq!(reciter(&from_folder, "ea.ali_jaber_64kbps").unwrap(), ("ea.ali_jaber_64kbps".into(), json!("Ali_Jaber_64kbps")));
        assert_eq!(reciter(&from_folder, "nobody").unwrap().0, "ar.alafasy");
        assert_eq!(starts(&from_folder).unwrap()[..3], [0, 7, 293]);
    }

    #[test]
    fn hadiths_go_round() {
        let first = hadith(&from_folder, 0, 0, true).unwrap();
        assert_eq!((first.index, first.of), (0, 362));
        assert!(!first.english.is_empty() && !first.from.is_empty());
        assert_eq!(hadith(&from_folder, first.id, -1, false).unwrap().index, 361);
        assert_eq!(hadith(&from_folder, first.id, 1, false).unwrap().index, 1);
    }

    /// As `dailyVerse` in ui/desk/desk.js has it.
    #[test]
    fn the_day_has_one() {
        assert_eq!([0, 1, 20000].map(|d| of_day(d, 6236)), [2654435761u64 as usize % 6236, (2654435761u64 * 2 % (1 << 32)) as usize % 6236, (2654435761u64 * 20001 % (1 << 32)) as usize % 6236]);
    }
}
