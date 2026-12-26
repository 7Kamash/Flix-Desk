//! The sheet it has pinned to the glass. That hangs there without it, in a
//! small window with a thread of its own that sleeps nearly all the time: a
//! click takes it down, and it can be moved. One that the person wrote says
//! what is done to it instead, and stays until it is told to go.
use super::film::{hand, inside, under, Film};
use crate::draw::picture::Picture;
use crate::geom::{mix, smooth, v, V2};
use crate::world::Screen;
use std::cell::RefCell;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use windows::core::{w, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::INFINITE;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::*;

/// It should go; and how many seconds it stays, in `wParam`.
const LEAVE: u32 = WM_APP + 1;
const STAYS: u32 = WM_APP + 2;
/// Whether anybody sees it, in `wParam`.
const SEEN: u32 = WM_APP + 3;
/// There is another picture of it.
const ANEW: u32 = WM_APP + 4;
/// How long it takes to come and to go.
const COMES: f32 = 0.30;
const GOES: f32 = 0.55;

/// What is done to a sheet that the person wrote.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Done {
    /// Where on its picture.
    Clicked(V2),
    /// With the right button.
    Asked,
    /// Where its pin is now.
    Moved(V2),
    /// Its time is over.
    Over,
}
type Tell = Box<dyn Fn(Done) + Send>;

/// It goes when this does, softly, and nobody waits for that.
pub struct Pinned {
    window: isize,
    pub screen: String,
    anew: Arc<Mutex<Option<Picture>>>,
}

impl Pinned {
    /// `pin` is where in the picture that is, `at` the middle of the picture
    /// on the desktop when it is `from` as large as it will be.
    pub fn new(picture: Picture, pin: V2, at: V2, from: f32, screen: &Screen, stays: u32) -> Option<Pinned> {
        let size = v(picture.width as f32, picture.height as f32);
        // The pin stays where it went in.
        let corner = at + (pin - size * 0.5) * from - pin;
        Self::hang(picture, pin, inside(&screen.all, corner, size), from, stays, None, screen.name.clone())
    }

    /// One that the person wrote, with its pin at this point of the desktop.
    pub fn own(picture: Picture, pin: V2, at: V2, stays: u32, tell: impl Fn(Done) + Send + 'static) -> Option<Pinned> {
        Self::hang(picture, pin, at - pin, 0.72, stays, Some(Box::new(tell)), under(at).name)
    }

    fn hang(picture: Picture, pin: V2, corner: V2, from: f32, stays: u32, own: Option<Tell>, screen: String) -> Option<Pinned> {
        let (tell, told) = channel();
        let anew = Arc::new(Mutex::new(None));
        let its = anew.clone();
        let run = move || match Sheet::new(picture, pin, corner, from, stays, own, its) {
            Ok(mut sheet) => {
                let _ = tell.send(Some(sheet.film.window.0 as isize));
                sheet.run();
            }
            Err(_) => {
                let _ = tell.send(None);
            }
        };
        std::thread::Builder::new().name("mishmish-note".into()).spawn(run).ok()?;
        Some(Pinned { window: told.recv().ok()??, screen, anew })
    }

    fn tell(&self, message: u32, w: usize) {
        // It may be gone already, and then nobody hears this.
        let _ = unsafe { PostMessageW(Some(HWND(self.window as _)), message, WPARAM(w), LPARAM(0)) };
    }

    /// The same sheet with something else on it; it stays where it is.
    pub fn redraw(&self, picture: Picture) {
        *self.anew.lock().unwrap_or_else(|e| e.into_inner()) = Some(picture);
        self.tell(ANEW, 0);
    }

    pub fn seen(&self, on: bool) {
        self.tell(SEEN, on as usize);
    }

    /// Counted from when it was pinned; 0 is until somebody takes it down.
    pub fn stays(&self, secs: u32) {
        self.tell(STAYS, secs as usize);
    }
}

impl Drop for Pinned {
    fn drop(&mut self) {
        self.tell(LEAVE, 0);
    }
}

thread_local! {
    static TOLD: RefCell<Vec<(u32, usize)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn told(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_LBUTTONDOWN => {
            SetCapture(window);
        }
        WM_LBUTTONUP => {
            // Before the capture ends: that is told as well.
            TOLD.with_borrow_mut(|all| all.push((message, w.0)));
            let _ = ReleaseCapture();
            return LRESULT(0);
        }
        WM_MOUSEMOVE | WM_CAPTURECHANGED | WM_RBUTTONUP | WM_DISPLAYCHANGE | LEAVE | STAYS | SEEN | ANEW => {}
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            if let Ok(hand) = LoadCursorW(None, IDC_HAND) {
                SetCursor(Some(hand));
            }
            return LRESULT(1);
        }
        WM_DPICHANGED | WM_ERASEBKGND => return LRESULT(0),
        _ => return DefWindowProcW(window, message, w, l),
    }
    TOLD.with_borrow_mut(|all| all.push((message, w.0)));
    LRESULT(0)
}

struct Sheet {
    film: Film,
    picture: Picture,
    pin: V2,
    corner: V2,
    /// Where it was put, whatever screens there are just now.
    home: V2,
    from: f32,
    stays: u32,
    own: Option<Tell>,
    anew: Arc<Mutex<Option<Picture>>>,
    begun: Instant,
    /// Since when it goes.
    goes: Option<Instant>,
    /// Where it was taken, where its corner was then, and whether it moved.
    hand: Option<(V2, V2, bool)>,
}

impl Sheet {
    fn new(picture: Picture, pin: V2, corner: V2, from: f32, stays: u32, own: Option<Tell>, anew: Arc<Mutex<Option<Picture>>>) -> Result<Sheet> {
        let film = Film::new(w!("Mishmish.Note"), told, false, corner, (picture.width, picture.height))?;
        let mut sheet = Sheet { film, picture, pin, corner, home: corner, from, stays, own, anew, begun: Instant::now(), goes: None, hand: None };
        sheet.fit();
        sheet.paint(from);
        sheet.show(1.0, 0.0)?;
        let _ = unsafe { ShowWindow(sheet.film.window, SW_SHOWNOACTIVATE) };
        Ok(sheet)
    }

    /// One of the person's is never lost with a screen.
    fn fit(&mut self) {
        if self.own.is_some() {
            self.corner = inside(&under(self.home + self.pin).all, self.home, v(self.picture.width as f32, self.picture.height as f32));
        }
    }

    /// `by` as large, about the pin.
    fn paint(&mut self, by: f32) {
        let (wide, high) = (self.picture.width as usize, self.picture.height as usize);
        let to = self.film.pixels();
        if (by - 1.0).abs() < 1e-3 {
            to.copy_from_slice(&self.picture.pixels);
            return;
        }
        let from = &self.picture.pixels;
        let one = |x: i32, y: i32, c: usize| if x < 0 || y < 0 || x >= wide as i32 || y >= high as i32 { 0.0 } else { from[(y as usize * wide + x as usize) * 4 + c] as f32 };
        for (i, pixel) in to.chunks_exact_mut(4).enumerate() {
            let at = self.pin + (v((i % wide) as f32 + 0.5, (i / wide) as f32 + 0.5) - self.pin) * (1.0 / by) - v(0.5, 0.5);
            let (x, y) = (at.x.floor(), at.y.floor());
            let (a, b, x, y) = (at.x - x, at.y - y, x as i32, y as i32);
            for (c, value) in pixel.iter_mut().enumerate() {
                *value = mix(mix(one(x, y, c), one(x + 1, y, c), a), mix(one(x, y + 1, c), one(x + 1, y + 1, c), a), b).round() as u8;
            }
        }
    }

    fn show(&self, alpha: f32, down: f32) -> Result<()> {
        self.film.show(self.corner + v(0.0, down), alpha)
    }

    /// Until it has gone. It goes upwards: what is on it isn't thrown to the
    /// ground.
    fn run(&mut self) {
        let mut grown = (self.from - 1.0).abs() < 0.01;
        if grown {
            self.paint(1.0);
            let _ = self.show(1.0, 0.0);
        }
        loop {
            let left = if self.stays == 0 { f32::INFINITY } else { self.stays as f32 - self.begun.elapsed().as_secs_f32() };
            let wait = if !grown || self.goes.is_some() { 15 } else if self.hand.is_some() || left > 86_400.0 * 20.0 { INFINITE } else { (left.max(0.0) * 1000.0).ceil() as u32 };
            unsafe {
                MsgWaitForMultipleObjectsEx(None, wait, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                let mut message = MSG::default();
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
            }
            let mut leaves = left <= 0.0 && self.hand.is_none() && self.goes.is_none();
            if let (true, Some(tell)) = (leaves, &self.own) {
                tell(Done::Over);
            }
            for (message, w) in TOLD.take() {
                match message {
                    WM_LBUTTONDOWN => self.hand = Some((hand(), self.corner, false)),
                    WM_MOUSEMOVE => {
                        if let Some((from, corner, moved)) = &mut self.hand {
                            let off = hand() - *from;
                            *moved |= off.len() > 5.0;
                            if *moved && self.goes.is_none() {
                                self.corner = *corner + off;
                                let _ = self.show(1.0, 0.0);
                            }
                        }
                    }
                    WM_LBUTTONUP => match (self.hand.take(), &self.own) {
                        (Some((.., true)), Some(tell)) => {
                            self.home = self.corner;
                            tell(Done::Moved(self.corner + self.pin));
                        }
                        (Some((from, corner, false)), Some(tell)) => tell(Done::Clicked(from - corner)),
                        // A click, and no way.
                        (taken, _) => leaves |= taken.is_some_and(|(_, _, moved)| !moved),
                    },
                    WM_CAPTURECHANGED => self.hand = None,
                    STAYS => self.stays = w as u32,
                    ANEW => {
                        let new = self.anew.lock().unwrap_or_else(|e| e.into_inner()).take();
                        if let Some(new) = new.filter(|n| (n.width, n.height) == (self.picture.width, self.picture.height)) {
                            self.picture = new;
                            if grown && self.goes.is_none() {
                                self.paint(1.0);
                                let _ = self.show(1.0, 0.0);
                            }
                        }
                    }
                    SEEN => drop(unsafe { ShowWindow(self.film.window, if w == 0 { SW_HIDE } else { SW_SHOWNOACTIVATE }) }),
                    WM_RBUTTONUP if self.own.is_some() => self.own.iter().for_each(|tell| tell(Done::Asked)),
                    WM_DISPLAYCHANGE if self.own.is_some() => {
                        self.fit();
                        let _ = self.show(1.0, 0.0);
                    }
                    _ => leaves = true,
                }
            }
            if leaves && self.goes.is_none() {
                self.goes = Some(Instant::now());
            }
            if let Some(since) = self.goes {
                let t = since.elapsed().as_secs_f32() / GOES;
                if t >= 1.0 || self.show(1.0 - smooth(0.15, 1.0, t), -22.0 * t * t).is_err() {
                    return;
                }
            } else if !grown {
                let t = self.begun.elapsed().as_secs_f32() / COMES;
                grown = t >= 1.0;
                self.paint(mix(self.from, 1.0, smooth(0.0, 1.0, t)));
                let _ = self.show(1.0, 0.0);
            }
        }
    }
}

/// On the desktop itself: it writes one, and that hangs there without it. The
/// first is taken down by a click, the second goes by itself.
#[cfg(test)]
#[test]
#[ignore]
fn it_hangs_on_the_real_glass() {
    use crate::settings::{Notes, Settings};
    use crate::Event;
    use std::time::Duration;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::RECT;
    let nap = |secs: f32| std::thread::sleep(Duration::from_secs_f32(secs));
    let find = || unsafe { FindWindowW(w!("Mishmish.Note"), PCWSTR::null()) }.ok().filter(|w| !w.is_invalid());
    let its = crate::start(Settings { size: 180, notes: Notes { stays: 6, ..Notes::default() }, ..Settings::default() }, None).unwrap();
    nap(9.0);
    for click in [true, false] {
        its.event(Event::Note);
        let since = Instant::now();
        let window = loop {
            assert!(since.elapsed().as_secs() < 40, "it never came: {:?}", its.state());
            nap(0.1);
            if let Some(w) = find() {
                break w;
            }
        };
        nap(1.6);
        let mut at = RECT::default();
        unsafe { GetWindowRect(window, &mut at) }.unwrap();
        println!("HANGS {} {} {} {} after {:.1}", at.left, at.top, at.right, at.bottom, since.elapsed().as_secs_f32());
        nap(2.0);
        assert!(find().is_some());
        if click {
            for message in [WM_LBUTTONDOWN, WM_LBUTTONUP] {
                unsafe { PostMessageW(Some(window), message, WPARAM(0), LPARAM(0)) }.unwrap();
            }
            nap(1.0);
        } else {
            nap(3.6);
        }
        assert!(find().is_none(), "it is still there");
    }
    its.stop();
}
