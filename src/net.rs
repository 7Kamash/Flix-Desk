//! Gets a file from the internet with Windows' own WinHTTP, piece by piece.
use crate::process::wide;
use std::ffi::c_void;
use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::Networking::WinHttp::*;

/// Closed when it goes out of sight, the later ones first.
struct Handle(*mut c_void);

impl Handle {
    fn new(handle: *mut c_void) -> Result<Self, String> {
        if handle.is_null() { Err(error()) } else { Ok(Self(handle)) }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn error() -> String {
    format!("internet {}", unsafe { GetLastError() })
}

fn yes(ok: i32) -> Result<(), String> {
    if ok != 0 { Ok(()) } else { Err(error()) }
}

/// Hands every piece to `piece`, which can end it with an error.
pub fn get(url: &str, mut piece: impl FnMut(&[u8]) -> Result<(), String>) -> Result<(), String> {
    ask(url, "", |bytes, _| piece(bytes))
}

/// The same with a line for the server, such as the range of bytes to send.
/// Every piece comes with the length of the whole file, where the server says it.
pub fn ask(url: &str, line: &str, mut piece: impl FnMut(&[u8], u64) -> Result<(), String>) -> Result<(), String> {
    let (secure, rest) = match url.split_once("://") {
        Some(("https", rest)) => (true, rest),
        Some(("http", rest)) => (false, rest),
        _ => return Err("not an address".into()),
    };
    let (host, path) = rest.split_once('/').ok_or("not an address")?;
    let (host, port) = match host.split_once(':') {
        Some((host, port)) => (host, port.parse().map_err(|_| "not an address")?),
        None => (host, if secure { 443 } else { 80 }),
    };
    let agent = wide(concat!("FlixDesk/", env!("CARGO_PKG_VERSION")));
    unsafe {
        let session = Handle::new(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, std::ptr::null(), std::ptr::null(), 0))?;
        WinHttpSetTimeouts(session.0, 15_000, 15_000, 30_000, 30_000);
        let server = Handle::new(WinHttpConnect(session.0, wide(host).as_ptr(), port, 0))?;
        // From https it only ever goes on to https: that is WinHTTP's rule.
        let flags = if secure { WINHTTP_FLAG_SECURE } else { 0 };
        let request = Handle::new(WinHttpOpenRequest(server.0, wide("GET").as_ptr(), wide(&format!("/{path}")).as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), flags))?;
        let line = wide(line);
        yes(WinHttpSendRequest(request.0, line.as_ptr(), line.len() as u32 - 1, std::ptr::null(), 0, 0, 0))?;
        yes(WinHttpReceiveResponse(request.0, std::ptr::null_mut()))?;
        let (mut status, mut size) = (0u32, 4u32);
        yes(WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, std::ptr::null(), (&raw mut status).cast(), &mut size, std::ptr::null_mut()))?;
        // Whoever asks for a range can do nothing with the whole.
        if status != if line.len() > 1 { 206 } else { 200 } {
            return Err(format!("answer {status}"));
        }
        // "bytes 5-9/3000"
        let (mut text, mut size) = ([0u16; 80], 160u32);
        let range = WinHttpQueryHeaders(request.0, WINHTTP_QUERY_CONTENT_RANGE, std::ptr::null(), text.as_mut_ptr().cast(), &mut size, std::ptr::null_mut()) != 0;
        let whole = if range { String::from_utf16_lossy(&text[..size as usize / 2]).rsplit('/').next().and_then(|n| n.parse().ok()).unwrap_or(0) } else { 0 };
        let mut buffer = vec![0u8; 1 << 16];
        loop {
            let mut n = 0;
            yes(WinHttpReadData(request.0, buffer.as_mut_ptr().cast(), buffer.len() as u32, &mut n))?;
            if n == 0 {
                return Ok(());
            }
            piece(&buffer[..n as usize], whole)?;
        }
    }
}
