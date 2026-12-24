//! Keeps the real Start menu open while its look is chosen. Windows closes it
//! as soon as another window is used, so the program's own window gives up
//! being used in that sense for as long: it can be clicked, but takes neither
//! the front nor the keyboard. A menu that a click there has closed all the
//! same is opened again; closed in any other way, it stays closed and this ends.
use crate::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use tauri::{Emitter, WebviewWindow};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{AppVisibility, IAppVisibility};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE, VK_LWIN, VK_RWIN};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Counts up with every start and end: whoever holds an older number stops.
static TURN: AtomicU32 = AtomicU32::new(0);

/// The menu is on the screen.
fn seen(shell: Option<&IAppVisibility>) -> bool {
    if shell.is_some_and(|s| unsafe { s.IsLauncherVisible() }.is_ok_and(|yes| yes.as_bool())) {
        return true;
    }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    process::image_path(pid).is_some_and(|p| p.to_lowercase().ends_with("startmenuexperiencehost.exe"))
}

/// Asks the taskbar for the menu, as its own button does.
fn open(shell: Option<&IAppVisibility>) -> bool {
    unsafe {
        let bar = FindWindowW(process::wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        if bar.is_null() {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(bar, &mut pid);
        AllowSetForegroundWindow(pid);
        PostMessageW(bar, WM_SYSCOMMAND, SC_TASKLIST as usize, 0);
    }
    let since = Instant::now();
    while since.elapsed() < Duration::from_millis(1500) {
        if seen(shell) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    false
}

fn place(window: HWND) -> RECT {
    let mut r = unsafe { std::mem::zeroed() };
    unsafe { GetWindowRect(window, &mut r) };
    r
}

/// The window takes the front when it is clicked, or it doesn't.
fn quiet(window: HWND, on: bool) {
    unsafe {
        let (style, never) = (GetWindowLongPtrW(window, GWL_EXSTYLE), WS_EX_NOACTIVATE as isize);
        SetWindowLongPtrW(window, GWL_EXSTYLE, if on { style | never } else { style & !never });
        SetWindowPos(window, if on { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

/// The mouse is on this window.
fn under_mouse(window: HWND) -> bool {
    let (mut p, r): (POINT, RECT) = (unsafe { std::mem::zeroed() }, place(window));
    unsafe { GetCursorPos(&mut p) != 0 && GetAncestor(WindowFromPoint(p), GA_ROOT) == window && p.x >= r.left && p.x < r.right }
}

/// One of the keys that close the menu was pressed since the last question.
fn closed_by_key() -> bool {
    [VK_ESCAPE, VK_LWIN, VK_RWIN].into_iter().fold(false, |any, key| unsafe { GetAsyncKeyState(key as i32) } != 0 || any)
}

pub fn stop() {
    TURN.fetch_add(1, Ordering::SeqCst);
}

/// Until `stop`, or until the menu is closed. The page hears `held` with
/// "open", "closed", or "failed" when Windows did not open it.
pub fn start(window: WebviewWindow) {
    let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    let Ok(hwnd) = window.hwnd().map(|h| h.0 as usize) else { return };
    std::thread::spawn(move || {
        let own = hwnd as HWND;
        let shell: Option<IAppVisibility> = unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            CoCreateInstance(&AppVisibility, None, CLSCTX_ALL).ok()
        };
        let shell = shell.as_ref();
        let tell = |what: &str| { let _ = window.emit_to("main", "held", what); };
        // While it is still the window in use: only that one may hand the front on.
        let mut good = seen(shell) || open(shell);
        if good {
            quiet(own, true);
            closed_by_key();
            tell("open");
        }
        let mut again: Vec<Instant> = Vec::new();
        while good && TURN.load(Ordering::SeqCst) == turn && unsafe { IsWindowVisible(own) != 0 && IsIconic(own) == 0 } {
            std::thread::sleep(Duration::from_millis(120));
            let key = closed_by_key();
            if seen(shell) {
                continue;
            }
            if key || TURN.load(Ordering::SeqCst) != turn || !under_mouse(own) {
                break;
            }
            // Closing again and again is no use to anyone.
            again.retain(|t| t.elapsed() < Duration::from_secs(4));
            again.push(Instant::now());
            good = again.len() < 4 && open(shell);
        }
        // Another start may have taken over.
        let last = TURN.load(Ordering::SeqCst);
        if (last == turn || last == turn + 1) && unsafe { IsWindow(own) } != 0 {
            quiet(own, false);
        }
        tell(if good { "closed" } else { "failed" });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a real desktop: can the shell be asked whether the menu is open?
    #[test]
    #[ignore]
    fn the_shell_answers() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let shell: IAppVisibility = CoCreateInstance(&AppVisibility, None, CLSCTX_ALL).unwrap();
            println!("open: {:?}", shell.IsLauncherVisible().unwrap().as_bool());
        }
    }
}
