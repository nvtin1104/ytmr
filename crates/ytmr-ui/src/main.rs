//! The windows: `ytmr` opens the main one, `ytmr --widget` the floating one.
//! Both are thin clients of the background host and may come and go freely.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod artwork;
mod audio;
mod desktop;
mod language;
mod link;
mod looks;
mod main_window;
mod palette;
mod pictures;
mod player;
#[cfg(test)]
mod snapshots;
mod style;
mod wave;
mod widget;
mod widgets;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().any(|a| a == "--widget") {
        widget::run()
    } else {
        main_window::run()
    }
}

/// `m:ss`, or `h:mm:ss` from an hour up.
fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Brings a window forward when another launch asks for it.
fn raise(window: &slint::Window) {
    use slint::winit_030::WinitWindowAccessor;
    window.with_winit_window(|w| {
        w.set_minimized(false);
        w.focus_window();
    });
}

fn quit() {
    let _ = slint::quit_event_loop();
}

#[cfg(test)]
mod tests {
    #[test]
    fn clock() {
        assert_eq!(super::clock(-1.0), "0:00");
        assert_eq!(super::clock(65.9), "1:05");
        assert_eq!(super::clock(3661.0), "1:01:01");
    }
}
