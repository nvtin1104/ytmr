//! Shows the style of the floating widget in use and turns edits into styles for
//! the host. Also what the widget itself shows of a style.

use slint::{Color, ComponentHandle, Global, ModelRc, VecModel, Weak};
use ytmr_core::{
    store::{self, Stored},
    widget::{Layout, WidgetStyle},
};

use crate::{
    MainWindow, WidgetCard, WidgetLook,
    looks::{BACKDROPS, PROGRESS, SHAPES, WAVE_COLORS, WAVES, bind},
    palette::Palette,
    style::{delete_text, index_of},
};

// In the order the page numbers them.
const LAYOUTS: [Layout; 4] = [
    Layout::Cover,
    Layout::Vinyl,
    Layout::Minimal,
    Layout::Backdrop,
];

bind! {
    WidgetLook, WidgetStyle:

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

    text.font: text = set_font, get_font;
    text.size: number = set_text_size, get_text_size;

    player.cover_shape: one SHAPES = set_cover_shape, get_cover_shape;
    player.progress: one PROGRESS = set_progress, get_progress;
    player.skip: flag = set_skip, get_skip;
    player.like: flag = set_like, get_like;
    player.time: flag = set_time, get_time;

    wave.show: flag = set_wave, get_wave;
    wave.style: one WAVES = set_wave_style, get_wave_style;
    wave.color: one WAVE_COLORS = set_wave_color, get_wave_color;
    wave.sensitivity: number = set_sensitivity, get_sensitivity;
    wave.height: number = set_wave_height, get_wave_height;
    wave.smooth: number = set_smooth, get_smooth;
    wave.opacity: number = set_wave_opacity, get_wave_opacity;

    window.width: number = set_width, get_width;
    window.height: number = set_height, get_height;
    window.radius: number = set_radius, get_radius;
    window.opacity: number = set_opacity, get_opacity;
}

/// What the widget looks like in this style while a cover of this color is there.
pub fn card(style: &WidgetStyle, cover: Option<Color>) -> WidgetCard {
    let colors = Palette::of_widget(style, cover);
    let WidgetStyle {
        background,
        player,
        wave,
        window,
        ..
    } = style;
    WidgetCard {
        name: store::title(&style.name).into(),
        kind: index_of(&LAYOUTS, &style.layout),

        accent: colors.accent,
        on_accent: colors.on_accent,
        second: colors.second,
        background: colors.background,
        fade: colors.fade,
        text: colors.text,
        font: crate::desktop::font(&style.text.font),
        text_size: style.text.size as f32,
        radius: window.radius as f32,

        backdrop: index_of(&BACKDROPS, &background.kind),
        angle: background.angle as f32,
        picture: background.picture.as_str().into(),
        blur: background.blur as f32,
        dim: background.dim as f32,

        shape: index_of(&SHAPES, &player.cover_shape),
        progress: index_of(&PROGRESS, &player.progress),
        skip: player.skip,
        like: player.like,
        time: player.time,

        wave: if wave.show {
            index_of(&WAVES, &wave.style)
        } else {
            -1
        },
        wave_from: colors.wave[0],
        wave_to: colors.wave[1],
        wave_height: wave.height as f32,
        wave_opacity: wave.opacity as f32,

        width: window.width as f32,
        height: window.height as f32,
        opacity: window.opacity as f32,
    }
}

pub struct Widgets {
    window: Weak<MainWindow>,
    all: Vec<WidgetStyle>,
    /// What the page shows, saved or not.
    pub draft: WidgetStyle,
    /// The main color of the cover, for styles that take theirs from it.
    cover: Option<Color>,
}

impl Widgets {
    pub fn new(window: &MainWindow) -> Self {
        let widgets = Self {
            window: window.as_weak(),
            all: WidgetStyle::bundled(),
            draft: WidgetStyle::default(),
            cover: None,
        };
        widgets.show();
        widgets
    }

    pub fn set_all(&mut self, all: Vec<WidgetStyle>) {
        self.all = all;
        self.show();
    }

    pub fn set_current(&mut self, style: WidgetStyle) {
        if self.draft != style {
            self.draft = style;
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
        self.all.get(index).map(|w| w.name.clone())
    }

    /// Call again when the language changed.
    pub fn show(&self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let look = WidgetLook::get(&window);
        show_on(&look, &self.draft);
        look.set_layout(index_of(&LAYOUTS, &self.draft.layout));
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
            let look = WidgetLook::get(&window);
            look.set_shown(card(&self.draft, self.cover));
            let cards = self.all.iter().map(|style| card(style, self.cover));
            look.set_widgets(ModelRc::new(VecModel::from_iter(cards)));
        }
    }

    fn show_status(&self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let look = WidgetLook::get(&window);
        let saved = self.all.iter().position(|w| w.name == self.draft.name);
        look.set_current(saved.map_or(-1, |i| i as i32));
        look.set_changed(saved.is_none_or(|i| self.all[i] != self.draft));
        look.set_delete_text(delete_text(&self.all, &self.draft).into());
    }

    /// Takes over what the user changed on the page.
    pub fn read(&mut self) {
        if let Some(window) = self.window.upgrade() {
            let look = WidgetLook::get(&window);
            read_from(&look, &mut self.draft);
            self.draft.layout = crate::style::at(&LAYOUTS, look.get_layout());
            look.set_shown(card(&self.draft, self.cover));
            self.show_status();
        }
    }
}
