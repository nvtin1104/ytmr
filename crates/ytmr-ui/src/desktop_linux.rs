//! The compositor owns placement on Wayland. On X11 the widget can also
//! remember its location and request translucency from the window manager.
use std::process::Command;
use x11rb::{
    connection::Connection,
    protocol::xproto::{AtomEnum, ConnectionExt, PropMode},
    wrapper::ConnectionExt as _,
};

pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

pub fn work_area() -> Area {
    if let Ok((conn, screen)) = x11rb::connect(None) {
        let root = &conn.setup().roots[screen];
        return Area {
            left: 0,
            top: 0,
            right: root.width_in_pixels.into(),
            bottom: root.height_in_pixels.into(),
        };
    }
    // Pure Wayland ignores absolute window positions.
    Area {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    }
}

pub fn screen_at(x: i32, y: i32) -> Option<Area> {
    let area = work_area();
    ((0..area.right).contains(&x) && (0..area.bottom).contains(&y)).then_some(area)
}

pub fn scale() -> f64 {
    std::env::var("WINIT_X11_SCALE_FACTOR")
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(1.0)
}

pub fn scale_at(_: i32, _: i32) -> f64 {
    scale()
}

// Linux does not require the Win32 foreground transfer handshake.
pub fn let_others_take_focus() {}

pub fn set_opacity(window: &slint::Window, percent: u32) {
    use slint::winit_030::{WinitWindowAccessor, winit::raw_window_handle::*};
    window.with_winit_window(|w| {
        let Ok(handle) = w.window_handle() else {
            return;
        };
        let id = match handle.as_raw() {
            RawWindowHandle::Xlib(h) => h.window as u32,
            RawWindowHandle::Xcb(h) => h.window.get(),
            _ => return,
        };
        let Ok((conn, _)) = x11rb::connect(None) else {
            return;
        };
        let Ok(request) = conn.intern_atom(false, b"_NET_WM_WINDOW_OPACITY") else {
            return;
        };
        let Ok(reply) = request.reply() else { return };
        let opacity = (u64::from(u32::MAX) * u64::from(percent.min(100)) / 100) as u32;
        if let Ok(cookie) = conn.change_property32(
            PropMode::REPLACE,
            id,
            reply.atom,
            AtomEnum::CARDINAL,
            &[opacity],
        ) {
            let _ = cookie.check();
        }
    });
}

pub fn fonts() -> Vec<String> {
    let Ok(list) = Command::new("fc-list")
        .arg("--format=%{family[0]}\\n")
        .output()
    else {
        return vec![];
    };
    let mut fonts: Vec<_> = String::from_utf8_lossy(&list.stdout)
        .lines()
        .filter(|f| !f.is_empty() && *f != "FontAwesome")
        .map(String::from)
        .collect();
    fonts.sort_unstable();
    fonts.dedup();
    fonts
}

pub fn pick_picture() -> Option<std::path::PathBuf> {
    let dialog = Command::new("/usr/bin/python3")
        .args([
            "-I",
            "-c",
            r#"
from PyQt6.QtWidgets import QApplication, QFileDialog
app = QApplication([])
print(QFileDialog.getOpenFileName(None, "YM Wrap", "", "Images (*.jpg *.jpeg *.png *.webp)")[0])
"#,
        ])
        .output()
        .ok()?;
    let path = String::from_utf8(dialog.stdout).ok()?;
    let path = path.trim_end_matches('\n');
    (dialog.status.success() && !path.is_empty()).then(|| path.into())
}
