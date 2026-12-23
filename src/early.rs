//! Starting as soon as the person has signed in. Windows starts the programs
//! of its `Run` list one after the other, and only a while after the desktop
//! is there; a task of the person's own starts at once. The list stays the one
//! that counts, so that the switch in the Task Manager works: a start by the
//! task ends right away when Flix Desk isn't on it, and if there is no task
//! the list starts it as before.
use crate::process::wide;
use windows::core::{Result, BSTR};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::System::TaskScheduler::{ITaskFolder, ITaskService, TaskScheduler, TASK_CREATE_OR_UPDATE, TASK_LOGON_INTERACTIVE_TOKEN};
use windows::Win32::System::Variant::VARIANT;
use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, ERROR_SUCCESS, HANDLE};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_BINARY};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

pub const FLAG: &str = "--early";
const TASK: &str = "Flix Desk";

/// Whether it is to start with Windows, and the person didn't switch that off
/// in Windows itself.
pub fn wanted() -> bool {
    let (mut state, mut size) = ([0u8; 32], 32u32);
    let read = unsafe {
        let key = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
        RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), wide(crate::setup::NAME).as_ptr(), RRF_RT_REG_BINARY, std::ptr::null_mut(), state.as_mut_ptr().cast(), &mut size)
    };
    crate::setup::autostart() && !(read == ERROR_SUCCESS && state[0] & 1 != 0)
}

/// Whose task it is: only their own may anyone make without an administrator.
pub fn person() -> Option<String> {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let (mut about, mut size) = ([0u64; 32], 0);
        let known = GetTokenInformation(token, TokenUser, about.as_mut_ptr().cast(), size_of_val(&about) as u32, &mut size) != 0;
        CloseHandle(token);
        let mut text = std::ptr::null_mut();
        if !known || ConvertSidToStringSidW((*about.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut text) == 0 {
            return None;
        }
        let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, (0..).take_while(|i| *text.add(*i) != 0).count()));
        LocalFree(text.cast());
        Some(sid)
    }
}

/// Priority 4 is that of a program the person starts; tasks have less.
fn describe(who: &str, program: &str) -> String {
    let program = program.replace('&', "&amp;").replace('<', "&lt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>Starts Flix Desk when you sign in. Switch it off in Flix Desk itself.</Description></RegistrationInfo>
  <Triggers><LogonTrigger><UserId>{who}</UserId></LogonTrigger></Triggers>
  <Principals><Principal id="Me"><UserId>{who}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority></Settings>
  <Actions Context="Me"><Exec><Command>{program}</Command><Arguments>{FLAG}</Arguments></Exec></Actions>
</Task>"#
    )
}

fn folder() -> Result<ITaskFolder> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let none = VARIANT::default();
        service.Connect(&none, &none, &none, &none)?;
        service.GetFolder(&BSTR::from("\\"))
    }
}

/// Has the task there, for the program where it is now, or not there.
fn put(name: &str, program: Option<&str>) -> Result<()> {
    let (folder, name) = (folder()?, BSTR::from(name));
    unsafe {
        let there = folder.GetTask(&name).and_then(|task| task.Xml()).map(|xml| xml.to_string()).ok();
        match program {
            Some(program) => {
                let Some(who) = person() else { return Ok(()) };
                let text = describe(&who, program);
                let part = |xml: &str| xml.split("<Command>").nth(1).and_then(|x| x.split("</Exec>").next()).map(|x| x.split_whitespace().collect::<String>());
                // One that the person switched off stays off.
                if there.is_none_or(|xml| part(&xml) != part(&text)) {
                    let none = VARIANT::default();
                    folder.RegisterTask(&name, &BSTR::from(text), TASK_CREATE_OR_UPDATE.0, &none, &none, TASK_LOGON_INTERACTIVE_TOKEN, &none)?;
                }
            }
            None if there.is_some() => folder.DeleteTask(&name, 0)?,
            None => {}
        }
    }
    Ok(())
}

/// Makes the task say what the list says. Nobody waits for it.
pub fn keep() {
    if crate::setup::trial() {
        return;
    }
    crate::process::task("early", || {
        let program = std::env::current_exe().ok().map(|p| p.display().to_string());
        let _ = put(TASK, program.as_deref().filter(|_| crate::setup::autostart()));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_task_names_the_program() {
        let text = describe("S-1-5-21-1", "C:\\A & B\\FlixDesk.exe");
        assert!(text.contains("<Command>C:\\A &amp; B\\FlixDesk.exe</Command><Arguments>--early</Arguments>"));
        assert_eq!(text.matches("<UserId>S-1-5-21-1</UserId>").count(), 2);
        assert!(person().is_some_and(|sid| sid.starts_with("S-1-")));
    }

    /// By hand: makes a task, changes it and takes it away again.
    #[test]
    #[ignore]
    fn a_task_comes_and_goes() {
        let (name, xml) = ("Flix Desk test", |name: &str| unsafe { folder().unwrap().GetTask(&BSTR::from(name)).and_then(|t| t.Xml()).map(|x| x.to_string()).ok() });
        put(name, Some("C:\\none & nothing\\a.exe")).unwrap();
        let first = xml(name).unwrap();
        assert!(first.contains("none &amp; nothing\\a.exe</Command>"), "{first}");
        put(name, Some("C:\\none & nothing\\a.exe")).unwrap();
        assert_eq!(xml(name).unwrap(), first);
        put(name, Some("C:\\other\\b.exe")).unwrap();
        assert!(xml(name).unwrap().contains("C:\\other\\b.exe</Command>"));
        put(name, None).unwrap();
        assert!(xml(name).is_none());
        put(name, None).unwrap();
    }
}
