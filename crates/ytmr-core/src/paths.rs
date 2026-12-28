//! Where things live on disk and how the processes find each other.

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
};

/// Setting this runs a fully separate instance: own profile, settings and pipe.
const DATA_DIR: &str = "YTMR_DATA_DIR";

#[cfg(windows)]
fn dir(variable: &str) -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(DATA_DIR) {
        return Some(dir.into());
    }
    Some(PathBuf::from(std::env::var_os(variable)?).join("ytmr"))
}

/// Browser profile and other data that should not roam.
pub fn local_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    return dir("LOCALAPPDATA");
    #[cfg(target_os = "linux")]
    return xdg("XDG_DATA_HOME", ".local/share");
}

/// Settings and user presets.
pub fn config_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    return dir("APPDATA");
    #[cfg(target_os = "linux")]
    return xdg("XDG_CONFIG_HOME", ".config");
}

#[cfg(windows)]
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

#[cfg(target_os = "linux")]
fn xdg(variable: &str, fallback: &str) -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(DATA_DIR) {
        return Some(dir.into());
    }
    let base = std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(fallback)))?;
    Some(base.join("ytmr"))
}

/// Use a short socket path even when a profile is deeply nested.
#[cfg(target_os = "linux")]
pub fn socket() -> std::io::Result<PathBuf> {
    let profile = local_dir().ok_or_else(|| std::io::Error::other("Missing data directory"))?;
    let mut hasher = DefaultHasher::new();
    profile.hash(&mut hasher);
    let run = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or(profile);
    Ok(run
        .join("ytmr-run")
        .join(format!("{:x}.sock", hasher.finish())))
}
