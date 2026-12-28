//! One JSON object per line, in both directions.

use serde::{Deserialize, Serialize};

use crate::{
    language::Language,
    model::{Account, Like, Lyrics, Page, PlayerState, Queue, Repeat, Target, Watch},
    preset::Preset,
    theme::Theme,
    widget::WidgetStyle,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    Window,
    Widget,
    /// Tools that only send commands.
    Tool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Library {
    Playlists,
    Songs,
    Albums,
    Artists,
    History,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SearchFilter {
    #[default]
    All,
    Songs,
    Albums,
    Artists,
    Playlists,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    Browse,
    Search,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Command {
    /// Must come first. Refused when that role is already connected; the
    /// existing window is then brought to the front.
    Hello {
        role: Role,
    },

    // Player
    Play {
        watch: Watch,
    },
    Resume,
    Pause,
    Toggle,
    Next,
    Previous,
    Seek {
        position: f64,
    },
    Volume {
        value: f64,
    },
    Shuffle,
    Repeat {
        mode: Repeat,
    },
    Jump {
        index: usize,
    },
    Enqueue {
        video_id: String,
        /// Right after the current track instead of at the end.
        next: bool,
    },
    Remove {
        index: usize,
    },
    Like {
        video_id: String,
        status: Like,
    },
    /// Pauses after this many minutes; zero cancels.
    SleepTimer {
        minutes: u32,
    },

    // Data
    Home,
    Search {
        query: String,
        #[serde(default)]
        filter: SearchFilter,
    },
    Library {
        section: Library,
    },
    Browse {
        target: Target,
    },
    More {
        source: Source,
        token: String,
    },
    Lyrics {
        video_id: String,
    },
    AddToPlaylist {
        playlist_id: String,
        video_id: String,
    },
    RemoveFromPlaylist {
        playlist_id: String,
        video_id: String,
        set_video_id: String,
    },

    Account,

    // Playstyles
    Presets,
    UsePreset {
        name: String,
    },
    /// Applies without saving, for live editing.
    PreviewPreset {
        preset: Preset,
    },
    SavePreset {
        preset: Preset,
    },
    DeletePreset {
        name: String,
    },

    // Themes, in the same way
    Themes,
    UseTheme {
        name: String,
    },
    PreviewTheme {
        theme: Box<Theme>,
    },
    SaveTheme {
        theme: Box<Theme>,
    },
    DeleteTheme {
        name: String,
    },

    // Styles of the floating widget, in the same way
    Widgets,
    UseWidget {
        name: String,
    },
    PreviewWidget {
        style: Box<WidgetStyle>,
    },
    SaveWidget {
        style: Box<WidgetStyle>,
    },
    DeleteWidget {
        name: String,
    },

    // App
    SetLanguage {
        language: Language,
    },
    /// Opens Google's page, where the user signs in or chooses another account.
    SignIn,
    /// Shows the YouTube Music page itself.
    OpenPage,
    /// Removes the account from this app.
    SignOut,
    OpenWindow,
    ToggleWidget,
    Quit,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Request {
    #[serde(default)]
    pub id: u64,
    #[serde(flatten)]
    pub command: Command,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "camelCase")]
pub enum Response {
    Done,
    Page(Page),
    Lyrics(Option<Lyrics>),
    Account(Option<Account>),
    Presets(Vec<Preset>),
    Themes(Vec<Theme>),
    Widgets(Vec<WidgetStyle>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum Message {
    Reply {
        id: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        ok: Option<Response>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
    State(PlayerState),
    Queue(Queue),
    Preset(Preset),
    Theme(Box<Theme>),
    Widget(Box<WidgetStyle>),
    /// The process that plays the sound, for listening to it. `None` while the
    /// page is closed.
    Sound(Option<u32>),
    /// Linux receives frequency levels directly from its browser.
    #[cfg(target_os = "linux")]
    Spectrum(Vec<f32>),
    /// `None` as long as the user has not chosen one.
    Language(Option<Language>),
    /// Another launch asked for this window.
    Focus,
    /// The host is going away, or this window should close.
    Close,
}

impl Message {
    pub fn reply(id: u64, result: Result<Response, String>) -> Self {
        let (ok, error) = match result {
            Ok(response) => (Some(response), None),
            Err(error) => (None, Some(error)),
        };
        Self::Reply { id, ok, error }
    }

    pub fn to_line(&self) -> String {
        to_line(self)
    }
}

impl Request {
    pub fn to_line(&self) -> String {
        to_line(self)
    }
}

fn to_line(value: &impl Serialize) -> String {
    // These types have string keys and no fallible serializers.
    let mut line = serde_json::to_string(value).expect("protocol types serialize");
    line.push('\n');
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_round_trip_as_single_lines() {
        for command in [
            Command::Toggle,
            Command::Hello { role: Role::Widget },
            Command::Search {
                query: "a\nb \"c\"".into(),
                filter: SearchFilter::Songs,
            },
            Command::Play {
                watch: Watch {
                    video_id: Some("abc".into()),
                    ..Default::default()
                },
            },
            Command::PreviewPreset {
                preset: Preset::default(),
            },
            Command::PreviewTheme {
                theme: Default::default(),
            },
            Command::SaveWidget {
                style: Default::default(),
            },
        ] {
            let line = Request { id: 7, command }.to_line();
            assert_eq!(line.matches('\n').count(), 1);
            let back: Request = serde_json::from_str(&line).unwrap();
            assert_eq!(back.id, 7);
            assert_eq!(back.to_line(), line);
        }
    }

    #[test]
    fn commands_have_readable_names() {
        let request: Request =
            serde_json::from_str(r#"{"cmd":"enqueue","videoId":"x","next":true}"#).unwrap();
        assert_eq!(
            request.command,
            Command::Enqueue {
                video_id: "x".into(),
                next: true
            }
        );
    }

    #[test]
    fn messages_round_trip() {
        for message in [
            Message::Focus,
            Message::Language(None),
            Message::Sound(Some(7)),
            Message::Theme(Default::default()),
            Message::Widget(Default::default()),
            Message::reply(2, Ok(Response::Widgets(vec![Default::default()]))),
            Message::Language(Some(Language::Ko)),
            Message::State(PlayerState::default()),
            Message::reply(3, Err("no".into())),
            Message::reply(4, Ok(Response::Done)),
            Message::reply(5, Ok(Response::Lyrics(None))),
            Message::reply(6, Ok(Response::Account(Some(Account::default())))),
        ] {
            let back: Message = serde_json::from_str(&message.to_line()).unwrap();
            assert_eq!(back, message);
        }
    }
}
