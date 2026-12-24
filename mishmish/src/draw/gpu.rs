//! What Direct2D draws with.
use windows::core::{Interface, Result};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct2D::{D2D1CreateFactory, ID2D1Device3, ID2D1Factory4, D2D1_FACTORY_TYPE_SINGLE_THREADED};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::{D3D11CreateDevice, ID3D11Device, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS, D3D11_SDK_VERSION};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;

pub struct Gpu {
    pub d3d: ID3D11Device,
    pub factory: ID2D1Factory4,
    pub device: ID2D1Device3,
}

impl Gpu {
    /// `soft` lets the processor do it instead of the graphics card: slower,
    /// and the same on every computer.
    pub fn new(soft: bool) -> Result<Gpu> {
        let kind = if soft { D3D_DRIVER_TYPE_WARP } else { D3D_DRIVER_TYPE_HARDWARE };
        let mut d3d = None;
        unsafe {
            D3D11CreateDevice(None, kind, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS, None, D3D11_SDK_VERSION, Some(&mut d3d), None, None)?;
            let d3d: ID3D11Device = d3d.unwrap();
            let factory: ID2D1Factory4 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let device = factory.CreateDevice(&d3d.cast::<IDXGIDevice>()?)?;
            Ok(Gpu { d3d, factory, device })
        }
    }
}
