//! Where windows go on the screen.

use slint::{
    PlatformError,
    winit_030::winit::{dpi, window::WindowAttributes},
};
use windows_sys::Win32::{
    Foundation::RECT,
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
pub fn centered(width: f64, height: f64) -> dpi::PhysicalPosition<i32> {
    let (area, scale) = (work_area(), scale());
    let title_bar = 32.0;
    let start =
        |from: i32, to: i32, size: f64| from + ((to - from - (size * scale) as i32) / 2).max(0);
    dpi::PhysicalPosition::new(
        start(area.left, area.right, width),
        start(area.top, area.bottom, height + title_bar),
    )
}
