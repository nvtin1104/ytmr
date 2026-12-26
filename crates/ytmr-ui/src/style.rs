//! Shows the playstyle in use and turns edits into presets for the host.

use slint::{ComponentHandle, Global, Model, ModelRc, VecModel, Weak};
use ytmr_core::{
    language::texts,
    model::Repeat,
    preset::{EQ_BANDS, Preset},
    store::{self, Stored},
};

use crate::{MainWindow, PresetCard, Style};

const SHUFFLE: [Option<bool>; 3] = [None, Some(true), Some(false)];
const REPEAT: [Option<Repeat>; 4] = [
    None,
    Some(Repeat::None),
    Some(Repeat::All),
    Some(Repeat::One),
];

pub fn index_of<T: PartialEq>(all: &[T], value: &T) -> i32 {
    all.iter().position(|v| v == value).unwrap_or(0) as i32
}

pub fn at<T: Copy>(all: &[T], index: i32) -> T {
    *all.get(index as usize).unwrap_or(&all[0])
}

/// What deleting `draft` would do, for its button. Empty when it does nothing.
pub fn delete_text<T: Stored>(all: &[T], draft: &T) -> &'static str {
    let same = |t: &&T| t.name() == draft.name();
    let bundled = T::bundled();
    match (bundled.iter().find(same), all.iter().find(same)) {
        (Some(bundled), Some(saved)) if saved != bundled => texts().restore_style,
        (None, Some(_)) => texts().delete_style,
        _ => "",
    }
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
        let styles = Self {
            window: window.as_weak(),
            all: Preset::bundled(),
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

    /// Call again when the language changed.
    pub fn show(&self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let (style, p) = (Style::get(&window), &self.draft);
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
        let title = store::title(&p.name);
        if style.get_name() != title {
            style.set_new_name(title.into());
        }
        style.set_name(title.into());

        style.set_presets(ModelRc::new(VecModel::from_iter(self.all.iter().map(
            |p| PresetCard {
                name: store::title(&p.name).into(),
                detail: detail(p).into(),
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
        style.set_delete_text(delete_text(&self.all, &self.draft).into());
    }

    /// Takes over what the user changed on the page.
    pub fn read(&mut self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let (style, p) = (Style::get(&window), &mut self.draft);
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
}

/// What a playstyle does, in few enough words to need no translation.
fn detail(preset: &Preset) -> String {
    let (mode, sound) = (&preset.mode, &preset.sound);
    let mut parts = vec![format!("{}x", mode.speed)];
    if sound.bass > 0.0 {
        parts.push(format!("Bass +{}", sound.bass));
    }
    if sound.eq.iter().any(|g| *g != 0.0) {
        parts.push("EQ".into());
    }
    parts.join(" · ")
}

/// `0.85f32` should be saved as `0.85`, not `0.8500000238418579`.
fn tidy(value: f32) -> f64 {
    (f64::from(value) * 100.0).round() / 100.0
}
