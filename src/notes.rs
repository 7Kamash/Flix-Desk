//! The notifications that wait in Windows' notification center, for Notchi.
//! Windows asks the person first; nothing of them is kept or sent anywhere.
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;
use windows::Foundation::Size;
use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus as Access};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds};

/// The pictures of the programs, as addresses for the page.
static LOGOS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

pub fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let n = (part[0] as u32) << 16 | (*part.get(1).unwrap_or(&0) as u32) << 8 | *part.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= part.len() { LETTERS[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// `ask` lets Windows ask the person, if it hasn't yet.
pub fn list(ask: bool) -> Value {
    let read = || -> windows::core::Result<Value> {
        let source = UserNotificationListener::Current()?;
        let mut access = source.GetAccessStatus()?;
        if access != Access::Allowed && ask {
            access = source.RequestAccessAsync()?.join()?;
        }
        if access != Access::Allowed {
            return Ok(json!({ "access": if access == Access::Denied { "denied" } else { "ask" }, "all": [] }));
        }
        let toast = KnownNotificationBindings::ToastGeneric()?;
        let mut all = Vec::new();
        for note in source.GetNotificationsAsync(NotificationKinds::Toast)?.join()? {
            let one = || -> windows::core::Result<Value> {
                let texts = note.Notification()?.Visual()?.GetBinding(&toast)?.GetTextElements()?;
                let texts: Vec<String> = texts.into_iter().filter_map(|t| t.Text().ok()).map(|t| t.to_string()).collect();
                let app = note.AppInfo().ok();
                let name = app.as_ref().and_then(|a| a.DisplayInfo().ok()?.DisplayName().ok()).map(|n| n.to_string()).unwrap_or_default();
                let id = app.as_ref().and_then(|a| a.AppUserModelId().ok()).map(|n| n.to_string()).unwrap_or_default();
                let logo = app.and_then(|a| logo(&id, &a));
                Ok(json!({
                    "id": note.Id()?,
                    "app": name,
                    "logo": logo,
                    "title": texts.first(),
                    "text": texts.get(1..).unwrap_or_default().join("\n"),
                    "at": note.CreationTime()?.UniversalTime / 10_000 - 11_644_473_600_000,
                }))
            };
            all.extend(one());
        }
        all.sort_by_key(|n| std::cmp::Reverse(n["at"].as_i64()));
        Ok(json!({ "access": "allowed", "all": all }))
    };
    read().unwrap_or_else(|_| json!({ "access": "none", "all": [] }))
}

fn logo(id: &str, app: &windows::ApplicationModel::AppInfo) -> Option<String> {
    if let Some(known) = LOGOS.lock().unwrap().get_or_insert_default().get(id) {
        return Some(known.clone()).filter(|l| !l.is_empty());
    }
    let picture = app.DisplayInfo().and_then(|i| i.GetLogo(Size { Width: 48.0, Height: 48.0 })).and_then(|l| crate::pc::picture(&l.cast_reference()?)).unwrap_or_default();
    let address = if picture.is_empty() { String::new() } else { format!("data:image/png;base64,{}", base64(&picture)) };
    LOGOS.lock().unwrap().get_or_insert_default().insert(id.to_owned(), address.clone());
    Some(address).filter(|l| !l.is_empty())
}

trait Reference {
    fn cast_reference(&self) -> windows::core::Result<windows::Storage::Streams::IRandomAccessStreamReference>;
}

impl Reference for windows::Storage::Streams::RandomAccessStreamReference {
    fn cast_reference(&self) -> windows::core::Result<windows::Storage::Streams::IRandomAccessStreamReference> {
        windows::core::Interface::cast(self)
    }
}

/// Takes one away, or all of them.
pub fn remove(id: Option<u32>) {
    if let Ok(source) = UserNotificationListener::Current() {
        let _ = match id {
            Some(id) => source.RemoveNotification(id),
            None => source.ClearNotifications(),
        };
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_is_right() {
        for (from, to) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(super::base64(from.as_bytes()), to);
        }
    }
}
