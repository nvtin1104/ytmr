//! Controller of the floating widget. Lives on the UI thread.

use std::{cell::RefCell, collections::BTreeMap, fs, path::PathBuf, time::Duration};

use serde::{Deserialize, Serialize};
#[cfg(windows)]
use slint::winit_030::winit::platform::windows::{WindowAttributesExtWindows, WindowExtWindows};
use slint::{
    ComponentHandle, Global, LogicalSize, Timer, TimerMode,
    winit_030::{
        EventResult, WinitWindowAccessor,
        winit::{
            dpi::{PhysicalPosition, PhysicalSize},
            event::WindowEvent,
        },
    },
};
use ytmr_core::{
    paths,
    protocol::{Command, Message, Role},
    store,
    widget::{self, WidgetStyle, clamp_size},
};

use crate::{
    App, Look, Waves, WidgetLook, WidgetWindow, desktop, language,
    link::{self, Event, Host},
    looks, pictures,
    player::Player,
    quit, raise, wave, widgets,
};

/// Logical, as the user sees it.
type Size = (u32, u32);

/// What the user did to the window. Kept here and not by the host, which only
/// knows how the styles look.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    /// Top left corner in physical pixels.
    position: Option<(i32, i32)>,
    /// Where the user dragged the edges to, by name of the style.
    sizes: BTreeMap<String, Size>,
}

fn settings_file() -> Option<PathBuf> {
    Some(paths::config_dir()?.join("widget.toml"))
}

fn original(style: &WidgetStyle) -> Size {
    (style.window.width, style.window.height)
}

fn physical((width, height): Size, scale: f64) -> PhysicalSize<i32> {
    let pixels = |v: u32| (f64::from(v) * scale).round() as i32;
    PhysicalSize::new(pixels(width), pixels(height))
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

    fn size(&self, style: &WidgetStyle) -> Size {
        let (width, height) = self
            .sizes
            .get(&style.name)
            .copied()
            .unwrap_or(original(style));
        clamp_size(width, height)
    }

    fn set_size(&mut self, style: &WidgetStyle, size: Size) {
        if size == original(style) {
            self.sizes.remove(&style.name);
        } else {
            self.sizes.insert(style.name.clone(), size);
        }
    }

    /// Where it was, or the bottom right corner if that is off screen now.
    fn start(&self, size: Size) -> PhysicalPosition<i32> {
        if let Some((x, y)) = self.position {
            let size = physical(size, desktop::scale_at(x, y));
            if let Some(area) = desktop::screen_at(x + size.width / 2, y + size.height / 2) {
                return desktop::inside(&area, PhysicalPosition::new(x, y), size);
            }
        }
        let area = desktop::work_area();
        let size = physical(size, desktop::scale());
        let margin = (16.0 * desktop::scale()) as i32;
        PhysicalPosition::new(
            area.right - size.width - margin,
            area.bottom - size.height - margin,
        )
    }
}

/// Where a window goes when its size changes, away from the edges of the screen
/// it is nearest to.
fn grown(
    area: &desktop::Area,
    position: PhysicalPosition<i32>,
    old: PhysicalSize<i32>,
    new: PhysicalSize<i32>,
) -> PhysicalPosition<i32> {
    let mut target = position;
    if position.x + old.width / 2 > (area.left + area.right) / 2 {
        target.x += old.width - new.width;
    }
    if position.y + old.height / 2 > (area.top + area.bottom) / 2 {
        target.y += old.height - new.height;
    }
    desktop::inside(area, target, new)
}

/// The style in use, before the host is there to ask.
fn style_from_disk() -> WidgetStyle {
    let folder = paths::config_dir().unwrap_or_default().join(widget::FOLDER);
    let name = ytmr_core::settings::Settings::load().widget;
    store::pick(store::load_all(&folder), &name)
}

struct Controller {
    window: WidgetWindow,
    host: Host,
    player: Player,
    style: Box<WidgetStyle>,
    settings: Settings,
    save: Timer,
    /// Runs while the size keeps changing.
    settle: Timer,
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
    let style = style_from_disk();
    let size = settings.size(&style);
    let position = settings.start(size);
    #[cfg(windows)]
    let corners = desktop::corners(style.window.radius);
    desktop::select_backend(move |attributes| {
        let attributes = attributes.with_position(position);
        #[cfg(windows)]
        let attributes = attributes
            .with_skip_taskbar(true)
            .with_corner_preference(corners);
        attributes
    })?;
    let window = WidgetWindow::new()?;
    crate::Icons::get(&window).set_linux(cfg!(target_os = "linux"));
    language::start(&App::get(&window));
    WidgetLook::get(&window).set_shown(widgets::card(&style, None));
    window
        .window()
        .set_size(LogicalSize::new(size.0 as f32, size.1 as f32));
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
            c.show_style();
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
        match *event {
            WindowEvent::Moved(position) => with(|c| c.moved(position)),
            WindowEvent::Resized(size) => with(|c| c.resized(size)),
            _ => {}
        }
        EventResult::Propagate
    });
    desktop::set_opacity(window.window(), style.window.opacity);
    CONTROLLER.set(Some(Controller {
        window,
        host,
        player: Player::default(),
        style: style.into(),
        settings,
        save: Timer::default(),
        settle: Timer::default(),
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
    window.on_original_size(|| with(|c| c.original_size()));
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
            Event::Connected => {}
            Event::Lost => {
                let mut state = self.player.state.clone();
                state.playing = false;
                self.player.update(&App::get(&self.window), state);
                wave::set_process(None);
                self.show_style();
            }
            Event::Refused => quit(),
            Event::Message(message) => match *message {
                Message::State(state) => {
                    self.player.update(&App::get(&self.window), state);
                    self.show_style();
                }
                Message::Widget(style) => self.use_style(style),
                Message::Sound(process) => wave::set_process(process),
                #[cfg(target_os = "linux")]
                Message::Spectrum(bands) => crate::audio::Listener::receive(bands),
                Message::Language(chosen) => {
                    language::show(&self.app(), chosen);
                    self.player.show_position(&self.app());
                }
                Message::Focus => raise(self.window.window()),
                Message::Close => quit(),
                Message::Queue(_)
                | Message::Preset(_)
                | Message::Theme(_)
                | Message::Reply { .. } => {}
            },
        }
    }

    fn show_style(&self) {
        let card = widgets::card(&self.style, self.player.color);
        wave::set_look(&(&self.style.wave).into(), [card.wave_from, card.wave_to]);
        wave::update(self.player.state.playing, self.style.wave.show);
        WidgetLook::get(&self.window).set_shown(card);
    }

    fn use_style(&mut self, style: Box<WidgetStyle>) {
        let old = std::mem::replace(&mut self.style, style);
        let window = &self.style.window;
        desktop::set_opacity(self.window.window(), window.opacity);
        #[cfg(windows)]
        self.window.window().with_winit_window(|w| {
            w.set_corner_preference(desktop::corners(window.radius));
        });
        // Whoever changes the original size wants to see it.
        if old.name == self.style.name && original(&old) != original(&self.style) {
            self.settings.sizes.remove(&self.style.name);
        }
        self.resize();
        self.show_style();
    }

    fn original_size(&mut self) {
        self.settings.sizes.remove(&self.style.name);
        self.resize();
    }

    /// Gives the window the size its style should have.
    fn resize(&mut self) {
        let window = self.window.window();
        let new = physical(
            self.settings.size(&self.style),
            window.scale_factor().into(),
        );
        let old = window.size();
        let old = PhysicalSize::new(old.width as i32, old.height as i32);
        if new == old {
            return;
        }
        let position = window.with_winit_window(|w| w.outer_position().ok());
        if let Some(position) = position.flatten()
            && let Some(area) =
                desktop::screen_at(position.x + old.width / 2, position.y + old.height / 2)
        {
            let target = grown(&area, position, old, new);
            window.with_winit_window(|w| w.set_outer_position(target));
            self.settings.position = Some((target.x, target.y));
        }
        window.set_size(slint::PhysicalSize::new(
            new.width as u32,
            new.height as u32,
        ));
        self.save_later();
    }

    /// The user drags an edge, or `resize` had its way.
    fn resized(&mut self, size: PhysicalSize<u32>) {
        // Minimized windows have none.
        if size.width == 0 || size.height == 0 {
            return;
        }
        let size = size.to_logical::<f64>(self.window.window().scale_factor().into());
        let size = clamp_size(size.width.round() as u32, size.height.round() as u32);
        self.settings.set_size(&self.style, size);
        self.save_later();
        // Every size needs pictures of its own, so wait for the last one.
        pictures::pause(true);
        self.settle
            .start(TimerMode::SingleShot, Duration::from_millis(250), || {
                pictures::pause(false);
            });
    }

    fn moved(&mut self, position: PhysicalPosition<i32>) {
        self.settings.position = Some((position.x, position.y));
        self.save_later();
    }

    /// Many changes arrive during a move.
    fn save_later(&mut self) {
        self.save
            .start(TimerMode::SingleShot, Duration::from_secs(1), || {
                with(|c| c.settings.save());
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_has_its_own_size() {
        let text = "position = [3, 4]\nmedium = true\nzoom = 150\n";
        let mut settings: Settings = toml::from_str(text).unwrap();
        assert_eq!(settings.position, Some((3, 4)));
        let mut style = WidgetStyle::default();
        assert_eq!(settings.size(&style), (320, 64));
        settings.set_size(&style, (400, 100));
        let text = toml::to_string(&settings).unwrap();
        assert!(toml::from_str::<Settings>(&text).unwrap() == settings);
        assert_eq!(settings.size(&style), (400, 100));

        style.name = "Của tôi".into();
        assert_eq!(settings.size(&style), (320, 64));
        settings.sizes.insert(style.name.clone(), (9999, 1));
        assert_eq!(settings.size(&style), (640, 56));
        // Back at the original there is nothing to remember.
        settings.set_size(&style, (320, 64));
        assert_eq!(settings.sizes.len(), 1);
    }

    #[test]
    fn grows_away_from_the_edge() {
        let area = desktop::Area {
            left: 0,
            top: 0,
            right: 1000,
            bottom: 700,
        };
        let (small, large) = (PhysicalSize::new(300, 100), PhysicalSize::new(400, 300));
        let put = |x, y| {
            let target = grown(&area, PhysicalPosition::new(x, y), small, large);
            (target.x, target.y)
        };
        assert_eq!(put(10, 10), (10, 10));
        assert_eq!(put(690, 590), (590, 390));
        // Never off the screen, even from the middle of it.
        assert_eq!(put(349, 290), (349, 290));
        assert_eq!(put(-50, 650), (0, 400));
    }
}
