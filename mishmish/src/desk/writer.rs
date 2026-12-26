//! A yellow sheet for the person to write on. Windows' own field has the
//! keyboard, so that every language, the clipboard and undoing work as they
//! do everywhere; nobody sees that one, and what is in it is drawn here.
use super::film::{hand, inside, under, Film};
use crate::color::{hex, Rgb};
use crate::draw::note::{is_arabic, is_box, letter, on_sheet, painter, Caret, Letter, Tone, BOX, TICK};
use crate::draw::painter::{point, Painter};
use crate::draw::picture::Picture;
use crate::geom::{v, V2};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::UI::Controls::{EM_GETSEL, EM_REPLACESEL, EM_SETLIMITTEXT, EM_SETSEL};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_numerics::Matrix3x2;

const LEAVE: u32 = WM_APP + 1;
const FRONT: u32 = WM_APP + 2;
/// The pointer has left the window; the headers have this among the controls.
const WM_MOUSELEAVE: u32 = 0x02A3;
/// How large it is while one writes and once it hangs there, from side to side
/// at 100%, and the room for the buttons.
const WIDE: f32 = 380.0;
pub const HANGS: f32 = 260.0;
const BELOW: f32 = 86.0;
/// From the row with the colors to the one below it.
const NEXT: f32 = 40.0;
const BUTTON: f32 = 34.0;
/// More than that never fits, however small it is written.
const MOST: usize = 400;
const BLINK: Duration = Duration::from_millis(530);

/// What has become of it.
pub enum Answer {
    /// What was written, the sheet as it will hang there, where in that its
    /// pin is, and where the pin goes on the desktop.
    Pin { text: String, tone: Tone, picture: Picture, pin: V2, at: V2 },
    /// The one it was about shall be gone.
    Remove,
    /// All stays as it was.
    Cancel,
}

/// The sheet goes when this does.
pub struct Writer {
    window: Arc<AtomicIsize>,
    gone: Arc<AtomicBool>,
}

impl Writer {
    /// About the middle of the sheet `at`. With `known` it hung there before,
    /// and can be taken down.
    pub fn new(text: String, tone: Tone, arabic: bool, known: bool, at: V2, tell: impl Fn(Answer) + Send + 'static) -> Writer {
        let (window, gone) = (Arc::new(AtomicIsize::new(0)), Arc::new(AtomicBool::new(false)));
        let its = (window.clone(), gone.clone());
        let run = move || {
            let answer = Page::new(&text, tone, arabic, known, at).and_then(|mut page| {
                its.0.store(page.film.window.0 as isize, SeqCst);
                if its.1.load(SeqCst) {
                    return Ok(None);
                }
                let answer = page.run();
                its.0.store(0, SeqCst);
                answer
            });
            tell(answer.ok().flatten().unwrap_or(Answer::Cancel));
        };
        let _ = std::thread::Builder::new().name("mishmish-paper".into()).spawn(run);
        Writer { window, gone }
    }

    fn tell(&self, message: u32) {
        let window = self.window.load(SeqCst);
        if window != 0 {
            let _ = unsafe { PostMessageW(Some(HWND(window as _)), message, WPARAM(0), LPARAM(0)) };
        }
    }

    pub fn front(&self) {
        self.tell(FRONT);
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.gone.store(true, SeqCst);
        self.tell(LEAVE);
    }
}

thread_local! {
    static TOLD: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn told(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_LBUTTONDOWN => {
            SetCapture(window);
        }
        WM_LBUTTONUP => {
            // Before the capture ends: that is told as well.
            TOLD.with_borrow_mut(|all| all.push(message));
            let _ = ReleaseCapture();
            return LRESULT(0);
        }
        WM_MOUSEMOVE => {
            let mut leave = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut leave);
        }
        // The field within has the keyboard, not the window around it.
        WM_SETFOCUS => {
            if let Ok(field) = GetWindow(window, GW_CHILD) {
                let _ = SetFocus(Some(field));
            }
            return LRESULT(0);
        }
        WM_CAPTURECHANGED | WM_MOUSELEAVE | LEAVE | FRONT => {}
        WM_CLOSE => {
            TOLD.with_borrow_mut(|all| all.push(LEAVE));
            return LRESULT(0);
        }
        WM_DPICHANGED | WM_ERASEBKGND => return LRESULT(0),
        _ => return DefWindowProcW(window, message, w, l),
    }
    TOLD.with_borrow_mut(|all| all.push(message));
    LRESULT(0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Pin,
    Cancel,
    Remove,
    Tone(Tone),
    /// A box before each line, or none anymore.
    List,
}

struct Button {
    act: Act,
    /// None on a color.
    words: Option<IDWriteTextLayout>,
    /// Left, top, right and bottom in the picture.
    at: [f32; 4],
}

/// The words of a button, with how wide they are.
fn words(text: &str, size: f32, arabic: bool) -> Result<(IDWriteTextLayout, f32)> {
    unsafe {
        let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let format = factory.CreateTextFormat(w!("Segoe UI"), None, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!(""))?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        format.SetReadingDirection(if arabic { DWRITE_READING_DIRECTION_RIGHT_TO_LEFT } else { DWRITE_READING_DIRECTION_LEFT_TO_RIGHT })?;
        let words = factory.CreateTextLayout(&text.encode_utf16().collect::<Vec<_>>(), &format, 2000.0, 200.0)?;
        let mut m = DWRITE_TEXT_METRICS::default();
        words.GetMetrics(&mut m)?;
        words.SetMaxWidth(m.width)?;
        words.SetMaxHeight(m.height)?;
        Ok((words, m.width))
    }
}

/// The colors and the list, right below the sheet; and what ends it, below that.
fn buttons(arabic: bool, known: bool, wide: f32, top: f32, k: f32) -> Result<Vec<Button>> {
    let mut all = tools(arabic, wide, top, k)?;
    all.extend(ends(arabic, known, wide, top + NEXT * k, k)?);
    Ok(all)
}

fn tools(arabic: bool, wide: f32, top: f32, k: f32) -> Result<Vec<Button>> {
    let dot = BUTTON * k;
    let mut row: Vec<Button> = Tone::ALL.map(|tone| Button { act: Act::Tone(tone), words: None, at: [0.0, top, dot, top + dot] }).into();
    let (words, long) = words(if arabic { "قائمة مهام" } else { "To-do list" }, 14.0 * k, arabic)?;
    row.push(Button { act: Act::List, words: Some(words), at: [0.0, top, long + 32.0 * k, top + dot] });
    if arabic {
        row.reverse();
    }
    place(&mut row, wide, 3.0 * k);
    Ok(row)
}

/// Beside each other, in the middle.
fn place(row: &mut [Button], wide: f32, gap: f32) {
    let mut x = (wide - row.iter().map(|b| b.at[2] + gap).sum::<f32>() + gap) / 2.0;
    for b in row {
        (b.at[0], b.at[2]) = (x, x + b.at[2]);
        x = b.at[2] + gap;
    }
}

/// The first one where the reading starts.
fn ends(arabic: bool, known: bool, wide: f32, top: f32, k: f32) -> Result<Vec<Button>> {
    let mut all = vec![(Act::Pin, if arabic { "علّقها" } else { "Pin it" })];
    if known {
        all.push((Act::Remove, if arabic { "أزلها" } else { "Take it down" }));
    }
    all.push((Act::Cancel, if arabic { "إلغاء" } else { "Cancel" }));
    if arabic {
        all.reverse();
    }

    let mut row = all.into_iter().map(|(act, text)| words(text, 14.0 * k, arabic).map(|(words, long)| Button { act, words: Some(words), at: [0.0, top, long + 32.0 * k, top + BUTTON * k] })).collect::<Result<Vec<_>>>()?;
    place(&mut row, wide, 8.0 * k);
    Ok(row)
}

const DARK: Rgb = hex(0x1B1A20);
const LIGHT: Rgb = hex(0xFFFFFF);
const YELLOW: Rgb = hex(0xFBD251);

impl Button {
    fn has(&self, p: V2) -> bool {
        let [l, t, r, b] = self.at;
        (l..r).contains(&p.x) && (t..b).contains(&p.y)
    }

    /// `on` is the color of the sheet.
    fn draw(&self, p: &Painter, near: bool, on: Tone) {
        let [left, top, right, bottom] = self.at;
        let round = (bottom - top) / 2.0;
        let shape = D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left, top, right, bottom }, radiusX: round, radiusY: round };
        let first = self.act == Act::Pin;
        let (back, ink) = if first { (YELLOW, DARK) } else { (DARK, LIGHT) };
        unsafe {
            p.dc.SetTransform(&Matrix3x2::identity());
            if let Act::Tone(tone) = self.act {
                let disc = |by: f32| D2D1_ELLIPSE { point: point(v(left + right, top + bottom) * 0.5), radiusX: round * by, radiusY: round * by };
                // The one it has now has a ring around it.
                p.dc.FillEllipse(&disc(if tone == on || near { 0.86 } else { 0.72 }), p.ink(if tone == on { LIGHT } else { DARK }, 0.96));
                p.dc.FillEllipse(&disc(if tone == on { 0.70 } else { 0.64 }), p.ink(tone.of(YELLOW), 1.0));
                if tone == on {
                    p.dc.DrawEllipse(&disc(0.86), p.ink(DARK, 0.85), round * 0.10, None);
                }
            }
            let Some(words) = &self.words else { return };
            let mut m = DWRITE_TEXT_METRICS::default();
            let _ = words.GetMetrics(&mut m);
            p.dc.FillRoundedRectangle(&shape, p.ink(back, 0.96));
            if near {
                p.dc.FillRoundedRectangle(&shape, p.ink(LIGHT, if first { 0.35 } else { 0.14 }));
            }
            p.dc.DrawTextLayout(point(v((left + right - m.width) / 2.0, (top + bottom - m.height) / 2.0)), words, p.ink(ink, 1.0), D2D1_DRAW_TEXT_OPTIONS_NONE);
        }
    }
}

struct Page {
    film: Film,
    field: HWND,
    painter: Painter,
    letter: Letter,
    tone: Tone,
    /// What is in the field, and it is on the sheet.
    text: Vec<u16>,
    /// The language of the program, for a sheet without a word.
    arabic: bool,
    known: bool,
    /// Pixels at 100%, how wide the sheet is, and the size of the picture.
    k: f32,
    wide: f32,
    size: V2,
    corner: V2,
    buttons: Vec<Button>,
    near: Option<Act>,
    /// What is chosen, and since when the caret stands there.
    chosen: (u32, u32),
    since: Instant,
    hand: Option<(V2, V2, bool)>,
}

impl Page {
    fn new(text: &str, tone: Tone, arabic: bool, known: bool, at: V2) -> Result<Page> {
        let mut painter = painter()?;
        let on = under(at);
        let (k, wide) = (on.scale, WIDE * on.scale);
        let text: Vec<u16> = text.replace("\r\n", "\n").replace('\n', "\r\n").encode_utf16().collect();
        let empty = || Letter::new(&[], arabic).map(|l| l.expect("nothing fits"));
        let (text, letter) = match Letter::new(&text, is_arabic(&String::from_utf16_lossy(&text), arabic))? {
            Some(letter) => (text, letter),
            None => (Vec::new(), empty()?),
        };
        let (first, _) = self::letter(&mut painter, &letter, tone, Caret::default(), wide, BELOW * k, |_| Ok(()))?;
        let size = v(first.width as f32, first.height as f32);
        let sheet = v(size.x, size.y - BELOW * k);
        let corner = inside(&on.all, at - sheet * 0.5, size);
        let film = Film::new(w!("Mishmish.Paper"), told, true, corner, (first.width, first.height))?;
        let long = text.len() as u32;
        let how = WS_CHILD | WS_VISIBLE | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_AUTOHSCROLL | ES_WANTRETURN) as u32);
        // In the middle, where a window that helps to write would come up.
        let field = unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), w!("EDIT"), PCWSTR::null(), how, sheet.x as i32 / 2, sheet.y as i32 / 2, 1, 1, Some(film.window), None, None, None)? };
        unsafe { SendMessageW(field, EM_SETLIMITTEXT, Some(WPARAM(MOST)), None) };
        let buttons = buttons(arabic, known, size.x, sheet.y + 4.0 * k, k)?;
        let mut page = Page { film, field, painter, letter, tone, text, arabic, known, k, wide, size, corner, buttons, near: None, chosen: (long, long), since: Instant::now(), hand: None };
        page.put();
        page.draw()?;
        unsafe {
            // A test leaves the keyboard to the person.
            let _ = ShowWindow(page.film.window, if cfg!(test) { SW_SHOWNOACTIVATE } else { SW_SHOW });
        }
        #[cfg(not(test))]
        page.front();
        Ok(page)
    }

    fn front(&self) {
        unsafe {
            let _ = SetForegroundWindow(self.film.window);
            let _ = SetFocus(Some(self.field));
        }
    }

    /// Puts what is on the sheet into the field, as it was.
    fn put(&self) {
        let text: Vec<u16> = self.text.iter().copied().chain([0]).collect();
        unsafe {
            let _ = SetWindowTextW(self.field, PCWSTR(text.as_ptr()));
        }
        self.turn();
        self.choose(self.chosen);
    }

    /// The keys to the left and to the right go the way it is read.
    fn turn(&self) {
        unsafe {
            let (now, rtl) = (GetWindowLongPtrW(self.field, GWL_EXSTYLE), WS_EX_RTLREADING.0 as isize);
            let new = if is_arabic(&String::from_utf16_lossy(&self.text), self.arabic) { now | rtl } else { now & !rtl };
            if new != now {
                SetWindowLongPtrW(self.field, GWL_EXSTYLE, new);
            }
        }
    }

    fn choose(&self, (from, to): (u32, u32)) {
        unsafe { SendMessageW(self.field, EM_SETSEL, Some(WPARAM(from as usize)), Some(LPARAM(to as isize))) };
    }

    /// What is in the field just now, and what is chosen of it.
    fn typed(&self) -> (Vec<u16>, u32, u32) {
        let mut text = vec![0u16; MOST + 2];
        let long = unsafe { GetWindowTextW(self.field, &mut text) } as usize;
        text.truncate(long);
        let (mut from, mut to) = (0u32, 0u32);
        unsafe { SendMessageW(self.field, EM_GETSEL, Some(WPARAM(&raw mut from as usize)), Some(LPARAM(&raw mut to as isize))) };
        (text, from, to)
    }

    /// Puts this there instead, as if it was typed: it can be undone.
    fn instead(&self, (from, to): (usize, usize), new: &[u16]) {
        self.choose((from as u32, to as u32));
        let new: Vec<u16> = new.iter().copied().chain([0]).collect();
        unsafe { SendMessageW(self.field, EM_REPLACESEL, Some(WPARAM(1)), Some(LPARAM(new.as_ptr() as isize))) };
    }

    /// A new line of a list has a box as well; an empty one ends the list.
    fn next(&self) -> bool {
        let (text, from, to) = self.typed();
        let (from, to) = (from as usize, to as usize);
        let begins = text[..from].iter().rposition(|c| *c == 10).map_or(0, |n| n + 1);
        if from < begins + 2 || !is_box(text[begins]) {
            return false;
        }
        if text[begins + 1..from].iter().all(|c| *c == 32) {
            self.instead((begins, to), &[]);
        } else {
            self.instead((from, to), &[13, 10, BOX, 32]);
        }
        true
    }

    /// What was typed since then. What finds no room on the sheet isn't taken.
    fn read(&mut self) -> Result<bool> {
        let (text, from, to) = self.typed();
        if text != self.text {
            let laid = |text: &[u16]| Letter::new(text, is_arabic(&String::from_utf16_lossy(text), self.arabic));
            match laid(&text)? {
                Some(letter) => (self.letter, self.text) = (letter, text),
                None => {
                    // Of something long that was pasted, as much as there is room for.
                    if text.len() > self.text.len() + 2 && text.starts_with(&self.text) {
                        let (mut fits, mut too) = (self.text.len(), text.len());
                        while too - fits > 1 {
                            let half = (fits + too) / 2;
                            if laid(&text[..half])?.is_some() { fits = half } else { too = half }
                        }
                        // Not half of a letter, and not half of a new line.
                        if fits > 0 && (matches!(text[fits - 1], 0xD800..=0xDBFF) || text[fits - 1] == 13) {
                            fits -= 1;
                        }
                        if let Some(letter) = laid(&text[..fits])? {
                            (self.letter, self.text) = (letter, text[..fits].to_vec());
                            self.chosen = (fits as u32, fits as u32);
                        }
                    }
                    self.put();
                    self.since = Instant::now();
                    return Ok(true);
                }
            }
            self.turn();
        } else if (from, to) == self.chosen {
            return Ok(false);
        }
        self.chosen = (from, to);
        self.since = Instant::now();
        Ok(true)
    }

    /// Whether the caret is seen now, and until when.
    fn blinks(&self) -> (bool, Duration) {
        let gone = self.since.elapsed();
        let n = gone.as_millis() / BLINK.as_millis();
        (n % 2 == 0, BLINK * (n as u32 + 1) - gone)
    }

    fn draw(&mut self) -> Result<()> {
        let caret = Caret { from: self.chosen.0, to: self.chosen.1, on: self.blinks().0 };
        let (buttons, near, tone) = (&self.buttons, self.near, self.tone);
        let (picture, _) = letter(&mut self.painter, &self.letter, tone, caret, self.wide, BELOW * self.k, |p| {
            buttons.iter().for_each(|b| b.draw(p, near == Some(b.act), tone));
            Ok(())
        })?;
        self.film.pixels().copy_from_slice(&picture.pixels);
        self.film.show(self.corner, 1.0)
    }

    fn button(&self, p: V2) -> Option<Act> {
        self.buttons.iter().find(|b| b.has(p)).map(|b| b.act)
    }

    fn key(&self, key: u16) -> Option<Option<Act>> {
        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
        match VIRTUAL_KEY(key) {
            VK_ESCAPE => Some(Some(Act::Cancel)),
            VK_RETURN if ctrl => Some(Some(Act::Pin)),
            VK_RETURN if self.next() => Some(None),
            VK_A if ctrl => {
                self.choose((0, self.text.len() as u32));
                Some(None)
            }
            _ => None,
        }
    }

    fn done(&mut self, act: Act) -> Result<Option<Answer>> {
        let text = String::from_utf16_lossy(&self.text).replace("\r\n", "\n").trim_end().to_owned();
        Ok(Some(match act {
            Act::Cancel => Answer::Cancel,
            Act::Remove => Answer::Remove,
            Act::Tone(tone) => {
                self.tone = tone;
                return Ok(None);
            }
            Act::List => {
                let new = listed(&self.text);
                self.instead((0, self.text.len()), &new);
                return Ok(None);
            }
            // Nothing is on it: then there is nothing to pin.
            Act::Pin if text.encode_utf16().all(|c| is_box(c) || c <= 32) => if self.known { Answer::Remove } else { Answer::Cancel },
            Act::Pin => {
                let (picture, pin) = drawn(&mut self.painter, &text, self.tone, self.arabic, self.k)?;
                let middle = self.corner + v(self.size.x, self.size.y - BELOW * self.k) * 0.5;
                let at = middle - v(picture.width as f32, picture.height as f32) * 0.5 + pin;
                Answer::Pin { text, tone: self.tone, picture, pin, at }
            }
        }))
    }

    /// Until somebody is done with it. None if it was told to go.
    fn run(&mut self) -> Result<Option<Answer>> {
        let mut shown = true;
        loop {
            unsafe { MsgWaitForMultipleObjectsEx(None, self.blinks().1.as_millis() as u32 + 1, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
            let mut message = MSG::default();
            while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
                if message.message == WM_KEYDOWN {
                    match self.key(message.wParam.0 as u16) {
                        Some(Some(act)) => {
                            self.read()?;
                            if let Some(answer) = self.done(act)? {
                                return Ok(Some(answer));
                            }
                        }
                        Some(None) => continue,
                        None => {}
                    }
                }
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            let mut new = self.read()?;
            for message in TOLD.take() {
                let p = hand() - self.corner;
                match message {
                    LEAVE => return Ok(None),
                    FRONT => self.front(),
                    WM_LBUTTONDOWN => self.hand = Some((hand(), self.corner, false)),
                    WM_MOUSEMOVE => {
                        if let Some((from, corner, moved)) = &mut self.hand {
                            let off = hand() - *from;
                            *moved |= off.len() > 5.0;
                            if *moved {
                                self.corner = *corner + off;
                                self.film.show(self.corner, 1.0)?;
                            }
                        } else {
                            let near = self.button(p);
                            new |= near != self.near;
                            self.near = near;
                        }
                    }
                    WM_MOUSELEAVE => new |= self.near.take().is_some(),
                    WM_LBUTTONUP => {
                        if let Some((_, _, false)) = self.hand.take() {
                            let on = on_sheet(p, self.wide);
                            if let Some(act) = self.button(p) {
                                if let Some(answer) = self.done(act)? {
                                    return Ok(Some(answer));
                                }
                                new = true;
                            } else if let Some(n) = self.letter.box_at(&self.text, on) {
                                self.instead((n, n + 1), &[other(self.text[n])]);
                            } else {
                                let at = self.letter.at(on).min(self.text.len() as u32);
                                self.choose((at, at));
                            }
                            new |= self.read()?;
                        }
                    }
                    WM_CAPTURECHANGED => self.hand = None,
                    _ => {}
                }
            }
            let on = self.blinks().0;
            if new || on != shown {
                self.draw()?;
                shown = on;
            }
        }
    }
}

/// The other one of the two boxes.
fn other(c: u16) -> u16 {
    if c == BOX { TICK } else { BOX }
}

/// With a box before each line that has none; if all of them have one, without.
fn listed(text: &[u16]) -> Vec<u16> {
    let lines: Vec<&[u16]> = text.split_inclusive(|c| *c == 10).collect();
    let words = |l: &[u16]| l.iter().any(|c| *c > 32);
    let has = |l: &[u16]| l.first().is_some_and(|c| is_box(*c));
    if !lines.iter().any(|l| words(l)) {
        return vec![BOX, 32];
    }
    let all = lines.iter().all(|l| has(l) || !words(l));
    lines.into_iter().flat_map(|l| match (has(l), all) {
        (true, true) => l[if l.get(1) == Some(&32) { 2 } else { 1 }..].to_vec(),
        (false, false) if words(l) => [&[BOX, 32][..], l].concat(),
        _ => l.to_vec(),
    }).collect()
}

/// Another font may need more room than the one it was written with.
fn laid(text: &str, arabic: bool) -> Result<(Letter, Vec<u16>)> {
    let mut text: Vec<u16> = text.encode_utf16().collect();
    let arabic = is_arabic(&String::from_utf16_lossy(&text), arabic);
    loop {
        match Letter::new(&text, arabic)? {
            Some(letter) => return Ok((letter, text)),
            None => text.truncate(text.len() * 9 / 10),
        }
    }
}

/// A sheet with this on it, as it hangs there, and where its pin is.
pub fn drawn(painter: &mut Painter, text: &str, tone: Tone, arabic: bool, scale: f32) -> Result<(Picture, V2)> {
    letter(painter, &laid(text, arabic)?.0, tone, Caret::default(), HANGS * scale, 0.0, |_| Ok(()))
}

/// What is on it after a click there, if that was on one of its boxes.
pub fn ticked(text: &str, arabic: bool, scale: f32, p: V2) -> Option<String> {
    let (letter, on) = laid(text, arabic).ok()?;
    let n = letter.box_at(&on, on_sheet(p, HANGS * scale))?;
    let mut all: Vec<u16> = text.encode_utf16().collect();
    all[n] = other(all[n]);
    Some(String::from_utf16_lossy(&all))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MM_OUT is the folder for the pictures.
    #[test]
    fn it_can_be_written_on_and_hung_up() {
        let mut painter = painter().unwrap();
        let out = std::env::var("MM_OUT").ok();
        let texts = [("empty", ""), ("tasks", "☑ مراجعة الفصل الثالث\n☐ الاتصال بأحمد\n☐ دفع فاتورة الكهرباء والماء والإنترنت قبل الخميس\n☑ شراء هدية"), ("todo", "☑ Call the bank\n☐ Buy bread"), ("short", "اشترِ الخبز"), ("list", "• مراجعة الفصل الثالث\n• الاتصال بأحمد\n• دفع فاتورة الكهرباء\n• موعد الطبيب ٥ مساءً\n• شراء هدية لأمي 🎁"), ("english", "Call the bank\nbefore 3 pm"), ("mixed", "ابعت الـ PR على GitHub قبل بكرة"), ("long", &"كلمة وكلمة أخرى ثم كلمة ".repeat(9))];
        for ((name, text), tone) in texts.into_iter().zip(Tone::ALL.into_iter().cycle()) {
            let (one, pin) = drawn(&mut painter, text, tone, true, 1.5).unwrap();
            assert!(one.width == 462 && pin.x > 0.0 && pin.y < one.height as f32 / 3.0, "{name}: {} {pin:?}", one.width);
            if let Some(to) = &out {
                one.save(std::path::Path::new(&format!("{to}/own-{name}.png"))).unwrap();
            }
        }
        assert!(Letter::new(&"م ".repeat(300).encode_utf16().collect::<Vec<_>>(), true).unwrap().is_none());
        for (arabic, known) in [(true, true), (false, false)] {
            let text: Vec<u16> = if arabic { "اشترِ الخبز\r\nوالحليب" } else { "Buy bread" }.encode_utf16().collect();
            let laid = Letter::new(&text, arabic).unwrap().unwrap();
            let (k, wide) = (1.5, WIDE * 1.5);
            let end = text.len() as u32;
            let caret = Caret { from: if arabic { end } else { 4 }, to: end, on: true };
            let size = letter(&mut painter, &laid, Tone::Yellow, caret, wide, BELOW * k, |_| Ok(())).unwrap().0;
            let all = buttons(arabic, known, size.width as f32, size.height as f32 - (BELOW - 4.0) * k, k).unwrap();
            assert_eq!(all.len(), if known { 9 } else { 8 });
            assert!(all.iter().all(|b| b.at[0] > 0.0 && b.at[2] < size.width as f32 && b.at[3] < size.height as f32));
            let tone = if arabic { Tone::Blue } else { Tone::Yellow };
            let (one, _) = letter(&mut painter, &laid, tone, caret, wide, BELOW * k, |p| {
                all.iter().for_each(|b| b.draw(p, b.act == Act::Cancel, tone));
                Ok(())
            }).unwrap();
            if let Some(to) = &out {
                one.save(std::path::Path::new(&format!("{to}/paper-{arabic}.png"))).unwrap();
            }
        }
    }

    #[test]
    fn a_list_is_made_and_ticked_off() {
        let list = |text: &str| String::from_utf16_lossy(&listed(&text.encode_utf16().collect::<Vec<_>>()));
        assert_eq!((list(""), list("a\r\n\r\nb")), ("☐ ".into(), "☐ a\r\n\r\n☐ b".into()));
        assert_eq!((list("☑ a\r\nb"), list("☑ a\r\n☐ b")), ("☑ a\r\n☐ b".into(), "a\r\nb".into()));
        for (text, arabic) in [("☐ خبز\n☑ حليب", true), ("☐ bread\n☑ milk", false)] {
            let mut found = std::collections::BTreeMap::new();
            for (x, y) in (0..80).flat_map(|x| (0..70).map(move |y| (x as f32 * 4.0, y as f32 * 4.0))) {
                if let Some(new) = ticked(text, arabic, 1.0, v(x, y)) {
                    *found.entry(new).or_insert(0) += 1;
                }
            }
            // Each box by itself, large enough to be hit, and nothing else.
            let both = [text.replace('☐', "☑"), text.replace('☑', "☐")];
            assert!(found.len() == 2 && both.iter().all(|t| found.get(t).is_some_and(|n| (40..200).contains(n))), "{found:?}");
        }
        assert_eq!(ticked("no list", false, 1.0, v(140.0, 100.0)), None);
    }

    #[test]
    fn a_click_finds_its_letter() {
        let laid = Letter::new(&"abc def".encode_utf16().collect::<Vec<_>>(), false).unwrap().unwrap();
        assert_eq!((laid.at(v(-119.0, -20.0)), laid.at(v(119.0, -20.0))), (0, 7));
        let laid = Letter::new(&"سطر أول\r\nثان".encode_utf16().collect::<Vec<_>>(), true).unwrap().unwrap();
        assert_eq!(laid.at(v(119.0, -20.0)), 0);
        assert_eq!(laid.at(v(119.0, 12.0)), 9);
        // From the picture to the sheet: its middle is the middle.
        let half = (v(120.0, 100.0) + v(22.0, 26.0)) * 2.0;
        assert!(on_sheet(half, 480.0).len() < 0.01);
    }

    /// A new line of a list begins with a box, and an empty one ends the list.
    #[test]
    #[ignore]
    fn a_real_list_goes_on() {
        let nap = |ms| std::thread::sleep(Duration::from_millis(ms));
        let writer = Writer::new("☐ خبز".into(), Tone::Pink, true, false, v(700.0, 400.0), |_| {});
        nap(1200);
        let field = unsafe { GetWindow(HWND(writer.window.load(SeqCst) as _), GW_CHILD) }.unwrap();
        for now in ["☐ خبز\r\n☐ ", "☐ خبز\r\n"] {
            unsafe { PostMessageW(Some(field), WM_KEYDOWN, WPARAM(VK_RETURN.0 as usize), LPARAM(0)) }.unwrap();
            nap(300);
            let mut long = [0u16; 64];
            let n = unsafe { SendMessageW(field, WM_GETTEXT, Some(WPARAM(64)), Some(LPARAM(long.as_mut_ptr() as isize))) }.0 as usize;
            assert_eq!(String::from_utf16_lossy(&long[..n]), now);
        }
    }

    /// The real window, without the keyboard: it is typed into by messages.
    #[test]
    #[ignore]
    fn a_real_sheet() {
        let nap = |ms| std::thread::sleep(Duration::from_millis(ms));
        let (tell, told) = std::sync::mpsc::channel();
        for (text, key) in [("مرحبا", VK_RETURN), ("", VK_ESCAPE)] {
            let tell = tell.clone();
            let writer = Writer::new(text.into(), Tone::Green, true, false, v(700.0, 400.0), move |a| drop(tell.send(a)));
            let begun = Instant::now();
            while writer.window.load(SeqCst) == 0 {
                assert!(begun.elapsed().as_secs() < 10);
                nap(10);
            }
            println!("there after {} ms", begun.elapsed().as_millis());
            let window = HWND(writer.window.load(SeqCst) as _);
            let field = unsafe { GetWindow(window, GW_CHILD) }.unwrap();
            for c in " هنا".encode_utf16() {
                unsafe { PostMessageW(Some(field), WM_CHAR, WPARAM(c as usize), LPARAM(0)) }.unwrap();
            }
            nap(400);
            if key == VK_ESCAPE {
                unsafe { PostMessageW(Some(field), WM_KEYDOWN, WPARAM(key.0 as usize), LPARAM(0)) }.unwrap();
                assert!(matches!(told.recv_timeout(Duration::from_secs(3)).unwrap(), Answer::Cancel));
            } else {
                let mut long = [0u16; 64];
                let n = unsafe { SendMessageW(field, WM_GETTEXT, Some(WPARAM(64)), Some(LPARAM(long.as_mut_ptr() as isize))) }.0 as usize;
                assert_eq!(String::from_utf16_lossy(&long[..n]), "مرحبا هنا");
                drop(writer);
                assert!(matches!(told.recv_timeout(Duration::from_secs(3)).unwrap(), Answer::Cancel));
            }
        }
    }
}
