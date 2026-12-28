//! Where windows go on the screen.

use slint::{
    PlatformError,
    winit_030::winit::{
        dpi::{PhysicalPosition, PhysicalSize},
        window::WindowAttributes,
    },
};
#[cfg(target_os = "linux")]
#[path = "desktop_linux.rs"]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
use slint::winit_030::winit::platform::windows::CornerPreference;
#[cfg(windows)]
use windows::{
    Win32::Graphics::DirectWrite::{
        DWRITE_FACTORY_TYPE_SHARED, DWriteCreateFactory, IDWriteFactory,
    },
    core::{BOOL, w},
};
#[cfg(windows)]
pub use windows_sys::Win32::Foundation::RECT as Area;
#[cfg(windows)]
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromPoint},
    UI::{
        Controls::Dialogs::{
            GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OPENFILENAMEW,
        },
        HiDpi::{GetDpiForMonitor, GetDpiForSystem, MDT_EFFECTIVE_DPI},
        WindowsAndMessaging::{
            ASFW_ANY, AllowSetForegroundWindow, GWL_EXSTYLE, GetWindowLongPtrW, LWA_ALPHA,
            SPI_GETWORKAREA, SetLayeredWindowAttributes, SetWindowLongPtrW, SystemParametersInfoW,
            WS_EX_LAYERED,
        },
    },
};

pub fn font(name: &str) -> slint::SharedString {
    if cfg!(target_os = "linux") && name == "Segoe UI" {
        return "DejaVu Sans".into();
    }
    name.into()
}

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

/// Lets the host put its window in front. Windows only allows that if the
/// process that was last used agrees.
#[cfg(windows)]
pub fn let_others_take_focus() {
    unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}

/// Main screen without the taskbar, in physical pixels.
#[cfg(windows)]
pub fn work_area() -> RECT {
    let mut area = RECT::default();
    unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut area).cast(), 0) };
    area
}

#[cfg(windows)]
pub fn scale() -> f64 {
    f64::from(unsafe { GetDpiForSystem() }) / 96.0
}

/// The same for the screen that shows this point.
#[cfg(windows)]
pub fn scale_at(x: i32, y: i32) -> f64 {
    let (mut across, mut down) = (0, 0);
    let found = unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL);
        !monitor.is_null()
            && GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut across, &mut down) >= 0
    };
    if found {
        f64::from(across) / 96.0
    } else {
        scale()
    }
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
#[cfg(windows)]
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
    area: &Area,
    position: PhysicalPosition<i32>,
    size: PhysicalSize<i32>,
) -> PhysicalPosition<i32> {
    PhysicalPosition::new(
        position.x.min(area.right - size.width).max(area.left),
        position.y.min(area.bottom - size.height).max(area.top),
    )
}

#[cfg(windows)]
fn handle(window: &slint::Window) -> Option<HWND> {
    use slint::winit_030::{WinitWindowAccessor, winit::raw_window_handle::*};
    window
        .with_winit_window(|w| match w.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as HWND),
            _ => None,
        })
        .flatten()
}

pub fn is_minimized(window: &slint::Window) -> bool {
    use slint::winit_030::WinitWindowAccessor;
    window
        .with_winit_window(|w| w.is_minimized())
        .flatten()
        .unwrap_or(false)
}

/// How to round a window. Windows knows only two kinds of round corners, of 8 and
/// of 4 pixels.
#[cfg(windows)]
pub fn corners(radius: u32) -> CornerPreference {
    match radius {
        0..=1 => CornerPreference::DoNotRound,
        2..=5 => CornerPreference::RoundSmall,
        _ => CornerPreference::Round,
    }
}

/// Lets what is behind the window show through.
#[cfg(windows)]
pub fn set_opacity(window: &slint::Window, percent: u32) {
    let Some(hwnd) = handle(window) else { return };
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let layered = WS_EX_LAYERED as isize;
        if percent >= 100 {
            if style & layered != 0 {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style & !layered);
            }
            return;
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | layered);
        SetLayeredWindowAttributes(hwnd, 0, (percent * 255 / 100) as u8, LWA_ALPHA);
    }
}

/// Names of all font families, as the text renderer knows them.
#[cfg(windows)]
pub fn fonts() -> Vec<String> {
    fn read() -> windows::core::Result<Vec<String>> {
        let mut names = Vec::new();
        unsafe {
            let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let mut families = None;
            factory.GetSystemFontCollection(&mut families, false)?;
            let families = families.ok_or_else(windows::core::Error::empty)?;
            for i in 0..families.GetFontFamilyCount() {
                let family = families.GetFontFamily(i)?;
                // Icons and the like are of no use for text.
                if family.GetFont(0)?.IsSymbolFont().as_bool() {
                    continue;
                }
                let all = family.GetFamilyNames()?;
                let (mut index, mut found) = (0, BOOL(0));
                all.FindLocaleName(w!("en-us"), &mut index, &mut found)?;
                let index = if found.as_bool() { index } else { 0 };
                let mut name = vec![0; all.GetStringLength(index)? as usize + 1];
                all.GetString(index, &mut name)?;
                name.pop();
                names.push(String::from_utf16_lossy(&name));
            }
        }
        names.sort_by_key(|n| n.to_lowercase());
        Ok(names)
    }
    read().unwrap_or_default()
}

/// Has the user pick a picture. Returns when the dialog closed, so not for the
/// UI thread.
#[cfg(windows)]
pub fn pick_picture() -> Option<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    let kinds: Vec<u16> = "JPG, PNG, WebP\0*.jpg;*.jpeg;*.png;*.webp\0\0"
        .encode_utf16()
        .collect();
    let mut path = [0u16; 1024];
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: kinds.as_ptr(),
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
        return None;
    }
    let end = path.iter().position(|c| *c == 0)?;
    Some(std::ffi::OsString::from_wide(&path[..end]).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(windows)]
    fn finds_the_fonts_of_windows() {
        let fonts = fonts();
        assert!(fonts.iter().any(|f| f == "Segoe UI"), "{fonts:?}");
        assert!(!fonts.iter().any(|f| f == "Segoe Fluent Icons"));
    }

    #[test]
    fn keeps_windows_on_the_screen() {
        let area = Area {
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
