//! Finds where Windows' own functions are, from Microsoft's public symbols.
//! The offsets are kept per build in `symbols\<pdb id>.txt`, so a download
//! happens only after Windows itself was updated.
use pdb::FallibleIterator;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use windows_sys::Win32::System::Diagnostics::Debug::UnDecorateSymbolName;

/// Every name the taskbar module may look for.
const NAMES: List = List { names: include_str!("../native/symbols.txt"), prefix: "" };
/// What the modules that are off at first look for. In files of its own, so
/// that nobody who leaves them off has to download anything.
const MORE: List = List { names: include_str!("../native/symbols-more.txt"), prefix: "more-" };
const SERVER: &str = "https://msdl.microsoft.com/download/symbols";
/// The Windows files the taskbar is made of.
pub const FILES: [&str; 4] = ["taskbar.dll", "Taskbar.View.dll", "SystemTray.dll", "SearchUx.UI.dll"];

pub struct List {
    names: &'static str,
    prefix: &'static str,
}

fn header(list: &List) -> String {
    // A new list of names makes the old files stale.
    let sum = list.names.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    format!("#{sum:016x}")
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4).map(|s| u32::from_le_bytes(s.try_into().unwrap()))
}
fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    b.get(at..at + 2).map(|s| u16::from_le_bytes(s.try_into().unwrap()))
}

/// The name and the identity of the PDB that belongs to a DLL.
pub fn pdb_of(dll: &Path) -> Option<(String, String)> {
    let b = std::fs::read(dll).ok()?;
    let nt = u32_at(&b, 0x3c)? as usize;
    let sections = u16_at(&b, nt + 6)? as usize;
    let optional = nt + 24;
    // PE32+ only: the debug directory is number 6.
    let rva = u32_at(&b, optional + 112 + 6 * 8)?;
    let size = u32_at(&b, optional + 112 + 6 * 8 + 4)? as usize;
    let table = optional + u16_at(&b, nt + 20)? as usize;
    let at = (0..sections).find_map(|i| {
        let s = table + i * 40;
        let (va, raw_size, raw) = (u32_at(&b, s + 12)?, u32_at(&b, s + 16)?, u32_at(&b, s + 20)?);
        (rva >= va && rva < va + raw_size).then(|| (rva - va + raw) as usize)
    })?;
    (0..size / 28).find_map(|i| {
        let e = at + i * 28;
        if u32_at(&b, e + 12)? != 2 {
            return None;
        }
        let c = u32_at(&b, e + 24)? as usize;
        if b.get(c..c + 4)? != b"RSDS" {
            return None;
        }
        let g = b.get(c + 4..c + 20)?;
        let mut id = format!("{:08X}{:04X}{:04X}", u32_at(g, 0)?, u16_at(g, 4)?, u16_at(g, 6)?);
        g[8..].iter().for_each(|v| id += &format!("{v:02X}"));
        id += &format!("{:X}", u32_at(&b, c + 20)?);
        let name = b[c + 24..].split(|v| *v == 0).next()?;
        let name = String::from_utf8_lossy(name);
        let name = name.rsplit(['\\', '/']).next()?.to_string();
        // It becomes part of a URL and of a file name.
        let plain = name.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
        plain.then_some((name, id))
    })
}

fn undecorate(name: &str) -> String {
    // DbgHelp isn't made for several threads at once.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let Ok(name_c) = std::ffi::CString::new(name) else { return name.into() };
    let mut out = [0u8; 4096];
    let _one = ONE.lock().unwrap();
    let n = unsafe { UnDecorateSymbolName(name_c.as_ptr().cast(), out.as_mut_ptr(), out.len() as u32, 0) };
    if n == 0 { name.into() } else { tidy(&String::from_utf8_lossy(&out[..n as usize])) }
}

/// The form the names in the list have: without `__ptr64`.
fn tidy(name: &str) -> String {
    name.replace("const __ptr64", "const ").replace(" __ptr64", "")
}

fn offsets(list: &List, pdb: &Path) -> Result<HashMap<&'static str, u32>, String> {
    let wanted: HashSet<&'static str> = list.names.lines().filter(|l| !l.is_empty()).collect();
    let file = std::fs::File::open(pdb).map_err(|e| e.to_string())?;
    let mut pdb = pdb::PDB::open(file).map_err(|e| e.to_string())?;
    let map = pdb.address_map().map_err(|e| e.to_string())?;
    let globals = pdb.global_symbols().map_err(|e| e.to_string())?;
    let mut found = HashMap::new();
    let mut local = Vec::new();
    let mut symbols = globals.iter();
    while let Some(symbol) = symbols.next().map_err(|e| e.to_string())? {
        match symbol.parse() {
            Ok(pdb::SymbolData::Public(data)) => {
                let Some(rva) = data.offset.to_rva(&map) else { continue };
                let name = undecorate(&data.name.to_string());
                if let Some(name) = wanted.get(name.as_str()) {
                    found.entry(*name).or_insert(rva.0);
                }
            }
            // A coroutine's body has no public name, only one inside its module.
            Ok(pdb::SymbolData::ProcedureReference(data)) => {
                let (Some(name), Some(module)) = (data.name, data.module) else { continue };
                let name = format!("static  {}()", name.to_string());
                if let Some(name) = wanted.get(name.as_str()) {
                    local.push((*name, module));
                }
            }
            _ => {}
        }
    }
    if local.is_empty() {
        return Ok(found);
    }
    let info = pdb.debug_information().map_err(|e| e.to_string())?;
    for (name, module) in local {
        let Ok(Some(module)) = info.modules().and_then(|mut m| m.nth(module)) else { continue };
        let Ok(Some(module)) = pdb.module_info(&module) else { continue };
        let Ok(mut symbols) = module.symbols() else { continue };
        while let Ok(Some(symbol)) = symbols.next() {
            let Ok(pdb::SymbolData::Procedure(data)) = symbol.parse() else { continue };
            if format!("static  {}()", data.name.to_string()) == name {
                if let Some(rva) = data.offset.to_rva(&map) {
                    found.entry(name).or_insert(rva.0);
                }
                break;
            }
        }
    }
    Ok(found)
}

fn ready(list: &List, dir: &Path, id: &str) -> bool {
    std::fs::read_to_string(dir.join(format!("{}{id}.txt", list.prefix))).is_ok_and(|t| t.lines().next() == Some(&header(list)))
}

fn listed(list: &List, found: &HashMap<&'static str, u32>) -> String {
    let mut lines: Vec<_> = found.iter().collect();
    lines.sort();
    lines.iter().fold(header(list) + "\n", |text, (name, rva)| text + &format!("{rva:x}\t{name}\n"))
}

/// Makes sure the offsets of one DLL are in `dir`.
pub fn prepare(dir: &Path, dll: &Path) -> Result<(), String> {
    prepare_list(&NAMES, dir, dll)
}

/// The same for the names only the modules that are off at first need.
pub fn prepare_more(dir: &Path, dll: &Path) -> Result<(), String> {
    prepare_list(&MORE, dir, dll)
}

fn prepare_list(list: &List, dir: &Path, dll: &Path) -> Result<(), String> {
    let (name, id) = pdb_of(dll).ok_or_else(|| format!("{}: no PDB id", dll.display()))?;
    if ready(list, dir, &id) {
        return Ok(());
    }
    let temp = dir.join(format!("{}{id}.pdb", list.prefix));
    crate::process::download(&format!("{SERVER}/{name}/{id}/{name}"), &temp)?;
    let found = offsets(list, &temp);
    let _ = std::fs::remove_file(&temp);
    let found = found.map_err(|e| format!("{name}: {e}"))?;
    // Written whole or not at all: a module reads it from another process.
    let part = dir.join(format!("{}{id}.part", list.prefix));
    std::fs::write(&part, listed(list, &found)).and_then(|_| std::fs::rename(&part, dir.join(format!("{}{id}.txt", list.prefix)))).map_err(|e| e.to_string())
}

/// The file the look of folder windows needs names from.
pub fn folder_files() -> Vec<PathBuf> {
    let root = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()));
    vec![root.join("System32\\Windows.UI.FileExplorer.dll")]
}

/// Those the volume of each program needs: the first two of the taskbar's.
pub fn button_files() -> Vec<PathBuf> {
    let mut files = windows_files();
    files.retain(|p| FILES[..2].iter().any(|f| p.ends_with(f)));
    files
}

/// Every copy of the taskbar's files that Explorer could load.
pub fn windows_files() -> Vec<PathBuf> {
    let root = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()));
    let mut out = vec![root.join("System32").join(FILES[0])];
    for folder in std::fs::read_dir(root.join("SystemApps")).into_iter().flatten().flatten() {
        out.extend(FILES[1..].iter().map(|f| folder.path().join(f)));
    }
    out.retain(|p| p.is_file());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The files that come with Flix Desk are of no use when they are older than the list.
    #[test]
    fn known_files_have_every_name() {
        for file in std::fs::read_dir("native/symbols").unwrap() {
            let file = file.unwrap().path();
            assert_eq!(std::fs::read_to_string(&file).unwrap().lines().next(), Some(&*header(&NAMES)), "{}", file.display());
        }
    }

    /// Writes one of those files anew. GB_PDB is Microsoft's file, GB_OUT ours.
    #[test]
    #[ignore]
    fn write_known_file() {
        let found = offsets(&NAMES, Path::new(&std::env::var("GB_PDB").unwrap())).unwrap();
        std::fs::write(std::env::var("GB_OUT").unwrap(), listed(&NAMES, &found)).unwrap();
    }

    /// Which names of the second list Microsoft's file at GB_PDB has.
    #[test]
    #[ignore]
    fn names_of_the_second_list() {
        let found = offsets(&MORE, Path::new(&std::env::var("GB_PDB").unwrap())).unwrap();
        found.iter().for_each(|(name, at)| println!("{at:x} {name}"));
        println!("{} found", found.len());
    }

    /// Compares with the offsets Windhawk found for the same builds.
    /// GB_REFERENCE is a text file of its `SymbolCache` values.
    #[test]
    #[ignore]
    fn same_as_windhawk() {
        let dir = PathBuf::from(std::env::var("GB_SYMBOLS").unwrap());
        std::fs::create_dir_all(&dir).unwrap();
        let reference = std::fs::read_to_string(std::env::var("GB_REFERENCE").unwrap()).unwrap();
        let files = windows_files();
        std::thread::scope(|s| {
            for f in &files {
                let dir = &dir;
                s.spawn(move || {
                    let t = std::time::Instant::now();
                    let r = prepare(dir, f);
                    println!("{} {:?} {:?} {:.1?}", f.display(), pdb_of(f), r, t.elapsed());
                });
            }
        });
        let (mut same, mut bad) = (0, 0);
        for block in reference.split("## pdb_").skip(1) {
            let (id, rest) = block.split_once('\n').unwrap();
            let ours = std::fs::read_to_string(dir.join(format!("{}.txt", id.trim()))).unwrap();
            let ours: HashMap<&str, &str> = ours.lines().filter_map(|l| l.split_once('\t')).map(|(o, n)| (n, o)).collect();
            let parts: Vec<&str> = rest.trim_end_matches(['\r', '\n']).split('#').collect();
            for pair in parts[3..].chunks(2) {
                let theirs = pair.get(1).and_then(|v| v.trim().parse::<u32>().ok());
                let mine = ours.get(pair[0]).map(|v| u32::from_str_radix(v, 16).unwrap());
                if theirs == mine { same += 1 } else { bad += 1; println!("DIFF {} theirs {theirs:?} ours {mine:?}", pair[0]) }
            }
        }
        println!("same {same}, different {bad}");
        assert_eq!(bad, 0);
    }
}
