//! Mishary Alafasy's recordings of the adhkar ("Adhkar of the day and night").
//! The first time one is listened to it comes from the internet, and plays
//! while it is still arriving; after that it is on the computer.
use crate::net;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const FROM: &str = "https://archive.org/download/sheikh-mishary-rashid-alafasy-azkar/Sheikh%20Mishary%20Rashid%20Alafasy%20-%20";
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

fn name(kind: &str) -> Option<&'static str> {
    match kind {
        "morning" => Some("%D8%A3%D8%B0%D9%83%D8%A7%D8%B1%20%D8%A7%D9%84%D8%B5%D8%A8%D8%A7%D8%AD"),
        "evening" => Some("%D8%A3%D8%B0%D9%83%D8%A7%D8%B1%20%D8%A7%D9%84%D9%85%D8%B3%D8%A7%D8%A1"),
        _ => None,
    }
}

/// The bytes of a recording that a player asks for ("bytes=5-"), with where
/// they begin and the length of the whole.
pub fn part(dir: &Path, kind: &str, range: Option<&str>) -> Option<(Vec<u8>, u64, u64)> {
    let url = format!("{FROM}{}.mp3", name(kind)?);
    piece(&dir.join("audio").join(format!("adhkar-{kind}.mp3")), &url, range, Duration::from_secs(40))
}

/// The same of a file that the person chose.
pub fn own(file: &Path, range: Option<&str>) -> Option<(Vec<u8>, u64, u64)> {
    file.is_file().then(|| piece(file, "", range, Duration::ZERO))?
}

fn piece(file: &Path, url: &str, range: Option<&str>, patience: Duration) -> Option<(Vec<u8>, u64, u64)> {
    let (from, to) = range.and_then(|r| r.strip_prefix("bytes=")?.split_once('-')).unwrap_or(("0", ""));
    let (from, to) = (from.parse::<u64>().ok()?, to.parse().unwrap_or(u64::MAX));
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
