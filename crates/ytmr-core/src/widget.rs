//! A style of the floating widget: how it looks and how large it starts out.
//! Every style has all of its settings to itself, apart from the theme.

use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::{
    language::texts,
    settings::Settings,
    store::{self, Stored, tidy_name},
    theme::{self, Background, Colors, Progress, Shape, Text, Theme, WaveColor, WaveStyle},
};

/// Smallest and largest size, in logical pixels. The same is in `widget.slint`.
pub const WIDTH: (u32, u32) = (200, 640);
pub const HEIGHT: (u32, u32) = (56, 480);

/// Colors are `#rrggbb`, or empty to have the app choose.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetStyle {
    pub name: String,
    pub layout: Layout,
    pub colors: Colors,
    /// `everywhere` means nothing here.
    pub background: Background,
    pub text: Text,
    pub player: Player,
    pub wave: Wave,
    pub window: Window,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    #[default]
    Cover,
    Vinyl,
    /// Texts only.
    Minimal,
    /// The cover behind everything.
    Backdrop,
}

/// The last three say what is shown when there is room for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Player {
    pub cover_shape: Shape,
    pub progress: Progress,
    /// Buttons for the previous and the next song.
    pub skip: bool,
    pub like: bool,
    pub time: bool,
}

/// Waves that move with the music.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wave {
    pub show: bool,
    /// There is no room for a ring.
    pub style: WaveStyle,
    pub color: WaveColor,
    /// The rest is in percent.
    pub sensitivity: u32,
    pub height: u32,
    pub smooth: u32,
    pub opacity: u32,
}

/// The size it has until the user drags it to another, in logical pixels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Window {
    pub width: u32,
    pub height: u32,
    /// Corners in pixels.
    pub radius: u32,
    /// In percent.
    pub opacity: u32,
}

impl Default for WidgetStyle {
    fn default() -> Self {
        Self {
            name: FIRST.into(),
            layout: Layout::default(),
            colors: Colors::default(),
            background: Background::default(),
            text: Text::default(),
            player: Player::default(),
            wave: Wave::default(),
            window: Window::default(),
        }
    }
}

impl Default for Player {
    fn default() -> Self {
        Self {
            cover_shape: Shape::Rounded,
            progress: Progress::Thin,
            skip: true,
            like: true,
            time: true,
        }
    }
}

impl Default for Wave {
    fn default() -> Self {
        let theme::Wave {
            style,
            color,
            sensitivity,
            height,
            smooth,
            opacity,
            ..
        } = theme::Wave::default();
        Self {
            show: false,
            style,
            color,
            sensitivity,
            height,
            smooth,
            opacity,
        }
    }
}

impl Default for Window {
    fn default() -> Self {
        Self {
            width: 320,
            height: 64,
            radius: 12,
            opacity: 100,
        }
    }
}

impl From<&Wave> for theme::Wave {
    fn from(wave: &Wave) -> Self {
        Self {
            player: false,
            bar: false,
            style: wave.style,
            color: wave.color,
            sensitivity: wave.sensitivity,
            height: wave.height,
            smooth: wave.smooth,
            opacity: wave.opacity,
        }
    }
}

/// Where the user's own ones are, next to the settings.
pub const FOLDER: &str = "widgets";

const FIRST: &str = "Thanh gọn";

const BUNDLED: [&str; 6] = [
    include_str!("../../../widgets/compact.toml"),
    include_str!("../../../widgets/card.toml"),
    include_str!("../../../widgets/cover.toml"),
    include_str!("../../../widgets/vinyl.toml"),
    include_str!("../../../widgets/minimal.toml"),
    include_str!("../../../widgets/backdrop.toml"),
];

/// Within what the window can be dragged to.
pub fn clamp_size(width: u32, height: u32) -> (u32, u32) {
    (
        width.clamp(WIDTH.0, WIDTH.1),
        height.clamp(HEIGHT.0, HEIGHT.1),
    )
}

impl Stored for WidgetStyle {
    fn name(&self) -> &str {
        &self.name
    }

    fn clamped(mut self) -> Self {
        self.name = tidy_name(&self.name);
        self.background = self.background.clamped();
        self.background.everywhere = false;
        self.text = self.text.clamped();
        let w = &mut self.wave;
        if w.style == WaveStyle::Ring {
            w.style = WaveStyle::Flow;
        }
        let theme::Wave {
            sensitivity,
            height,
            smooth,
            opacity,
            ..
        } = theme::Wave::from(&*w).clamped();
        (w.sensitivity, w.height, w.smooth, w.opacity) = (sensitivity, height, smooth, opacity);
        let w = &mut self.window;
        (w.width, w.height) = clamp_size(w.width, w.height);
        w.radius = w.radius.min(40);
        w.opacity = w.opacity.clamp(40, 100);
        self
    }

    fn bundled() -> Vec<Self> {
        BUNDLED
            .iter()
            .map(|text| toml::from_str(text).expect("bundled styles are valid"))
            .collect()
    }
}

/// What version 0.4 kept about the widget in themes.
#[derive(Deserialize)]
#[serde(default)]
struct OldTheme {
    name: String,
    wave: OldWave,
    widget: OldWidget,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct OldWave {
    widget: bool,
}

/// In percent.
#[derive(Clone, Copy, Deserialize)]
#[serde(default)]
struct OldWidget {
    opacity: u32,
    size: u32,
}

/// `widget.toml`, where the widget itself remembered which of two sizes it had.
#[derive(Default, Deserialize)]
#[serde(default)]
struct OldWindow {
    medium: bool,
}

impl Default for OldTheme {
    fn default() -> Self {
        Self {
            name: Theme::default().name,
            wave: OldWave::default(),
            widget: OldWidget::default(),
        }
    }
}

impl Default for OldWidget {
    fn default() -> Self {
        Self {
            opacity: 100,
            size: 100,
        }
    }
}

/// Bundled themes of version 0.4 with waves on the widget.
const WAVED: [&str; 3] = ["Sóng", "Cực quang", "Hào quang"];

/// The widget as version 0.4 showed it with this theme.
fn from_theme(theme: Theme, old: &OldTheme, medium: bool) -> WidgetStyle {
    // It was always this small, and grew as a whole.
    let size = old.widget.size.clamp(90, 150);
    WidgetStyle {
        name: texts().mine.into(),
        layout: Layout::Cover,
        colors: theme.colors,
        background: theme.background,
        text: theme.text,
        player: Player {
            cover_shape: theme.player.cover_shape,
            // The low one only had a thin line.
            progress: if medium {
                theme.player.progress
            } else {
                Progress::Thin
            },
            like: theme.player.like,
            ..Player::default()
        },
        wave: Wave {
            show: old.wave.widget,
            style: theme.wave.style,
            color: theme.wave.color,
            sensitivity: theme.wave.sensitivity,
            height: theme.wave.height,
            smooth: theme.wave.smooth,
            opacity: theme.wave.opacity,
        },
        window: Window {
            width: 320 * size / 100,
            height: if medium { 136 } else { 64 } * size / 100,
            radius: theme.window.radius,
            opacity: old.widget.opacity,
        },
    }
    .clamped()
}

/// Chooses a style, once. Up to version 0.4 the widget looked like the theme, so
/// whoever `used` the app before gets a style that looks the same; others start
/// with the first one. No old file is changed.
pub fn keep_old(settings: &mut Settings, used: bool, config: &Path) {
    if !settings.widget.is_empty() {
        return;
    }
    if !used {
        settings.widget = FIRST.into();
        return;
    }
    let themes = config.join("themes");
    let theme = store::pick(store::load_all::<Theme>(&themes), &settings.theme);
    let own = store::files(&themes)
        .iter()
        .filter_map(|text| toml::from_str::<OldTheme>(text).ok())
        .rfind(|old| tidy_name(&old.name) == theme.name);
    let old = own.unwrap_or_else(|| OldTheme {
        wave: OldWave {
            widget: WAVED.contains(&theme.name.as_str()),
        },
        ..Default::default()
    });
    let window: OldWindow = fs::read_to_string(config.join("widget.toml"))
        .ok()
        .and_then(|text| toml::from_str(&text).ok())
        .unwrap_or_default();
    let style = from_theme(theme, &old, window.medium);

    let widgets = config.join(FOLDER);
    let there = store::load_all::<WidgetStyle>(&widgets)
        .iter()
        .any(|w| w.name == style.name);
    // If it cannot be written, try again the next time.
    if there || store::save(&widgets, &style).is_ok() {
        settings.widget = style.name;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{load_all, tests::temp};

    #[test]
    fn example_in_the_readme_is_valid() {
        let text = store::tests::example(2);
        let style: WidgetStyle = toml::from_str(&text).unwrap();
        assert_eq!(style.layout, Layout::Vinyl);
        assert_eq!(style.clone().clamped(), style);
        // It shows every option there is.
        let mut all = store::tests::options(&toml::to_string(&style).unwrap());
        all.retain(|option| option != "background.everywhere");
        assert_eq!(store::tests::options(&text), all);
    }

    #[test]
    fn bundled_ones_are_valid_and_cover_every_layout() {
        let all = WidgetStyle::bundled();
        assert_eq!(all[0], WidgetStyle::default());
        for layout in [
            Layout::Cover,
            Layout::Vinyl,
            Layout::Minimal,
            Layout::Backdrop,
        ] {
            assert!(all.iter().any(|w| w.layout == layout), "{layout:?}");
        }
        for style in all {
            assert_eq!(style.clone().clamped(), style);
        }
    }

    #[test]
    fn odd_values_are_brought_back() {
        let text = "name = ' X '\n[background]\npicture = '../x.jpg'\neverywhere = true\n\
                    [wave]\nstyle = 'ring'\nheight = 0\n\
                    [window]\nwidth = 5\nheight = 9999\nradius = 99\nopacity = 0";
        let style = toml::from_str::<WidgetStyle>(text).unwrap().clamped();
        assert_eq!(style.name, "X");
        assert_eq!(style.background.picture, "");
        assert!(!style.background.everywhere);
        assert_eq!((style.wave.style, style.wave.height), (WaveStyle::Flow, 20));
        let window = Window {
            width: 200,
            height: 480,
            radius: 40,
            opacity: 40,
        };
        assert_eq!(style.window, window);
        assert_eq!(clamp_size(9999, 0), (640, 56));
    }

    #[test]
    fn a_changed_style_leaves_the_others_alone() {
        let dir = temp("widget-own");
        let bundled = WidgetStyle::bundled();
        let mut card = bundled[1].clone();
        card.colors.accent = "#123456".into();
        card.window.width = 500;
        store::save(&dir, &card).unwrap();
        let all: Vec<WidgetStyle> = load_all(&dir);
        for (i, (now, before)) in all.iter().zip(&bundled).enumerate() {
            assert_eq!(now, if i == 1 { &card } else { before });
        }
        store::delete(&dir, &card.name).unwrap();
        assert_eq!(load_all::<WidgetStyle>(&dir), bundled);
        fs::remove_dir_all(dir).unwrap();
    }

    fn settings(theme: &str) -> Settings {
        Settings {
            preset: "Mặc định".into(),
            theme: theme.into(),
            ..Default::default()
        }
    }

    #[test]
    fn the_look_of_an_own_theme_is_kept() {
        let config = temp("widget-migrate");
        fs::create_dir_all(config.join("themes")).unwrap();
        let theme = "name = 'Neon'\n[colors]\naccent = '#123456'\n\
                     [background]\nkind = 'cover'\nblur = 30\neverywhere = true\n\
                     [text]\nfont = 'Cambria'\n[player]\nprogress = 'wavy'\nlike = false\n\
                     [wave]\nwidget = true\nstyle = 'ring'\nopacity = 90\n\
                     [window]\nradius = 3\n[widget]\nopacity = 70\nsize = 150\n";
        let window = "position = [5, 6]\nmedium = true\nzoom = 150\n";
        fs::write(config.join("themes/a.toml"), theme).unwrap();
        fs::write(config.join("widget.toml"), window).unwrap();

        let mut chosen = settings("Neon");
        keep_old(&mut chosen, true, &config);
        assert_eq!(chosen.widget, texts().mine);
        let all: Vec<WidgetStyle> = load_all(&config.join("widgets"));
        assert_eq!(all.len(), WidgetStyle::bundled().len() + 1);
        let style = all.last().unwrap();
        assert_eq!(style.colors.accent, "#123456");
        assert_eq!(style.background.blur, 30);
        assert_eq!(style.text.font, "Cambria");
        assert_eq!(style.player.progress, Progress::Wavy);
        assert!(!style.player.like && style.wave.show);
        // Rings showed as flow.
        assert_eq!(
            (style.wave.style, style.wave.opacity),
            (WaveStyle::Flow, 90)
        );
        let size = Window {
            width: 480,
            height: 204,
            radius: 3,
            opacity: 70,
        };
        assert_eq!(style.window, size);
        let read = |file: &str| fs::read_to_string(config.join(file)).unwrap();
        assert_eq!(read("themes/a.toml"), theme);
        assert_eq!(read("widget.toml"), window);

        // Already done: nothing happens.
        let mut other = settings("Neon");
        other.widget = "Thẻ".into();
        fs::remove_dir_all(config.join("widgets")).unwrap();
        keep_old(&mut other, true, &config);
        assert_eq!(other.widget, "Thẻ");
        assert!(!config.join("widgets").exists());

        // Settings lost: what the user made of it since then stays.
        let mut mine = style.clone();
        mine.window.width = 222;
        store::save(&config.join("widgets"), &mine).unwrap();
        keep_old(&mut settings("Neon"), true, &config);
        assert_eq!(
            load_all::<WidgetStyle>(&config.join("widgets")).last(),
            Some(&mine)
        );
        fs::remove_dir_all(config).unwrap();
    }

    #[test]
    fn bundled_themes_keep_their_waves_and_new_users_get_the_first() {
        let config = temp("widget-bundled");
        for (theme, waves) in [("Cực quang", true), ("Đêm", false)] {
            let mut chosen = settings(theme);
            keep_old(&mut chosen, true, &config);
            let all: Vec<WidgetStyle> = load_all(&config.join("widgets"));
            let style = all.last().unwrap();
            assert_eq!((style.wave.show, &style.name), (waves, &chosen.widget));
            assert_eq!((style.window.width, style.window.height), (320, 64));
            fs::remove_dir_all(config.join("widgets")).unwrap();
        }
        let mut new = Settings::default();
        keep_old(&mut new, false, &config);
        assert_eq!(new.widget, WidgetStyle::bundled()[0].name);
        assert!(!config.join("widgets").exists());
        fs::remove_dir_all(config).unwrap();
    }
}
