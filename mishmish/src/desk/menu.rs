//! What it is asked with the right button. A menu holds up the thread that
//! opens it, so it has one of its own, and that ends with the menu.
use crate::event::Event;
use crate::settings::Language;
use crate::wish::Food;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::OnceLock;
use windows::core::{w, Result, HSTRING};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::WindowsAndMessaging::*;

static OPEN: AtomicBool = AtomicBool::new(false);

/// A program that has it within can ask in its own way: where the pointer is,
/// is it in Arabic, does it sleep. It waits for the answer on a thread of its own.
pub type Own = fn(at: (i32, i32), arabic: bool, asleep: bool) -> Option<Event>;
pub static OWN: OnceLock<Own> = OnceLock::new();

/// Returns at once. `tell` gets what was chosen, if anything was, from another
/// thread. While one is open there is no second.
pub fn open(at: (i32, i32), language: Language, asleep: bool, tell: impl Fn(Event) + Send + 'static) {
    if OPEN.swap(true, SeqCst) {
        return;
    }
    let run = move || {
        let chosen = match OWN.get() {
            Some(own) => Ok(own(at, is_arabic(language), asleep)),
            None => ask(at, is_arabic(language), asleep),
        };
        OPEN.store(false, SeqCst);
        if let Ok(Some(event)) = chosen {
            tell(event);
        }
    };
    if std::thread::Builder::new().name("mishmish-menu".into()).spawn(run).is_err() {
        OPEN.store(false, SeqCst);
    }
}

pub(crate) fn is_arabic(language: Language) -> bool {
    match language {
        Language::Ar => true,
        Language::En => false,
        // The lower ten bits are the language, and 1 is Arabic.
        Language::Auto => (unsafe { GetUserDefaultUILanguage() }) & 0x3FF == 1,
    }
}

type Entry = (&'static str, &'static str, Event);

fn foods() -> [Entry; 4] {
    [
        ("مشمش", "An apricot", Event::Feed { food: Food::Apricot }),
        ("بسكويت", "A cookie", Event::Feed { food: Food::Cookie }),
        ("حليب", "Milk", Event::Feed { food: Food::Milk }),
        ("حلوى", "Candy", Event::Feed { food: Food::Candy }),
    ]
}

fn others(asleep: bool) -> [Entry; 9] {
    [
        ("حمّمه", "Wash it", Event::Wash),
        ("قصّ شعره", "Cut its fur", Event::Cut),
        ("العب معه", "Play with it", Event::Play),
        ("دعه يصنع شيئًا من ورق", "Let it fold some paper", Event::Papers),
        ("دعه يكتب لك شيئًا", "Let it write you something", Event::Note),
        ("خذ منه ورقة واكتب عليها", "Take a sheet and write on it", Event::Write),
        ("دعه يقفز من الأعلى", "Let it jump from high up", Event::Dive),
        ("نادِه إلى هنا", "Call it here", Event::Call { at: None }),
        if asleep { ("أيقظه", "Wake it up", Event::Wake) } else { ("دعه ينام", "Let it sleep", Event::Sleep) },
    ]
}

/// Gone again, whatever happens.
struct Owner(HWND);

impl Drop for Owner {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

struct Menu(HMENU);

impl Drop for Menu {
    fn drop(&mut self) {
        // The one within it goes with it.
        let _ = unsafe { DestroyMenu(self.0) };
    }
}

fn ask((x, y): (i32, i32), arabic: bool, asleep: bool) -> Result<Option<Event>> {
    let (foods, others) = (foods(), others(asleep));
    let name = |e: &Entry| HSTRING::from(if arabic { e.0 } else { e.1 });
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // Nobody sees it. A menu needs a window that has the focus, or it stays
        // when one clicks elsewhere.
        let owner = Owner(CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, w!("STATIC"), w!("Mishmish.Menu"), WS_POPUP, x, y, 0, 0, None, None, None, None)?);
        let menu = Menu(CreatePopupMenu()?);
        let food = CreatePopupMenu()?;
        AppendMenuW(menu.0, MF_POPUP, food.0 as usize, &HSTRING::from(if arabic { "أطعمه" } else { "Feed it" }))?;
        for (n, entry) in foods.iter().enumerate() {
            AppendMenuW(food, MF_STRING, n + 1, &name(entry))?;
        }
        for (n, entry) in others.iter().enumerate() {
            AppendMenuW(menu.0, MF_STRING, foods.len() + n + 1, &name(entry))?;
        }
        let before = GetForegroundWindow();
        let _ = SetForegroundWindow(owner.0);
        let way = if arabic { TPM_LAYOUTRTL | TPM_RIGHTALIGN } else { TPM_LEFTALIGN };
        let chosen = TrackPopupMenuEx(menu.0, (TPM_RETURNCMD | TPM_RIGHTBUTTON | way).0, x, y, owner.0, None).0 as usize;
        let _ = PostMessageW(Some(owner.0), WM_NULL, WPARAM(0), LPARAM(0));
        // Whoever was typing goes on typing, unless they went elsewhere.
        if GetForegroundWindow() == owner.0 && !before.is_invalid() {
            let _ = SetForegroundWindow(before);
        }
        Ok(foods.iter().chain(&others).nth(chosen.wrapping_sub(1)).map(|entry| entry.2.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn it_can_be_put_to_sleep_or_woken_but_not_both() {
        let has = |asleep, event| others(asleep).iter().any(|e| e.2 == event);
        assert!(has(false, Event::Sleep) && !has(false, Event::Wake) && has(true, Event::Wake) && !has(true, Event::Sleep));
        assert!(is_arabic(Language::Ar) && !is_arabic(Language::En));
    }

    /// Opens it for a moment and chooses by the keyboard:
    /// `cargo test menu -- --ignored`. It takes the focus for half a second.
    #[test]
    #[ignore]
    fn what_is_chosen_is_told() {
        let (tell, told) = channel();
        let again = tell.clone();
        open((400, 400), Language::Ar, false, move |event| tell.send(event).unwrap());
        open((400, 400), Language::Ar, false, move |_| again.send(Event::Call { at: None }).unwrap());
        std::thread::sleep(Duration::from_millis(250));
        unsafe {
            let owner = FindWindowW(w!("STATIC"), w!("Mishmish.Menu")).unwrap();
            // Down twice is the second entry.
            for key in [0x28, 0x28, 0x0D] {
                PostMessageW(Some(owner), WM_KEYDOWN, WPARAM(key), LPARAM(0)).unwrap();
            }
        }
        assert_eq!(told.recv_timeout(Duration::from_secs(2)).ok(), Some(Event::Wash));
        assert!(told.recv_timeout(Duration::from_millis(100)).is_err() && !OPEN.load(SeqCst));
        assert!(unsafe { FindWindowW(w!("STATIC"), w!("Mishmish.Menu")) }.is_err());
    }
}
