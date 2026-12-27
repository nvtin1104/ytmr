use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Track {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub thumbnail: Option<String>,
    /// As shown by YouTube Music, e.g. `3:34`.
    pub length: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Repeat {
    #[default]
    None,
    All,
    One,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Like {
    #[default]
    Indifferent,
    Like,
    Dislike,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlayerState {
    pub signed_in: bool,
    /// Changes with the account in use; means nothing by itself. Empty when
    /// signed out.
    pub account: String,
    /// The page is up and accepts commands. False while starting or asleep.
    pub ready: bool,
    pub track: Option<Track>,
    pub playlist_id: Option<String>,
    pub position: f64,
    pub duration: f64,
    pub playing: bool,
    pub ad: bool,
    pub volume: f64,
    pub rate: f64,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub like: Like,
    /// Seconds until the sleep timer pauses playback.
    pub sleep_in: Option<u64>,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            signed_in: false,
            account: String::new(),
            ready: false,
            track: None,
            playlist_id: None,
            position: 0.0,
            duration: 0.0,
            playing: false,
            ad: false,
            volume: 100.0,
            rate: 1.0,
            shuffle: false,
            repeat: Repeat::None,
            like: Like::Indifferent,
            sleep_in: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Queue {
    pub tracks: Vec<Track>,
    pub current: Option<usize>,
}

/// What to play: a track, a playlist, or a track inside a playlist.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Watch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playlist_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<String>,
}

impl Watch {
    /// The same playlist or album in random order. `None` for radios, which have
    /// no order, and for single tracks.
    pub fn shuffled(&self) -> Option<Self> {
        // What the page's own "Shuffle play" sends.
        const SHUFFLE: &str = "wAEB8gECKAE%3D";
        let list = self.playlist_id.as_ref().filter(|l| !l.starts_with("RD"))?;
        Some(Self {
            video_id: None,
            playlist_id: Some(list.clone()),
            params: Some(SHUFFLE.into()),
        })
    }
}

/// A page that can be opened with a browse request.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Target {
    pub browse_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemKind {
    Track,
    Playlist,
    Album,
    Artist,
    #[default]
    Other,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Item {
    pub kind: ItemKind,
    pub title: String,
    pub subtitle: String,
    pub thumbnail: Option<String>,
    pub length: String,
    pub watch: Option<Watch>,
    pub target: Option<Target>,
    /// Identifies the row inside a playlist the user can edit.
    pub set_video_id: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShelfStyle {
    /// Cover art next to each other.
    #[default]
    Cards,
    /// One row per entry.
    Rows,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Shelf {
    pub title: String,
    pub style: ShelfStyle,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Page {
    pub title: String,
    pub subtitle: String,
    pub thumbnail: Option<String>,
    pub watch: Option<Watch>,
    pub shelves: Vec<Shelf>,
    /// Token for the next part of the page.
    pub continuation: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Lyrics {
    pub text: String,
    pub source: String,
}

/// Who is signed in.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Account {
    pub name: String,
    /// Handle or email address, whatever YouTube Music shows.
    pub detail: String,
    pub picture: Option<String>,
}

/// Google's image server scales on request: `...=w60-h60-l90-rj`.
pub fn sized_picture(url: &str, size: u32) -> String {
    match url.rsplit_once('=') {
        Some((base, options))
            if url.contains("googleusercontent.com")
                && (options.starts_with('w') || options.starts_with('s')) =>
        {
            format!("{base}=w{size}-h{size}-l90-rj")
        }
        _ => url.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lists_can_be_shuffled() {
        let watch = |list: Option<&str>| Watch {
            video_id: Some("first".into()),
            playlist_id: list.map(Into::into),
            params: None,
        };
        let shuffled = watch(Some("PLx")).shuffled().unwrap();
        assert_eq!(shuffled.playlist_id.as_deref(), Some("PLx"));
        // Naming a track would have it always come first.
        assert!(shuffled.video_id.is_none() && shuffled.params.is_some());
        assert_eq!(watch(Some("RDAMPLPLx")).shuffled(), None);
        assert_eq!(watch(None).shuffled(), None);
    }

    #[test]
    fn asks_google_for_the_right_size() {
        assert_eq!(
            sized_picture("https://lh3.googleusercontent.com/abc=w60-h60-l90-rj", 226),
            "https://lh3.googleusercontent.com/abc=w226-h226-l90-rj"
        );
        let video = "https://i.ytimg.com/vi/x/hqdefault.jpg?a=w1";
        assert_eq!(sized_picture(video, 226), video);
    }
}
