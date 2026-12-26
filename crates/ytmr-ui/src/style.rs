//! Shows the playstyle in use and turns edits into presets for the host.

use slint::{ComponentHandle, Global, Image, Model, ModelRc, VecModel, Weak};
use ytmr_core::{
    model::Repeat,
    preset::{self, Controls, EQ_BANDS, Layout, Preset},
};

use crate::{MainWindow, PresetCard, Style, Theme, artwork, palette::Palette, pictures};

const LAYOUTS: [(Layout, &str); 5] = [
    (Layout::Cover, "Bìa lớn"),
    (Layout::Vinyl, "Đĩa than"),
    (Layout::Cassette, "Cassette"),
    (Layout::Minimal, "Tối giản"),
    (Layout::Lyrics, "Lời bài hát"),
];
const CONTROLS: [Controls; 3] = [Controls::Left, Controls::Center, Controls::Right];
const SHUFFLE: [Option<bool>; 3] = [None, Some(true), Some(false)];
const REPEAT: [Option<Repeat>; 4] = [
    None,
    Some(Repeat::None),
    Some(Repeat::All),
    Some(Repeat::One),
];

fn index_of<T: PartialEq>(all: &[T], value: &T) -> i32 {
    all.iter().position(|v| v == value).unwrap_or(0) as i32
}

fn at<T: Copy>(all: &[T], index: i32) -> T {
    *all.get(index as usize).unwrap_or(&all[0])
}

pub struct Styles {
    window: Weak<MainWindow>,
    all: Vec<Preset>,
    /// What the page shows, saved or not.
    pub draft: Preset,
}

impl Styles {
    pub fn new(window: &MainWindow) -> Self {
        let style = Style::get(window);
        style.set_eq_bands(ModelRc::new(VecModel::from_iter(EQ_BANDS.map(|hz| {
            if hz < 1000 {
                hz.to_string().into()
            } else {
                format!("{}k", hz / 1000).into()
            }
        }))));
        style.on_record(|size| artwork::record(pixels(size)));
        style.on_tonearm(|size, playing| artwork::tonearm(pixels(size), playing));
        style.on_reel(|size, angle| artwork::reel(pixels(size), angle));
        style.on_label(|url, size, angle, _| {
            if url.is_empty() {
                return Image::default();
            }
            let size = pixels(size);
            artwork::label(&pictures::get(&url, size), size, angle)
        });
        let styles = Self {
            window: window.as_weak(),
            all: preset::built_in(),
            draft: Preset::default(),
        };
        styles.show();
        styles
    }

    pub fn set_all(&mut self, all: Vec<Preset>) {
        self.all = all;
        self.show();
    }

    pub fn set_current(&mut self, preset: Preset) {
        if self.draft != preset {
            self.draft = preset;
            self.show();
        }
    }

    pub fn name_at(&self, index: usize) -> Option<String> {
        self.all.get(index).map(|p| p.name.clone())
    }

    fn show(&self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let (style, p) = (Style::get(&window), &self.draft);
        style.set_layout(
            LAYOUTS
                .iter()
                .position(|(l, _)| *l == p.look.layout)
                .unwrap_or(0) as i32,
        );
        style.set_accent(p.look.accent.as_str().into());
        style.set_background(p.look.background.as_str().into());
        style.set_font(p.look.font.as_str().into());
        style.set_radius(p.look.radius as f32);
        style.set_controls(index_of(&CONTROLS, &p.look.controls));
        style.set_shuffle(index_of(&SHUFFLE, &p.mode.shuffle));
        style.set_repeat(index_of(&REPEAT, &p.mode.repeat));
        style.set_radio(p.mode.radio);
        style.set_speed(p.mode.speed as f32);
        style.set_fade_ms(p.mode.fade_ms as f32);
        style.set_sleep_minutes(p.mode.sleep_minutes as f32);
        style.set_bass(p.sound.bass as f32);
        style.set_normalize(p.sound.normalize);
        style.set_keep_pitch(p.sound.keep_pitch);
        self.show_eq(&style);
        if style.get_name() != p.name.as_str() {
            style.set_new_name(p.name.as_str().into());
        }
        style.set_name(p.name.as_str().into());

        style.set_presets(ModelRc::new(VecModel::from_iter(self.all.iter().map(
            |p| {
                let colors = Palette::new(&p.look, None);
                PresetCard {
                    name: p.name.as_str().into(),
                    layout: LAYOUTS
                        .iter()
                        .find(|(l, _)| *l == p.look.layout)
                        .map_or("", |(_, name)| name)
                        .into(),
                    accent: colors.accent,
                    background: colors.background,
                }
            },
        ))));
        self.show_status();
    }

    /// Keeps the model, so that a slider being dragged is not replaced.
    fn show_eq(&self, style: &Style) {
        let shown = style.get_eq();
        let gains = self.draft.sound.eq.map(|g| g as f32);
        if shown.row_count() == gains.len() {
            for (i, gain) in gains.into_iter().enumerate() {
                if shown.row_data(i) != Some(gain) {
                    shown.set_row_data(i, gain);
                }
            }
        } else {
            style.set_eq(ModelRc::new(VecModel::from_iter(gains)));
        }
    }

    fn show_status(&self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let style = Style::get(&window);
        let saved = self.all.iter().position(|p| p.name == self.draft.name);
        style.set_current(saved.map_or(-1, |i| i as i32));
        style.set_changed(saved.is_none_or(|i| self.all[i] != self.draft));
        let bundled = preset::built_in()
            .into_iter()
            .find(|p| p.name == self.draft.name);
        style.set_delete_text(
            match (bundled, saved) {
                (Some(bundled), Some(i)) if self.all[i] != bundled => "Khôi phục gốc",
                (None, Some(_)) => "Xóa",
                _ => "",
            }
            .into(),
        );
    }

    /// Takes over what the user changed on the page.
    pub fn read(&mut self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let (style, p) = (Style::get(&window), &mut self.draft);
        p.look.layout = LAYOUTS
            .get(style.get_layout() as usize)
            .map_or(Layout::Cover, |(l, _)| *l);
        p.look.accent = style.get_accent().trim().into();
        p.look.background = style.get_background().trim().into();
        p.look.font = style.get_font().into();
        p.look.radius = style.get_radius() as u32;
        p.look.controls = at(&CONTROLS, style.get_controls());
        p.mode.shuffle = at(&SHUFFLE, style.get_shuffle());
        p.mode.repeat = at(&REPEAT, style.get_repeat());
        p.mode.radio = style.get_radio();
        p.mode.speed = tidy(style.get_speed());
        p.mode.fade_ms = style.get_fade_ms() as u32;
        p.mode.sleep_minutes = style.get_sleep_minutes() as u32;
        p.sound.bass = tidy(style.get_bass());
        p.sound.normalize = style.get_normalize();
        p.sound.keep_pitch = style.get_keep_pitch();
        for (gain, shown) in p.sound.eq.iter_mut().zip(style.get_eq().iter()) {
            *gain = tidy(shown);
        }
        self.show_status();
    }

    pub fn set_eq(&mut self, band: usize, gain: f64) {
        if let Some(g) = self.draft.sound.eq.get_mut(band) {
            *g = gain;
        }
        if let Some(window) = self.window.upgrade() {
            self.show_eq(&Style::get(&window));
        }
        self.show_status();
    }

    pub fn apply_theme(&self, colors: Palette) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let theme = Theme::get(&window);
        theme.set_accent(colors.accent);
        theme.set_background(colors.background);
        theme.set_text(colors.text);
        theme.set_on_accent(colors.on_accent);
        theme.set_font(self.draft.look.font.as_str().into());
        theme.set_radius(self.draft.look.radius as f32);
    }
}

/// Sizes come from layout, which may briefly be zero or absurd.
fn pixels(size: i32) -> u32 {
    size.clamp(0, 2000) as u32
}

/// `0.85f32` should be saved as `0.85`, not `0.8500000238418579`.
fn tidy(value: f32) -> f64 {
    (f64::from(value) * 100.0).round() / 100.0
}
