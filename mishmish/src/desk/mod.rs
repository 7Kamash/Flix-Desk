//! Puts it on the desktop. `start` gives it a thread of its own, with its
//! windows, its eyes and its clock; all others only leave messages there.
mod film;
mod keep;
pub mod menu;
mod own;
mod pinned;
mod stage;
mod window;
mod writer;

use crate::body::motion::Sight;
use crate::draw::props::Bubble;
use crate::event::Event;
use crate::geom::{v, V2};
use crate::life::{Life, Status, Time, FRAME};
use crate::look::Lived;
use crate::see;
use crate::settings::Settings;
use crate::wish::Wish;
use crate::world::{rect, Bins, Pane, Rect};
use own::Notes;
use pinned::Pinned;
use stage::{reach, Stage};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use window::{inputs, pointer, pressed, Box4, Input, Windows, ORDERS, SEEN};
use windows::core::{Error, Result};
use windows::Win32::Foundation::{CloseHandle, E_FAIL, HANDLE, HWND, LPARAM, POINT, WPARAM};
use windows::Win32::System::Threading::{CreateWaitableTimerExW, SetWaitableTimer, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, INFINITE, TIMER_ALL_ACCESS};
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN};
use windows::Win32::UI::WindowsAndMessaging::*;

enum Order {
    Set(Box<Settings>),
    Event(Event),
    Tell(Sender<Status>),
    Shelves(Vec<Pane>),
    Bins(Bins),
    Bed(Option<Rect>),
    OutOfBed(V2),
    Wish(Wish),
    /// From one of the sheets the person wrote.
    Own(own::Word),
    Stop,
}

#[derive(Default)]
struct Shared {
    inbox: Mutex<Vec<Order>>,
    /// Which window is to be woken; 0 before there is one, and afterwards.
    window: AtomicIsize,
    last: Mutex<Status>,
    in_bed: AtomicBool,
    scoops: Mutex<Option<[i32; 2]>>,
}

impl Shared {
    fn send(&self, order: Order) {
        self.inbox.lock().unwrap_or_else(|e| e.into_inner()).push(order);
        let window = self.window.load(Ordering::Acquire);
        if window != 0 {
            let _ = unsafe { PostMessageW(Some(HWND(window as _)), ORDERS, WPARAM(0), LPARAM(0)) };
        }
    }
}

/// It lives as long as this does.
pub struct Mishmish {
    shared: Arc<Shared>,
    thread: Option<std::thread::JoinHandle<()>>,
}

/// Lets it come onto the desktop. `folder` is where it keeps how it is from
/// one time to the next; without one it is new every time.
pub fn start(settings: Settings, folder: Option<PathBuf>) -> Result<Mishmish> {
    let shared = Arc::new(Shared::default());
    let (tell, stands) = channel();
    let its = shared.clone();
    let thread = std::thread::Builder::new()
        .name("mishmish".into())
        .spawn(move || match Desk::new(settings, folder, its) {
            Ok(mut desk) => {
                let _ = tell.send(Ok(()));
                desk.run();
            }
            Err(error) => {
                let _ = tell.send(Err(error));
            }
        })
        .map_err(|_| Error::from(E_FAIL))?;
    stands.recv().unwrap_or_else(|_| Err(E_FAIL.into()))?;
    Ok(Mishmish { shared, thread: Some(thread) })
}

impl Mishmish {
    pub fn set(&self, settings: Settings) {
        self.shared.send(Order::Set(Box::new(settings)));
    }

    pub fn event(&self, event: Event) {
        self.shared.send(Order::Event(event));
    }

    /// Places in the windows of this program that it can sit on, as on the
    /// upper edge of any other window: which window each belongs to, and its
    /// left, top, right and bottom in pixels of the desktop. It says so again
    /// when one moves, and leaves out what is gone.
    pub fn shelves(&self, all: &[(isize, [i32; 4])]) {
        self.shared.send(Order::Shelves(all.iter().map(|(id, at)| Pane { id: *id, at: numbers(*at) }).collect()));
    }

    /// Where its bed is while one can see that, in pixels of the desktop: left,
    /// top, right and bottom. Whoever lets go of it there puts it to bed. It
    /// leaves the desktop, nothing of it runs anymore, and `asleep` has the
    /// pictures for whoever shows the bed.
    pub fn bed(&self, at: Option<[i32; 4]>) {
        self.shared.send(Order::Bed(at.map(numbers)));
    }

    /// Whether it is there now. This may be asked as often as one likes.
    pub fn in_bed(&self) -> bool {
        self.shared.in_bed.load(Ordering::Acquire)
    }

    /// Where its feet are while it plays with snow. As often as one likes, too:
    /// it isn't asked, and nobody waits for it.
    pub fn scoops(&self) -> Option<[i32; 2]> {
        *self.shared.scoops.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Takes it out again, at this point of the desktop. While the button of
    /// the mouse is down it hangs from the pointer, else it hops down there.
    pub fn out_of_bed(&self, at: [i32; 2]) {
        self.shared.send(Order::OutOfBed(v(at[0] as f32, at[1] as f32)));
    }

    /// How it is just now.
    pub fn state(&self) -> Status {
        let (tell, told) = channel();
        self.shared.send(Order::Tell(tell));
        told.recv_timeout(Duration::from_millis(300)).unwrap_or_else(|_| self.shared.last.lock().unwrap_or_else(|e| e.into_inner()).clone())
    }

    /// What it does next is its own business; this is for trying things out.
    #[doc(hidden)]
    pub fn wish(&self, wish: Wish) {
        self.shared.send(Order::Wish(wish));
    }

    /// Writes down how it is, and is gone when this returns.
    pub fn stop(self) {}
}

impl Drop for Mishmish {
    fn drop(&mut self) {
        self.shared.send(Order::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn numbers([left, top, right, bottom]: [i32; 4]) -> Rect {
    rect(left as f32, top as f32, right as f32, bottom as f32)
}

/// What was drawn last.
struct Drawn {
    sight: Sight,
    bubble: Option<Bubble>,
    /// Where its feet were, before anything carried them on.
    at: V2,
    unit: f32,
    /// Where the window was then.
    corner: Box4,
    lived: Lived,
}

struct Desk {
    life: Life,
    eyes: see::Sight,
    stage: Option<Stage>,
    windows: Windows,
    shared: Arc<Shared>,
    folder: Option<PathBuf>,
    timer: HANDLE,
    begun: Instant,
    /// When the last step was, and when the next one is.
    last: f64,
    due: f64,
    /// It is out of sight, and nothing is listened to.
    resting: bool,
    /// Since when it is out of sight.
    gone: Option<f64>,
    drawn: Option<Drawn>,
    /// Until when the processor draws, if the graphics card won't.
    soft: Option<f64>,
    nudged: f64,
    save_at: f64,
    /// When somebody was sent to look for the bin.
    sought: f64,
    /// It was taken out of its bed, and the window with that has the mouse.
    taken: bool,
    /// How often drawing has failed, one time after the other.
    failed: u32,
    /// What it has pinned to the glass, and where that is.
    pinned: Option<Pinned>,
    /// Those the person wrote.
    notes: Notes,
}

/// Without having to: it writes down how it is.
const SAVE: f64 = 300.0;
/// For so long it is believed that the bin is where it was.
const STAYS: f64 = 45.0;

fn whole(p: V2) -> (i32, i32) {
    (p.x.floor() as i32, p.y.floor() as i32)
}

impl Desk {
    fn new(settings: Settings, folder: Option<PathBuf>, shared: Arc<Shared>) -> Result<Desk> {
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let windows = Windows::new()?;
        let mut eyes = see::Sight::new(windows.feel, SEEN);
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(7, |t| t.as_nanos() as u64);
        let state = folder.as_deref().map(keep::read).unwrap_or_default();
        let mut life = Life::new(settings, state, seed);
        life.look(eyes.look());
        let to = shared.clone();
        let notes = Notes::new(folder.clone(), menu::is_arabic(life.settings().language), move |word| to.send(Order::Own(word)));
        let timer = unsafe { CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)? };
        shared.in_bed.store(life.is_in_bed(), Ordering::Release);
        shared.window.store(windows.feel.0 as isize, Ordering::Release);
        Ok(Desk {
            life,
            eyes,
            stage: None,
            windows,
            shared,
            folder,
            timer,
            begun: Instant::now(),
            last: 0.0,
            due: 0.0,
            resting: false,
            gone: None,
            drawn: None,
            soft: None,
            nudged: 0.0,
            save_at: SAVE,
            sought: f64::NEG_INFINITY,
            taken: false,
            failed: 0,
            pinned: None,
            notes,
        })
    }

    fn now(&self) -> f64 {
        self.begun.elapsed().as_secs_f64()
    }

    fn time(&self) -> Time {
        let local = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        let clock = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs() as i64);
        Time { now: self.now(), clock, hour: local.wHour as f32 + local.wMinute as f32 / 60.0 + local.wSecond as f32 / 3600.0 }
    }

    fn run(&mut self) {
        loop {
            self.wait();
            let mut message = MSG::default();
            while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe { DispatchMessageW(&message) };
            }
            for input in inputs() {
                if !self.take(input) {
                    return self.save();
                }
            }
            if self.now() >= self.due {
                self.step();
            }
            self.shared.in_bed.store(self.life.is_in_bed(), Ordering::Release);
            *self.shared.scoops.lock().unwrap_or_else(|e| e.into_inner()) = self.life.scoops();
        }
    }

    /// Until something comes, or it is time for the next step.
    fn wait(&self) {
        let secs = (self.due - self.now()).max(0.0);
        let long = if secs < 86_400.0 { (secs * 1000.0).ceil() as u32 } else { INFINITE };
        unsafe {
            // To the point; this one doesn't make the whole computer hurry.
            if secs > 0.0 && secs < 0.06 && SetWaitableTimer(self.timer, &-((secs * 1e7) as i64).max(1), 0, None, None, false).is_ok() {
                MsgWaitForMultipleObjectsEx(Some(&[self.timer]), long + 20, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            } else {
                MsgWaitForMultipleObjectsEx(None, long, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
        }
    }

    /// What the windows were told. False when it is time to go.
    fn take(&mut self, input: Input) -> bool {
        let hand = pointer();
        match (input, hand) {
            (Input::Move, Some(p)) => {
                if self.life.is_held() || self.windows.is_visible() {
                    self.life.drag(p);
                    self.life.touch(Some(p));
                    self.nudge();
                }
            }
            (Input::Press, Some(p)) => {
                self.life.press(p);
                self.hurry();
            }
            (Input::Release, p) => {
                if let Some(p) = p {
                    self.life.drag(p);
                }
                self.life.release();
                self.hurry();
            }
            (Input::Leave, _) => self.life.touch(None),
            (Input::Seen(see::MOVED), _) => {
                if let Some(id) = self.life.clings_to() {
                    let at = self.eyes.rect(id);
                    self.life.moved(id, at);
                    if at.is_some() { self.nudge() } else { self.hurry() }
                }
            }
            (Input::Seen(_) | Input::Screens, _) => {
                if !self.resting {
                    self.life.look(self.eyes.look());
                    self.windows.raise();
                    self.hurry();
                }
            }
            (Input::Save, _) => self.save(),
            (Input::Menu, Some(p)) => {
                let shared = self.shared.clone();
                let asleep = self.life.state().asleep;
                menu::open((p.x as i32, p.y as i32), self.life.settings().language, asleep, move |event| shared.send(Order::Event(event)));
            }
            (Input::Orders, _) => {
                let orders = std::mem::take(&mut *self.shared.inbox.lock().unwrap_or_else(|e| e.into_inner()));
                return orders.into_iter().all(|order| self.obey(order));
            }
            _ => {}
        }
        true
    }

    fn obey(&mut self, order: Order) -> bool {
        match order {
            Order::Stop => return false,
            Order::Tell(to) => {
                if self.resting {
                    // Nobody has looked at the clock since then.
                    self.life.pass(self.time());
                }
                let _ = to.send(self.life.status());
                return true;
            }
            Order::Set(set) => {
                if set.look != self.life.settings().look {
                    if let Some(stage) = &mut self.stage {
                        stage.undress();
                    }
                    self.drawn = None;
                }
                match &self.pinned {
                    Some(_) if !set.does.note && self.life.settings().does.note => self.pinned = None,
                    Some(pinned) => pinned.stays(set.notes.stays),
                    None => {}
                }
                self.notes.arabic(menu::is_arabic(set.language));
                self.life.set(*set);
            }
            Order::Shelves(all) => {
                let panes = all.clone();
                if self.eyes.put(all) {
                    panes.iter().for_each(|p| self.life.moved(p.id, Some(p.at)));
                    self.nudge();
                } else if !self.resting {
                    self.life.look(self.eyes.look());
                }
            }
            Order::Bins(bins) => {
                self.life.bins(bins);
                return true;
            }
            Order::Bed(at) => {
                self.life.bed(at);
                return true;
            }
            Order::OutOfBed(at) => {
                if !self.life.is_in_bed() {
                    return true;
                }
                self.get_up();
                self.taken = pressed();
                self.life.out_of_bed(at, self.taken, self.time());
            }
            Order::Wish(wish) => self.life.wish(wish),
            Order::Own(word) => {
                let stays = self.life.settings().notes.own;
                self.notes.hear(word, stays);
                return true;
            }
            Order::Event(Event::Write) => {
                // It holds the sheet up; from its bed it only hands it out.
                let hand = pointer().unwrap_or_default();
                let at = if self.life.sight().is_some() { self.life.feet() + v(0.0, -260.0) * film::under(self.life.feet()).scale } else { hand };
                self.notes.write(at);
                return true;
            }
            Order::Event(event) => {
                let time = self.time();
                self.life.event(&event, time);
                if let Event::FullScreen { screen, .. } = &event {
                    self.notes.away(screen.as_deref());
                }
                if let Event::FullScreen { screen: Some(name), .. } = &event {
                    // Not over a game or a film.
                    if self.pinned.as_ref().is_some_and(|p| p.screen == *name) {
                        self.pinned = None;
                    }
                }
                if let Event::Snow { .. } = event {
                    // It sees that when it looks around the next time.
                    return true;
                }
                if matches!(event, Event::Feed { .. } | Event::Wash | Event::Cut | Event::Play | Event::Anew) {
                    if self.resting {
                        self.save();
                    } else {
                        self.save_at = self.save_at.min(self.now() + 10.0);
                    }
                }
            }
        }
        // During a game a song or a message is no reason to wake up.
        if !self.resting || self.life.is_due(self.now()) {
            self.hurry();
        } else {
            self.due = self.now() + self.life.rest();
        }
        true
    }

    /// It is on the desktop again, and wants to know what that looks like.
    fn get_up(&mut self) {
        self.resting = false;
        self.eyes.rest(false);
        self.life.look(self.eyes.look());
    }

    /// The next step is now.
    fn hurry(&mut self) {
        self.due = self.due.min(self.now());
    }

    fn step(&mut self) {
        let now = self.now();
        if self.resting && self.life.is_due(now) {
            // A game that has the screen for itself could lose it by a window.
            if exclusive() {
                (self.last, self.due) = (now, now + 60.0);
                return;
            }
            self.get_up();
        }
        let Some(hand) = pointer() else {
            // The desktop is locked: nobody can see it, and it can wait.
            (self.last, self.due) = (now, now + 1.0);
            return;
        };
        if self.taken {
            self.life.drag(hand);
            if !pressed() {
                self.taken = false;
                self.life.release();
            }
        }
        let time = self.time();
        self.life.step((now - self.last) as f32, time, hand);
        self.last = now;
        if now - self.sought > STAYS && self.life.wants_bins() {
            self.sought = now;
            let shared = self.shared.clone();
            see::bin::find(move |bins| shared.send(Order::Bins(bins)));
        }
        for sound in self.life.sounds() {
            let set = self.life.settings();
            if set.sound {
                crate::sound::play(sound, set.volume);
            }
        }
        self.eyes.watch(self.life.clings_to());
        let shown = self.show(now, hand);
        self.pin();
        match shown {
            Ok(()) => self.failed = 0,
            Err(_) => {
                // The graphics card was taken away, or its driver is new.
                (self.stage, self.drawn) = (None, None);
                self.failed += 1;
                if self.failed > 1 {
                    self.soft = Some(now + 60.0);
                }
                self.due = now + if self.failed < 4 { 0.05 } else { 2.0 };
                return;
            }
        }
        if now >= self.save_at {
            self.save();
        }
        // Once it is gone, one more step sends everything to rest.
        let rest = self.life.rest().min(if self.gone.is_some() && !self.resting { 2.1 } else { f64::INFINITY });
        // In step with the last one, unless that is too long ago.
        let next = self.due + rest;
        self.due = if rest < 3.0 * FRAME && next > now { next } else { now + rest };
    }

    fn show(&mut self, now: f64, hand: V2) -> Result<()> {
        let Some(sight) = self.life.sight() else {
            self.windows.hide();
            self.drawn = None;
            // After a while it needs nothing at all anymore.
            if !self.resting && (now - *self.gone.get_or_insert(now) > 2.0 || self.life.is_in_bed()) {
                self.resting = true;
                self.stage = None;
                self.eyes.rest(true);
                self.save();
            }
            return Ok(());
        };
        self.gone = None;
        let (unit, at) = (self.life.unit(), self.life.feet());
        // As large as it takes, around its middle.
        let (aside, up, down) = reach(self.life.looks(), &sight);
        let middle = sight.feet + v(0.0, -48.0).turned(sight.pose.lean) * unit;
        let (left, top) = whole(middle - v(aside, up) * unit);
        let (wide, high) = ((aside * 2.0 * unit).ceil() as i32 + 1, ((up + down) * unit).ceil() as i32 + 1);
        let corner = (left, top, wide, high);
        let from = v(left as f32, top as f32);

        let bubble = self.life.bubble();
        let same = self.drawn.as_ref().is_some_and(|d| d.unit == unit && d.lived == self.life.looks().lived && d.bubble == bubble && d.corner == corner && d.sight.feet == sight.feet && alike(&d.sight, &sight));
        if !same || !self.windows.is_visible() {
            if self.soft.is_some_and(|until| now > until) {
                (self.stage, self.soft) = (None, None);
            }
            if self.stage.is_none() {
                self.stage = Some(Stage::new(self.windows.show, self.soft.is_some())?);
            }
            let stage = self.stage.as_mut().unwrap();
            let within = sight.within.map(|w| rect(w.left - from.x, w.top - from.y, w.right - from.x, w.bottom - from.y));
            stage.draw(&sight, bubble, self.life.looks(), unit, sight.feet - from, (wide as u32, high as u32), within)?;
            // Nobody sees an empty window, or one that is where it was.
            if self.windows.is_visible() {
                self.windows.place(corner);
                stage.commit()?;
            } else {
                stage.commit()?;
                self.windows.place(corner);
            }
        } else {
            self.windows.place(corner);
        }
        // Where it feels the pointer matters only when that is near.
        let near = Rect { left: left as f32 - 60.0, top: top as f32 - 60.0, right: (left + wide) as f32 + 60.0, bottom: (top + high) as f32 + 60.0 };
        if near.has(hand) || !self.windows.has_shape() {
            let lines = crate::body::figure::outline(self.life.looks(), &sight.pose);
            self.windows.shape(lines.into_iter().map(|l| l.into_iter().map(|p| { let p = p * unit + sight.feet - from; POINT { x: p.x.round() as i32, y: p.y.round() as i32 } }).collect()).collect());
        }
        self.drawn = Some(Drawn { sight, bubble, at, unit, corner, lived: self.life.looks().lived });
        Ok(())
    }

    /// What it has pinned to the glass stays there without it.
    fn pin(&mut self) {
        let Some((hung, screen)) = self.life.hung().and_then(|h| Some((h, self.life.screen_at(h.at)?))) else { return };
        if let (Some(stage), true) = (&mut self.stage, self.life.settings().does.note || self.pinned.is_none() || crate::sayings::is_told(hung.n)) {
            // One can read it, however small it is itself.
            let wide = hung.wide.max(260.0 * screen.scale);
            if let Ok((picture, pin)) = stage.hanging(hung.n, wide) {
                // The one before goes when this one is there.
                self.pinned = Pinned::new(picture, pin, hung.at, hung.wide / wide, &screen, self.life.settings().notes.stays);
            }
        }
    }

    /// What it sits on, or the hand that has it, has moved: it goes along at
    /// once, as it was drawn last.
    fn nudge(&mut self) {
        let now = self.now();
        self.due = self.due.min(now + FRAME);
        if now - self.nudged.max(self.last) < 0.004 {
            return;
        }
        self.nudged = now;
        if let Some(d) = &self.drawn {
            let by = self.life.feet() - d.at;
            let (x, y, wide, high) = d.corner;
            self.windows.place((x + by.x.round() as i32, y + by.y.round() as i32, wide, high));
        }
    }

    fn save(&mut self) {
        self.save_at = self.now() + SAVE;
        *self.shared.last.lock().unwrap_or_else(|e| e.into_inner()) = self.life.status();
        if let Some(folder) = &self.folder {
            let _ = keep::write(folder, self.life.state());
        }
    }
}

/// Whether a game has a screen for itself alone.
fn exclusive() -> bool {
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|s| s == QUNS_RUNNING_D3D_FULL_SCREEN)
}

/// Nobody could tell these two apart.
fn alike(a: &Sight, b: &Sight) -> bool {
    let quiet = |s: &Sight| s.stars.is_none() && s.hearts < 0.01 && s.show.is_none() && s.dance.is_none() && s.chute.is_none() && s.balloon.is_none();
    quiet(a) && quiet(b) && a.above == b.above && a.cane == b.cane && a.within == b.within && a.pose.off(&b.pose) < 0.001
}

impl Drop for Desk {
    fn drop(&mut self) {
        self.shared.window.store(0, Ordering::Release);
        let _ = unsafe { CloseHandle(self.timer) };
    }
}

/// It on the desktop itself, for some seconds: what all of it costs. MM_LOOK
/// may name the settings of somebody.
#[cfg(test)]
#[test]
#[ignore]
fn what_it_costs_on_the_desktop() {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let look = std::env::var("MM_LOOK").ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str::<serde_json::Value>(t.trim_start_matches('\u{feff}')).ok()).and_then(|v| serde_json::from_value(v["mishmish"]["look"].clone()).ok()).unwrap_or_default();
    let its = start(Settings { look, size: 180, sound: false, ..Settings::default() }, None).unwrap();
    let busy = || {
        let mut t = [FILETIME::default(); 4];
        let [a, b, k, u] = &mut t;
        unsafe { GetProcessTimes(GetCurrentProcess(), a, b, k, u).unwrap() };
        [t[2], t[3]].map(|t| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) as f64 / 1e7).iter().sum::<f64>()
    };
    std::thread::sleep(Duration::from_secs(1));
    for _ in 0..12 {
        let was = busy();
        std::thread::sleep(Duration::from_secs(2));
        println!("{:5.1} %  {}", (busy() - was) * 50.0, its.state().doing);
    }
    its.stop();
}
