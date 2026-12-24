//! The recordings of the adhkar by several reciters, from the Internet Archive.
//! The first time one is listened to it comes from the internet, and plays
//! while it is still arriving; after that it is on the computer.
use crate::net;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const FROM: &str = "https://archive.org/download/";
/// Who recites, for the morning and for the evening; the same twice is one
/// recording for both. The names of the people are in ui/desk/looks.js.
const VOICES: &[(&str, &str, &str)] = &[
    (
        "alafasy",
        "sheikh-mishary-rashid-alafasy-azkar/Sheikh%20Mishary%20Rashid%20Alafasy%20-%20%D8%A3%D8%B0%D9%83%D8%A7%D8%B1%20%D8%A7%D9%84%D8%B5%D8%A8%D8%A7%D8%AD.mp3",
        "sheikh-mishary-rashid-alafasy-azkar/Sheikh%20Mishary%20Rashid%20Alafasy%20-%20%D8%A3%D8%B0%D9%83%D8%A7%D8%B1%20%D8%A7%D9%84%D9%85%D8%B3%D8%A7%D8%A1.mp3",
    ),
    ("abbad", "adkar-Morning-Evening/athkar_05.mp3", "adkar-Morning-Evening/athkar_06.mp3"),
    ("jibreel", "adkar-Morning-Evening/athkar_07.mp3", "adkar-Morning-Evening/athkar_08.mp3"),
    ("otaibi", "adkar-Morning-Evening/athkar_21.mp3", "adkar-Morning-Evening/athkar_22.mp3"),
    ("rifai", "adkar-Morning-Evening/athkar_30.mp3", "adkar-Morning-Evening/athkar_30.mp3"),
    ("asiri", "adkar-Morning-Evening/athkar_31.mp3", "adkar-Morning-Evening/athkar_31.mp3"),
    ("sahood", "adkar-Morning-Evening/athkar_29.mp3", "adkar-Morning-Evening/athkar_29.mp3"),
    ("abkar", "AthkarAlsabahAbdulazizBi356856835685683356568/Athkar%20Idrees%20Abkar.mp3", "AthkarAlsabahAbdulazizBi356856835685683356568/Athkar%20Idrees%20Abkar.mp3"),
    ("labban", "AthkarAlsabahAbdulazizBi356856835685683356568/Athkar%20Alsabah%20-%20Faisal%20Labban.mp3", "AthkarAlsabahAbdulazizBi356856835685683356568/Athkar%20Almasaa%20-%20Faisal%20Labban.mp3"),
    ("ibrahim", "AthkarAlsabahAbdulazizBi356856835685683356568/AthkarAlsabah-AbdulazizBinIbrahim.mp3", "AthkarAlsabahAbdulazizBi356856835685683356568/AthkarAlmasaa-AbdulazizBinIbrahim.mp3"),
    ("muaiqly", "adkar-Morning-Evening/athkar_25.mp3", ""),
    ("asmari", "adkar-Morning-Evening/athkar_26.mp3", ""),
    ("failakawi", "adkar-Morning-Evening/athkar_28.mp3", ""),
    ("ghamdi", "20250607_20250607_1005/%D8%A3%D8%B0%D9%83%D8%A7%D8%B1%20%D8%A7%D9%84%D8%B5%D8%A8%D8%A7%D8%AD%20%D9%84%D9%84%D8%B4%D9%8A%D8%AE%20%D8%B3%D8%B9%D8%AF%20%D8%A7%D9%84%D8%BA%D8%A7%D9%85%D8%AF%D9%8A.mp3", ""),
    ("dosari", "20250607_20250607_0959/%D8%A3%D8%B0%D9%83%D8%A7%D8%B1%20%D8%A7%D9%84%D8%B5%D8%A8%D8%A7%D8%AD%20%20%D8%A8%D8%B5%D9%88%D8%AA%20%D8%A7%D9%84%D8%B4%D9%8A%D8%AE%20%D9%8A%D8%A7%D8%B3%D8%B1%20%D8%A7%D9%84%D8%AF%D9%88%D8%B3%D8%B1%D9%8A.mp3", ""),
];
/// A player looks at the end of a recording before it begins, so the end
/// comes on its own, next to the rest.
const END: usize = 256 << 10;
/// The most a player gets at once.
const PIECE: u64 = 1 << 20;
/// What has to be there before it gets anything.
const ENOUGH: u64 = 128 << 10;

/// A recording on its way.
#[derive(Default)]
struct Way {
    size: u64,
    here: u64,
    end: Vec<u8>,
    over: bool,
}
type Shared = Arc<(Mutex<Way>, Condvar)>;

/// The file that a recording ("evening-abbad") is kept in, and where it is from.
fn name(kind: &str) -> Option<(String, String)> {
    let (time, who) = kind.split_once('-')?;
    let (_, morning, evening) = VOICES.iter().find(|v| v.0 == who)?;
    let from = match time {
        "morning" => morning,
        "evening" => evening,
        _ => return None,
    };
    let file = match who {
        // As they were called when there was only this one.
        "alafasy" => format!("adhkar-{time}.mp3"),
        _ if morning == evening => format!("adhkar-both-{who}.mp3"),
        _ => format!("adhkar-{time}-{who}.mp3"),
    };
    (!from.is_empty()).then(|| (file, format!("{FROM}{from}")))
}

/// Whether this voice is there for that time.
pub fn has(who: &str, evening: bool) -> bool {
    VOICES.iter().any(|v| v.0 == who && !(evening && v.2.is_empty()))
}

/// The bytes of a recording that a player asks for ("bytes=5-"), with where
/// they begin and the length of the whole.
pub fn part(dir: &Path, kind: &str, range: Option<&str>) -> Option<(Vec<u8>, u64, u64)> {
    let (file, url) = name(kind)?;
    piece(&dir.join("audio").join(file), &url, range, Duration::from_secs(40))
}

/// The same of a file that the person chose.
pub fn own(file: &Path, range: Option<&str>) -> Option<(Vec<u8>, u64, u64)> {
    file.is_file().then(|| piece(file, "", range, Duration::ZERO))?
}

/// The one for the prayers that comes with the program (ui/control/ring.js).
pub fn falah(range: Option<&str>) -> Option<(Vec<u8>, u64, u64)> {
    let all: &[u8] = include_bytes!("../sounds/falah.mp3");
    let (from, to) = asked(range)?;
    let last = to.min(all.len() as u64 - 1).min(from.checked_add(PIECE - 1)?);
    let part = all.get(from as usize..=last as usize).filter(|p| !p.is_empty())?;
    Some((part.to_vec(), from, all.len() as u64))
}

/// "bytes=5-" as numbers.
fn asked(range: Option<&str>) -> Option<(u64, u64)> {
    let (from, to) = range.and_then(|r| r.strip_prefix("bytes=")?.split_once('-')).unwrap_or(("0", ""));
    Some((from.parse().ok()?, to.parse().unwrap_or(u64::MAX)))
}

fn piece(file: &Path, url: &str, range: Option<&str>, patience: Duration) -> Option<(Vec<u8>, u64, u64)> {
    let (from, to) = asked(range)?;
    let read = |path: &Path, size: u64, here: u64| {
        let mut bytes = Vec::new();
        let mut file = File::open(path).ok()?;
        file.seek(SeekFrom::Start(from)).ok()?;
        file.take(to.min(here.checked_sub(1)?).min(from + PIECE - 1).checked_sub(from)? + 1).read_to_end(&mut bytes).ok()?;
        (!bytes.is_empty()).then_some((bytes, from, size))
    };
    let kept = || File::open(file).and_then(|f| f.metadata()).map(|m| m.len()).ok();
    if let Some(size) = kept() {
        return read(file, size, size);
    }
    let shared = on_its_way(file, url);
    let until = Instant::now() + patience;
    let mut way = shared.0.lock().unwrap();
    loop {
        if let Some(size) = way.over.then(kept).flatten() {
            return read(file, size, size);
        }
        if way.size > 0 {
            if from >= way.size {
                return None;
            }
            if way.here >= to.min(way.size - 1).min(from + ENOUGH - 1) + 1 {
                return read(&file.with_extension("part"), way.size, way.here);
            }
            if let Some(at) = from.checked_sub(way.size - way.end.len() as u64) {
                let last = to.min(way.size - 1) - (from - at);
                return Some((way.end.get(at as usize..=last as usize)?.to_vec(), from, way.size));
            }
        }
        let left = until.saturating_duration_since(Instant::now());
        if way.over || left.is_zero() {
            return None;
        }
        way = shared.1.wait_timeout(way, left).unwrap().0;
    }
}

/// Begins to fetch a recording, or finds the one that is being fetched.
fn on_its_way(file: &Path, url: &str) -> Shared {
    static WAYS: Mutex<Vec<(PathBuf, Shared)>> = Mutex::new(Vec::new());
    let mut ways = WAYS.lock().unwrap();
    ways.retain(|(_, w)| !w.0.lock().unwrap().over);
    if let Some((_, shared)) = ways.iter().find(|(f, _)| f == file) {
        return shared.clone();
    }
    let shared = Shared::default();
    ways.push((file.to_owned(), shared.clone()));
    let (way, from) = (shared.clone(), url.to_owned());
    std::thread::spawn(move || {
        let (mut end, mut size) = (Vec::new(), 0);
        let got = net::ask(&from, &format!("Range: bytes=-{END}"), |bytes, whole| {
            end.extend_from_slice(bytes);
            size = whole;
            if end.len() > END { Err("too much".into()) } else { Ok(()) }
        });
        if got.is_ok() && end.len() as u64 == size.min(END as u64) {
            let mut w = way.0.lock().unwrap();
            // The other one goes by the same file, or this one is of no use.
            if w.size == 0 || w.size == size {
                (w.size, w.end) = (size, end);
            }
            way.1.notify_all();
        }
    });
    let (way, file, url) = (shared.clone(), file.to_owned(), url.to_owned());
    std::thread::spawn(move || {
        let _ = arrive(&way, &file, &url);
        way.0.lock().unwrap().over = true;
        way.1.notify_all();
    });
    shared
}

/// Fetches the whole. When the connection breaks it goes on where it was.
fn arrive(way: &Shared, file: &Path, url: &str) -> Result<(), String> {
    let part = file.with_extension("part");
    std::fs::create_dir_all(file.parent().unwrap_or(file)).map_err(|e| e.to_string())?;
    let mut out = File::create(&part).map_err(|e| e.to_string())?;
    let (mut here, mut size, mut tries) = (0u64, 0u64, 0);
    loop {
        let before = here;
        let got = net::ask(url, &format!("Range: bytes={here}-"), |bytes, whole| {
            if size != 0 && size != whole {
                return Err("another file".into());
            }
            size = whole;
            out.write_all(bytes).map_err(|e| e.to_string())?;
            here += bytes.len() as u64;
            let mut w = way.0.lock().unwrap();
            if w.size != size {
                w.end = Vec::new();
            }
            (w.size, w.here) = (size, here);
            way.1.notify_all();
            Ok(())
        });
        if size > 0 && here >= size {
            break;
        }
        tries = if here > before { 0 } else { tries + 1 };
        if tries == 3 {
            drop(out);
            let _ = std::fs::remove_file(&part);
            return Err(got.err().unwrap_or("it ended early".into()));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    drop(out);
    std::fs::rename(&part, file).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// The window offers just the voices that are here, and for the evening
    /// only the ones that have it.
    #[test]
    fn voices_are_the_ones_offered() {
        let page = include_str!("../ui/desk/looks.js");
        let list = page.split_once("const VOICES = [").unwrap().1.split_once("];").unwrap().0;
        assert_eq!(list.matches("['").count(), VOICES.len());
        for (who, _, evening) in VOICES {
            let line = list.split_once(&format!("['{who}'")).unwrap().1.split_once(']').unwrap().0;
            assert_eq!(line.ends_with("true"), evening.is_empty(), "{who}");
            assert!(name(&format!("morning-{who}")).unwrap().1.ends_with(".mp3"));
            assert_eq!(name(&format!("evening-{who}")).is_some(), !evening.is_empty());
        }
        assert_eq!(name("morning-alafasy").unwrap().0, "adhkar-morning.mp3");
        assert!(name("noon-abbad").is_none() && name("morning").is_none() && name("morning-../x").is_none());
    }

    #[test]
    fn the_one_for_prayers_is_here() {
        let (all, from, size) = falah(None).unwrap();
        assert!(from == 0 && all.len() as u64 == size && all[0] == 0xff);
        assert_eq!(falah(Some("bytes=100-199")).unwrap(), (all[100..200].to_vec(), 100, size));
        assert_eq!(falah(Some(&format!("bytes={}-", size - 5))).unwrap().0.len(), 5);
        assert!(falah(Some(&format!("bytes={size}-"))).is_none() && falah(Some("bytes=9-3")).is_none());
        // It is the one that a new installation plays.
        let fresh: serde_json::Value = serde_json::from_str(include_str!("../fresh.json")).unwrap();
        assert_eq!(fresh["notch"]["prayer"]["sound"], "falah");
        assert!(include_str!("../ui/control/ring.js").contains("RECORDED = ['falah']"));
    }

    /// A server with one file. It sends `pace` bytes at a time, and hangs up
    /// after `cut` of them.
    fn serve(all: Vec<u8>, pace: usize, cut: usize) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/a.mp3", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let (mut stream, all) = (stream.unwrap(), all.clone());
                std::thread::spawn(move || {
                    let mut asked = Vec::new();
                    let mut byte = [0];
                    while !asked.ends_with(b"\r\n\r\n") && stream.read(&mut byte).unwrap() == 1 {
                        asked.push(byte[0]);
                    }
                    let asked = String::from_utf8(asked).unwrap();
                    let (from, to) = asked.split("bytes=").nth(1).unwrap().lines().next().unwrap().split_once('-').unwrap();
                    let from = if from.is_empty() { all.len().saturating_sub(to.parse().unwrap()) } else { from.parse().unwrap() };
                    let _ = write!(stream, "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{}/{}\r\nConnection: close\r\n\r\n", all.len() - from, all.len() - 1, all.len());
                    for piece in all[from..].chunks(pace).take(cut.div_ceil(pace)) {
                        if stream.write_all(piece).is_err() {
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                });
            }
        });
        url
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("audio").join("a.mp3")
    }

    #[test]
    fn a_kept_one_is_given_in_the_parts_that_are_asked_for() {
        let file = folder("flix-desk-test-kept");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let all: Vec<u8> = (0..3_000_000u32).map(|n| (n % 251) as u8).collect();
        std::fs::write(&file, &all).unwrap();
        let part = |range| piece(&file, "http://127.0.0.1:1/", range, Duration::ZERO);
        assert_eq!(part(Some("bytes=5-9")), Some((all[5..10].to_vec(), 5, 3_000_000)));
        assert_eq!(part(Some("bytes=2999990-")), Some((all[2_999_990..].to_vec(), 2_999_990, 3_000_000)));
        assert_eq!(part(Some("bytes=0-")).unwrap().0.len() as u64, PIECE);
        assert_eq!(part(None).unwrap().0.len() as u64, PIECE);
        assert!(part(Some("bytes=3000000-")).is_none() && part(Some("bytes=9-5")).is_none());
        assert!(super::part(file.parent().unwrap(), "../x", None).is_none());
        std::fs::remove_dir_all(file.parent().unwrap().parent().unwrap()).unwrap();
    }

    #[test]
    fn it_can_be_listened_to_while_it_arrives() {
        let file = folder("flix-desk-test-arriving");
        let all: Vec<u8> = (0..4_000_000u32).map(|n| (n % 251) as u8).collect();
        // Whole in about a second, over connections that break off.
        let url = serve(all.clone(), 20_000, 1_500_000);
        let part = |range: &str| piece(&file, &url, Some(range), Duration::from_secs(20));
        let start = Instant::now();
        let (first, from, size) = part("bytes=0-").unwrap();
        assert!((from, size) == (0, 4_000_000) && first.len() as u64 >= ENOUGH && all.starts_with(&first));
        assert_eq!(part("bytes=3999872-"), Some((all[3_999_872..].to_vec(), 3_999_872, 4_000_000)));
        assert!(!file.exists(), "it was there before it was asked for");
        let soon = start.elapsed();
        let mut heard = first;
        while (heard.len() as u64) < size {
            let (next, at, _) = part(&format!("bytes={}-", heard.len())).unwrap();
            assert_eq!(at, heard.len() as u64);
            heard.extend(next);
        }
        assert!(heard == all);
        for _ in 0..100 {
            if file.exists() { break; }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(std::fs::read(&file).unwrap() == all);
        assert!(start.elapsed() > soon * 3, "{soon:?} of {:?}", start.elapsed());
        std::fs::remove_dir_all(file.parent().unwrap().parent().unwrap()).unwrap();
    }

    #[test]
    fn without_the_internet_it_says_so() {
        let file = folder("flix-desk-test-none");
        assert_eq!(piece(&file, "http://127.0.0.1:1/a.mp3", None, Duration::from_secs(20)), None);
        assert!(!file.exists() && !file.with_extension("part").exists());
        std::fs::remove_dir_all(file.parent().unwrap().parent().unwrap()).unwrap();
    }

    /// Needs the internet.
    #[test]
    #[ignore]
    fn the_recordings_arrive() {
        let dir = std::env::temp_dir().join("flix-desk-test-adhkar");
        let _ = std::fs::remove_dir_all(&dir);
        for kind in ["morning", "evening"] {
            let start = Instant::now();
            let (first, _, size) = part(&dir, kind, Some("bytes=0-")).unwrap();
            assert!(first.starts_with(b"ID3") || first[0] == 0xff);
            let end = part(&dir, kind, Some(&format!("bytes={}-", size - 128))).unwrap();
            println!("{kind}: {size} bytes, begins after {:?}", start.elapsed());
            assert_eq!(end.0.len(), 128);
        }
        std::thread::sleep(Duration::from_secs(1));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
