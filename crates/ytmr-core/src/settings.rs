//! What the host remembers. The windows only read it, to start in the right
//! language before the host answers.

use std::{fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::{language::Language, paths};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Name of the playstyle.
    pub preset: String,
    /// Name of the theme; empty until version 0.3 has split the two.
    pub theme: String,
    /// Name of the style of the widget; empty until version 0.5 has chosen one.
    pub widget: String,
    /// Code of the language; empty until one was chosen. Kept as text so that
    /// an unknown one does not make the rest unreadable.
    pub(crate) language: String,
}

fn file() -> Option<PathBuf> {
    Some(paths::config_dir()?.join("settings.toml"))
}

impl Settings {
    pub fn load() -> Self {
        file()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        let path = file().ok_or_else(|| io::Error::other("Missing configuration directory"))?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(path, toml::to_string(self).map_err(io::Error::other)?)
    }

    /// Whether these come from an earlier run.
    pub fn were_used(&self) -> bool {
        !self.preset.is_empty() || !self.theme.is_empty()
    }

    /// `None` until the user has chosen one.
    pub fn language(&self) -> Option<Language> {
        Language::from_code(&self.language)
    }

    pub fn set_language(&mut self, language: Language) {
        self.language = language.code().into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_is_optional_and_forgiving() {
        let read = |text| toml::from_str::<Settings>(text).unwrap();
        assert_eq!(read("preset = 'Nightcore'").language(), None);
        let odd = read("preset = 'Nightcore'\nlanguage = 'xx'");
        assert_eq!((odd.language(), odd.preset.as_str()), (None, "Nightcore"));

        let mut settings = Settings::default();
        settings.set_language(Language::Ja);
        let text = toml::to_string(&settings).unwrap();
        assert_eq!(read(&text).language(), Some(Language::Ja));
    }
}
