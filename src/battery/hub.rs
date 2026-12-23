//! Hundreds of devices of other makers, read by the device files of Battery
//! Hub (hub/). They are JavaScript and stay as they are; the engine that runs
//! them is only there while something is connected that they know.
use super::hid::{self, Device};
use super::read::Reading;
use super::Kind;
use crate::process;
use rquickjs::convert::List;
use rquickjs::{Array, CatchResultExt, Context, Ctx, Function, IntoJs, Object, Runtime, Value};
use serde::Deserialize;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

include!(concat!(env!("OUT_DIR"), "/hub.rs"));

/// No device takes longer to answer, or to show that it won't.
const LONGEST: Duration = Duration::from_secs(20);
/// Receivers are asked again for what is paired with them.
const AGAIN: Duration = Duration::from_secs(300);

struct Engine {
    context: Context,
    runtime: Runtime,
    until: Rc<Cell<Instant>>,
}

#[derive(Deserialize)]
struct Answer<T> {
    value: Option<T>,
    error: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
struct Known {
    id: String,
    usb: String,
    kind: Kind,
    name: String,
    driver: String,
    family: Option<String>,
    cable: bool,
}

#[derive(Deserialize)]
struct Level {
    percent: u8,
    charging: Option<bool>,
}

/// The open devices, by number.
#[derive(Default)]
struct Open {
    devices: HashMap<i32, Device>,
    last: i32,
}

impl Open {
    fn add(&mut self, device: Option<Device>) -> i32 {
        let Some(device) = device else { return -1 };
        self.last += 1;
        self.devices.insert(self.last, device);
        self.last
    }
}

/// What start.js asks of Windows.
fn host<'js>(ctx: &Ctx<'js>) -> rquickjs::Result<Object<'js>> {
    let host = Object::new(ctx.clone())?;
    let open = Rc::new(RefCell::new(Open::default()));
    macro_rules! give {
        ($name:literal, |$($arg:ident: $type:ty),*| $body:expr) => {{
            #[allow(unused_variables)]
            let open = open.clone();
            host.set($name, Function::new(ctx.clone(), move |$($arg: $type),*| $body(&open))?)?;
        }};
    }
    type All = Rc<RefCell<Open>>;
    give!("open", |path: String| |open: &All| open.borrow_mut().add(Device::open(&path)));
    give!("listen", |path: String| |open: &All| open.borrow_mut().add(Device::listen(&path)));
    give!("close", |id: i32| |open: &All| drop(open.borrow_mut().devices.remove(&id)));
    give!("read", |id: i32, wait: f64, whole: bool| |open: &All| open.borrow().devices.get(&id)?.read(wait.min(10_000.0) as u32, whole));
    give!("write", |id: i32, report: Vec<u8>| |open: &All| open.borrow().devices.get(&id).is_some_and(|d| d.write(report)));
    give!("getFeature", |id: i32, number: u8, length: usize| |open: &All| open.borrow().devices.get(&id)?.get_feature(number, length.min(4096)));
    give!("setFeature", |id: i32, report: Vec<u8>| |open: &All| open.borrow().devices.get(&id).is_some_and(|d| d.set_feature(report)));
    give!("getInput", |id: i32, number: u8, length: usize| |open: &All| open.borrow().devices.get(&id)?.get_input(number, length.min(4096)));
    give!("setOutput", |id: i32, report: Vec<u8>| |open: &All| open.borrow().devices.get(&id).is_some_and(|d| d.set_output(&report)));
    give!("sleep", |ms: f64| |_: &All| std::thread::sleep(Duration::from_millis(ms.clamp(0.0, 5000.0) as u64)));
    give!("file", |name: String| |_: &All| FILES.iter().find(|f| f.0 == name).map(|f| f.1));
    give!("processes", | | |_: &All| process::names());
    give!("containers", | | |_: &All| {
        let device = |path: String| {
            let instance = hid::instance(&path)?;
            let id = hid::reg_string(&format!("SYSTEM\\CurrentControlSet\\Enum\\{instance}"), "ContainerID")?;
            Some(vec![instance, id])
        };
        hid::paths().into_iter().filter_map(device).collect::<Vec<_>>()
    });
    host.set("list", Function::new(ctx.clone(), |ctx: Ctx<'js>| -> rquickjs::Result<Value<'js>> {
        let all: Vec<_> = hid::paths().iter().filter_map(|p| hid::look(p)).collect();
        ctx.json_parse(serde_json::to_string(&all).unwrap_or_default())
    })?)?;
    host.set("serial", Function::new(ctx.clone(), |ctx: Ctx<'js>, device: String, frames: Vec<Vec<u8>>, line: List<(u32, u32, bool)>, prefix: Vec<u8>, length: usize| -> rquickjs::Result<Value<'js>> {
        let (names, List((baud, wait, ready))) = (hid::ports(&device), line);
        let port = match hid::port(&names, baud, ready) {
            Ok(port) => port,
            // The numbers of serial-exchange.ps1.
            Err(busy) => return (if busy { 5 } else { 4 }).into_js(&ctx),
        };
        let answers = Array::new(ctx.clone())?;
        for (n, frame) in frames.iter().enumerate() {
            let done = |got: &[u8]| match prefix.is_empty() {
                false => got.windows(length.max(prefix.len())).any(|w| w.starts_with(&prefix)),
                true => got.chunks_exact(64).any(|g| g[1..3] == frame[1..3]),
            };
            let got = hid::converse(&port, frame, Duration::from_millis(wait.min(5000) as u64), done);
            answers.set(n, got.unwrap_or_default())?;
        }
        Ok(answers.into_value())
    })?)?;
    Ok(host)
}

impl Engine {
    fn new() -> Result<Self, String> {
        let runtime = Runtime::new().map_err(|e| e.to_string())?;
        runtime.set_memory_limit(64 << 20);
        let until = Rc::new(Cell::new(Instant::now() + LONGEST));
        let end = until.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() > end.get())));
        let context = Context::full(&runtime).map_err(|e| e.to_string())?;
        context.with(|ctx| {
            let start = || -> rquickjs::Result<()> {
                ctx.globals().set("host", host(&ctx)?)?;
                ctx.eval::<(), _>(FILES.iter().find(|f| f.0 == "start.js").map_or("", |f| f.1))
            };
            start().catch(&ctx).map_err(|e| e.to_string())
        })?;
        Ok(Self { context, runtime, until })
    }

    /// Calls `look` or `ask` and waits for what it promised.
    fn call<T: for<'a> Deserialize<'a>>(&self, name: &str, argument: usize) -> Result<T, String> {
        let end = Instant::now() + LONGEST;
        // The time that a script waits in itself isn't checked elsewhere.
        self.until.set(end + Duration::from_secs(1));
        self.context.with(|ctx| ctx.eval::<(), _>(format!("begin('{name}', {argument})")).catch(&ctx).map_err(|e| e.to_string()))?;
        loop {
            let (out, next) = self.context.with(|ctx| -> rquickjs::Result<(Option<String>, f64)> {
                while ctx.drain_jobs().is_err() {}
                let out: Option<String> = ctx.globals().get("out")?;
                Ok((out.clone(), if out.is_none() { ctx.eval("tick()")? } else { 0.0 }))
            }).map_err(|e| e.to_string())?;
            if let Some(out) = out {
                let answer: Answer<T> = serde_json::from_str(&out).map_err(|e| e.to_string())?;
                return answer.value.ok_or(answer.error.unwrap_or_default());
            }
            if next < 0.0 && !self.runtime.is_job_pending() {
                return Err("nothing left to wait for".into());
            }
            if Instant::now() > end {
                return Err("took too long".into());
            }
            std::thread::sleep(Duration::from_millis(next.clamp(0.0, 1000.0) as u64));
        }
    }
}

/// How a device has answered so far.
#[derive(Default)]
struct Past {
    answered: bool,
    misses: u32,
    later: Option<Instant>,
}

#[derive(Default)]
pub struct Hub {
    engine: Option<Engine>,
    /// What was connected when it was looked at last.
    paths: Vec<String>,
    looked: Option<Instant>,
    known: Vec<Known>,
    past: HashMap<String, Past>,
    /// What went wrong last with each device, for the test.
    pub errors: Vec<String>,
}

impl Hub {
    /// `own` are the devices that Flix Desk reads itself, as "1532:00a4".
    pub fn read(&mut self, own: &[String], fresh: bool) -> Vec<Reading> {
        self.errors.clear();
        let mut paths = hid::paths();
        paths.sort();
        let changed = paths != self.paths;
        if changed || fresh || self.engine.is_some() && self.looked.is_none_or(|t| t.elapsed() > AGAIN) {
            if changed || fresh {
                self.past.values_mut().for_each(|p| (p.misses, p.later) = (0, None));
            }
            self.look(own);
            (self.paths, self.looked) = (paths, Some(Instant::now()));
        }
        let mut out: Vec<(Option<String>, bool, Reading)> = Vec::new();
        for n in 0..self.known.len() {
            let known = self.known[n].clone();
            let past = self.past.entry(known.id.clone()).or_default();
            if own.contains(&known.usb) || past.later.is_some_and(|t| t > Instant::now()) {
                continue;
            }
            let Some(engine) = &self.engine else { break };
            let level = engine.call::<Level>("ask", n);
            match &level {
                Ok(_) => *past = Past { answered: true, ..Past::default() },
                // Something else uses these numbers, or it is off for long.
                Err(e) => {
                    self.errors.push(format!("{} {} ({}): {e}", known.usb, known.name, known.driver));
                    past.misses += 1;
                    if past.misses >= 3 && !past.answered {
                        past.later = Some(Instant::now() + AGAIN);
                    }
                }
            }
            let level = level.ok();
            let mut charging = level.as_ref().and_then(|l| l.charging);
            let percent = level.map(|l| l.percent);
            if known.cable && charging.is_none() {
                charging = percent.map(|p| p < 100);
            }
            // Mice and keyboards sleep soon and say nothing then.
            let patience = if matches!(known.kind, Kind::Mouse | Kind::Keyboard) { 10 } else { 3 };
            out.push((known.family, known.cable, Reading { key: known.id, kind: known.kind, name: known.name, percent, charging, patience }));
        }
        // On its cable a device answers there; its receiver only repeats what it heard last.
        let on_cable: Vec<String> = out.iter().filter(|(_, cable, r)| *cable && r.percent.is_some()).filter_map(|o| o.0.clone()).collect();
        for (family, cable, reading) in &mut out {
            if !*cable && family.as_ref().is_some_and(|f| on_cable.contains(f)) {
                (reading.percent, reading.patience) = (None, 0);
            }
        }
        out.into_iter().map(|o| o.2).collect()
    }

    /// Finds the devices that can be read. Without any the engine goes again.
    fn look(&mut self, own: &[String]) {
        if self.engine.is_none() {
            match Engine::new() {
                Ok(engine) => self.engine = Some(engine),
                Err(e) => return self.errors.push(e),
            }
        }
        match self.engine.as_ref().map(|e| e.call("look", 0)) {
            Some(Ok(known)) => self.known = known,
            Some(Err(e)) => self.errors.push(format!("look: {e}")),
            None => {}
        }
        if self.known.iter().all(|k| own.contains(&k.usb)) {
            self.known.clear();
            self.engine = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Devices that aren't here, played by the script below.
    #[test]
    fn devices_of_other_makers_are_read() {
        let engine = Engine::new().unwrap();
        engine.context.with(|ctx| ctx.eval::<(), _>(r#"
            const device = (vendorId, productId, product, usagePage, usage, answers) => ({ info: { path: product, vendorId, productId, product, manufacturer: '', serialNumber: '', interface: vendorId === 0x1b1c ? 3 : 0, usagePage, usage }, answers, queue: [] });
            const there = [
                device(0x03f0, 0x098d, 'HyperX Cloud Alpha Wireless', 0xffc0, 1, { '21bb03': '21bb0302', '21bb0c': '21bb0c00', '21bb0b': '21bb0b4b' }),
                device(0x03f0, 0x08be, 'HyperX Cloud Alpha 2 Wireless', 0xff13, 0xff00, { '5201': '530101', '5002': '51022801' }),
                device(0x1b1c, 0x1b27, 'Corsair VOID', 0xffc5, 1, { 'c964': '6400320001' }),
                device(0x03f0, 0x0d93, 'HyperX off', 0xffc0, 1, {}),
            ];
            const bytes = s => s.match(/../g).map(b => parseInt(b, 16)), hex = a => a.map(b => b.toString(16).padStart(2, '0')).join('');
            Object.assign(host, {
                list: () => there.map(d => d.info), containers: () => [], processes: () => [],
                open: path => there.findIndex(d => d.info.path === path), close() {},
                write(id, report) {
                    const asked = hex(report), answer = Object.entries(there[id].answers).find(([start]) => asked.startsWith(start));
                    if (answer) there[id].queue.push([...bytes(answer[1]), ...new Array(27).fill(0)]);
                    return true;
                },
                read: (id, ms) => there[id].queue.shift() ?? [],
                getFeature: () => undefined, setFeature: () => false,
            });
        "#)).unwrap();
        let known: Vec<Known> = engine.call("look", 0).unwrap();
        let mut got = Vec::new();
        for (n, k) in known.iter().enumerate() {
            let level = engine.call::<Level>("ask", n);
            got.push(format!("{:?} {}: {}", k.kind, k.name, level.map_or_else(|e| e, |l| format!("{} {:?}", l.percent, l.charging))));
        }
        println!("{got:#?}");
        assert!(got.contains(&"Headset HyperX Cloud Alpha Wireless: 75 Some(false)".into()));
        assert!(got.contains(&"Headset HyperX Cloud Alpha 2 Wireless: 40 Some(true)".into()));
        assert!(got.iter().any(|g| g.contains("Corsair") && g.contains(": 50 ")));
    }

    #[test]
    fn all_files_load() {
        let engine = Engine::new().unwrap();
        let known: Vec<Known> = engine.call("look", 0).unwrap();
        println!("{known:#?}");
        let memory = engine.runtime.memory_usage();
        println!("{} files, {} KB in use", FILES.len(), memory.malloc_size / 1024);
    }

    /// Needs the devices: shows what they say.
    #[test]
    #[ignore]
    fn devices() {
        let mut hub = Hub::default();
        for turn in 0..3 {
            let start = Instant::now();
            for r in hub.read(&[], false) {
                println!("{:?} {:?} charging {:?} {} {}", r.kind, r.percent, r.charging, r.name, r.key);
            }
            println!("turn {turn}: {:.1?} {:?}", start.elapsed(), hub.errors);
        }
        println!("Windows: {:?}", super::super::system::read());
    }
}
