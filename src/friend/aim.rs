//! "Call it here": the next click says where. A window over all screens that
//! nobody sees takes that one click, so that it opens and moves nothing, and a
//! few words go along with the pointer until then.
use super::menu::{ground, paint, ROOM};
use crate::ink::{Color, Layer, Taste, WHITE};
use crate::lay::{self, row, sign, text, Node};
use crate::plate::Plate;
use crate::process::wide;
use std::cell::Cell;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Milliseconds until it is taken for forgotten.
const LONG: u32 = 20_000;
const HIGH: f32 = 38.0;

thread_local! {
    /// Where the button went down, and what came of it: None while it waits.
    static DOWN: Cell<Option<[i32; 2]>> = const { Cell::new(None) };
    static DONE: Cell<Option<Option<[i32; 2]>>> = const { Cell::new(None) };
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_LBUTTONDOWN => {
            let mut p = POINT { x: (l & 0xFFFF) as i16 as i32, y: (l >> 16) as i16 as i32 };
            windows_sys::Win32::Graphics::Gdi::ClientToScreen(window, &mut p);
            DOWN.set(Some([p.x, p.y]));
            SetCapture(window);
        }
        // Only now, or whatever is below would get the end of the click.
        WM_LBUTTONUP if DOWN.get().is_some() => DONE.set(Some(DOWN.get())),
        WM_RBUTTONUP | WM_HOTKEY | WM_TIMER => DONE.set(Some(None)),
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        _ => return DefWindowProcW(window, message, w, l),
    }
    0
}

fn words(arabic: bool, accent: Color) -> Node<()> {
    let (say, end) = if arabic { ("انقر حيث تريده", "Esc للإلغاء") } else { ("Click where you want it", "Esc to cancel") };
    row(9.0, vec![sign("call", 17.0, accent.mix(0.55, WHITE)), text(say, 13.5, 600, WHITE), text(end, 11.5, 400, WHITE.fade(0.6))]).pad(14.0, 0.0).high(HIGH)
}

fn draw(arabic: bool, accent: Color, taste: &Taste, k: f32) -> Option<(Plate, f32)> {
    let node = words(arabic, accent);
    let wide = lay::size(&node, taste).0.ceil();
    let laid = lay::lay(&node, [0.0, 0.0, wide, HIGH], arabic, taste, None);
    let mut under = Layer::new(&[]);
    under.lay(&ground(wide, HIGH, HIGH / 2.0, accent, k)?, -ROOM, -ROOM, true);
    let long = |v: f32| ((v + 2.0 * ROOM) * k).ceil() as i32;
    let plate = Plate::new(long(wide), long(HIGH))?;
    paint(&plate, &under, &laid.layer, k);
    Some((plate, wide))
}

/// Below the pointer and on the side where there is room, without its shadow.
fn beside(p: (i32, i32), (w, h): (i32, i32), area: [i32; 4], k: f32) -> (i32, i32) {
    let gap = (22.0 * k) as i32;
    let x = (p.0 - w / 2).min(area[2] - w - 8).max(area[0] + 8);
    (x, if p.1 + gap + h + 8 <= area[3] { p.1 + gap } else { p.1 - gap - h })
}

/// Waits for the click. None if it was taken back with Esc or the right button,
/// or if nothing happens for a while.
pub fn ask(arabic: bool, accent: Color, taste: &Taste, k: f32) -> Option<[i32; 2]> {
    DOWN.set(None);
    DONE.set(None);
    unsafe {
        let (name, module) = (wide("FlixDeskFriendAim"), GetModuleHandleW(std::ptr::null()));
        let class = WNDCLASSW { lpfnWndProc: Some(procedure), hInstance: module, hCursor: LoadCursorW(std::ptr::null_mut(), IDC_CROSS), lpszClassName: name.as_ptr(), ..std::mem::zeroed() };
        RegisterClassW(&class);
        let make = |more, x, y, w, h| CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | more, name.as_ptr(), std::ptr::null(), WS_POPUP, x, y, w, h, std::ptr::null_mut(), std::ptr::null_mut(), module, std::ptr::null());
        let all = |i| GetSystemMetrics(i);
        let window = make(0, all(SM_XVIRTUALSCREEN), all(SM_YVIRTUALSCREEN), all(SM_CXVIRTUALSCREEN), all(SM_CYVIRTUALSCREEN));
        if window.is_null() {
            return None;
        }
        // As good as nothing, but enough for the mouse to find it.
        SetLayeredWindowAttributes(window, 0, 1, LWA_ALPHA);
        ShowWindow(window, SW_SHOWNOACTIVATE);
        RegisterHotKey(window, 1, MOD_NOREPEAT, VK_ESCAPE as u32);
        SetTimer(window, 1, LONG, None);
        let hint = make(WS_EX_TRANSPARENT, 0, 0, 1, 1);
        let plate = draw(arabic, accent, taste, k);
        let along = || {
            let (p, o) = (crate::battery::pointer(), (ROOM * k) as i32);
            let monitor = windows_sys::Win32::Graphics::Gdi::MonitorFromPoint(p, 2);
            if let (Some((plate, wide)), Some(screen)) = (&plate, crate::battery::screen_of(monitor)) {
                let a = &screen.rect;
                let at = beside((p.x, p.y), ((wide * k) as i32, (HIGH * k) as i32), [a.left, a.top, a.right, a.bottom], k);
                plate.show(hint, (at.0 - o, at.1 - o), 1.0);
            }
        };
        along();
        ShowWindow(hint, SW_SHOWNOACTIVATE);
        let mut message: MSG = std::mem::zeroed();
        while DONE.get().is_none() && GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            if message.message == WM_MOUSEMOVE {
                along();
            }
            DispatchMessageW(&message);
        }
        UnregisterHotKey(window, 1);
        DestroyWindow(hint);
        DestroyWindow(window);
    }
    DONE.take().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_stay_on_the_screen() {
        let area = [0, 0, 1920, 1080];
        for p in [(0, 0), (1919, 0), (0, 1079), (1919, 1079), (900, 500)] {
            let (x, y) = beside(p, (260, 38), area, 1.0);
            assert!(x >= 0 && x + 260 <= 1920 && y >= 0 && y + 38 <= 1080);
            assert!(p.1 < y || p.1 > y + 38);
        }
        for arabic in [true, false] {
            let (plate, wide) = draw(arabic, WHITE, &Taste::default(), 2.0).unwrap();
            assert!(wide > 120.0 && wide < 360.0);
            if let Ok(to) = std::env::var("GB_OUT") {
                std::fs::write(format!("{to}/aim-{}.bin", if arabic { "ar" } else { "en" }), plate.bytes()).unwrap();
                println!("aim {arabic} {} {}", plate.width, plate.height);
            }
        }
    }

    /// The real window, for a moment, and its own messages: a click and Esc.
    #[test]
    #[ignore]
    fn a_real_aim() {
        for click in [true, false] {
            let asks = std::thread::spawn(|| {
                let begun = std::time::Instant::now();
                let got = ask(true, WHITE, &Taste::default(), 1.0);
                println!("{got:?} after {} ms", begun.elapsed().as_millis());
                got
            });
            std::thread::sleep(std::time::Duration::from_millis(700));
            unsafe {
                let mut window = std::ptr::null_mut();
                let name = wide("FlixDeskFriendAim");
                let mut large: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
                loop {
                    window = FindWindowExW(std::ptr::null_mut(), window, name.as_ptr(), std::ptr::null());
                    assert!(!window.is_null());
                    GetWindowRect(window, &mut large);
                    if large.right - large.left == GetSystemMetrics(SM_CXVIRTUALSCREEN) {
                        break;
                    }
                }
                println!("{} {} {} {}", large.left, large.top, large.right, large.bottom);
                if click {
                    let at = (300 | (200 << 16)) as LPARAM;
                    PostMessageW(window, WM_LBUTTONDOWN, 1, at);
                    PostMessageW(window, WM_LBUTTONUP, 0, at);
                    assert_eq!(asks.join().unwrap(), Some([large.left + 300, large.top + 200]));
                } else {
                    PostMessageW(window, WM_HOTKEY, 1, 0);
                    assert_eq!(asks.join().unwrap(), None);
                }
                assert!(FindWindowW(name.as_ptr(), std::ptr::null()).is_null());
            }
        }
    }
}
