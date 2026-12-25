//! What is in the window that shows it: one surface of DirectComposition, just
//! large enough for the creature and what is around it.
use crate::body::chutes::room;
use crate::body::motion::Sight;
use crate::body::wear::{aside, tall};
use crate::draw::gpu::Gpu;
use crate::draw::note::hanging;
use crate::draw::painter::{Doll, Painter};
use crate::draw::picture::Picture;
use crate::draw::props::Bubble;
use crate::geom::{v, V2};
use crate::look::{EarShape, Look};
use crate::wish::Show;
use crate::world::Rect;
use windows::core::{Interface, Result};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, ID2D1DeviceContext3, D2D1_ANTIALIAS_MODE_ALIASED};
use windows::Win32::Graphics::DirectComposition::{DCompositionCreateDevice2, IDCompositionDesktopDevice, IDCompositionSurface, IDCompositionTarget, IDCompositionVisual2};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM};
use windows_numerics::Matrix3x2;

/// How far something of it can be from its middle, in units: to the sides, up
/// and down. Below it is its shadow while it is in the air.
pub fn reach(look: &Look, sight: &Sight) -> (f32, f32, f32) {
    let (aside, up, down) = own(look);
    // What takes more room, for a moment.
    let (more, higher, lower) = match (&sight.chute, sight.show) {
        (Some(chute), _) => room(chute.kind),
        (_, Some((Show::Knock, _))) => (150.0, 138.0, 0.0),
        // What flies out of the bin, or away from its hands. It hangs at a bin
        // that is high, and some of that lies on the floor by then.
        (_, Some((Show::Rummage(_), _))) => (150.0, 118.0, 54.0 + sight.above.unwrap_or(0.0)),
        (_, Some((Show::Butterfly | Show::Bubbles | Show::Juggle | Show::Shiver, _))) => (104.0, 134.0, 0.0),
        (_, Some((Show::Snow | Show::Fire, _))) => (112.0, 146.0, 0.0),
        // The pin comes from the side, and the sheet hangs a little over the edge.
        (_, Some((Show::Note(_), _))) => (118.0, up * 1.55 + 8.0, 0.0),
        (_, Some((Show::Fold(_), _))) => (152.0, 142.0, 0.0),
        // It turns over high above the ground, with all that it wears.
        (_, Some((Show::Stunt(..) | Show::Joy, _))) => (0.0, up + 64.0, 0.0),
        _ => (0.0, 0.0, 0.0),
    };
    let ball: f32 = if sight.balloon.is_some() { 152.0 } else { 0.0 };
    (aside.max(more).max(ball * 0.7), up.max(higher).max(ball), down.max(lower))
}

fn own(look: &Look) -> (f32, f32, f32) {
    let ears = look.ears.size.clamp(50, 160) as f32 / 100.0;
    let ears = match look.ears.shape {
        EarShape::None => 0.0,
        EarShape::Round | EarShape::Pointed => 20.0,
        EarShape::Long => 46.0,
        EarShape::Floppy => 16.0,
    } * ears;
    // A high hat and an umbrella go along when it rolls over, and wings too.
    let around = (68.0 + ears).max(tall(look) + 40.0).max(aside(look) + 24.0);
    (around.max(84.0), around.max(112.0), around.max(122.0))
}

pub struct Stage {
    painter: Painter,
    device: IDCompositionDesktopDevice,
    visual: IDCompositionVisual2,
    surface: Option<(IDCompositionSurface, (u32, u32))>,
    doll: Option<Doll>,
    /// For how large it was made.
    fine: f32,
    _target: IDCompositionTarget,
}

impl Stage {
    pub fn new(window: HWND, soft: bool) -> Result<Stage> {
        unsafe {
            let gpu = Gpu::new(soft)?;
            let device: IDCompositionDesktopDevice = DCompositionCreateDevice2(&gpu.device)?;
            let target = device.CreateTargetForHwnd(window, true)?;
            let visual = device.CreateVisual()?;
            target.SetRoot(&visual)?;
            Ok(Stage { painter: Painter::new(&gpu)?, device, visual, surface: None, doll: None, fine: 0.0, _target: target })
        }
    }

    /// Another look: its fur has to grow again.
    pub fn undress(&mut self) {
        self.doll = None;
    }

    /// Draws it with its feet at `feet`, from the corner of a window that is
    /// `size` large. `within` is where it is seen, from there too.
    pub fn draw(&mut self, sight: &Sight, bubble: Option<Bubble>, look: &Look, unit: f32, feet: V2, size: (u32, u32), within: Option<Rect>) -> Result<()> {
        // A little larger or smaller, the same fur does as well.
        if self.doll.as_ref().is_none_or(|d| d.look.lived != look.lived) || (unit / self.fine - 1.0).abs() > 0.04 {
            (self.doll, self.fine) = (Some(Doll::new(look, unit)), unit);
        }
        let fits = |has: (u32, u32)| has.0 >= size.0 && has.1 >= size.1 && has.0 <= size.0 * 2;
        if !self.surface.as_ref().is_some_and(|(_, has)| fits(*has)) {
            // With some room to grow, if it is on its way to that.
            let has = if self.surface.is_some() { (size.0 * 5 / 4, size.1 * 5 / 4) } else { size };
            unsafe {
                let surface = self.device.CreateSurface(has.0, has.1, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_ALPHA_MODE_PREMULTIPLIED)?;
                self.visual.SetContent(&surface)?;
                self.surface = Some((surface, has));
            }
        }
        let (surface, _) = self.surface.as_ref().unwrap();
        let doll = self.doll.as_ref().unwrap();
        unsafe {
            let mut corner = POINT::default();
            let all = RECT { left: 0, top: 0, right: size.0 as i32, bottom: size.1 as i32 };
            let dc: ID2D1DeviceContext = surface.BeginDraw(Some(&all), &mut corner)?;
            let dc: ID2D1DeviceContext3 = dc.cast()?;
            let corner = v(corner.x as f32, corner.y as f32);
            dc.SetDpi(96.0, 96.0);
            dc.SetTransform(&Matrix3x2::identity());
            let clip = |r: D2D_RECT_F| dc.PushAxisAlignedClip(&r, D2D1_ANTIALIAS_MODE_ALIASED);
            clip(D2D_RECT_F { left: corner.x, top: corner.y, right: corner.x + size.0 as f32, bottom: corner.y + size.1 as f32 });
            dc.Clear(None);
            if let Some(w) = within {
                clip(D2D_RECT_F { left: w.left + corner.x, top: w.top + corner.y, right: w.right + corner.x, bottom: w.bottom + corner.y });
            }
            let own = std::mem::replace(&mut self.painter.dc, dc.clone());
            let at = feet + corner;
            let view = Matrix3x2 { M11: unit, M12: 0.0, M21: 0.0, M22: unit, M31: at.x, M32: at.y };
            let p = &mut self.painter;
            let drawn = p.shadow(sight, &view).and_then(|_| p.behind(sight, look, &view)).and_then(|_| p.creature(doll, &sight.pose, &view)).and_then(|_| p.around(sight, look, &view)).and_then(|_| p.over(doll, sight, &view)).and_then(|_| bubble.map_or(Ok(()), |b| p.bubble(&b, sight, &view)));
            dc.SetTransform(&Matrix3x2::identity());
            if within.is_some() {
                dc.PopAxisAlignedClip();
            }
            dc.PopAxisAlignedClip();
            self.painter.dc = own;
            surface.EndDraw()?;
            drawn
        }
    }

    /// The sheet it has pinned to the glass, as a picture.
    pub fn hanging(&mut self, n: u16, wide: f32) -> Result<(Picture, V2)> {
        hanging(&mut self.painter, n, wide)
    }

    /// Puts it on the screen.
    pub fn commit(&self) -> Result<()> {
        unsafe { self.device.Commit() }
    }
}

/// It on the screen, 60 times a second as it is there: what the whole program
/// needs for that. Off the screen, and without pauses, the processor is awake
/// and everything looks much cheaper.
#[cfg(test)]
#[test]
#[ignore]
fn what_it_costs_on_the_screen() {
    use super::window::Windows;
    use crate::body::{moves, pose::Pose};
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let look = std::env::var("MM_LOOK").ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str::<serde_json::Value>(t.trim_start_matches('\u{feff}')).ok()).and_then(|v| serde_json::from_value(v["mishmish"]["look"].clone()).ok()).unwrap_or_default();
    let mut windows = Windows::new().unwrap();
    let mut stage = Stage::new(windows.show, false).unwrap();
    let busy = || {
        let mut t = [FILETIME::default(); 4];
        let [a, b, k, u] = &mut t;
        unsafe { GetProcessTimes(GetCurrentProcess(), a, b, k, u).unwrap() };
        [t[2], t[3]].map(|t| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) as f64 / 1e7).iter().sum::<f64>()
    };
    let looks = |t: f32| { let mut p = moves::stand(t); p.head = v((t * 1.3).sin() * 0.4, (t * 0.9).sin() * 0.2); p };
    let ways: [(&str, &dyn Fn(f32) -> Pose); 4] = [("breathing", &moves::stand), ("looking around", &looks), ("walking", &|t| moves::walk(t * 33.0, 1.0, false)), ("sitting", &|t| moves::sit(t, true))];
    for (name, pose) in ways {
        let (begun, mut was, mut n) = (std::time::Instant::now(), 0.0, 0);
        while begun.elapsed().as_secs_f32() < 3.5 {
            if n == 30 {
                was = busy();
            }
            let sight = Sight { pose: pose(n as f32 / 60.0), above: Some(0.0), clock: n as f32 / 60.0, ..Sight::default() };
            stage.draw(&sight, None, &look, 1.8, v(210.0, 260.0), (420, 300), None).unwrap();
            windows.place((300, 300, 420, 300));
            stage.commit().unwrap();
            n += 1;
            std::thread::sleep(std::time::Duration::from_secs_f64(n as f64 / 60.0).saturating_sub(begun.elapsed()));
        }
        println!("{name}: {:.2} ms a picture", (busy() - was) * 1000.0 / (n - 30) as f64);
    }
}
