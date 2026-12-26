//! Shows the windows in the chosen language.

use slint::{ModelRc, VecModel};
pub use ytmr_core::language::current;
use ytmr_core::{language::Language, settings::Settings};

use crate::App;

/// Before the host is there to ask. Needs a window to exist.
pub fn start(app: &App) {
    app.set_languages(ModelRc::new(VecModel::from_iter(
        Language::ALL.map(|l| l.name().into()),
    )));
    show(app, Settings::load().language());
}

/// `None` as long as the user has not chosen: then guess, and ask.
pub fn show(app: &App, chosen: Option<Language>) {
    let language = chosen.unwrap_or_else(Language::system);
    language.activate();
    // Only fails for languages without a file, which a test rules out.
    let _ = slint::select_bundled_translation(language.code());
    let index = Language::ALL.iter().position(|l| *l == language);
    app.set_language(index.unwrap_or(0) as i32);
    app.set_language_chosen(chosen.is_some());
    app.set_choosing_language(chosen.is_none());
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, fs, path::Path};

    use super::*;

    /// A text in quotes, up to the closing one. None of ours has escapes.
    fn quoted(rest: &str) -> &str {
        rest.split_once('"').unwrap().0
    }

    #[test]
    fn every_text_is_translated() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut used = BTreeSet::new();
        for file in fs::read_dir(root.join("ui")).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_some_and(|e| e == "slint") {
                let text = fs::read_to_string(path).unwrap();
                used.extend(
                    text.split("@tr(\"")
                        .skip(1)
                        .map(|rest| quoted(rest).to_owned()),
                );
            }
        }
        assert!(!used.is_empty());

        for language in Language::ALL.into_iter().filter(|l| *l != Language::En) {
            let code = language.code();
            let file = root.join(format!("lang/{code}/LC_MESSAGES/ytmr-ui.po"));
            let text = fs::read_to_string(file).unwrap().replace('\r', "");
            let mut translated = BTreeSet::new();
            for entry in text.split("\nmsgid \"").skip(1) {
                let original = quoted(entry);
                let translation = quoted(entry.split_once("\nmsgstr \"").unwrap().1);
                assert!(!translation.is_empty(), "{code}: {original}");
                assert_eq!(
                    original.matches("{}").count(),
                    translation.matches("{}").count(),
                    "{code}: {original}"
                );
                translated.insert(original.to_owned());
            }
            assert_eq!(translated, used, "{code}");
        }
    }
}
