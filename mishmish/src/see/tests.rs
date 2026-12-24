use super::*;
use std::time::{Duration, Instant};
use windows::core::w;
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

#[test]
fn the_floor_is_the_bar_if_it_is_there() {
    let all = rect(0.0, 0.0, 2560.0, 1440.0);
    let bar = |top: f32, bottom: f32| rect(0.0, top, 2560.0, bottom);
    assert_eq!(floor(&all, &[bar(1392.0, 1440.0)]), 1392.0);
    assert_eq!(floor(&all, &[bar(1438.0, 1486.0)]), 1440.0, "hidden by itself");
    assert_eq!(floor(&all, &[bar(0.0, 48.0)]), 1440.0, "at the top");
    assert_eq!(floor(&all, &[rect(0.0, 0.0, 60.0, 1440.0)]), 1440.0, "at the side");
    assert_eq!(floor(&all, &[rect(2560.0, 1392.0, 5000.0, 1440.0)]), 1440.0, "of another screen");
}

fn messages(for_ms: u64, wanted: u32) -> Vec<usize> {
    let (end, mut got) = (Instant::now() + Duration::from_millis(for_ms), Vec::new());
    while Instant::now() < end {
        let mut m = MSG::default();
        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
            if m.message == wanted {
                got.push(m.wParam.0);
            }
            unsafe { DispatchMessageW(&m) };
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    got
}

/// On a real desktop: `cargo test see -- --ignored --nocapture`.
#[test]
#[ignore]
fn it_sees_this_desktop() {
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let wake = unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None) }.unwrap();
    let message = WM_APP + 7;
    let mut sight = Sight::new(wake, message);
    let start = Instant::now();
    let world = sight.look();
    println!("one look: {:?}", start.elapsed());
    for s in &world.screens {
        println!("{s:?}");
    }
    println!("{} windows, {} ledges", world.panes.len(), world.ledges(|s| 140.0 * s.scale).len());
    assert!(world.screens.iter().filter(|s| s.main).count() == 1);
    // Another program's window, which this test opens and moves itself.
    let mut other = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["see::tests::a_window_for_the_other_test", "--ignored", "--exact"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut told = messages(700, message);
    let now = sight.look();
    let new = now.panes.iter().find(|p| !world.panes.iter().any(|o| o.id == p.id)).copied().expect("the new window");
    assert!(told.contains(&CHANGED));
    sight.watch(Some(new.id));
    let mut places = vec![new.at];
    for _ in 0..60 {
        if messages(20, message).contains(&MOVED) {
            places.extend(sight.rect(new.id));
        }
    }
    println!("{} moves were told", places.len() - 1);
    assert!(places.len() > 8 && places.last().unwrap().left > new.at.left + 20.0);
    // During a game nothing is heard, but for what was on its way already.
    sight.rest(true);
    messages(30, message);
    assert!(messages(400, message).is_empty());
    sight.rest(false);
    other.wait().unwrap();
    told = messages(400, message);
    assert!(told.contains(&CHANGED) && sight.rect(new.id).is_none(), "{told:?}");
}

/// Opened by the test above in a program of its own: moves a little, and closes.
#[test]
#[ignore]
fn a_window_for_the_other_test() {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let window = CreateWindowExW(WS_EX_APPWINDOW | WS_EX_NOACTIVATE, w!("STATIC"), w!("Mishmish test"), WS_POPUP, 60, 200, 260, 120, None, None, None, None).unwrap();
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        messages(900, 0);
        for n in 0..90 {
            let _ = SetWindowPos(window, None, 60 + n * 2, 200, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            messages(16, 0);
        }
        messages(600, 0);
        let _ = DestroyWindow(window);
    }
}
