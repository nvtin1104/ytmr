//! Draws both windows into pictures, without showing anything on the screen.
//! `YTMR_SNAPSHOTS` names the folder to put them in; run with `--ignored`.

use std::{path::PathBuf, rc::Rc, time::Duration};

use image::{Rgb, RgbImage};
use slint::{
    ComponentHandle, Global, ModelRc, PhysicalSize, Rgb8Pixel, SharedPixelBuffer, VecModel,
    platform::{
        Platform, PlatformError, WindowAdapter, WindowEvent,
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
    },
};
use ytmr_core::{
    language::Language,
    model::{PlayerState, Track},
    store::Stored,
    theme::{Backdrop, Layout, Progress, Shape, Theme, WaveColor, WaveStyle},
};

use crate::{
    App, Item, Look, MainWindow, Section, Theme as Colors, Waves, WidgetWindow,
    audio::BANDS,
    looks::{self, Looks},
    palette::Palette,
    pictures,
    player::Player,
    style::Styles,
    wave,
};

struct Paper;

thread_local! {
    static LAST: std::cell::RefCell<Option<Rc<MinimalSoftwareWindow>>> = const { std::cell::RefCell::new(None) };
}

impl Platform for Paper {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        LAST.set(Some(window.clone()));
        Ok(window)
    }
}

const COVER: &str = "https://example.com/cover";

/// Something colorful with recognizable corners.
fn cover() -> RgbImage {
    RgbImage::from_fn(400, 400, |x, y| {
        let (fx, fy) = (x as f32 / 400.0, y as f32 / 400.0);
        let ring = ((fx - 0.5).hypot(fy - 0.4) * 40.0).sin() * 0.5 + 0.5;
        Rgb([
            (240.0 * (1.0 - fy) + 20.0 * ring) as u8,
            (70.0 + 110.0 * fx * ring) as u8,
            (90.0 + 150.0 * fy) as u8,
        ])
    })
}

struct Studio {
    folder: PathBuf,
    adapter: Rc<MinimalSoftwareWindow>,
    size: (u32, u32),
    /// Tells the window that pictures did.
    arrived: Box<dyn Fn()>,
}

impl Studio {
    fn resize(&mut self, width: u32, height: u32, scale: f32) {
        self.size = (width, height);
        self.adapter
            .dispatch_event(WindowEvent::ScaleFactorChanged {
                scale_factor: scale,
            });
        self.adapter.set_size(PhysicalSize::new(width, height));
    }

    fn take(&self, name: &str) {
        let (width, height) = self.size;
        let mut pixels = SharedPixelBuffer::<Rgb8Pixel>::new(width, height);
        for _ in 0..2 {
            slint::platform::update_timers_and_animations();
            self.adapter.request_redraw();
            self.adapter.draw_if_needed(|renderer| {
                renderer.render(pixels.make_mut_slice(), width as usize);
            });
            // Covers are missing in the first round, which finds out their size.
            for wanted in pictures::wanted() {
                pictures::pretend(COVER, wanted, &cover());
            }
            (self.arrived)();
        }
        let picture = RgbImage::from_raw(width, height, pixels.as_bytes().to_vec()).unwrap();
        picture
            .save(self.folder.join(format!("{name}.png")))
            .unwrap();
    }
}

fn state() -> PlayerState {
    PlayerState {
        signed_in: true,
        ready: true,
        track: Some(Track {
            video_id: "x".into(),
            title: "A Rather Long Title of a Song (Remastered)".into(),
            artist: "Somebody & The Others".into(),
            thumbnail: Some(COVER.into()),
            length: "3:34".into(),
        }),
        position: 83.0,
        duration: 214.0,
        ..Default::default()
    }
}

fn sound() -> [f32; BANDS] {
    std::array::from_fn(|i| {
        let x = i as f32;
        (0.75 - 0.010 * x + 0.22 * (x * 1.3).sin() + 0.12 * (x * 3.7).cos()).clamp(0.05, 1.0)
    })
}

fn dress(theme: &Theme, colors: &Colors, player: &Player) {
    let palette = Palette::new(theme, player.color);
    palette.apply(colors, theme);
    wave::set_look(&theme.wave, palette.wave);
    wave::set_sound(sound(), 1.7);
}

#[test]
#[ignore = "only makes pictures to look at"]
fn take_all() {
    let folder = PathBuf::from(std::env::var_os("YTMR_SNAPSHOTS").unwrap());
    slint::platform::set_platform(Box::new(Paper)).unwrap();
    pictures::start(64 * 1024 * 1024, 0, || {});
    wave::start(Duration::from_millis(33), || {});

    let window = MainWindow::new().unwrap();
    let mut studio = Studio {
        folder,
        adapter: LAST.take().unwrap(),
        size: (0, 0),
        arrived: Box::new({
            let window = window.as_weak();
            move || {
                let window = window.unwrap();
                let app = App::get(&window);
                app.set_pictures(app.get_pictures() + 1);
            }
        }),
    };
    let app = App::get(&window);
    app.on_picture(|url, size, _| pictures::get(&url, size.max(1) as u32));
    looks::bind_drawings(&Look::get(&window), &Waves::get(&window));
    let styles = Styles::new(&window);
    let mut looks = Looks::new(&window);
    looks.search_fonts();
    let speak = |language| crate::language::show(&App::get(&window), Some(language));
    app.set_languages(ModelRc::new(VecModel::from(vec!["x".into()])));
    speak(Language::Vi);
    styles.show();
    window.show().unwrap();

    pictures::get(COVER, 48);
    pictures::pretend(COVER, (48, 48, None), &cover());
    let mut player = Player::default();
    player.update(&app, state());
    app.set_queue(ModelRc::new(VecModel::from(vec![Item::default()])));
    studio.resize(1120, 690, 1.0);

    let mut show = |theme: &Theme| {
        looks.set_current(theme.clone());
        dress(theme, &Colors::get(&window), &player);
        looks.show();
    };
    for theme in Theme::bundled() {
        show(&theme);
        app.set_section(Section::Player);
        studio.take(&format!("player {}", theme.name));
    }
    // Every layout with every wave.
    for layout in [
        Layout::Cover,
        Layout::Vinyl,
        Layout::Cassette,
        Layout::Minimal,
        Layout::Lyrics,
    ] {
        for style in [
            WaveStyle::Flow,
            WaveStyle::Bars,
            WaveStyle::Mirror,
            WaveStyle::Line,
            WaveStyle::Ring,
        ] {
            let mut theme = Theme::default();
            theme.player.layout = layout;
            theme.wave.style = style;
            theme.wave.player = true;
            show(&theme);
            studio.take(&format!("wave {layout:?} {style:?}"));
        }
    }

    let mut busy = Theme::default();
    busy.wave.player = true;
    busy.wave.bar = true;
    busy.wave.color = WaveColor::Two;
    busy.wave.style = WaveStyle::Bars;
    busy.player.progress = Progress::Wavy;
    busy.player.cover_shape = Shape::Round;
    busy.background.kind = Backdrop::Cover;
    busy.background.everywhere = true;
    show(&busy);
    app.set_section(Section::Look);
    studio.take("look");
    app.set_section(Section::Style);
    studio.take("style");
    app.set_section(Section::Account);
    studio.take("account unknown");
    app.set_account_known(true);
    app.set_account_name("Somebody".into());
    app.set_account_detail("@somebody".into());
    app.set_account_picture(COVER.into());
    studio.take("account");
    app.set_signed_in(false);
    studio.take("account signed out");
    app.set_signed_in(true);
    for (name, language) in [("es", Language::Es), ("ja", Language::Ja)] {
        speak(language);
        show(&busy);
        styles.show();
        studio.resize(900, 560, 1.0);
        app.set_section(Section::Look);
        studio.take(&format!("small look {name}"));
        app.set_section(Section::Style);
        studio.take(&format!("small style {name}"));
        app.set_section(Section::Account);
        studio.take(&format!("small account {name}"));
        // Tall enough to see all settings at once.
        studio.resize(900, 3000, 1.0);
        app.set_section(Section::Look);
        studio.take(&format!("long look {name}"));
    }
    speak(Language::Vi);
    styles.show();
    studio.resize(1120, 690, 1.0);
    busy.window.icons_only = true;
    busy.window.compact_bar = true;
    busy.text.size = 120;
    busy.player.button_size = 130;
    show(&busy);
    app.set_section(Section::Look);
    studio.take("compact");
    app.set_section(Section::Player);
    studio.take("compact player");
    window.hide().unwrap();

    let widget = WidgetWindow::new().unwrap();
    studio.adapter = LAST.take().unwrap();
    studio.arrived = Box::new({
        let widget = widget.as_weak();
        move || {
            let widget = widget.unwrap();
            let app = App::get(&widget);
            app.set_pictures(app.get_pictures() + 1);
        }
    });
    let app = App::get(&widget);
    app.on_picture(|url, size, _| pictures::get(&url, size.max(1) as u32));
    looks::bind_drawings(&Look::get(&widget), &Waves::get(&widget));
    player.update(&app, state());
    widget.show().unwrap();
    for (name, size, kind) in [
        ("small", 100, Backdrop::Glow),
        ("large", 150, Backdrop::Cover),
    ] {
        for medium in [false, true] {
            busy.widget.size = size;
            busy.background.kind = kind;
            busy.wave.widget = true;
            busy.wave.style = WaveStyle::Flow;
            busy.text.size = 100;
            widget.set_medium(medium);
            looks::show_on(&Look::get(&widget), &busy);
            dress(&busy, &Colors::get(&widget), &player);
            let height = if medium { 136 } else { 64 };
            studio.resize(320 * size / 100, height * size / 100, 1.0);
            studio.take(&format!("widget {name} {medium}"));
        }
    }
}

/// How long a frame of each kind takes. Only means something with `--release`.
#[test]
#[ignore = "only prints numbers"]
fn time_waves() {
    slint::platform::set_platform(Box::new(Paper)).unwrap();
    pictures::start(64 * 1024 * 1024, 0, || {});
    wave::start(Duration::from_millis(33), || {});
    let window = MainWindow::new().unwrap();
    let adapter = LAST.take().unwrap();
    let app = App::get(&window);
    app.on_picture(|url, size, _| pictures::get(&url, size.max(1) as u32));
    looks::bind_drawings(&Look::get(&window), &Waves::get(&window));
    window.show().unwrap();
    let mut player = Player::default();
    player.update(&app, state());
    app.set_section(Section::Player);
    let (width, height) = (1680, 1035);
    adapter.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: 1.5 });
    adapter.set_size(PhysicalSize::new(width, height));
    let mut pixels = SharedPixelBuffer::<Rgb8Pixel>::new(width, height);
    for theme in Theme::bundled().iter().filter(|t| t.wave.player) {
        looks::show_on(&Look::get(&window), theme);
        dress(theme, &Colors::get(&window), &player);
        for reused in [
            RepaintBufferType::NewBuffer,
            RepaintBufferType::ReusedBuffer,
        ] {
            let (mut total, mut area) = (0, 0);
            for i in 0..60 {
                wave::set_sound(sound().map(|b| b * (0.9 + (i % 7) as f32 * 0.01)), i as f32);
                let waves = Waves::get(&window);
                waves.set_frame(waves.get_frame() + 1);
                let start = std::time::Instant::now();
                adapter.draw_if_needed(|renderer| {
                    renderer.set_repaint_buffer_type(reused);
                    let part = renderer.render(pixels.make_mut_slice(), width as usize);
                    let size = part.bounding_box_size();
                    area = size.width * size.height;
                });
                for wanted in pictures::wanted() {
                    pictures::pretend(COVER, wanted, &cover());
                }
                if i >= 10 {
                    total += start.elapsed().as_micros();
                }
            }
            println!(
                "{} {reused:?}: {} us, {area} pixels",
                theme.name,
                total / 50
            );
        }
        let start = std::time::Instant::now();
        for _ in 0..50 {
            wave::draw(0, 1380, 372);
        }
        println!("  flow alone {} us", start.elapsed().as_micros() / 50);
    }
}
