//! Where windows go on the screen.

use slint::{
    PlatformError,
    winit_030::winit::{
        dpi::{PhysicalPosition, PhysicalSize},
        window::WindowAttributes,
    },
};
use windows_sys::Win32::{
    Foundation::{POINT, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromPoint},
    UI::{
        HiDpi::GetDpiForSystem,
        WindowsAndMessaging::{SPI_GETWORKAREA, SystemParametersInfoW},
    },
};

/// Draws on the CPU. A graphics driver alone would take over 100 MB of memory,
/// several times more than everything else in the window.
pub fn select_backend(
    attributes: impl Fn(WindowAttributes) -> WindowAttributes + 'static,
) -> Result<(), PlatformError> {
    // Leave the choice to Slint's own switch when someone uses it.
    if std::env::var_os("SLINT_BACKEND").is_some() {
        return Ok(());
    }
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .with_winit_window_attributes_hook(attributes)
        .select()
}

/// Main screen without the taskbar, in physical pixels.
pub fn work_area() -> RECT {
    let mut area = RECT::default();
    unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut area).cast(), 0) };
    area
}

pub fn scale() -> f64 {
    f64::from(unsafe { GetDpiForSystem() }) / 96.0
}

/// Position of a window with this logical size in the middle of the screen,
/// with the title bar always reachable.
pub fn centered(width: f64, height: f64) -> PhysicalPosition<i32> {
    let (area, scale) = (work_area(), scale());
    let title_bar = 32.0;
    let start =
        |from: i32, to: i32, size: f64| from + ((to - from - (size * scale) as i32) / 2).max(0);
    PhysicalPosition::new(
        start(area.left, area.right, width),
        start(area.top, area.bottom, height + title_bar),
    )
}

/// Usable part of the screen that shows this point, if any does.
pub fn screen_at(x: i32, y: i32) -> Option<RECT> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let found = unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL);
        !monitor.is_null() && GetMonitorInfoW(monitor, &mut info) != 0
    };
    found.then_some(info.rcWork)
}

/// Moves a rectangle by as little as possible to be fully in `area`.
pub fn inside(
    area: &RECT,
    position: PhysicalPosition<i32>,
    size: PhysicalSize<i32>,
) -> PhysicalPosition<i32> {
    PhysicalPosition::new(
        position.x.min(area.right - size.width).max(area.left),
        position.y.min(area.bottom - size.height).max(area.top),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_windows_on_the_screen() {
        let area = RECT {
            left: 0,
            top: 0,
            right: 1000,
            bottom: 700,
        };
        let size = PhysicalSize::new(300, 100);
        let put = |x, y| inside(&area, PhysicalPosition::new(x, y), size);
        assert_eq!(put(20, 30), PhysicalPosition::new(20, 30));
        assert_eq!(put(900, 690), PhysicalPosition::new(700, 600));
        assert_eq!(put(-50, -50), PhysicalPosition::new(0, 0));
    }
}
