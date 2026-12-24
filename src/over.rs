//! Windows over everything else that never take the keyboard from the program
//! in use: the control center and Notchi. Each is a see-through page, and
//! live glass can lie below parts of it.
use crate::battery::Screen;
use crate::dock::glass::{compositor, soft, Compositor};
use crate::process::wide;
use std::sync::Once;
use std::time::Duration;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::core::{Interface, Result};
use windows::Win32::Foundation::HWND as Handle;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionBrush, ContainerVisual, RectangleClip, SpriteVisual};
use windows_numerics::{Vector2, Vector3};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, MonitorFromPoint, SetWindowRgn, MONITOR_DEFAULTTONEAREST, RGN_OR};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_MOUSE};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// What the themes send for the parts of the old frame; not in the headers.
const DRAW_CAPTION: u32 = 0xAE;
const DRAW_FRAME: u32 = 0xAF;

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    match message {
        // Unless it is to be typed in, which takes this mark off.
        WM_MOUSEACTIVATE if GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_NOACTIVATE != 0 => MA_NOACTIVATE as LRESULT,
        WM_NCPAINT | DRAW_CAPTION | DRAW_FRAME => 0,
        WM_NCACTIVATE => DefSubclassProc(window, message, w, -1),
        _ => DefSubclassProc(window, message, w, l),
    }
}

/// For the engine that shows the pages, the same for all of them. The first
/// two are what Tauri gives it by itself. All pages are of one site, so that
/// one process does for all of them instead of one for each.
pub const BROWSER: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required --process-per-site";

/// The page is loaded and laid out, but nothing of it is there yet: neither
/// to be seen nor to be clicked.
pub fn create(app: &AppHandle, label: &str, page: &str, place: RECT) -> Option<(WebviewWindow, HWND)> {
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
        .title("Flix Desk")
        .additional_browser_args(BROWSER)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()
        .ok()?;
    let hwnd = window.hwnd().ok()?.0 as HWND;
    let number = hwnd as usize;
    // Only the thread that owns the window can do this.
    let (done, ready) = std::sync::mpsc::channel();
    let _ = window.run_on_main_thread(move || unsafe {
        SetWindowSubclass(number as HWND, Some(procedure), 1, 0);
        let _ = done.send(());
    });
    let _ = ready.recv_timeout(Duration::from_secs(5));
    unsafe {
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & !(WS_EX_APPWINDOW as isize) | (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize);
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & !(WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX);
        SetWindowLongPtrW(hwnd, GWL_STYLE, (style | WS_POPUP) as i32 as isize);
        SetWindowRgn(hwnd, CreateRectRgn(0, 0, 0, 0), 0);
        SetWindowPos(hwnd, HWND_TOPMOST, place.left, place.top, place.right - place.left, place.bottom - place.top, SWP_NOACTIVATE | SWP_FRAMECHANGED);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Some((window, hwnd))
}

/// Windows lets only the program in use hand the keyboard on; an empty
/// movement of the mouse makes this one count as that.
pub fn take_front(window: HWND) {
    unsafe {
        let mut nothing: INPUT = std::mem::zeroed();
        nothing.r#type = INPUT_MOUSE;
        SendInput(1, &nothing, std::mem::size_of::<INPUT>() as i32);
        SetForegroundWindow(window);
    }
}

/// The pages stay and go on, but the engine lets go of the memory that it
/// doesn't need for that: for as long as a game fills a screen.
pub fn spare(app: &AppHandle, on: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    let level = if on { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
    for window in app.webview_windows().into_values() {
        // An older engine doesn't know this, and stays as it is.
        let _ = window.with_webview(move |page| unsafe {
            if let Ok(view) = page.controller().CoreWebView2().and_then(|v| v.cast::<ICoreWebView2_19>()) {
                let _ = view.SetMemoryUsageTargetLevel(level);
            }
        });
    }
}

/// How much larger than at 96 DPI things are on this screen.
pub fn scale(screen: &Screen) -> f64 {
    let (mut dpi, mut other) = (96, 96);
    unsafe {
        let middle = POINT { x: (screen.rect.left + screen.rect.right) / 2, y: (screen.rect.top + screen.rect.bottom) / 2 };
        GetDpiForMonitor(MonitorFromPoint(middle, MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut dpi, &mut other);
    }
    dpi as f64 / 96.0
}

/// Only these rectangles of the window are there; the mouse goes through
/// everything else.
pub fn cut(window: HWND, pieces: impl IntoIterator<Item = [i32; 4]>) {
    unsafe {
        let all = CreateRectRgn(0, 0, 0, 0);
        for [x, y, w, h] in pieces {
            let part = CreateRectRgn(x, y, x + w, y + h);
            CombineRgn(all, all, part, RGN_OR);
            DeleteObject(part);
        }
        // The region is the window's from here on.
        SetWindowRgn(window, all, 1);
    }
}

/// Pieces of blurred glass in a window of their own.
pub struct Panes {
    window: HWND,
    compositor: Compositor,
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    brush: Option<CompositionBrush>,
    blur: f32,
    panes: Vec<(SpriteVisual, RectangleClip)>,
}

impl Panes {
    /// The thread has to look at its messages from here on.
    pub fn new() -> Option<Self> {
        static CLASS: Once = Once::new();
        let class = wide("GlassBarPanes");
        let compositor = compositor()?;
        let window = unsafe {
            CLASS.call_once(|| {
                let mut c: WNDCLASSW = std::mem::zeroed();
                (c.lpszClassName, c.hInstance) = (class.as_ptr(), GetModuleHandleW(std::ptr::null()));
                c.lpfnWndProc = Some(DefWindowProcW);
                RegisterClassW(&c);
            });
            let style = WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
            let window = CreateWindowExW(style, class.as_ptr(), wide("Flix Desk glass").as_ptr(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), GetModuleHandleW(std::ptr::null()), std::ptr::null());
            if window.is_null() {
                return None;
            }
            SetLayeredWindowAttributes(window, 0, 255, LWA_ALPHA);
            window
        };
        let make = || -> Result<_> {
            let target = unsafe { compositor.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(Handle(window), true)? };
            let root = compositor.CreateContainerVisual()?;
            root.SetOpacity(0.0)?;
            target.SetRoot(&root)?;
            Ok((target, root))
        };
        match make() {
            Ok((target, root)) => Some(Self { window, compositor, _target: target, root, brush: None, blur: -1.0, panes: Vec::new() }),
            Err(_) => {
                unsafe { DestroyWindow(window) };
                None
            }
        }
    }

    /// Each pane is x, y, width, height and the radius of its corners.
    pub fn set(&mut self, panes: &[[f32; 5]], blur: f32) -> Result<()> {
        if blur != self.blur {
            self.brush = if blur > 0.0 { Some(soft(&self.compositor, blur)?) } else { None };
            self.blur = blur;
            for (visual, _) in &self.panes {
                visual.SetBrush(self.brush.as_ref())?;
            }
        }
        let children = self.root.Children()?;
        while self.panes.len() > panes.len() {
            let (visual, _) = self.panes.pop().unwrap();
            children.Remove(&visual)?;
        }
        while self.panes.len() < panes.len() {
            let (visual, clip) = (self.compositor.CreateSpriteVisual()?, self.compositor.CreateRectangleClip()?);
            visual.SetBrush(self.brush.as_ref())?;
            visual.SetClip(&clip)?;
            children.InsertAtTop(&visual)?;
            self.panes.push((visual, clip));
        }
        for ((visual, clip), [x, y, w, h, r]) in self.panes.iter().zip(panes.iter().copied()) {
            visual.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
            visual.SetSize(Vector2 { X: w, Y: h })?;
            // A little inside of what is drawn on it, so that it never looks out.
            (clip.SetLeft(0.5)?, clip.SetTop(0.5)?, clip.SetRight(w - 0.5)?, clip.SetBottom(h - 0.5)?);
            let round = Vector2 { X: r.min(w / 2.0), Y: r.min(h / 2.0) };
            (clip.SetTopLeftRadius(round)?, clip.SetTopRightRadius(round)?, clip.SetBottomLeftRadius(round)?, clip.SetBottomRightRadius(round)?);
        }
        Ok(())
    }

    /// Comes up, or goes, in so many milliseconds. `over` is the window it
    /// lies below.
    pub fn fade(&self, on: bool, over: HWND, place: RECT, ms: u64) {
        if on {
            self.place(over, place);
        }
        let go = || -> Result<()> {
            let to = if on { 1.0 } else { 0.0 };
            let way = self.compositor.CreateScalarKeyFrameAnimation()?;
            way.InsertKeyFrame(1.0, to)?;
            way.SetDuration(Duration::from_millis(ms.max(1)).into())?;
            self.root.StartAnimation(&"Opacity".into(), &way)
        };
        let _ = go();
    }

    pub fn place(&self, over: HWND, place: RECT) {
        unsafe { SetWindowPos(self.window, over, place.left, place.top, place.right - place.left, place.bottom - place.top, SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW) };
    }

    pub fn hide(&self) {
        unsafe { ShowWindow(self.window, SW_HIDE) };
    }
}

impl Drop for Panes {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.window) };
    }
}
