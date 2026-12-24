//! Where the events come from when it lives alone. Flix Desk knows all of
//! this already and sends the events itself, so it leaves this part out.
//!
//! One thread that looks every two seconds, and listens to how loud it is
//! only while something plays. Of a notification it learns that one came, and
//! nothing else.
mod beat;

use crate::event::Event;
use beat::Beats;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime};
use windows::core::Result;
use windows::Media::Control::{GlobalSystemMediaTransportControlsSessionManager as Sessions, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Playback};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITORINFOEXW, MONITOR_DEFAULTTONEAREST};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN};
use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId};
use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus as Access};
use windows::UI::Notifications::NotificationKinds;

const LOOK: Duration = Duration::from_secs(2);
/// Asking for notifications costs Windows as much as all the rest a hundred
/// times over, so it is asked when its file of them has changed, or this late.
const NOTES: Duration = Duration::from_secs(30);
const LISTEN: Duration = Duration::from_millis(12);

/// Listens until it is dropped.
pub struct Listening(Option<(Sender<()>, std::thread::JoinHandle<()>)>);

impl Drop for Listening {
    fn drop(&mut self) {
        if let Some((stop, thread)) = self.0.take() {
            drop(stop);
            let _ = thread.join();
        }
    }
}

/// `send` is called from a thread of its own.
pub fn listen(send: impl Fn(Event) + Send + Sync + 'static) -> Listening {
    let (stop, stopped) = channel::<()>();
    let run = move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let (mut all, begun) = (All::default(), Instant::now());
        let mut looked: Option<Instant> = None;
        loop {
            if looked.is_none_or(|at| at.elapsed() >= LOOK) {
                looked = Some(Instant::now());
                all.look(&send);
            }
            let hears = all.meter.is_some();
            if let Some(level) = all.meter.as_ref().map(|m| unsafe { m.GetPeakValue() }) {
                match level {
                    Ok(level) => {
                        if let Some(strength) = all.beats.hear(level, begun.elapsed().as_secs_f64(), LISTEN.as_secs_f32()) {
                            send(Event::Beat { strength });
                        }
                    }
                    // Another device plays now.
                    Err(_) => all.meter = None,
                }
            }
            match stopped.recv_timeout(if hears { LISTEN } else { LOOK }) {
                Err(RecvTimeoutError::Timeout) => {}
                _ => return,
            }
        }
    };
    Listening(std::thread::Builder::new().name("mishmish-sources".into()).spawn(run).ok().map(|thread| (stop, thread)))
}

#[derive(Default)]
struct All {
    sessions: Option<Sessions>,
    playing: bool,
    meter: Option<IAudioMeterInformation>,
    beats: Beats,
    full: Option<(String, bool)>,
    /// The newest notification it knows of.
    notes: Option<u32>,
    /// When their file was written, and when they were asked for.
    asked: Option<(Option<SystemTime>, Instant)>,
    power: Option<(u32, bool)>,
}

impl All {
    fn look(&mut self, send: &impl Fn(Event)) {
        let full = full_screen();
        if full != self.full {
            self.full = full.clone();
            let (screen, game) = full.map_or((None, false), |(name, game)| (Some(name), game));
            send(Event::FullScreen { screen, game });
        }
        let game = matches!(self.full, Some((_, true)));
        if self.sessions.is_none() {
            self.sessions = Sessions::RequestAsync().and_then(|r| r.join()).ok();
        }
        let playing = self.sessions.as_ref().is_some_and(plays);
        if playing != self.playing {
            self.playing = playing;
            send(Event::Music { playing, tempo: None });
        }
        // Nobody dances during a game.
        if !playing || game {
            self.meter = None;
        } else if self.meter.is_none() {
            self.beats = Beats::default();
            self.meter = meter().ok();
        }
        if !game && self.notes_due() {
            if let Ok(Some(newest)) = newest_note() {
                if self.notes.is_some_and(|known| newest > known) {
                    send(Event::Notification);
                }
                self.notes = Some(newest.max(self.notes.unwrap_or(0)));
            }
        }
        let power = power();
        if power != self.power {
            self.power = power;
            if let Some((percent, charging)) = power {
                send(Event::Battery { percent, charging });
            }
        }
    }
}

impl All {
    fn notes_due(&mut self) -> bool {
        let written = notes_written();
        let due = self.asked.is_none_or(|(then, at)| then != written || at.elapsed() >= NOTES);
        if due {
            self.asked = Some((written, Instant::now()));
        }
        due
    }
}

/// When Windows last wrote down a notification. The file is not opened to be
/// read, only looked at from outside.
fn notes_written() -> Option<SystemTime> {
    let home = std::env::var_os("LOCALAPPDATA")?;
    std::fs::metadata(std::path::Path::new(&home).join(r"Microsoft\Windows\Notifications\wpndatabase.db-wal")).ok()?.modified().ok()
}

fn plays(sessions: &Sessions) -> bool {
    let any = || -> Result<bool> {
        for session in sessions.GetSessions()? {
            if session.GetPlaybackInfo()?.PlaybackStatus()? == Playback::Playing {
                return Ok(true);
            }
        }
        Ok(false)
    };
    any().unwrap_or(false)
}

/// How loud the speakers are. It hears no sound, only one number.
fn meter() -> Result<IAudioMeterInformation> {
    unsafe {
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        all.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)
    }
}

/// The number of the newest one, if the person allowed programs to know. It
/// never asks for that by itself.
fn newest_note() -> Result<Option<u32>> {
    let source = UserNotificationListener::Current()?;
    if source.GetAccessStatus()? != Access::Allowed {
        return Ok(None);
    }
    let mut newest = 0;
    for note in source.GetNotificationsAsync(NotificationKinds::Toast)?.join()? {
        newest = newest.max(note.Id()?);
    }
    Ok(Some(newest))
}

fn power() -> Option<(u32, bool)> {
    let mut now = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut now) }.ok()?;
    (now.BatteryFlag & 128 == 0 && now.BatteryLifePercent <= 100).then_some((now.BatteryLifePercent as u32, now.ACLineStatus == 1))
}

/// The screen that the window in front covers to its last pixel, and whether
/// that is a game.
fn full_screen() -> Option<(String, bool)> {
    unsafe {
        let window: HWND = GetForegroundWindow();
        let (mut process, mut at) = (0, RECT::default());
        GetWindowThreadProcessId(window, Some(&mut process));
        if window.is_invalid() || process == GetCurrentProcessId() || GetWindowRect(window, &mut at).is_err() {
            return None;
        }
        let mut name = [0u16; 128];
        let long = GetClassNameW(window, &mut name).max(0) as usize;
        let class = String::from_utf16_lossy(&name[..long]);
        if ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "Windows.UI.Core.CoreWindow", "XamlExplorerHostIslandWindow", "ForegroundStaging"].contains(&class.as_str()) {
            return None;
        }
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if !GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), (&raw mut info).cast::<MONITORINFO>()).as_bool() {
            return None;
        }
        let all = info.monitorInfo.rcMonitor;
        if at.left > all.left || at.top > all.top || at.right < all.right || at.bottom < all.bottom {
            return None;
        }
        // A maximized window reaches over the edges where there is no taskbar.
        if windows::Win32::UI::WindowsAndMessaging::IsZoomed(window).as_bool() && !exclusive() && has_title_bar(window) {
            return None;
        }
        let long = info.szDevice.iter().position(|c| *c == 0).unwrap_or(info.szDevice.len());
        Some((String::from_utf16_lossy(&info.szDevice[..long]), exclusive() || !shows_films(&class)))
    }
}

fn has_title_bar(window: HWND) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, GWL_STYLE, WS_CAPTION};
    unsafe { GetWindowLongPtrW(window, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0 }
}

fn exclusive() -> bool {
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|state| state == QUNS_RUNNING_D3D_FULL_SCREEN)
}

/// Browsers and players, by the class of their windows.
fn shows_films(class: &str) -> bool {
    ["Chrome_WidgetWin_", "MozillaWindowClass", "ApplicationFrameWindow", "MediaPlayerClassicW", "mpv", "PotPlayer", "WMPlayerApp", "Qt5", "Qt6", "Qt7", "WinUIDesktopWin32WindowClass"]
        .iter()
        .any(|start| class.starts_with(start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browsers_show_films_and_games_do_not() {
        assert!(shows_films("Chrome_WidgetWin_1") && shows_films("Qt683QWindowIcon"));
        assert!(!shows_films("UnrealWindow") && !shows_films("SDL_app"));
    }

    /// On a real desktop: `cargo test --features sources sources -- --ignored --nocapture`.
    /// It says what kind of events come within some seconds.
    #[test]
    #[ignore]
    fn it_hears_this_desktop() {
        let (tell, told) = channel();
        let start = Instant::now();
        let listening = listen(move |event| {
            println!("{:.1} s: {event:?}", start.elapsed().as_secs_f32());
            tell.send(event).unwrap_or(())
        });
        std::thread::sleep(Duration::from_secs(9));
        drop(listening);
        let all: Vec<Event> = told.try_iter().collect();
        let beats = all.iter().filter(|e| matches!(e, Event::Beat { .. })).count();
        println!("{beats} beats, and {:?}; over after {:?}", all.iter().filter(|e| !matches!(e, Event::Beat { .. })).collect::<Vec<_>>(), start.elapsed());
        assert!(start.elapsed() < Duration::from_secs(12));
    }
}
