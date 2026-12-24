//! Windows notifications. They stay in the notification center until someone
//! has seen them, which a notice from an icon by the clock doesn't.
use std::path::PathBuf;
use windows::core::{Result, HSTRING};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
use windows_sys::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};

/// Windows knows the program by this name. The uninstaller takes it away.
const ID: &str = "FlixDesk";

pub struct Toast<'a> {
    pub title: &'a str,
    pub text: &'a str,
    /// Stays on the screen until it is closed, with this word on its button.
    pub stay: Option<&'a str>,
    /// Someone else makes the sound.
    pub silent: bool,
}

fn escaped(text: &str) -> String {
    let text: String = text.chars().filter(|c| !c.is_control() || *c == '\n').collect();
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn xml(t: &Toast) -> String {
    let (scenario, actions) = match t.stay {
        Some(word) => (" scenario=\"reminder\"", format!("<actions><action activationType=\"system\" arguments=\"dismiss\" content=\"{}\"/></actions>", escaped(word))),
        None => ("", String::new()),
    };
    let audio = if t.silent { "<audio silent=\"true\"/>" } else { "<audio src=\"ms-winsoundevent:Notification.Reminder\"/>" };
    format!("<toast{scenario}><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual>{audio}{actions}</toast>", escaped(t.title), escaped(t.text))
}

/// Its name and its picture, for Windows.
fn known(icon: PathBuf) {
    if !icon.is_file() {
        let _ = std::fs::write(&icon, include_bytes!("../icons/preview.png"));
    }
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
    let key = wide(&format!(r"Software\Classes\AppUserModelId\{ID}"));
    for (name, value) in [("DisplayName", "Flix Desk".to_owned()), ("IconUri", icon.to_string_lossy().into_owned())] {
        let value = wide(&value);
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), wide(name).as_ptr(), REG_SZ, value.as_ptr().cast(), value.len() as u32 * 2) };
    }
}

pub fn show(t: &Toast) -> Result<()> {
    // The threads that call this have no COM of their own.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    known(crate::setup::dir().join("icon.png"));
    let page = XmlDocument::new()?;
    page.LoadXml(&HSTRING::from(xml(t)))?;
    let note = ToastNotification::CreateToastNotification(&page)?;
    if t.stay.is_some() {
        // The next prayer's takes the place of the last one's.
        note.SetTag(&HSTRING::from("prayer"))?;
    }
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(ID))?.Show(&note)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_text_is_a_good_notice() {
        let page = XmlDocument::new().unwrap();
        for stay in [None, Some("OK & <done>")] {
            let t = Toast { title: "حان وقت صلاة \"العصر\" & <b>", text: "a\u{1}b\nc", stay, silent: stay.is_some() };
            page.LoadXml(&HSTRING::from(xml(&t))).unwrap();
            assert_eq!(xml(&t).contains("reminder"), stay.is_some());
        }
    }

    /// On the screen, to be looked at.
    #[test]
    #[ignore]
    fn it_shows() {
        show(&Toast { title: "تجربة إشعار Flix Desk", text: "يبقى هذا الإشعار حتى تغلقه", stay: Some("إغلاق"), silent: true }).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(2));
        let kept = ToastNotificationManager::History().unwrap().GetHistoryWithId(&HSTRING::from(ID)).unwrap();
        let setting = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(ID)).unwrap().Setting().unwrap();
        println!("kept {} setting {}", kept.Size().unwrap(), setting.0);
        assert!(kept.Size().unwrap() > 0);
    }
}
