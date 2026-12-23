//! New versions of Flix Desk, from its releases on GitHub. Nothing is put on
//! the computer before the person says so, and only a file that is exactly
//! the one its release names. The installer does the rest (`--update` in
//! installer/src/main.rs): it keeps a copy of the settings and of the old
//! program, and goes back to them if the new one doesn't start.
use crate::{net, setup};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use windows_sys::Win32::Security::Cryptography::{BCryptCloseAlgorithmProvider, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash, BCryptHashData, BCryptOpenAlgorithmProvider, BCRYPT_SHA256_ALGORITHM};

/// Another place can be named when it is built, to try updates out.
const RELEASES: &str = match option_env!("GLASSBAR_RELEASES") {
    Some(other) => other,
    None => "https://github.com/Sattout-Flix/Flix-Desk/releases",
};
const SETUP: &str = "Flix-Desk-Setup.exe";
const EVERY: Duration = Duration::from_secs(12 * 3600);
/// No installer of Flix Desk is as large as this.
const MOST: u64 = 200 << 20;

/// latest.json of a release, as .github/workflows/release.yml writes it.
#[derive(Deserialize, Serialize, Clone, PartialEq, Debug)]
pub struct Version {
    pub version: String,
    pub size: u64,
    pub sha256: String,
}

/// What it remembers: update.json next to the settings.
#[derive(Deserialize, Serialize, Clone, Default)]
#[serde(default)]
struct Memory {
    /// The person was told of this one.
    told: String,
    /// This one didn't start here; the installer writes it.
    failed: String,
}

struct Shared {
    dir: PathBuf,
    automatic: AtomicBool,
    busy: AtomicBool,
    found: Mutex<Option<Version>>,
}

#[derive(Clone)]
pub struct Updates(Arc<Shared>);

fn number(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.trim_start_matches('v').split('.').map(|p| p.parse().ok());
    let all = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(all)
}

fn newer(version: &str, than: &str) -> bool {
    matches!((number(version), number(than)), (Some(a), Some(b)) if a > b)
}

fn read(text: &[u8]) -> Result<Version, String> {
    let v: Version = serde_json::from_slice(text).map_err(|e| e.to_string())?;
    let hash = v.sha256.len() == 64 && v.sha256.bytes().all(|b| b.is_ascii_hexdigit());
    if number(&v.version).is_none() || !hash || v.size == 0 || v.size > MOST {
        return Err("not a release".into());
    }
    Ok(v)
}

struct Sha256(*mut core::ffi::c_void, *mut core::ffi::c_void);

impl Sha256 {
    fn new() -> Self {
        let (mut kind, mut hash) = (std::ptr::null_mut(), std::ptr::null_mut());
        unsafe {
            BCryptOpenAlgorithmProvider(&mut kind, BCRYPT_SHA256_ALGORITHM, std::ptr::null(), 0);
            BCryptCreateHash(kind, &mut hash, std::ptr::null_mut(), 0, std::ptr::null(), 0, 0);
        }
        Self(kind, hash)
    }

    fn add(&mut self, bytes: &[u8]) {
        unsafe { BCryptHashData(self.1, bytes.as_ptr(), bytes.len() as u32, 0) };
    }

    fn text(self) -> String {
        let mut out = [0u8; 32];
        // All zeros if Windows couldn't work it out: that is no file's.
        unsafe { BCryptFinishHash(self.1, out.as_mut_ptr(), 32, 0) };
        out.iter().map(|b| format!("{b:02x}")).collect()
    }
}

impl Drop for Sha256 {
    fn drop(&mut self) {
        unsafe {
            BCryptDestroyHash(self.1);
            BCryptCloseAlgorithmProvider(self.0, 0);
        }
    }
}

/// Writes the installer of a version to `file`, or nothing at all.
fn fetch(from: &str, v: &Version, file: &Path, say: &dyn Fn(u64)) -> Result<(), String> {
    let part = file.with_extension("part");
    let result = (|| {
        std::fs::create_dir_all(file.parent().unwrap_or(file)).map_err(|_| "disk")?;
        let mut out = std::fs::File::create(&part).map_err(|_| "disk")?;
        let (mut hash, mut done) = (Sha256::new(), 0);
        net::get(&format!("{from}/download/v{}/{SETUP}", v.version), |piece| {
            done += piece.len() as u64;
            if done > v.size {
                return Err("file".into());
            }
            hash.add(piece);
            out.write_all(piece).map_err(|_| "disk")?;
            say(done);
            Ok(())
        })?;
        out.sync_all().map_err(|_| "disk")?;
        if done != v.size || !hash.text().eq_ignore_ascii_case(&v.sha256) {
            return Err("file".to_owned());
        }
        Ok(())
    })();
    match result {
        Ok(()) => std::fs::rename(&part, file).map_err(|_| "disk".into()),
        Err(e) => {
            let _ = std::fs::remove_file(&part);
            Err(e)
        }
    }
}

impl Updates {
    /// `found` hears of a new version, and whether the person has to be told.
    pub fn start(dir: &Path, automatic: bool, found: impl Fn(&Version, bool) + Send + 'static) -> Self {
        let shared = Arc::new(Shared { dir: dir.to_owned(), automatic: automatic.into(), busy: false.into(), found: Mutex::default() });
        let updates = Self(shared);
        let own = updates.clone();
        std::thread::spawn(move || {
            // The installer that brought this version may still be ending.
            for _ in 0..30 {
                std::thread::sleep(Duration::from_secs(2));
                let left = own.0.dir.join("update");
                if !left.exists() || std::fs::remove_dir_all(left).is_ok() {
                    break;
                }
            }
            // A copy that wasn't installed can't be replaced.
            if !setup::installed() {
                return;
            }
            let mut last: Option<SystemTime> = None;
            loop {
                let due = last.is_none_or(|t| t.elapsed().is_ok_and(|e| e >= EVERY));
                if due && own.0.automatic.load(Ordering::Relaxed) {
                    if let Ok(new) = own.check() {
                        last = Some(SystemTime::now());
                        if let Some(v) = new {
                            let mut memory = own.memory();
                            let told = std::mem::replace(&mut memory.told, v.version.clone()) == v.version;
                            if memory.failed != v.version {
                                own.remember(&memory);
                                found(&v, !told);
                            }
                        }
                    }
                }
                // Without a connection it is tried again.
                std::thread::sleep(Duration::from_secs(20 * 60));
            }
        });
        updates
    }

    fn memory(&self) -> Memory {
        std::fs::read(self.0.dir.join("update.json")).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
    }

    fn remember(&self, memory: &Memory) {
        let _ = std::fs::write(self.0.dir.join("update.json"), serde_json::to_string(memory).unwrap_or_default());
    }

    pub fn automatic(&self, on: bool) {
        self.0.automatic.store(on, Ordering::Relaxed);
    }

    /// The version that is ready to be fetched, without asking again.
    pub fn found(&self) -> Option<Version> {
        self.0.found.lock().unwrap().clone()
    }

    /// Whether the last update was taken back, and which one it was.
    pub fn failed(&self) -> Option<String> {
        Some(self.memory().failed).filter(|v| newer(v, env!("CARGO_PKG_VERSION")))
    }

    pub fn check(&self) -> Result<Option<Version>, String> {
        let mut text = Vec::new();
        net::get(&format!("{RELEASES}/latest/download/latest.json"), |piece| {
            text.extend_from_slice(piece);
            if text.len() > 1 << 16 { Err("not a release".into()) } else { Ok(()) }
        })?;
        let new = Some(read(&text)?).filter(|v| newer(&v.version, env!("CARGO_PKG_VERSION")));
        *self.0.found.lock().unwrap() = new.clone();
        Ok(new)
    }

    /// Fetches the new version and starts its installer, which ends this
    /// program and starts the new one.
    pub fn install(&self, say: impl Fn(u64)) -> Result<(), String> {
        let v = self.found().ok_or("nothing new")?;
        if !setup::installed() {
            return Err("not installed".into());
        }
        if self.0.busy.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        let last = std::cell::Cell::new((Instant::now(), 101));
        let result = (|| {
            let file = self.0.dir.join("update").join(SETUP);
            fetch(RELEASES, &v, &file, &|done| {
                let percent = done * 100 / v.size;
                if last.get().1 != percent && (percent == 100 || last.get().0.elapsed().as_millis() > 60) {
                    last.set((Instant::now(), percent));
                    say(percent);
                }
            })?;
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let dir = exe.parent().ok_or("folder")?;
            Command::new(&file).arg("--update").arg(dir).current_dir(std::env::temp_dir()).spawn().map_err(|e| e.to_string())
        })();
        let Ok(mut installer) = result else {
            self.0.busy.store(false, Ordering::Release);
            return result.map(drop);
        };
        // It ends this program. If it ends itself first, it couldn't go on.
        let own = self.clone();
        std::thread::spawn(move || {
            let _ = installer.wait();
            own.0.busy.store(false, Ordering::Release);
        });
        Ok(())
    }

    pub fn busy(&self) -> bool {
        self.0.busy.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn versions_are_compared_by_number() {
        assert!(newer("1.10.0", "1.9.9") && newer("2.0.0", "1.99.0") && newer("v1.1.1", "1.1.0"));
        assert!(!newer("1.1.0", "1.1.0") && !newer("1.0.9", "1.1.0") && !newer("1.2", "1.1.0") && !newer("x", "1.1.0") && !newer("1.2.0-beta", "1.1.0"));
    }

    #[test]
    fn only_a_whole_release_counts() {
        let hash = "a".repeat(64);
        assert!(read(format!(r#"{{"version":"1.2.0","size":5,"sha256":"{hash}","more":1}}"#).as_bytes()).is_ok());
        for text in ["", "[]", "<html>", r#"{"version":"1.2.0"}"#, r#"{"version":"1.2.0","size":5,"sha256":"abc"}"#] {
            assert!(read(text.as_bytes()).is_err(), "{text}");
        }
        for (version, size) in [("../x", 5), ("1.2.0", 0), ("1.2.0", MOST + 1)] {
            assert!(read(format!(r#"{{"version":"{version}","size":{size},"sha256":"{hash}"}}"#).as_bytes()).is_err());
        }
    }

    /// A server that gives one answer to everyone.
    fn serve(status: &str, body: Vec<u8>, claimed: usize) -> String {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/releases", server.local_addr().unwrap());
        let head = format!("HTTP/1.1 {status}\r\ncontent-length: {claimed}\r\nconnection: close\r\n\r\n");
        std::thread::spawn(move || {
            for stream in server.incoming() {
                let mut stream = stream.unwrap();
                let _ = stream.read(&mut [0u8; 4096]);
                let _ = stream.write_all(head.as_bytes()).and_then(|_| stream.write_all(&body));
            }
        });
        address
    }

    #[test]
    fn only_the_right_file_is_kept() {
        let dir = std::env::temp_dir().join("flix-desk-test-update");
        let file = dir.join(SETUP);
        let body: Vec<u8> = (0..400_000u32).map(|n| (n * 7) as u8).collect();
        let mut hash = Sha256::new();
        hash.add(&body);
        let right = Version { version: "9.9.9".into(), size: body.len() as u64, sha256: hash.text().to_uppercase() };
        let mut empty = Sha256::new();
        empty.add(b"abc");
        assert_eq!(empty.text(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let gone = || !file.exists() && !file.with_extension("part").exists();

        let whole = serve("200 OK", body.clone(), body.len());
        let seen = std::cell::Cell::new(0);
        fetch(&whole, &right, &file, &|n| seen.set(n)).unwrap();
        assert_eq!((std::fs::read(&file).unwrap(), seen.get()), (body.clone(), right.size));
        std::fs::remove_file(&file).unwrap();

        // Another file, one that is longer or shorter, one that breaks off, none.
        assert_eq!(fetch(&whole, &Version { sha256: "0".repeat(64), ..right.clone() }, &file, &|_| {}), Err("file".into()));
        assert!(gone());
        for size in [right.size - 1, right.size + 1] {
            assert_eq!(fetch(&whole, &Version { size, ..right.clone() }, &file, &|_| {}), Err("file".into()));
        }
        assert!(fetch(&serve("200 OK", body[..1000].to_vec(), body.len()), &right, &file, &|_| {}).is_err() && gone());
        assert_eq!(fetch(&serve("404 Not Found", body.clone(), body.len()), &right, &file, &|_| {}), Err("answer 404".into()));
        assert!(gone());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Needs the internet: https, and on to another address.
    #[test]
    #[ignore]
    fn files_arrive() {
        let mut n = 0;
        net::get("https://github.com/battery-hub/battery-hub/raw/HEAD/LICENSE", |p| { n += p.len(); Ok(()) }).unwrap();
        assert!(n > 500, "{n}");
        assert_eq!(net::get("https://github.com/battery-hub/battery-hub/raw/HEAD/none", |_| Ok(())), Err("answer 404".into()));
    }
}
