//! What Mishmish is asked with the right button: a card with a picture of
//! him, how he is, his food as small pictures, and what else he can do.
use super::Card;
use crate::ink::{shade, Color, Glass, Ink, Layer, Photo, Picture, WHITE};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use crate::lay::{self, col, mid, own, row, sign, text, Laid, Node};
use crate::plate::Plate;
use crate::process::wide;
use mishmish::{Event, Food, Status};
use std::cell::RefCell;
use std::time::Instant;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmFlush;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WIDE: f32 = 272.0;
/// Room for the shadow.
pub const ROOM: f32 = 30.0;
const ROUND: f32 = 20.0;
/// Seconds until it is all there.
const COMES: f32 = 0.16;
/// From the pointer to the card, so that he is seen beside it.
const BESIDE: f32 = 62.0;

type Box4 = [f32; 4];

struct Menu {
    card: Card,
    arabic: bool,
    asleep: bool,
    state: Option<Status>,
    photo: Option<Photo>,
    k: f32,
    high: f32,
    /// The card without anything on it, as pixels.
    ground: Option<Photo>,
    laid: Option<Laid<Event>>,
    pointer: Option<(f32, f32)>,
    warm: Vec<bool>,
    plate: Option<Plate>,
    at: (i32, i32),
    since: Instant,
    open: bool,
    choice: Option<Event>,
}

thread_local! {
    static MENU: RefCell<Option<Menu>> = const { RefCell::new(None) };
}

fn with<T>(f: impl FnOnce(&mut Menu) -> T) -> Option<T> {
    MENU.with(|menu| menu.try_borrow_mut().ok()?.as_mut().map(f))
}

/// Part of a circle of 44 by 44, from the top on, the way a clock goes.
fn arc(part: f32) -> String {
    let (r, end) = (19.0f32, part.clamp(0.0, 0.9999) * std::f32::consts::TAU);
    let (x, y) = (22.0 + r * end.sin(), 22.0 - r * end.cos());
    format!("M22 3A{r} {r} 0 {} 1 {x:.3} {y:.3}", (part > 0.5) as u8)
}

/// How full something is: a ring in its color, or in red when it is low.
fn ring(name: &'static str, color: u32, part: f32) -> Node<Event> {
    let part = part.clamp(0.0, 1.0);
    let color = Color(if part < 0.25 { 0xFF5A4E } else { color }, 1.0);
    own(move |to: &mut Layer, [l, t, r, _]: Box4, faint| {
        let at = [l, t, r - l];
        to.dot(l + 22.0, t + 22.0, 19.0, color.fade(0.13 * faint));
        to.sign(&arc(1.0), 44.0, at, Some((WHITE.fade(0.1 * faint), 3.6)), None);
        if part > 0.005 {
            to.sign(&arc(part), 44.0, at, Some((color.fade(faint), 3.6)), None);
        }
        lay::signs(to, name, [l + 12.5, t + 12.5, 19.0], 1.9, color.mix(0.75, WHITE).fade(faint));
    })
    .wide(44.0)
    .high(44.0)
}

impl Menu {
    fn new(card: Card, arabic: bool, asleep: bool, state: Option<Status>, photo: Option<Photo>, k: f32) -> Self {
        let mut menu = Self { card, arabic, asleep, state, photo, k, high: 0.0, ground: None, laid: None, pointer: None, warm: Vec::new(), plate: None, at: (0, 0), since: Instant::now(), open: true, choice: None };
        menu.high = lay::size(&menu.page(), &menu.card.taste).1.ceil();
        menu.ground = menu.empty();
        menu
    }

    fn page(&self) -> Node<Event> {
        let t = |ar: &'static str, en: &'static str| if self.arabic { ar } else { en };
        let accent = crate::notch::accents(&self.card.accent).1;
        let faint = WHITE.fade(0.62);
        let photo = self.photo.clone();
        let him = own(move |to: &mut Layer, [l, t, r, b]: Box4, _| {
            to.glow((l + r) / 2.0, b - 6.0, 40.0, accent.fade(0.5));
            if let Some(photo) = &photo {
                to.photo(photo, [l, t, r, b], 0.0, 1.0);
            }
        });
        let age = self.state.as_ref().map(|s| match (self.arabic, s.age) {
            (true, 0 | 1) => "يومه الأول معك".to_owned(),
            (true, n) => format!("يومه {n} معك"),
            (false, n) => format!("Day {} with you", n.max(1)),
        });
        let mut words = vec![text(self.card.name.clone(), 17.0, 700, WHITE).cut()];
        words.extend(age.map(|age| text(age, 12.0, 400, faint).cut()));
        let head = row(10.0, vec![him.wide(64.0).high(72.0), col(1.0, words).grow()]).pads([14.0, 12.0, 14.0, 10.0]);

        let mut all = vec![head];
        if let Some((needs, fur)) = self.state.as_ref().map(|s| (s.needs.clone(), 1.0 - s.hair)) {
            let one = |sign, color, name: &'static str, part: f32| mid(4.0, vec![ring(sign, color, part), text(name, 11.0, 500, faint)]).wide(44.0);
            all.push(row(6.0, vec![one("bowl", 0xFF9F45, t("الشبع", "Food"), needs.food), one("charge", 0xFFD24A, t("الطاقة", "Energy"), needs.energy), one("drop", 0x56C7F5, t("النظافة", "Clean"), needs.clean), one("scissors", 0xB79CFF, t("الشعر", "Hair"), fur), one("heart", 0xFF7FA3, t("المزاج", "Mood"), needs.joy)]).pads([14.0, 0.0, 14.0, 12.0]));
        }
        let food = |name: &'static str, ar, en, food| {
            mid(4.0, vec![sign(name, 27.0, WHITE), text(t(ar, en), 11.5, 500, WHITE.fade(0.86))]).wide(56.5).high(62.0).round(13.0).fill(WHITE.fade(0.06)).near(accent.fade(0.34)).act(Event::Feed { food })
        };
        all.push(
            row(6.0, vec![food("apricot", "مشمش", "Apricot", Food::Apricot), food("cookie", "بسكويت", "Cookie", Food::Cookie), food("milk", "حليب", "Milk", Food::Milk), food("candy", "حلوى", "Candy", Food::Candy)])
                .pads([14.0, 0.0, 14.0, 8.0]),
        );
        let line = |name: &'static str, ar, en, event| {
            row(12.0, vec![sign(name, 19.0, accent.mix(0.55, WHITE)), text(t(ar, en), 14.0, 500, WHITE.fade(0.95)).cut().grow()]).pad(12.0, 0.0).high(36.0).round(11.0).near(WHITE.fade(0.11)).act(event)
        };
        all.push(
            col(0.0, vec![
                line("bath", "حمّمه", "Wash it", Event::Wash),
                line("scissors", "قصّ شعره", "Cut its fur", Event::Cut),
                line("ball", "العب معه", "Play with it", Event::Play),
                line("plane", "دعه يصنع شيئًا من ورق", "Let it fold some paper", Event::Papers),
                line("memo", "دعه يكتب لك شيئًا", "Let it write you something", Event::Note),
                line("pencil", "خذ منه ورقة واكتب عليها", "Take a sheet and write on it", Event::Write),
                line("chute", "دعه يهبط بمظلته", "Let it come down by parachute", Event::Dive),
                line("call", "نادِه إلى هنا", "Call it here", Event::Call { at: None }),
                if self.asleep { line("sunny", "أيقظه", "Wake it up", Event::Wake) } else { line("sleep", "دعه ينام", "Let it sleep", Event::Sleep) },
            ])
            .pads([8.0, 0.0, 8.0, 8.0]),
        );
        col(0.0, all).wide(WIDE)
    }

    /// The glass and its shadow stay as they are while the pointer moves.
    fn empty(&self) -> Option<Photo> {
        ground(WIDE, self.high, ROUND, crate::notch::accents(&self.card.accent).0, self.k)
    }

    fn draw(&mut self) {
        let laid = lay::lay(&self.page(), [0.0, 0.0, WIDE, self.high], self.arabic, &self.card.taste, self.pointer);
        self.warm = laid.warmth(self.pointer);
        let mut ground = Layer::new(&[]);
        if let Some(photo) = &self.ground {
            ground.lay(photo, -ROOM, -ROOM, true);
        }
        let k = self.k;
        if self.plate.is_none() {
            let long = |v: f32| ((v + 2.0 * ROOM) * k).ceil() as i32;
            self.plate = Plate::new(long(WIDE), long(self.high));
        }
        if let Some(plate) = &self.plate {
            paint(plate, &ground, &laid.layer, k);
        }
        self.laid = Some(laid);
    }

    /// It comes up a little. True while it still moves.
    fn show(&self, window: HWND) -> bool {
        let part = (self.since.elapsed().as_secs_f32() / COMES).min(1.0);
        let done = 1.0 - (1.0 - part).powi(3);
        if let Some(plate) = &self.plate {
            plate.show(window, (self.at.0, self.at.1 + ((1.0 - done) * 10.0 * self.k) as i32), done);
        }
        part < 1.0
    }

    /// The pointer is there now: is anything different?
    fn point(&mut self, p: Option<(f32, f32)>) -> bool {
        self.pointer = p;
        self.laid.as_ref().is_some_and(|l| l.warmth(p) != self.warm)
    }

    fn press(&mut self) {
        let hit = self.pointer.and_then(|p| self.laid.as_ref()?.at(p)?.act.clone());
        if hit.is_some() {
            (self.open, self.choice) = (false, hit);
        }
    }

    /// The next one with the keys, around the ends.
    fn go(&mut self, back: bool) -> bool {
        let Some(laid) = &self.laid else { return false };
        let all: Vec<Box4> = laid.spots.iter().filter(|s| s.act.is_some()).map(|s| s.at).collect();
        if all.is_empty() {
            return false;
        }
        let now = self.pointer.and_then(|p| all.iter().position(|a| lay::within(*a, p)));
        let n = match (now, back) {
            (None, false) => 0,
            (None, true) => all.len() - 1,
            (Some(n), false) => (n + 1) % all.len(),
            (Some(n), true) => (n + all.len() - 1) % all.len(),
        };
        self.point(Some(((all[n][0] + all[n][2]) / 2.0, (all[n][1] + all[n][3]) / 2.0)))
    }
}

/// What is under it and what is on it, onto the picture that is shown.
pub fn paint(plate: &Plate, ground: &Layer, over: &Layer, k: f32) {
    let o = ROOM * k;
    let to = windows_numerics::Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: o, M32: o };
    let _ = plate.draw(|d| {
        unsafe {
            d.SetTransform(&to);
            d.SetTextAntialiasMode(windows::Win32::Graphics::Direct2D::D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }
        ground.run(d, &to)?;
        over.run(d, &to)
    });
}

/// A piece of dark glass with its shadow around it, as pixels.
pub fn ground(w: f32, h: f32, round: f32, accent: Color, k: f32) -> Option<Photo> {
    let mut under = Layer::new(&[shade(9.0, 26.0, 0.42), shade(1.0, 3.0, 0.3)]);
    under.area([0.0, 0.0, w, h], round, Color(0x16151B, 1.0));
    let mut over = Layer::new(&[]);
    over.area([0.0, 0.0, w, h], round, Ink::Down(vec![(0.0, accent.fade(0.2)), (0.34, accent.fade(0.03)), (1.0, accent.fade(0.0))]));
    over.frame([0.0, 0.0, w, h], round, 1.0, WHITE.fade(0.13));
    let glass: Vec<Glass> = Vec::new();
    let mut plate = Picture { w, h, pad: ROOM, glass, layers: vec![under, over], alpha: 1.0 }.draw(k, &|_, _, _| [0.0; 3], &|_, _| 1.0)?;
    Photo::new(plate.width as u32, plate.height as u32, plate.pixels().as_flattened().to_vec())
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let again = |new: Option<bool>| {
        if new == Some(true) {
            with(|m| {
                m.draw();
                m.show(window);
            });
        }
    };
    let place = |m: &Menu| (((l & 0xFFFF) as i16 as f32 / m.k - ROOM), ((l >> 16) as i16 as f32 / m.k - ROOM));
    match message {
        WM_MOUSEMOVE => {
            let mut track = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 };
            TrackMouseEvent(&mut track);
            again(with(|m| m.point(Some(place(m)))));
        }
        WM_MOUSELEAVE => again(with(|m| m.point(None))),
        WM_LBUTTONUP | WM_RBUTTONUP => drop(with(|m| {
            m.point(Some(place(m)));
            m.press();
        })),
        WM_KEYDOWN => again(with(|m| {
            let arabic = m.arabic;
            match w as u16 {
                VK_DOWN | VK_TAB => m.go(false),
                VK_UP => m.go(true),
                VK_LEFT => m.go(!arabic),
                VK_RIGHT => m.go(arabic),
                VK_RETURN | VK_SPACE => {
                    m.press();
                    false
                }
                VK_ESCAPE => {
                    m.open = false;
                    false
                }
                _ => false,
            }
        })),
        WM_ACTIVATE if w & 0xFFFF == WA_INACTIVE as usize => drop(with(|m| m.open = false)),
        // A click elsewhere, if it couldn't come to the front.
        WM_TIMER => {
            let down = GetAsyncKeyState(VK_LBUTTON as i32) < 0 || GetAsyncKeyState(VK_RBUTTON as i32) < 0;
            if down && GetWindowThreadProcessId(WindowFromPoint(crate::battery::pointer()), std::ptr::null_mut()) != GetCurrentThreadId() {
                with(|m| m.open = false);
            }
        }
        _ => return DefWindowProcW(window, message, w, l),
    }
    0
}

/// Where the card goes, without its shadow: beside the pointer, on the side
/// where the reading starts if there is room, and on the screen as a whole.
fn place(p: (i32, i32), (w, h): (i32, i32), area: &RECT, k: f32, arabic: bool) -> (i32, i32) {
    let (gap, edge) = ((BESIDE * k) as i32, (8.0 * k) as i32);
    let (left, right) = (p.0 - gap - w, p.0 + gap);
    let (fits_left, fits_right) = (left >= area.left + edge, right + w <= area.right - edge);
    let x = if (arabic && fits_left) || !fits_right { left } else { right };
    let keep = |v: i32, from: i32, to: i32| v.min(to).max(from);
    (keep(x, area.left + edge, area.right - w - edge), keep(p.1 - h * 2 / 3, area.top + edge, area.bottom - h - edge))
}

/// His picture for the head, as large as it is shown.
fn face(k: f32) -> Option<Photo> {
    let look = super::look()?;
    let p = mishmish::portrait(&look, (64.0 * k) as u32, (72.0 * k) as u32).ok()?;
    Photo::new(p.width, p.height, p.pixels)
}

/// Shows it and waits for what is chosen. It has this thread for itself.
pub fn ask(at: (i32, i32), arabic: bool, asleep: bool) -> Option<Event> {
    let card = super::CARD.lock().unwrap().clone().unwrap_or_default();
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let monitor = MonitorFromPoint(POINT { x: at.0, y: at.1 }, MONITOR_DEFAULTTONEAREST);
        let screen = crate::battery::screen_of(monitor)?;
        let k = crate::over::scale(&screen) as f32;
        let menu = Menu::new(card, arabic, asleep, super::alive().map(|its| its.state()), face(k), k);
        let (cx, cy) = place(at, ((WIDE * k) as i32, (menu.high * k) as i32), &screen.work, k, arabic);
        let o = (ROOM * k) as i32;
        MENU.set(Some(Menu { at: (cx - o, cy - o), ..menu }));
        with(Menu::draw);

        let (name, module) = (wide("FlixDeskFriendMenu"), GetModuleHandleW(std::ptr::null()));
        let class = WNDCLASSW { lpfnWndProc: Some(procedure), hInstance: module, hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW), lpszClassName: name.as_ptr(), ..std::mem::zeroed() };
        RegisterClassW(&class);
        let before = GetForegroundWindow();
        let window = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST, name.as_ptr(), wide("Flix Desk menu").as_ptr(), WS_POPUP, cx - o, cy - o, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), module, std::ptr::null());
        with(|m| {
            m.since = Instant::now();
            m.show(window);
        });
        ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
        SetTimer(window, 1, 50, None);
        let mut message: MSG = std::mem::zeroed();
        let mut moves = true;
        while with(|m| m.open) == Some(true) {
            if moves {
                while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
                DwmFlush();
                moves = with(|m| m.show(window)) == Some(true);
            } else if GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            } else {
                break;
            }
        }
        let menu = MENU.take();
        let accent = menu.as_ref().map(|m| crate::notch::accents(&m.card.accent).0);
        let taste = menu.as_ref().map(|m| m.card.taste.clone()).unwrap_or_default();
        let choice = menu.and_then(|m| m.choice);
        // Whoever was typing goes on typing, unless they went elsewhere.
        if GetForegroundWindow() == window && !before.is_null() {
            SetForegroundWindow(before);
        }
        DestroyWindow(window);
        match choice {
            // He comes to where the next click is, not to where the card was.
            Some(Event::Call { .. }) => super::aim::ask(arabic, accent.unwrap_or(WHITE), &taste, k).map(|at| Event::Call { at: Some(at) }),
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu(arabic: bool, asleep: bool) -> Menu {
        let status = Status { age: 3, needs: mishmish::mind::state::Needs { food: 0.8, energy: 0.4, clean: 1.0, joy: 0.2 }, ..Status::default() };
        let photo = mishmish::portrait(&mishmish::Look::default(), 128, 144).ok().and_then(|p| Photo::new(p.width, p.height, p.pixels));
        Menu::new(Card { name: if arabic { "مشمش" } else { "Mishmish" }.into(), accent: "red".into(), ..Card::default() }, arabic, asleep, Some(status), photo, 2.0)
    }

    #[test]
    fn everything_he_is_asked_is_on_it() {
        for (arabic, asleep) in [(true, false), (false, true)] {
            let mut m = menu(arabic, asleep);
            m.draw();
            let laid = m.laid.as_ref().unwrap();
            let acts: Vec<Event> = laid.spots.iter().filter_map(|s| s.act.clone()).collect();
            assert_eq!(acts.len(), 13);
            assert_eq!((acts.contains(&Event::Sleep), acts.contains(&Event::Wake)), (!asleep, asleep));
            assert!(laid.spots.iter().all(|s| s.at[0] >= 0.0 && s.at[2] <= WIDE && s.at[3] <= m.high));
            // With the keys: all of them, and around again.
            for want in acts.iter().chain(&acts[..1]) {
                m.go(false);
                m.open = true;
                m.press();
                assert!(!m.open && m.choice.as_ref() == Some(want));
                m.draw();
            }
            if let Ok(to) = std::env::var("GB_OUT") {
                let plate = m.plate.as_ref().unwrap();
                let name = if arabic { "ar" } else { "en" };
                std::fs::write(format!("{to}/fm-{name}.bin"), plate.bytes()).unwrap();
                println!("fm-{name}.bin {} {}", plate.width, plate.height);
            }
        }
    }

    /// The real window, for a moment: `GB_AT=x,y cargo test real_menu -- --ignored`.
    #[test]
    #[ignore]
    fn a_real_menu() {
        let at: Vec<i32> = std::env::var("GB_AT").unwrap().split(',').map(|v| v.parse().unwrap()).collect();
        *super::super::CARD.lock().unwrap() = Some(Card { name: "مشمش".into(), accent: "red".into(), ..Card::default() });
        *super::super::LOOK.lock().unwrap() = Some(mishmish::Look::default());
        for (n, want) in [(0, None), (6, Some(Event::Play))] {
            let begun = Instant::now();
            let asks = std::thread::spawn({ let at = (at[0], at[1]); move || ask(at, true, false) });
            let window = loop {
                let w = unsafe { FindWindowW(wide("FlixDeskFriendMenu").as_ptr(), std::ptr::null()) };
                if !w.is_null() {
                    break w as isize;
                }
                assert!(begun.elapsed().as_secs() < 5);
                std::thread::sleep(std::time::Duration::from_millis(5));
            };
            println!("there after {} ms", begun.elapsed().as_millis());
            std::thread::sleep(std::time::Duration::from_millis(500));
            let mut r: RECT = unsafe { std::mem::zeroed() };
            unsafe { GetWindowRect(window as HWND, &mut r) };
            println!("{} {} {} {}", r.left, r.top, r.right, r.bottom);
            assert!(r.right - r.left > 300 && r.bottom - r.top > 400);
            let key = |k: u16| unsafe { PostMessageW(window as HWND, WM_KEYDOWN, k as usize, 0) };
            (0..n).for_each(|_| drop(key(VK_DOWN)));
            key(if want.is_some() { VK_RETURN } else { VK_ESCAPE });
            assert_eq!(asks.join().unwrap(), want);
            assert!(unsafe { FindWindowW(wide("FlixDeskFriendMenu").as_ptr(), std::ptr::null()) }.is_null());
        }
    }

    #[test]
    fn it_stays_on_the_screen_and_beside_him() {
        let area = RECT { left: 0, top: 0, right: 2000, bottom: 1000 };
        let at = |x, y, arabic| place((x, y), (272, 400), &area, 1.0, arabic);
        assert_eq!(at(1000, 500, true).0, 1000 - 62 - 272);
        assert_eq!(at(1000, 500, false).0, 1062);
        assert_eq!((at(50, 990, true), at(1990, 990, false)), ((112, 592), (1990 - 62 - 272, 592)));
    }
}
