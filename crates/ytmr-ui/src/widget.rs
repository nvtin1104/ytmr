//! Controller of the floating widget. Lives on the UI thread.

use std::{cell::RefCell, fs, path::PathBuf, time::Duration};

use serde::{Deserialize, Serialize};
use slint::{
    ComponentHandle, Global, Timer, TimerMode,
    winit_030::{
        EventResult, WinitWindowAccessor,
        winit::{
            dpi::{PhysicalPosition, PhysicalSize},
            event::WindowEvent,
            platform::windows::{CornerPreference, WindowAttributesExtWindows},
        },
    },
};
use ytmr_core::{
    paths,
    protocol::{Command, Message, Role},
    theme,
};

use crate::{
    App, Look, Theme, Waves, WidgetWindow, desktop, language,
    link::{self, Event, Host},
    looks,
    palette::Palette,
    pictures,
    player::Player,
    quit, raise, wave,
};

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    /// Top left corner in physical pixels.
    position: Option<(i32, i32)>,
    medium: bool,
    /// Percent, from the theme; kept to be right before the host answers.
    zoom: Option<u32>,
}

fn settings_file() -> Option<PathBuf> {
    Some(paths::config_dir()?.join("widget.toml"))
}

impl Settings {
    fn load() -> Self {
        settings_file()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Only a convenience, so failing to write is not worth a message.
    fn save(&self) {
        if let (Some(path), Ok(text)) = (settings_file(), toml::to_string(self)) {
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let _ = fs::write(path, text);
        }
    }

    fn size(&self) -> PhysicalSize<i32> {
        let scale = desktop::scale() * f64::from(self.zoom.unwrap_or(100)) / 100.0;
        let height = if self.medium { 136.0 } else { 64.0 };
        PhysicalSize::new((320.0 * scale) as i32, (height * scale) as i32)
    }

    /// Where it was, or the bottom right corner if that is off screen now.
    fn start(&self) -> PhysicalPosition<i32> {
        let size = self.size();
        if let Some((x, y)) = self.position
            && let Some(area) = desktop::screen_at(x + size.width / 2, y + size.height / 2)
        {
            return desktop::inside(&area, PhysicalPosition::new(x, y), size);
        }
        let area = desktop::work_area();
        let margin = (16.0 * desktop::scale()) as i32;
        PhysicalPosition::new(
            area.right - size.width - margin,
            area.bottom - size.height - margin,
        )
    }
}

struct Controller {
    window: WidgetWindow,
    host: Host,
    player: Player,
    look: Box<theme::Theme>,
    settings: Settings,
    save: Timer,
}

thread_local! {
    static CONTROLLER: RefCell<Option<Controller>> = const { RefCell::new(None) };
}

fn with(f: impl FnOnce(&mut Controller)) {
    // Moving and resizing report back while they are still being asked for.
    CONTROLLER.with(|c| {
        if let Ok(mut c) = c.try_borrow_mut()
            && let Some(c) = c.as_mut()
        {
            f(c);
        }
    });
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::load();
    let start = settings.clone();
    desktop::select_backend(move |attributes| {
        attributes
            .with_position(start.start())
            .with_skip_taskbar(true)
            .with_corner_preference(CornerPreference::Round)
    })?;
    let window = WidgetWindow::new()?;
    language::start(&App::get(&window));
    window.set_medium(settings.medium);
    Look::get(&window).set_widget_size(settings.zoom.unwrap_or(100) as f32);
    let host = link::connect(Role::Widget, |event| {
        let _ = slint::invoke_from_event_loop(move || with(|c| c.on_event(event)));
    });

    let weak = window.as_weak();
    pictures::start(3 * 1024 * 1024, 1, move || {
        if let Some(window) = weak.upgrade() {
            let app = App::get(&window);
            app.set_pictures(app.get_pictures().wrapping_add(1));
        }
        with(|c| {
            c.player.read_color();
            c.show_theme();
        });
    });

    let weak = window.as_weak();
    wave::start(Duration::from_millis(50), move || {
        if let Some(window) = weak.upgrade() {
            let waves = Waves::get(&window);
            waves.set_frame(waves.get_frame().wrapping_add(1));
        }
    });

    bind(&window);
    window.show()?;
    window.window().on_winit_window_event(|_, event| {
        if let WindowEvent::Moved(position) = event {
            let position = *position;
            with(|c| c.moved(position));
        }
        EventResult::Propagate
    });
    CONTROLLER.set(Some(Controller {
        window,
        host,
        player: Player::default(),
        look: Box::default(),
        settings,
        save: Timer::default(),
    }));

    let clock = Timer::default();
    clock.start(TimerMode::Repeated, Duration::from_secs(1), || {
        with(|c| c.player.show_position(&c.app()));
    });
    slint::run_event_loop()?;
    if let Some(c) = CONTROLLER.take() {
        c.settings.save();
    }
    Ok(())
}

fn bind(window: &WidgetWindow) {
    let app = App::get(window);
    app.on_picture(|url, size, _| pictures::get(&url, size.max(1) as u32));
    looks::bind_drawings(&Look::get(window), &Waves::get(window));
    app.on_toggle(|| with(|c| c.command(Command::Toggle)));
    app.on_next(|| with(|c| c.command(Command::Next)));
    app.on_previous(|| with(|c| c.command(Command::Previous)));
    app.on_open_window(|| with(|c| c.command(Command::OpenWindow)));
    app.on_seek(|position| {
        with(|c| {
            let position = position as f64;
            c.player.seek(&App::get(&c.window), position);
            c.command(Command::Seek { position });
        })
    });
    app.on_set_volume(|value| {
        with(|c| {
            let value = value as f64;
            c.app().set_volume(value as f32);
            c.command(Command::Volume { value });
        })
    });
    app.on_toggle_like(|| {
        with(|c| {
            if let Some((video_id, status)) = c.player.toggled_like() {
                c.command(Command::Like { video_id, status });
            }
        })
    });
    let weak = window.as_weak();
    window.on_drag(move || {
        if let Some(window) = weak.upgrade() {
            window.window().with_winit_window(|w| {
                let _ = w.drag_window();
            });
        }
    });
    window.on_toggle_size(|| with(|c| c.toggle_size()));
    window.on_dismiss(quit);
}

impl Controller {
    fn app(&self) -> App<'_> {
        App::get(&self.window)
    }

    /// The state shows whether it worked, so nobody waits for the answer.
    fn command(&self, command: Command) {
        self.host.send(1, command);
    }

    fn on_event(&mut self, event: Event) {
        match event {
            Event::Connected => self.app().set_connected(true),
            Event::Lost => {
                let mut state = self.player.state.clone();
                state.playing = false;
                self.player.update(&App::get(&self.window), state);
                self.app().set_connected(false);
                wave::set_process(None);
                self.show_theme();
            }
            Event::Refused => quit(),
            Event::Message(message) => match *message {
                Message::State(state) => {
                    self.player.update(&App::get(&self.window), state);
                    self.show_theme();
                }
                Message::Theme(theme) => {
                    self.look = theme;
                    looks::show_on(&Look::get(&self.window), &self.look);
                    desktop::set_opacity(self.window.window(), self.look.widget.opacity);
                    let zoom = Some(self.look.widget.size);
                    if self.settings.zoom.unwrap_or(100) != self.look.widget.size {
                        self.resize(|s| s.zoom = zoom);
                    }
                    self.show_theme();
                }
                Message::Sound(process) => wave::set_process(process),
                Message::Language(chosen) => {
                    language::show(&self.app(), chosen);
                    self.player.show_position(&self.app());
                }
                Message::Focus => raise(self.window.window()),
                Message::Close => quit(),
                Message::Queue(_) | Message::Preset(_) | Message::Reply { .. } => {}
            },
        }
    }

    fn show_theme(&self) {
        let palette = Palette::new(&self.look, self.player.color);
        palette.apply(&Theme::get(&self.window), &self.look);
        wave::set_look(&self.look.wave, palette.wave);
        wave::update(self.player.state.playing, self.look.wave.widget);
    }

    fn toggle_size(&mut self) {
        self.resize(|s| s.medium = !s.medium);
        self.window.set_medium(self.settings.medium);
    }

    /// Moves the window so that it grows in the right direction. The size itself
    /// follows from what it shows.
    fn resize(&mut self, change: impl FnOnce(&mut Settings)) {
        let old = self.settings.size();
        change(&mut self.settings);
        let new = self.settings.size();
        let Some(position) = self
            .window
            .window()
            .with_winit_window(|w| w.outer_position().ok())
            .flatten()
        else {
            return;
        };
        // Grow away from the edge of the screen it sits at.
        let center = position.y + old.height / 2;
        if let Some(area) = desktop::screen_at(position.x + old.width / 2, center) {
            let mut target = position;
            if center > (area.top + area.bottom) / 2 {
                target.y += old.height - new.height;
            }
            let target = desktop::inside(&area, target, new);
            self.window
                .window()
                .with_winit_window(|w| w.set_outer_position(target));
            self.settings.position = Some((target.x, target.y));
        }
        self.settings.save();
    }

    fn moved(&mut self, position: PhysicalPosition<i32>) {
        self.settings.position = Some((position.x, position.y));
        // Many of these arrive during a move.
        self.save
            .start(TimerMode::SingleShot, Duration::from_secs(1), || {
                with(|c| c.settings.save());
            });
    }
}
