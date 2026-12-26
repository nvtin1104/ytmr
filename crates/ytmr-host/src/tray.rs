use std::sync::Arc;

use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};
use ytmr_core::{model::PlayerState, protocol::Command};

use crate::{Inbox, Input, Result};

pub struct Tray {
    icon: TrayIcon,
    toggle: MenuItem,
    shown: (String, bool),
}

impl Tray {
    pub fn new(inbox: Inbox) -> Result<Self> {
        let item = |text: &str| MenuItem::new(text, true, None);
        let open = item("Mở ytmr");
        let toggle = item(toggle_label(false));
        let next = item("Bài tiếp");
        let previous = item("Bài trước");
        let widget = item("Bật/tắt widget nổi");
        let account = item("Mở trang YouTube Music (đăng nhập)");
        let quit = item("Thoát hoàn toàn");
        let menu = Menu::with_items(&[
            &open,
            &PredefinedMenuItem::separator(),
            &toggle,
            &next,
            &previous,
            &PredefinedMenuItem::separator(),
            &widget,
            &account,
            &PredefinedMenuItem::separator(),
            &quit,
        ])?;

        let actions = [
            (open.id().clone(), Command::OpenWindow),
            (toggle.id().clone(), Command::Toggle),
            (next.id().clone(), Command::Next),
            (previous.id().clone(), Command::Previous),
            (widget.id().clone(), Command::ToggleWidget),
            (account.id().clone(), Command::SignIn),
            (quit.id().clone(), Command::Quit),
        ];
        let clicks = inbox.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if let Some((_, command)) = actions.iter().find(|(id, _)| *id == event.id) {
                clicks.send(Input::Local(command.clone()));
            }
        })));
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                inbox.send(Input::Local(Command::OpenWindow));
            }
        }));

        let icon = TrayIconBuilder::new()
            .with_tooltip("ytmr")
            .with_icon(Icon::from_rgba(draw_icon(), SIZE as u32, SIZE as u32)?)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()?;
        Ok(Self {
            icon,
            toggle,
            shown: Default::default(),
        })
    }

    pub fn update(&mut self, state: &PlayerState) {
        let tip = match &state.track {
            // Windows cuts tooltips at 127 characters.
            Some(t) => format!("{}\n{}", t.title, t.artist)
                .chars()
                .take(120)
                .collect(),
            None => "ytmr".to_owned(),
        };
        let shown = (tip, state.playing);
        if shown != self.shown {
            let _ = self.icon.set_tooltip(Some(&shown.0));
            self.toggle.set_text(toggle_label(shown.1));
            self.shown = shown;
        }
    }
}

fn toggle_label(playing: bool) -> &'static str {
    if playing { "Tạm dừng" } else { "Phát" }
}

const SIZE: usize = 32;

/// A red disc with a play triangle, antialiased by 4x4 supersampling.
fn draw_icon() -> Vec<u8> {
    const SUB: usize = 4;
    let mut pixels = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (mut disc, mut triangle) = (0, 0);
            for s in 0..SUB * SUB {
                let at = |p: usize, s: usize| p as f32 + (s as f32 + 0.5) / SUB as f32 - 16.0;
                let (dx, dy) = (at(x, s % SUB), at(y, s / SUB));
                if dx * dx + dy * dy <= 15.5 * 15.5 {
                    disc += 1;
                    if dx >= -4.5 && dy.abs() <= (8.5 - dx) * 0.58 {
                        triangle += 1;
                    }
                }
            }
            let white = (triangle * 255usize).checked_div(disc).unwrap_or(0);
            let mix = |c: usize| (c + (255 - c) * white / 255) as u8;
            pixels.extend([
                mix(0xe8),
                mix(0x2c),
                mix(0x3c),
                (disc * 255 / (SUB * SUB)) as u8,
            ]);
        }
    }
    pixels
}
