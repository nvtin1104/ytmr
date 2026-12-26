//! Where things live on disk and how the processes find each other.

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
};

/// Setting this runs a fully separate instance: own profile, settings and pipe.
const DATA_DIR: &str = "YTMR_DATA_DIR";

fn dir(variable: &str) -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(DATA_DIR) {
        return Some(dir.into());
    }
    Some(PathBuf::from(std::env::var_os(variable)?).join("ytmr"))
}

/// Browser profile and other data that should not roam.
pub fn local_dir() -> Option<PathBuf> {
    dir("LOCALAPPDATA")
}

/// Settings and user presets.
pub fn config_dir() -> Option<PathBuf> {
    dir("APPDATA")
}

pub fn pipe_name() -> String {
    let user = std::env::var("USERNAME").unwrap_or_default();
    let mut name = format!(r"\\.\pipe\ytmr-{user}");
    if let Some(dir) = std::env::var_os(DATA_DIR) {
        let mut hasher = DefaultHasher::new();
        dir.hash(&mut hasher);
        name += &format!("-{:x}", hasher.finish());
    }
    name
}
