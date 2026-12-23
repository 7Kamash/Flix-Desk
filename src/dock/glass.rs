//! The blurred glass under the dock. Windows draws it, live, in a window of
//! its own right below the icons: whatever is there shows through it, as soft
//! as the person wants.
use crate::process::wide;
use std::cell::OnceCell;
use windows::core::{implement, Interface, Result, GUID, HSTRING, PCWSTR};
use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectSource_Impl, IGraphicsEffect_Impl};
use windows::System::DispatcherQueueController;
use windows::Win32::Foundation::{E_INVALIDARG, HWND as Handle};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::Graphics::Direct2D::{IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl, GRAPHICS_EFFECT_PROPERTY_MAPPING};
use windows::Win32::System::WinRT::{CreateDispatcherQueueController, DispatcherQueueOptions, DQTAT_COM_NONE, DQTYPE_THREAD_CURRENT};
use windows::UI::Composition::Desktop::DesktopWindowTarget;
pub use windows::UI::Composition::Compositor;
use windows::UI::Composition::{CompositionBrush, CompositionEffectSourceParameter, RectangleClip, SpriteVisual};
use windows_numerics::Vector2;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Direct2D's Gaussian blur, for the compositor.
#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct Blur {
    amount: f32,
    source: IGraphicsEffectSource,
}

impl IGraphicsEffectSource_Impl for Blur_Impl {}

impl IGraphicsEffect_Impl for Blur_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok("Blur".into())
    }

    fn SetName(&self, _: &HSTRING) -> Result<()> {
        Ok(())
    }
}

impl IGraphicsEffectD2D1Interop_Impl for Blur_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        // CLSID_D2D1GaussianBlur
        Ok(GUID::from_u128(0x1feb6d69_2fe6_4ac9_8c58_1d7f93e7a6a5))
    }

    fn GetNamedPropertyMapping(&self, _: &PCWSTR, _: *mut u32, _: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING) -> Result<()> {
        Err(E_INVALIDARG.into())
    }

    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(3)
    }

    fn GetProperty(&self, index: u32) -> Result<IPropertyValue> {
        match index {
            0 => PropertyValue::CreateSingle(self.amount),
            // Balanced, and hard at its border.
            1 | 2 => PropertyValue::CreateUInt32(1),
            _ => Err(E_INVALIDARG.into()),
        }?
        .cast()
    }

    fn GetSource(&self, _: u32) -> Result<IGraphicsEffectSource> {
        Ok(self.source.clone())
    }

    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
}

thread_local! {
    /// The compositor needs a queue on its thread. Both stay.
    static ENGINE: OnceCell<Option<(DispatcherQueueController, Compositor)>> = const { OnceCell::new() };
}

/// What is behind a window, blurred.
pub fn soft(compositor: &Compositor, blur: f32) -> Result<CompositionBrush> {
    let effect: IGraphicsEffect = Blur { amount: blur, source: CompositionEffectSourceParameter::Create(&"behind".into())?.cast()? }.into();
    let brush = compositor.CreateEffectFactory(&effect)?.CreateBrush()?;
    brush.SetSourceParameter(&"behind".into(), &compositor.CreateBackdropBrush()?)?;
    brush.cast()
}

pub fn compositor() -> Option<Compositor> {
    ENGINE.with(|e| {
        e.get_or_init(|| {
            let options = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_NONE };
            let queue = unsafe { CreateDispatcherQueueController(options) }.ok()?;
            Some((queue, Compositor::new().ok()?))
        })
        .as_ref()
        .map(|e| e.1.clone())
    })
}

pub struct Glass {
    window: HWND,
    icons: HWND,
    _target: DesktopWindowTarget,
    visual: SpriteVisual,
    clip: RectangleClip,
    blur: f32,
    /// Where it is, and its size.
    place: [i32; 4],
    shown: bool,
}

impl Glass {
    /// The window of the icons always stays above it.
    pub fn new(icons: HWND) -> Option<Self> {
        let compositor = compositor()?;
        let window = unsafe {
            // Clicks go through it.
            let style = WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
            let window = CreateWindowExW(style, wide("GlassBarDock").as_ptr(), wide("Flix Desk glass").as_ptr(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), GetModuleHandleW(std::ptr::null()), std::ptr::null());
            if window.is_null() {
                return None;
            }
            SetLayeredWindowAttributes(window, 0, 255, LWA_ALPHA);
            SetWindowLongPtrW(icons, GWLP_HWNDPARENT, window as isize);
            window
        };
        let make = || -> Result<_> {
            let target = unsafe { compositor.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(Handle(window), true)? };
            let visual = compositor.CreateSpriteVisual()?;
            let clip = compositor.CreateRectangleClip()?;
            visual.SetClip(&clip)?;
            target.SetRoot(&visual)?;
            Ok((target, visual, clip))
        };
        match make() {
            Ok((target, visual, clip)) => Some(Self { window, icons, _target: target, visual, clip, blur: -1.0, place: [0; 4], shown: false }),
            Err(_) => {
                unsafe {
                    SetWindowLongPtrW(icons, GWLP_HWNDPARENT, 0);
                    DestroyWindow(window);
                }
                None
            }
        }
    }

    fn soften(&mut self, blur: f32) -> Result<()> {
        self.visual.SetBrush(&soft(&self.visual.Compositor()?, blur)?)
    }

    /// `area` is left, top, right and bottom of the glass in the window.
    pub fn show(&mut self, place: [i32; 4], area: [f32; 4], radius: f32, blur: f32, alpha: f32) {
        let mut draw = || -> Result<()> {
            if blur != self.blur {
                self.blur = blur;
                self.soften(blur)?;
            }
            if place[2..] != self.place[2..] || !self.shown {
                self.visual.SetSize(Vector2 { X: place[2] as f32, Y: place[3] as f32 })?;
            }
            self.clip.SetLeft(area[0])?;
            self.clip.SetTop(area[1])?;
            self.clip.SetRight(area[2])?;
            self.clip.SetBottom(area[3])?;
            let round = Vector2 { X: radius, Y: radius };
            self.clip.SetTopLeftRadius(round)?;
            self.clip.SetTopRightRadius(round)?;
            self.clip.SetBottomLeftRadius(round)?;
            self.clip.SetBottomRightRadius(round)?;
            self.visual.SetOpacity(alpha.clamp(0.0, 1.0))
        };
        let _ = draw();
        if place != self.place || !self.shown {
            // Right below the icons.
            unsafe { SetWindowPos(self.window, self.icons, place[0], place[1], place[2], place[3], SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW) };
            (self.place, self.shown) = (place, true);
        }
    }

    /// Its window, while there is something to see.
    pub fn window(&self) -> Option<HWND> {
        self.shown.then_some(self.window)
    }

    pub fn hide(&mut self) {
        if std::mem::take(&mut self.shown) {
            unsafe { ShowWindow(self.window, SW_HIDE) };
        }
    }

    /// Its window goes; the icons' window must not go with it.
    pub fn end(self) {
        unsafe {
            SetWindowLongPtrW(self.icons, GWLP_HWNDPARENT, 0);
            DestroyWindow(self.window);
        }
    }
}
