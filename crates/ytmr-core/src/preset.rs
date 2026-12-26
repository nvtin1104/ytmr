//! A playstyle: how the player looks, behaves and sounds. Stored as TOML.

use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};

use crate::{
    language::{Language, current},
    model::Repeat,
};

pub const EQ_BANDS: [u32; 10] = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    pub look: Look,
    pub mode: Mode,
    pub sound: Sound,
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub layout: Layout,
    /// `#rrggbb`, or empty to take it from the cover.
    pub accent: String,
    /// `#rrggbb`, or empty to take it from the cover.
    pub background: String,
    pub font: String,
    pub radius: u32,
    pub controls: Controls,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mode {
    /// `None` leaves the current setting alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shuffle: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    /// Keep playing similar songs when the queue ends.
    pub radio: bool,
    pub speed: f64,
    /// Fade out and back in between tracks.
    pub fade_ms: u32,
    /// Starts a sleep timer when the playstyle is chosen; zero is off.
    pub sleep_minutes: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sound {
    /// Gain in dB for each of [`EQ_BANDS`].
    pub eq: [f64; 10],
    /// Extra low shelf in dB.
    pub bass: f64,
    /// Even out loud and quiet parts.
    pub normalize: bool,
    /// Off: speed also shifts pitch (nightcore, slowed).
    pub keep_pitch: bool,
}

impl Default for Preset {
    fn default() -> Self {
        Self {
            name: "Mặc định".into(),
            look: Look::default(),
            mode: Mode::default(),
            sound: Sound::default(),
        }
    }
}

impl Default for Look {
    fn default() -> Self {
        Self {
            layout: Layout::Cover,
            accent: String::new(),
            background: String::new(),
            font: "Segoe UI".into(),
            radius: 12,
            controls: Controls::Center,
        }
    }
}

impl Default for Mode {
    fn default() -> Self {
        Self {
            shuffle: None,
            repeat: None,
            radio: true,
            speed: 1.0,
            fade_ms: 0,
            sleep_minutes: 0,
        }
    }
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            eq: [0.0; 10],
            bass: 0.0,
            normalize: false,
            keep_pitch: true,
        }
    }
}

impl Preset {
    /// Brings hand-edited values back into the supported range.
    pub fn clamped(mut self) -> Self {
        let limit = |v: f64, low: f64, high: f64, default: f64| {
            if v.is_finite() {
                v.clamp(low, high)
            } else {
                default
            }
        };
        self.name = self.name.trim().chars().take(40).collect();
        self.look.radius = self.look.radius.min(40);
        self.mode.speed = limit(self.mode.speed, 0.5, 2.0, 1.0);
        self.mode.fade_ms = self.mode.fade_ms.min(5000);
        self.mode.sleep_minutes = self.mode.sleep_minutes.min(600);
        self.sound.eq = self.sound.eq.map(|g| limit(g, -12.0, 12.0, 0.0));
        self.sound.bass = limit(self.sound.bass, 0.0, 12.0, 0.0);
        self
    }

    fn file_name(&self) -> String {
        file_name(&self.name)
    }
}

/// Names are free text, so spell out everything that is not safe in a path.
fn file_name(name: &str) -> String {
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_alphanumeric() {
            out.push(c);
        } else {
            out += &format!("-{:x}", c as u32);
        }
    }
    // The prefix also keeps clear of device names such as `con`.
    format!("p_{out}.toml")
}

const BUILT_IN: [&str; 7] = [
    include_str!("../../../presets/cover.toml"),
    include_str!("../../../presets/vinyl.toml"),
    include_str!("../../../presets/cassette.toml"),
    include_str!("../../../presets/minimal.toml"),
    include_str!("../../../presets/lyrics.toml"),
    include_str!("../../../presets/nightcore.toml"),
    include_str!("../../../presets/slowed.toml"),
];

pub fn built_in() -> Vec<Preset> {
    BUILT_IN
        .iter()
        .map(|text| toml::from_str(text).expect("bundled presets are valid"))
        .collect()
}

/// Bundled presets are stored and looked up under their Vietnamese names. These
/// are the ones that read differently elsewhere.
fn translated(language: Language) -> [(&'static str, &'static str); 6] {
    let t = language.texts();
    [
        ("Cover lớn", t.cover),
        ("Đĩa than", t.vinyl),
        ("Cassette", t.cassette),
        ("Tối giản", t.minimal),
        ("Lời bài hát", t.lyrics),
        ("Mặc định", t.default_style),
    ]
}

/// How to show the name of a preset in the current language.
pub fn title(name: &str) -> &str {
    title_in(current(), name)
}

/// The name of the preset that is shown as `title`.
pub fn name(title: &str) -> &str {
    name_in(current(), title)
}

fn title_in(language: Language, name: &str) -> &str {
    if language == Language::Vi {
        return name;
    }
    let found = translated(language).into_iter().find(|(n, _)| *n == name);
    found.map_or(name, |(_, title)| title)
}

fn name_in(language: Language, title: &str) -> &str {
    if language == Language::Vi {
        return title;
    }
    let found = translated(language).into_iter().find(|(_, t)| *t == title);
    found.map_or(title, |(name, _)| name)
}

/// Bundled presets followed by the user's own. A user preset with a bundled
/// name replaces it. Files that do not parse are skipped.
pub fn load_all(dir: &Path) -> Vec<Preset> {
    let mut presets = built_in();
    let mut files: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    for path in files {
        let Some(preset) = fs::read_to_string(path)
            .ok()
            .and_then(|text| toml::from_str::<Preset>(&text).ok())
            .map(Preset::clamped)
            .filter(|p| !p.name.is_empty())
        else {
            continue;
        };
        match presets.iter_mut().find(|p| p.name == preset.name) {
            Some(existing) => *existing = preset,
            None => presets.push(preset),
        }
    }
    presets
}

pub fn save(dir: &Path, preset: &Preset) -> io::Result<()> {
    let text = toml::to_string_pretty(preset).map_err(io::Error::other)?;
    fs::create_dir_all(dir)?;
    // Write beside it first so a crash cannot leave half a file.
    let path = dir.join(preset.file_name());
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, text)?;
    fs::rename(temporary, path)
}

/// Removes the user's version. A bundled preset returns to its original.
pub fn delete(dir: &Path, name: &str) -> io::Result<()> {
    match fs::remove_file(dir.join(file_name(name))) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("ytmr-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn example_in_the_readme_is_valid() {
        let readme = include_str!("../../../README.md").replace('\r', "");
        let (_, example) = readme.split_once("```toml\n").unwrap();
        let (example, _) = example.split_once("```").unwrap();
        let preset: Preset = toml::from_str(example).unwrap();
        assert_eq!(preset.look.layout, Layout::Vinyl);
        assert_eq!(preset.mode.repeat, Some(Repeat::All));
        assert_eq!(preset.sound.eq[9], -3.0);
        assert_eq!(preset.clone().clamped(), preset);
    }

    #[test]
    fn bundled_presets_are_valid_and_cover_every_layout() {
        let all = built_in();
        for layout in [
            Layout::Cover,
            Layout::Vinyl,
            Layout::Cassette,
            Layout::Minimal,
            Layout::Lyrics,
        ] {
            assert!(all.iter().any(|p| p.look.layout == layout), "{layout:?}");
        }
        for preset in all {
            assert_eq!(preset.clone().clamped(), preset);
        }
    }

    #[test]
    fn titles_lead_back_to_their_preset() {
        for language in Language::ALL {
            let mut titles: Vec<_> = built_in()
                .iter()
                .map(|p| {
                    let title = title_in(language, &p.name).to_owned();
                    assert_eq!(name_in(language, &title), p.name);
                    title
                })
                .collect();
            titles.sort();
            titles.dedup();
            assert_eq!(titles.len(), BUILT_IN.len());
        }
        // Every bundled name is either in the table or the same everywhere.
        for (name, _) in translated(Language::En) {
            let known = built_in().iter().any(|p| p.name == name);
            assert!(known || name == Preset::default().name, "{name}");
        }
        assert_eq!(title_in(Language::En, "Của tôi"), "Của tôi");
    }

    #[test]
    fn save_replace_and_delete() {
        let dir = temp("save");
        let mut preset = built_in().remove(0);
        preset.sound.bass = 5.0;
        save(&dir, &preset).unwrap();
        save(
            &dir,
            &Preset {
                name: "../Của tôi:?".into(),
                ..Default::default()
            },
        )
        .unwrap();

        let all = load_all(&dir);
        assert_eq!(all.len(), BUILT_IN.len() + 1);
        assert_eq!(all[0].sound.bass, 5.0);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);

        delete(&dir, &preset.name).unwrap();
        delete(&dir, "../Của tôi:?").unwrap();
        delete(&dir, "missing").unwrap();
        assert_eq!(load_all(&dir), built_in());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn broken_and_partial_files() {
        let dir = temp("broken");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.toml"), "name = [").unwrap();
        fs::write(dir.join("b.toml"), "name = 'Nhanh'\n[mode]\nspeed = 99.0\n").unwrap();
        let all = load_all(&dir);
        assert_eq!(all.len(), BUILT_IN.len() + 1);
        assert_eq!(all.last().unwrap().mode.speed, 2.0);
        assert!(all.last().unwrap().sound.keep_pitch);
        fs::remove_dir_all(dir).unwrap();
    }
}
