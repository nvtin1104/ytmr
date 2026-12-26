//! A theme: how the windows look.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{
    settings::Settings,
    store::{self, Stored, tidy_name},
};

/// Colors are `#rrggbb`, or empty to have the app choose.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Theme {
    pub name: String,
    pub colors: Colors,
    pub background: Background,
    pub text: Text,
    pub player: Player,
    pub wave: Wave,
    pub window: Window,
    pub widget: Widget,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Colors {
    /// Empty: from the cover.
    pub accent: String,
    /// Goes with the accent in waves of two colors. Empty: next to the accent.
    pub second: String,
    /// Empty: from the cover.
    pub background: String,
    /// Empty: whatever is readable on the background.
    pub text: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backdrop {
    /// The background color with some of the accent at the top.
    #[default]
    Glow,
    Plain,
    Gradient,
    Cover,
    Picture,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Background {
    pub kind: Backdrop,
    /// Where a gradient goes to from the background color. Empty: the accent.
    pub second: String,
    /// Direction of a gradient in degrees.
    pub angle: u32,
    /// File in the folder with the user's pictures.
    pub picture: String,
    /// 0 to 100.
    pub blur: u32,
    /// How much of the background color covers the picture, in percent.
    pub dim: u32,
    /// Behind the whole window instead of only the player.
    pub everywhere: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Text {
    pub font: String,
    /// Percent of the normal size.
    pub size: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    #[default]
    Cover,
    Vinyl,
    Cassette,
    Minimal,
    Lyrics,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Controls {
    #[default]
    Center,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    #[default]
    Rounded,
    Square,
    Round,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Progress {
    #[default]
    Thin,
    Thick,
    Wavy,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Player {
    pub layout: Layout,
    pub controls: Controls,
    /// Percent of the room there is.
    pub cover_size: u32,
    pub cover_shape: Shape,
    pub progress: Progress,
    /// Percent of the normal size.
    pub button_size: u32,
    pub shuffle: bool,
    pub repeat: bool,
    pub like: bool,
    pub timer: bool,
    pub volume: bool,
    pub queue: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WaveStyle {
    #[default]
    Flow,
    Bars,
    Mirror,
    Line,
    Ring,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WaveColor {
    #[default]
    Accent,
    /// From the accent to the second color.
    Two,
    Cover,
}

/// Waves that move with the music. The first three say where.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wave {
    pub player: bool,
    pub bar: bool,
    pub widget: bool,
    pub style: WaveStyle,
    pub color: WaveColor,
    /// The rest is in percent.
    pub sensitivity: u32,
    pub height: u32,
    pub smooth: u32,
    pub opacity: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Window {
    /// Corners in pixels.
    pub radius: u32,
    /// Sidebar with icons only.
    pub icons_only: bool,
    /// Low player bar.
    pub compact_bar: bool,
}

/// In percent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Widget {
    pub opacity: u32,
    pub size: u32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            name: FIRST.into(),
            colors: Colors::default(),
            background: Background::default(),
            text: Text::default(),
            player: Player::default(),
            wave: Wave::default(),
            window: Window::default(),
            widget: Widget::default(),
        }
    }
}

impl Default for Background {
    fn default() -> Self {
        Self {
            kind: Backdrop::Glow,
            second: String::new(),
            angle: 160,
            picture: String::new(),
            blur: 60,
            dim: 55,
            everywhere: false,
        }
    }
}

impl Default for Text {
    fn default() -> Self {
        Self {
            font: "Segoe UI".into(),
            size: 100,
        }
    }
}

impl Default for Player {
    fn default() -> Self {
        Self {
            layout: Layout::Cover,
            controls: Controls::Center,
            cover_size: 100,
            cover_shape: Shape::Rounded,
            progress: Progress::Thin,
            button_size: 100,
            shuffle: true,
            repeat: true,
            like: true,
            timer: true,
            volume: true,
            queue: true,
        }
    }
}

impl Default for Wave {
    fn default() -> Self {
        Self {
            player: false,
            bar: false,
            widget: false,
            style: WaveStyle::Flow,
            color: WaveColor::Accent,
            sensitivity: 100,
            height: 60,
            smooth: 40,
            opacity: 60,
        }
    }
}

impl Default for Window {
    fn default() -> Self {
        Self {
            radius: 12,
            icons_only: false,
            compact_bar: false,
        }
    }
}

impl Default for Widget {
    fn default() -> Self {
        Self {
            opacity: 100,
            size: 100,
        }
    }
}

const FIRST: &str = "Cover lớn";

const BUNDLED: [&str; 10] = [
    include_str!("../../../themes/cover.toml"),
    include_str!("../../../themes/waves.toml"),
    include_str!("../../../themes/aurora.toml"),
    include_str!("../../../themes/halo.toml"),
    include_str!("../../../themes/vinyl.toml"),
    include_str!("../../../themes/cassette.toml"),
    include_str!("../../../themes/minimal.toml"),
    include_str!("../../../themes/lyrics.toml"),
    include_str!("../../../themes/neon.toml"),
    include_str!("../../../themes/night.toml"),
];

impl Stored for Theme {
    fn name(&self) -> &str {
        &self.name
    }

    fn clamped(mut self) -> Self {
        self.name = tidy_name(&self.name);
        let b = &mut self.background;
        b.angle %= 360;
        b.blur = b.blur.min(100);
        b.dim = b.dim.min(95);
        // Only ever a file in our own folder.
        if b.picture.contains(['/', '\\', ':']) || b.picture.contains("..") {
            b.picture.clear();
        }
        self.text.size = self.text.size.clamp(85, 120);
        self.player.cover_size = self.player.cover_size.clamp(40, 100);
        self.player.button_size = self.player.button_size.clamp(80, 130);
        let w = &mut self.wave;
        w.sensitivity = w.sensitivity.clamp(30, 200);
        w.height = w.height.clamp(20, 100);
        w.smooth = w.smooth.min(100);
        w.opacity = w.opacity.clamp(10, 100);
        self.window.radius = self.window.radius.min(40);
        self.widget.opacity = self.widget.opacity.clamp(40, 100);
        self.widget.size = self.widget.size.clamp(90, 150);
        self
    }

    fn bundled() -> Vec<Self> {
        BUNDLED
            .iter()
            .map(|text| toml::from_str(text).expect("bundled themes are valid"))
            .collect()
    }
}

/// Up to version 0.2, a playstyle also had the look.
#[derive(Deserialize)]
#[serde(default)]
struct OldPreset {
    name: String,
    look: Option<OldLook>,
}

#[derive(Deserialize)]
#[serde(default)]
struct OldLook {
    layout: Layout,
    accent: String,
    background: String,
    font: String,
    radius: u32,
    controls: Controls,
}

impl Default for OldPreset {
    fn default() -> Self {
        Self {
            name: "Mặc định".into(),
            look: None,
        }
    }
}

impl Default for OldLook {
    fn default() -> Self {
        Self {
            layout: Layout::Cover,
            accent: String::new(),
            background: String::new(),
            font: Text::default().font,
            radius: Window::default().radius,
            controls: Controls::Center,
        }
    }
}

impl OldLook {
    fn into_theme(self, name: &str) -> Theme {
        let mut theme = Theme {
            name: name.into(),
            ..Default::default()
        };
        theme.colors.accent = self.accent;
        theme.colors.background = self.background;
        theme.text.font = self.font;
        theme.window.radius = self.radius;
        theme.player.layout = self.layout;
        theme.player.controls = self.controls;
        theme.clamped()
    }
}

/// The theme with the look, and the playstyle with the sound, of what used to be
/// one bundled playstyle.
fn successors(old: &str) -> Option<(&'static str, &'static str)> {
    Some(match old {
        "Cover lớn" => (FIRST, "Mặc định"),
        "Đĩa than" => ("Đĩa than", "Ấm"),
        "Cassette" => ("Cassette", "Băng cũ"),
        "Tối giản" => ("Tối giản", "Mặc định"),
        "Lời bài hát" => ("Lời bài hát", "Mặc định"),
        "Nightcore" => ("Neon", "Nightcore"),
        "Slowed" => ("Đêm", "Slowed"),
        _ => return None,
    })
}

/// Splits what version 0.2 left behind, once: the user's playstyles leave their
/// look as a theme of the same name, and the chosen one becomes a theme and a
/// playstyle that together look and sound as before. No file is changed.
pub fn split_old(settings: &mut Settings, presets: &Path, themes: &Path) {
    if !settings.theme.is_empty() {
        return;
    }
    let bundled = Theme::bundled();
    let known: Vec<Theme> = store::load_all(themes);
    let mut own = None;
    for text in store::files(presets) {
        let Ok(old) = toml::from_str::<OldPreset>(&text) else {
            continue;
        };
        let name = tidy_name(&old.name);
        if name.is_empty() {
            continue;
        }
        let look = old.look.unwrap_or_default().into_theme(&name);
        // Only the sound was changed: the look is there already.
        let same = successors(&name)
            .and_then(|(theme, _)| bundled.iter().find(|t| t.name == theme))
            .filter(|t| {
                Theme {
                    name: name.clone(),
                    ..(*t).clone()
                } == look
            });
        let theme = match same {
            Some(theme) => theme.name.clone(),
            None => {
                if !known.iter().any(|t| t.name == name && !bundled.contains(t)) {
                    let _ = store::save(themes, &look);
                }
                name.clone()
            }
        };
        if name == settings.preset {
            own = Some(theme);
        }
    }
    if let Some(theme) = own {
        // The file with the sound is still there under its name.
        settings.theme = theme;
    } else {
        let (theme, preset) = successors(&settings.preset).unwrap_or((FIRST, "Mặc định"));
        settings.theme = theme.into();
        settings.preset = preset.into();
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::{
        preset::Preset,
        store::{load_all, tests::temp},
    };

    #[test]
    fn example_in_the_readme_is_valid() {
        let theme: Theme = toml::from_str(&store::tests::example(1)).unwrap();
        assert_eq!(theme.player.layout, Layout::Vinyl);
        assert_eq!(theme.wave.style, WaveStyle::Mirror);
        assert_eq!(theme.clone().clamped(), theme);
        // It shows every option there is.
        let options = |text: &str| -> Vec<String> {
            let table: toml::Table = toml::from_str(text).unwrap();
            let mut all: Vec<_> = table
                .iter()
                .flat_map(|(group, v)| {
                    let inner = v.as_table().into_iter().flat_map(|t| t.keys());
                    inner.map(move |k| format!("{group}.{k}"))
                })
                .collect();
            all.sort();
            all
        };
        let all = toml::to_string(&Theme::default()).unwrap();
        assert_eq!(options(&store::tests::example(1)), options(&all));
    }

    #[test]
    fn bundled_ones_are_valid_and_cover_every_layout() {
        let all = Theme::bundled();
        assert_eq!(all[0], Theme::default());
        for layout in [
            Layout::Cover,
            Layout::Vinyl,
            Layout::Cassette,
            Layout::Minimal,
            Layout::Lyrics,
        ] {
            assert!(all.iter().any(|t| t.player.layout == layout), "{layout:?}");
        }
        for theme in all {
            assert_eq!(theme.clone().clamped(), theme);
        }
    }

    #[test]
    fn pictures_stay_in_their_folder() {
        for bad in ["..\\x.jpg", "C:x.jpg", "/x.jpg", ".."] {
            let mut theme = Theme::default();
            theme.background.picture = bad.into();
            assert_eq!(theme.clamped().background.picture, "", "{bad}");
        }
    }

    /// The seven playstyles of version 0.2 as they were.
    const OLD: [(&str, &str); 7] = [
        ("Cover lớn", "[look]\nlayout='cover'"),
        (
            "Đĩa than",
            "[look]\nlayout='vinyl'\naccent='#e0a458'\nbackground='#1c1512'\nfont='Cambria'\nradius=6\n[mode]\nfade_ms=1200\n[sound]\neq=[1.0,2.0,2.0,1.0,0.0,0.0,-0.5,-1.0,-2.0,-3.0]",
        ),
        (
            "Cassette",
            "[look]\nlayout='cassette'\naccent='#ff6b4a'\nbackground='#20262e'\nfont='Consolas'\nradius=4\ncontrols='left'\n[sound]\neq=[-3.0,-1.0,1.0,2.0,1.0,0.0,0.0,-1.0,-3.0,-5.0]",
        ),
        (
            "Tối giản",
            "[look]\nlayout='minimal'\naccent='#f2f2f2'\nbackground='#0e0e10'\nradius=0",
        ),
        ("Lời bài hát", "[look]\nlayout='lyrics'"),
        (
            "Nightcore",
            "[look]\nlayout='cover'\naccent='#ff5fd2'\nbackground='#17102b'\nradius=20\n[mode]\nspeed=1.25\n[sound]\nbass=3.0\nkeep_pitch=false",
        ),
        (
            "Slowed",
            "[look]\nlayout='vinyl'\naccent='#8fa8ff'\nbackground='#10131f'\nradius=20\n[mode]\nspeed=0.85\nfade_ms=2000\n[sound]\nbass=4.0\nkeep_pitch=false",
        ),
    ];

    #[test]
    fn old_bundled_playstyles_look_and_sound_the_same() {
        let dir = temp("split-bundled");
        for (name, text) in OLD {
            let look = toml::from_str::<OldPreset>(text).unwrap().look.unwrap();
            let sound: Preset = toml::from_str(text).unwrap();
            let mut settings = Settings {
                preset: name.into(),
                ..Default::default()
            };
            split_old(&mut settings, &dir, &dir);
            let theme = Theme::bundled()
                .into_iter()
                .find(|t| t.name == settings.theme)
                .unwrap();
            assert_eq!(look.into_theme(&settings.theme), theme, "{name}");
            let preset = Preset::bundled()
                .into_iter()
                .find(|p| p.name == settings.preset)
                .unwrap();
            assert_eq!((sound.mode, sound.sound), (preset.mode, preset.sound));
        }
    }

    #[test]
    fn own_old_playstyles_become_two_things() {
        let (presets, themes) = (temp("split-presets"), temp("split-themes"));
        fs::create_dir_all(&presets).unwrap();
        let mine = "name='Của tôi'\n[look]\naccent='#123456'\nradius=3\n[sound]\nbass=7.0";
        fs::write(presets.join("a.toml"), mine).unwrap();
        // Nightcore with another sound only.
        let louder = format!("name='Nightcore'\n{}", OLD[5].1.replace("3.0", "9.0"));
        fs::write(presets.join("b.toml"), louder).unwrap();

        let mut settings = Settings {
            preset: "Của tôi".into(),
            ..Default::default()
        };
        split_old(&mut settings, &presets, &themes);
        assert_eq!(
            (settings.preset.as_str(), settings.theme.as_str()),
            ("Của tôi", "Của tôi")
        );
        let all: Vec<Theme> = load_all(&themes);
        assert_eq!(all.len(), Theme::bundled().len() + 1);
        let theme = all.last().unwrap();
        assert_eq!(
            (theme.colors.accent.as_str(), theme.window.radius),
            ("#123456", 3)
        );
        let sound: Vec<Preset> = load_all(&presets);
        assert_eq!(sound.last().unwrap().sound.bass, 7.0);

        // Already split: nothing happens.
        settings.theme = "Neon".into();
        split_old(&mut settings, &presets, &themes);
        assert_eq!(settings.theme, "Neon");

        let mut settings = Settings {
            preset: "Nightcore".into(),
            ..Default::default()
        };
        split_old(&mut settings, &presets, &themes);
        assert_eq!(
            (settings.preset.as_str(), settings.theme.as_str()),
            ("Nightcore", "Neon")
        );
        fs::remove_dir_all(presets).unwrap();
        fs::remove_dir_all(themes).unwrap();
    }

    #[test]
    fn a_fresh_start_gets_the_first_of_each() {
        let dir = temp("split-fresh");
        let mut settings = Settings::default();
        split_old(&mut settings, &dir, &dir);
        assert_eq!(settings.theme, Theme::bundled()[0].name);
        assert_eq!(settings.preset, Preset::bundled()[0].name);
    }
}
