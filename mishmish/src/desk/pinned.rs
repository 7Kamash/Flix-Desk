//! The sheet it has pinned to the glass. That hangs there without it, in a
//! small window with a thread of its own that sleeps nearly all the time: a
//! click takes it down, and it can be moved.
use crate::draw::picture::Picture;
use crate::geom::{mix, smooth, v, V2};
use crate::world::Screen;
use std::cell::RefCell;
use std::sync::mpsc::channel;
use std::sync::Once;
use std::time::Instant;
use windows::core::{w, Error, Result, PCWSTR};
use windows::Win32::Foundation::{COLORREF, E_FAIL, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::INFINITE;
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::*;

/// It should go; and how many seconds it stays, in `wParam`.
const LEAVE: u32 = WM_APP + 1;
const STAYS: u32 = WM_APP + 2;
/// How long it takes to come and to go.
const COMES: f32 = 0.30;
const GOES: f32 = 0.55;

/// It goes when this does, softly, and nobody waits for that.
pub struct Pinned {
    window: isize,
    pub screen: String,
}

impl Pinned {
    /// `pin` is where in the picture that is, `at` the middle of the picture
    /// on the desktop when it is `from` as large as it will be.
    pub fn new(picture: Picture, pin: V2, at: V2, from: f32, screen: &Screen, stays: u32) -> Option<Pinned> {
        let size = v(picture.width as f32, picture.height as f32);
        // The pin stays where it went in.
        let corner = at + (pin - size * 0.5) * from - pin;
        // All of the sheet is on the screen; its shadow need not be.
        let (all, off) = (screen.all, size * 0.06);
        let corner = v(corner.x.min(all.right - size.x + off.x).max(all.left - off.x), corner.y.min(all.bottom - size.y + off.y).max(all.top - off.y));
        let (tell, told) = channel();
        let run = move || match Sheet::new(picture, pin, corner, from, stays) {
            Ok(mut sheet) => {
                let _ = tell.send(Some(sheet.window.0 as isize));
                sheet.run();
            }
            Err(_) => {
                let _ = tell.send(None);
            }
        };
        std::thread::Builder::new().name("mishmish-note".into()).spawn(run).ok()?;
        Some(Pinned { window: told.recv().ok()??, screen: screen.name.clone() })
    }

    fn tell(&self, message: u32, w: usize) {
        // It may be gone already, and then nobody hears this.
        let _ = unsafe { PostMessageW(Some(HWND(self.window as _)), message, WPARAM(w), LPARAM(0)) };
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
        WM_MOUSEMOVE | WM_CAPTURECHANGED | WM_RBUTTONUP | WM_DISPLAYCHANGE | LEAVE | STAYS => {}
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
    window: HWND,
    picture: Picture,
    dc: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    bits: *mut u8,
    pin: V2,
    corner: V2,
    from: f32,
    stays: u32,
    begun: Instant,
    /// Since when it goes.
    goes: Option<Instant>,
    /// Where it was taken, where its corner was then, and whether it moved.
    hand: Option<(V2, V2, bool)>,
}

fn pointer() -> V2 {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    v(p.x as f32, p.y as f32)
}

impl Sheet {
    fn new(picture: Picture, pin: V2, corner: V2, from: f32, stays: u32) -> Result<Sheet> {
        static ONCE: Once = Once::new();
        const NAME: PCWSTR = w!("Mishmish.Note");
        unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let here = GetModuleHandleW(None)?.into();
            ONCE.call_once(|| {
                RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(told), hInstance: here, lpszClassName: NAME, ..Default::default() });
            });
            let (wide, high) = (picture.width as i32, picture.height as i32);
            let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: wide, biHeight: -high, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let dc = CreateCompatibleDC(None);
            let before = SelectObject(dc, bitmap.into());
            let window = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST, NAME, PCWSTR::null(), WS_POPUP, corner.x as i32, corner.y as i32, wide, high, None, None, Some(here), None);
            // From here on all of it is cleaned up, whatever happens.
            let sheet = Sheet { window: *window.as_ref().unwrap_or(&HWND::default()), picture, dc, bitmap, before, bits: bits.cast(), pin, corner, from, stays, begun: Instant::now(), goes: None, hand: None };
            window?;
            if bits.is_null() {
                return Err(Error::from(E_FAIL));
            }
            sheet.paint(from);
            sheet.show(1.0, 0.0)?;
            let _ = ShowWindow(sheet.window, SW_SHOWNOACTIVATE);
            Ok(sheet)
        }
    }

    /// `by` as large, about the pin.
    fn paint(&self, by: f32) {
        let (wide, high) = (self.picture.width as usize, self.picture.height as usize);
        let to = unsafe { std::slice::from_raw_parts_mut(self.bits, wide * high * 4) };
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
        let at = POINT { x: self.corner.x.round() as i32, y: (self.corner.y + down).round() as i32 };
        let size = SIZE { cx: self.picture.width as i32, cy: self.picture.height as i32 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0).round() as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe { UpdateLayeredWindow(self.window, None, Some(&at), Some(&size), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA) }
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
            let mut leaves = left <= 0.0 && self.hand.is_none();
            for (message, w) in TOLD.take() {
                match message {
                    WM_LBUTTONDOWN => self.hand = Some((pointer(), self.corner, false)),
                    WM_MOUSEMOVE => {
                        if let Some((from, corner, moved)) = &mut self.hand {
                            let off = pointer() - *from;
                            *moved |= off.len() > 5.0;
                            if *moved && self.goes.is_none() {
                                self.corner = *corner + off;
                                let _ = self.show(1.0, 0.0);
                            }
                        }
                    }
                    // A click, and no way.
                    WM_LBUTTONUP => leaves |= self.hand.take().is_some_and(|(_, _, moved)| !moved),
                    WM_CAPTURECHANGED => self.hand = None,
                    STAYS => self.stays = w as u32,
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

impl Drop for Sheet {
    fn drop(&mut self) {
        unsafe {
            if !self.window.is_invalid() {
                let _ = DestroyWindow(self.window);
            }
            SelectObject(self.dc, self.before);
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bitmap.into());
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
