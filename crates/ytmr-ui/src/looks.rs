//! Shows the theme in use and turns edits into themes for the host.

use slint::{Color, ComponentHandle, Global, Image, ModelRc, SharedString, VecModel, Weak};
use ytmr_core::{
    language::texts,
    store::{self, Stored},
    theme::{Backdrop, Controls, Layout, Progress, Shape, Theme, WaveColor, WaveStyle},
};

use crate::{
    Look, MainWindow, ThemeCard, artwork, desktop,
    palette::{self, Palette},
    pictures,
    style::{at, index_of},
    wave,
};

// In the order the page numbers them.
const LAYOUTS: [Layout; 5] = [
    Layout::Cover,
    Layout::Vinyl,
    Layout::Cassette,
    Layout::Minimal,
    Layout::Lyrics,
];
const CONTROLS: [Controls; 3] = [Controls::Left, Controls::Center, Controls::Right];
const BACKDROPS: [Backdrop; 5] = [
    Backdrop::Glow,
    Backdrop::Plain,
    Backdrop::Gradient,
    Backdrop::Cover,
    Backdrop::Picture,
];
const SHAPES: [Shape; 3] = [Shape::Rounded, Shape::Square, Shape::Round];
const PROGRESS: [Progress; 3] = [Progress::Thin, Progress::Thick, Progress::Wavy];
const WAVES: [WaveStyle; 5] = [
    WaveStyle::Flow,
    WaveStyle::Bars,
    WaveStyle::Mirror,
    WaveStyle::Line,
    WaveStyle::Ring,
];
const WAVE_COLORS: [WaveColor; 3] = [WaveColor::Accent, WaveColor::Two, WaveColor::Cover];

/// Offered before anything is searched for.
const FONTS: [&str; 6] = [
    "Segoe UI",
    "Cambria",
    "Consolas",
    "Bahnschrift",
    "Verdana",
    "Georgia",
];
const FONTS_SHOWN: usize = 12;

/// Ties every part of a theme to its property in the UI, for both directions.
macro_rules! bind {
    ($(
        $group:ident.$part:ident: $kind:ident $($all:ident)? = $set:ident, $get:ident;
    )*) => {
        /// Shows all of a theme, in either window.
        pub fn show_on(look: &Look, theme: &Theme) {
            $( bind!(@show look, theme.$group.$part, $kind $($all)?, $set); )*
        }

        fn read_from(look: &Look, theme: &mut Theme) {
            $( bind!(@read look, theme.$group.$part, $kind $($all)?, $get); )*
        }
    };
    (@show $look:ident, $part:expr, text, $set:ident) => { $look.$set($part.as_str().into()) };
    (@show $look:ident, $part:expr, number, $set:ident) => { $look.$set($part as f32) };
    (@show $look:ident, $part:expr, flag, $set:ident) => { $look.$set($part) };
    (@show $look:ident, $part:expr, one $all:ident, $set:ident) => { $look.$set(index_of(&$all, &$part)) };
    (@read $look:ident, $part:expr, text, $get:ident) => { $part = $look.$get().trim().into() };
    (@read $look:ident, $part:expr, number, $get:ident) => { $part = $look.$get().round() as u32 };
    (@read $look:ident, $part:expr, flag, $get:ident) => { $part = $look.$get() };
    (@read $look:ident, $part:expr, one $all:ident, $get:ident) => { $part = at(&$all, $look.$get()) };
}

bind! {
    colors.accent: text = set_accent, get_accent;
    colors.second: text = set_second, get_second;
    colors.background: text = set_background, get_background;
    colors.text: text = set_text, get_text;

    background.kind: one BACKDROPS = set_backdrop, get_backdrop;
    background.second: text = set_fade, get_fade;
    background.angle: number = set_angle, get_angle;
    background.picture: text = set_picture, get_picture;
    background.blur: number = set_blur, get_blur;
    background.dim: number = set_dim, get_dim;
    background.everywhere: flag = set_everywhere, get_everywhere;

    text.font: text = set_font, get_font;
    text.size: number = set_text_size, get_text_size;

    player.layout: one LAYOUTS = set_layout, get_layout;
    player.controls: one CONTROLS = set_controls, get_controls;
    player.cover_size: number = set_cover_size, get_cover_size;
    player.cover_shape: one SHAPES = set_cover_shape, get_cover_shape;
    player.progress: one PROGRESS = set_progress, get_progress;
    player.button_size: number = set_button_size, get_button_size;
    player.shuffle: flag = set_shuffle, get_shuffle;
    player.repeat: flag = set_repeat, get_repeat;
    player.like: flag = set_like, get_like;
    player.timer: flag = set_timer, get_timer;
    player.volume: flag = set_volume, get_volume;
    player.queue: flag = set_queue, get_queue;

    wave.player: flag = set_wave_player, get_wave_player;
    wave.bar: flag = set_wave_bar, get_wave_bar;
    wave.widget: flag = set_wave_widget, get_wave_widget;
    wave.style: one WAVES = set_wave_style, get_wave_style;
    wave.color: one WAVE_COLORS = set_wave_color, get_wave_color;
    wave.sensitivity: number = set_sensitivity, get_sensitivity;
    wave.height: number = set_wave_height, get_wave_height;
    wave.smooth: number = set_smooth, get_smooth;
    wave.opacity: number = set_wave_opacity, get_wave_opacity;

    window.radius: number = set_radius, get_radius;
    window.icons_only: flag = set_icons_only, get_icons_only;
    window.compact_bar: flag = set_compact_bar, get_compact_bar;

    widget.opacity: number = set_widget_opacity, get_widget_opacity;
    widget.size: number = set_widget_size, get_widget_size;
}

/// Everything that is drawn in Rust, for either window.
pub fn bind_drawings(look: &Look, waves: &crate::Waves) {
    look.on_record(|size| artwork::record(pixels(size)));
    look.on_tonearm(|size, playing| artwork::tonearm(pixels(size), playing));
    look.on_reel(|size, angle| artwork::reel(pixels(size), angle));
    look.on_label(|url, size, angle, _| {
        if url.is_empty() {
            return Image::default();
        }
        let size = pixels(size);
        artwork::label(&pictures::get(&url, size), size, angle)
    });
    look.on_squiggle(wave::squiggle);
    look.on_scene(|source, width, height, blur, _| {
        // Before the first layout there is no size yet.
        if width < 1 || height < 1 {
            return Image::default();
        }
        let blur = blur.clamp(0, 100) as u32;
        pictures::background(&source, pixels(width), pixels(height), blur)
    });
    look.on_small_scene(|source, width, height, blur, _| {
        if width < 1 || height < 1 {
            return Image::default();
        }
        let blur = blur.clamp(0, 100) as u32;
        pictures::small_background(&source, pixels(width), pixels(height), blur)
    });
    look.on_hex(|color| palette::hex(color).into());
    waves.on_draw(|style, width, height, _| wave::draw(style, width, height));
    waves.on_still(|style, width, height, from, to, opacity, tall| {
        wave::still(style, (width, height), [from, to], opacity, tall)
    });
}

/// Sizes come from layout, which may briefly be zero or absurd.
fn pixels(size: i32) -> u32 {
    size.clamp(0, 5000) as u32
}

fn layout_name(layout: Layout) -> &'static str {
    let t = texts();
    match layout {
        Layout::Cover => t.cover,
        Layout::Vinyl => t.vinyl,
        Layout::Cassette => t.cassette,
        Layout::Minimal => t.minimal,
        Layout::Lyrics => t.lyrics,
    }
}

/// What a card shows of a theme while a cover of this color is there.
fn card(theme: &Theme, cover: Option<Color>) -> ThemeCard {
    let colors = Palette::new(theme, cover);
    let Theme {
        background,
        player,
        wave,
        ..
    } = theme;
    ThemeCard {
        name: store::title(&theme.name).into(),
        layout: layout_name(player.layout).into(),

        accent: colors.accent,
        on_accent: colors.on_accent,
        background: colors.background,
        fade: colors.fade,
        text: colors.text,
        font: theme.text.font.as_str().into(),
        radius: theme.window.radius as f32,

        backdrop: index_of(&BACKDROPS, &background.kind),
        angle: background.angle as f32,
        picture: background.picture.as_str().into(),
        blur: background.blur as f32,
        dim: background.dim as f32,

        kind: index_of(&LAYOUTS, &player.layout),
        controls: index_of(&CONTROLS, &player.controls),
        cover_size: player.cover_size as f32,
        shape: index_of(&SHAPES, &player.cover_shape),
        progress: index_of(&PROGRESS, &player.progress),

        wave: if wave.player {
            index_of(&WAVES, &wave.style)
        } else {
            -1
        },
        wave_from: colors.wave[0],
        wave_to: colors.wave[1],
        wave_height: wave.height as f32,
        wave_opacity: wave.opacity as f32,
    }
}

pub struct Looks {
    window: Weak<MainWindow>,
    all: Vec<Theme>,
    /// What the page shows, saved or not.
    pub draft: Theme,
    /// The main color of the cover, for themes that take theirs from it.
    cover: Option<Color>,
    /// Read from Windows when they are first needed.
    fonts: Vec<String>,
}

impl Looks {
    pub fn new(window: &MainWindow) -> Self {
        let looks = Self {
            window: window.as_weak(),
            all: Theme::bundled(),
            draft: Theme::default(),
            cover: None,
            fonts: Vec::new(),
        };
        looks.show();
        looks
    }

    pub fn set_all(&mut self, all: Vec<Theme>) {
        self.all = all;
        self.show();
    }

    pub fn set_current(&mut self, theme: Theme) {
        if self.draft != theme {
            self.draft = theme;
            self.show();
        }
    }

    pub fn set_cover(&mut self, color: Option<Color>) {
        if self.cover != color {
            self.cover = color;
            self.show_cards();
        }
    }

    pub fn name_at(&self, index: usize) -> Option<String> {
        self.all.get(index).map(|t| t.name.clone())
    }

    /// Call again when the language changed.
    pub fn show(&self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let look = Look::get(&window);
        show_on(&look, &self.draft);
        let title = store::title(&self.draft.name);
        if look.get_name() != title {
            look.set_new_name(title.into());
        }
        look.set_name(title.into());
        self.show_cards();
        self.show_status();
    }

    fn show_cards(&self) {
        if let Some(window) = self.window.upgrade() {
            let cards = self.all.iter().map(|theme| card(theme, self.cover));
            let cards = ModelRc::new(VecModel::from_iter(cards));
            Look::get(&window).set_themes(cards);
        }
    }

    fn show_status(&self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let look = Look::get(&window);
        let saved = self.all.iter().position(|t| t.name == self.draft.name);
        look.set_current(saved.map_or(-1, |i| i as i32));
        look.set_changed(saved.is_none_or(|i| self.all[i] != self.draft));
        let bundled = Theme::bundled()
            .into_iter()
            .find(|t| t.name == self.draft.name);
        look.set_delete_text(
            match (bundled, saved) {
                (Some(bundled), Some(i)) if self.all[i] != bundled => texts().restore_style,
                (None, Some(_)) => texts().delete_style,
                _ => "",
            }
            .into(),
        );
    }

    /// Takes over what the user changed on the page.
    pub fn read(&mut self) {
        if let Some(window) = self.window.upgrade() {
            read_from(&Look::get(&window), &mut self.draft);
            self.show_status();
        }
    }

    /// Offers fonts that fit what was typed, or a few common ones.
    pub fn search_fonts(&mut self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        if self.fonts.is_empty() {
            self.fonts = desktop::fonts();
        }
        let look = Look::get(&window);
        let wanted = look.get_font_search().trim().to_lowercase();
        let found: Vec<SharedString> = if wanted.is_empty() {
            FONTS
                .into_iter()
                .filter(|f| self.fonts.iter().any(|own| own == f))
                .map(Into::into)
                .collect()
        } else {
            let mut found: Vec<_> = self
                .fonts
                .iter()
                .filter(|f| f.to_lowercase().contains(&wanted))
                .collect();
            // Those that start with it are the likelier ones.
            found.sort_by_key(|f| !f.to_lowercase().starts_with(&wanted));
            found
                .into_iter()
                .take(FONTS_SHOWN)
                .map(|f| f.as_str().into())
                .collect()
        };
        look.set_fonts(ModelRc::new(VecModel::from(found)));
    }
}
