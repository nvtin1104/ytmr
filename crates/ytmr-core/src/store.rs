//! Named things the user can choose, change and save, each as one TOML file:
//! playstyles, themes and styles of the widget.

use std::{fs, io, path::Path};

use serde::{Serialize, de::DeserializeOwned};

use crate::language::{Language, current};

pub trait Stored: Clone + PartialEq + Serialize + DeserializeOwned {
    fn name(&self) -> &str;

    /// Brings hand-edited values back into the supported range.
    fn clamped(self) -> Self;

    /// The ones that ship with the app.
    fn bundled() -> Vec<Self>;
}

/// A name as it is kept: one line, not too long.
pub(crate) fn tidy_name(name: &str) -> String {
    name.trim().chars().take(40).collect()
}

/// `value`, or `default` when it is not a number.
pub(crate) fn limit(value: f64, low: f64, high: f64, default: f64) -> f64 {
    if value.is_finite() {
        value.clamp(low, high)
    } else {
        default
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

/// Text of every file in `dir`, in a stable order.
pub(crate) fn files(dir: &Path) -> Vec<String> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    files
        .into_iter()
        .filter_map(|path| fs::read_to_string(path).ok())
        .collect()
}

/// Bundled ones followed by the user's own. One of the user's with a bundled
/// name replaces it. Files that do not parse are skipped.
pub fn load_all<T: Stored>(dir: &Path) -> Vec<T> {
    let mut all = T::bundled();
    for text in files(dir) {
        let Some(own) = toml::from_str::<T>(&text)
            .ok()
            .map(T::clamped)
            .filter(|t| !t.name().is_empty())
        else {
            continue;
        };
        match all.iter_mut().find(|t| t.name() == own.name()) {
            Some(existing) => *existing = own,
            None => all.push(own),
        }
    }
    all
}

/// The one with this name, or the first.
pub fn pick<T: Stored>(mut all: Vec<T>, name: &str) -> T {
    let index = all.iter().position(|t| t.name() == name).unwrap_or(0);
    // The bundled ones are always there.
    all.swap_remove(index)
}

pub fn save<T: Stored>(dir: &Path, value: &T) -> io::Result<()> {
    let text = toml::to_string_pretty(value).map_err(io::Error::other)?;
    fs::create_dir_all(dir)?;
    // Write beside it first so a crash cannot leave half a file.
    let path = dir.join(file_name(value.name()));
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, text)?;
    fs::rename(temporary, path)
}

/// Removes the user's version. A bundled one returns to its original.
pub fn delete(dir: &Path, name: &str) -> io::Result<()> {
    match fs::remove_file(dir.join(file_name(name))) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// Bundled ones are stored and looked up under their Vietnamese names. These are
/// the ones that read differently elsewhere.
fn translated(language: Language) -> [(&'static str, &'static str); 20] {
    let t = language.texts();
    [
        ("Cover lớn", t.cover),
        ("Đĩa than", t.vinyl),
        ("Cassette", t.cassette),
        ("Tối giản", t.minimal),
        ("Lời bài hát", t.lyrics),
        ("Neon", t.neon),
        ("Đêm", t.night),
        ("Sóng", t.waves),
        ("Cực quang", t.aurora),
        ("Hào quang", t.halo),
        ("Mặc định", t.default_style),
        ("Ấm", t.warm),
        ("Băng cũ", t.old_tape),
        ("Bass mạnh", t.heavy_bass),
        ("Giọng hát", t.vocals),
        ("Đêm khuya", t.late_night),
        ("Thanh gọn", t.compact),
        ("Thẻ", t.card),
        ("Bìa lớn", t.large_cover),
        ("Nền bìa", t.cover_backdrop),
    ]
}

/// How to show the name of something bundled in the current language.
pub fn title(name: &str) -> &str {
    title_in(current(), name)
}

/// The name of what is shown as `title`.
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{preset::Preset, theme::Theme, widget::WidgetStyle};

    pub fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("ytmr-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    /// The `number`th TOML example in the configuration guide.
    pub fn example(number: usize) -> String {
        let readme = include_str!("../../../docs/README.md").replace('\r', "");
        let start = readme.split("```toml\n").nth(number + 1).unwrap();
        start.split_once("```").unwrap().0.to_owned()
    }

    /// Every option in a file, with its group.
    pub fn options(text: &str) -> Vec<String> {
        let table: toml::Table = toml::from_str(text).unwrap();
        let mut all: Vec<_> = table
            .iter()
            .flat_map(|(group, v)| match v.as_table() {
                Some(inner) => inner.keys().map(|k| format!("{group}.{k}")).collect(),
                None => vec![group.clone()],
            })
            .collect();
        all.sort();
        all
    }

    fn names<T: Stored>() -> Vec<String> {
        T::bundled().iter().map(|t| t.name().to_owned()).collect()
    }

    #[test]
    fn titles_lead_back_to_their_name() {
        // A theme and a style of the widget may share a name.
        let kinds = [names::<Preset>(), names::<Theme>(), names::<WidgetStyle>()];
        for language in Language::ALL {
            for names in &kinds {
                let mut titles: Vec<_> = names
                    .iter()
                    .map(|name| {
                        let title = title_in(language, name).to_owned();
                        assert_eq!(name_in(language, &title), name);
                        title
                    })
                    .collect();
                titles.sort();
                titles.dedup();
                assert_eq!(titles.len(), names.len(), "{language:?}");
            }
        }
        for (name, _) in translated(Language::En) {
            assert!(kinds.iter().flatten().any(|n| n == name), "{name}");
        }
        assert_eq!(title_in(Language::En, "Của tôi"), "Của tôi");
    }

    #[test]
    fn save_replace_and_delete() {
        let dir = temp("save");
        let bundled = Preset::bundled();
        let mut preset = bundled[0].clone();
        preset.sound.bass = 5.0;
        save(&dir, &preset).unwrap();
        let odd = Preset {
            name: "../Của tôi:?".into(),
            ..Default::default()
        };
        save(&dir, &odd).unwrap();

        let all = load_all::<Preset>(&dir);
        assert_eq!(all.len(), bundled.len() + 1);
        assert_eq!(all[0].sound.bass, 5.0);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);

        delete(&dir, &preset.name).unwrap();
        delete(&dir, "../Của tôi:?").unwrap();
        delete(&dir, "missing").unwrap();
        assert_eq!(load_all::<Preset>(&dir), bundled);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn broken_and_partial_files() {
        let dir = temp("broken");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.toml"), "name = [").unwrap();
        fs::write(dir.join("b.toml"), "name = 'Nhanh'\n[mode]\nspeed = 99.0\n").unwrap();
        let all = load_all::<Preset>(&dir);
        assert_eq!(all.len(), Preset::bundled().len() + 1);
        assert_eq!(all.last().unwrap().mode.speed, 2.0);
        assert!(all.last().unwrap().sound.keep_pitch);
        fs::remove_dir_all(dir).unwrap();
    }
}
