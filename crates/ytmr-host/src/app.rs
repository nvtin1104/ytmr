//! The host's state and every decision it makes.

use std::{
    collections::HashMap,
    path::PathBuf,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedSender;
#[cfg(windows)]
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow, PostQuitMessage},
};
use ytmr_core::{
    innertube,
    language::{self, Language, texts},
    model::{PlayerState, Queue, Watch},
    paths,
    preset::Preset,
    protocol::{Command, Library, Message, Request, Response, Role, SearchFilter, Source},
    settings::Settings,
    store::{self, Stored, pick},
    theme::{self, Theme},
    widget::{self, WidgetStyle},
};

#[cfg(target_os = "linux")]
use crate::linux::{Tray, WebView};
use crate::{Inbox, Input, Result, server::ClientId};
#[cfg(windows)]
use crate::{
    board::{self, Board},
    media::MediaPanel,
    tray::Tray,
    webview::WebView,
};

/// How long playback may be paused before the page is closed to free memory.
const IDLE: Duration = Duration::from_secs(10 * 60);
/// How long a host that was only started to fill the Widgets board stays after
/// the board closed.
#[cfg(windows)]
const BOARD_LINGER: Duration = Duration::from_secs(60);
const REPLY_TIMEOUT: Duration = Duration::from_secs(30);
/// Give up restarting a page that crashes this often within a minute.
const MAX_CRASHES: usize = 3;

struct Client {
    tx: UnboundedSender<Message>,
    role: Role,
}

/// How to turn the page's answer into a response.
#[derive(Clone, Copy)]
enum Answer {
    Done,
    Page,
    Lyrics,
    Account,
}

struct Waiting {
    client: ClientId,
    request: u64,
    answer: Answer,
    since: Instant,
}

/// What to go back to when the page is opened again.
struct Restore {
    watch: Watch,
    position: f64,
}

pub struct App {
    inbox: Inbox,
    tray: Tray,
    #[cfg(windows)]
    media: Option<MediaPanel>,
    #[cfg(windows)]
    board: Option<Board>,
    /// Set while nothing but the board has asked for this host.
    #[cfg(windows)]
    only_for_board: Option<Instant>,

    view: Option<WebView>,
    view_number: u64,
    page_ready: bool,
    /// Messages for the page that arrived before it was ready.
    pending: Vec<Value>,
    waiting: HashMap<u64, Waiting>,
    next_id: u64,
    restore: Option<Restore>,
    crashes: Vec<Instant>,
    retry_wake: bool,

    state: PlayerState,
    state_at: Instant,
    queue: Queue,
    clients: HashMap<ClientId, Client>,

    preset: Preset,
    theme: Theme,
    widget: WidgetStyle,
    settings: Settings,
    idle: Duration,
    paused_since: Option<Instant>,
    sleep_at: Option<Instant>,
}

impl App {
    /// `for_board`: Windows only needs something to show on the Widgets board, so
    /// the page stays closed until a button is pressed.
    pub fn new(#[cfg(windows)] window: HWND, inbox: Inbox, for_board: bool) -> Result<Self> {
        let mut settings = Settings::load();
        settings
            .language()
            .unwrap_or_else(Language::system)
            .activate();
        if settings.theme.is_empty() || settings.widget.is_empty() {
            let used = settings.were_used();
            theme::split_old(&mut settings, &presets_dir(), &themes_dir());
            widget::keep_old(&mut settings, used, &config_dir());
            // Not worth failing over: it would be done again the next time.
            let _ = settings.save();
        }
        let preset = pick(store::load_all(&presets_dir()), &settings.preset);
        let theme = pick(store::load_all(&themes_dir()), &settings.theme);
        let widget = pick(store::load_all(&widgets_dir()), &settings.widget);
        let idle = std::env::var("YTMR_IDLE_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .map_or(IDLE, Duration::from_secs);

        let mut app = Self {
            tray: Tray::new(inbox.clone())?,
            // Playback works without the panel, so do not fail over it.
            #[cfg(windows)]
            media: MediaPanel::new(window, inbox.clone()).ok(),
            #[cfg(windows)]
            board: board::packaged().then(|| Board::start(inbox.clone())),
            #[cfg(windows)]
            only_for_board: for_board.then(Instant::now),
            inbox,
            view: None,
            view_number: 0,
            page_ready: false,
            pending: Vec::new(),
            waiting: HashMap::new(),
            next_id: 1,
            restore: None,
            crashes: Vec::new(),
            retry_wake: false,
            state: PlayerState::default(),
            state_at: Instant::now(),
            queue: Queue::default(),
            clients: HashMap::new(),
            preset,
            theme,
            widget,
            settings,
            idle,
            paused_since: Some(Instant::now()),
            sleep_at: None,
        };
        // A browser left over from a killed host can block this for a moment;
        // the tick tries again.
        if !for_board {
            app.retry_wake = app.wake().is_err();
        }
        Ok(app)
    }

    #[cfg(windows)]
    pub fn close(mut self) {
        let state = self.snapshot();
        if let Some(board) = self.board.take() {
            board.stop(&state);
        }
    }

    pub fn handle(&mut self, input: Input) {
        match input {
            Input::Page(number, message) if number == self.view_number => self.on_page(message),
            Input::PageCrashed(number) if number == self.view_number => self.on_crash(),
            Input::Page(..) | Input::PageCrashed(_) => {}
            Input::Connected(id, tx) => {
                #[cfg(windows)]
                {
                    self.only_for_board = None;
                }
                self.clients.insert(
                    id,
                    Client {
                        tx,
                        role: Role::Tool,
                    },
                );
            }
            Input::Disconnected(id) => {
                self.clients.remove(&id);
                self.waiting.retain(|_, w| w.client != id);
            }
            Input::Request(client, request) => self.on_request(client, request),
            Input::Local(command) => {
                #[cfg(windows)]
                {
                    self.only_for_board = None;
                }
                // Nobody is waiting for this answer.
                let _ = self.run(0, 0, command);
            }
            Input::Tick => self.on_tick(),
            #[cfg(target_os = "linux")]
            Input::Stop => unreachable!("consumed by host loop"),
        }
    }

    // ---- clients --------------------------------------------------------

    fn on_request(&mut self, client: ClientId, Request { id, command }: Request) {
        let result = match self.run(client, id, command) {
            Ok(Some(response)) => Ok(response),
            // The page will answer.
            Ok(None) => return,
            Err(e) => Err(e.to_string()),
        };
        self.send(client, Message::reply(id, result));
    }

    fn send(&self, client: ClientId, message: Message) {
        if let Some(client) = self.clients.get(&client) {
            let _ = client.tx.send(message);
        }
    }

    fn broadcast(&self, message: Message) {
        for client in self.clients.values().filter(|c| c.role != Role::Tool) {
            let _ = client.tx.send(message.clone());
        }
    }

    fn client_with(&self, role: Role) -> Option<ClientId> {
        self.clients
            .iter()
            .find(|(_, c)| c.role == role)
            .map(|(id, _)| *id)
    }

    fn hello(&mut self, client: ClientId, role: Role) -> Result<()> {
        if role != Role::Tool
            && let Some(existing) = self.client_with(role)
        {
            self.focus(existing);
            return Err(texts().already_open.into());
        }
        if let Some(entry) = self.clients.get_mut(&client) {
            entry.role = role;
        }
        self.send(client, Message::Language(self.settings.language()));
        self.send(client, Message::Preset(self.preset.clone()));
        self.send(client, Message::Theme(self.theme.clone().into()));
        self.send(client, Message::Widget(self.widget.clone().into()));
        self.send(client, Message::Sound(self.sound()));
        self.send(client, Message::Queue(self.queue.clone()));
        self.send(client, Message::State(self.snapshot()));
        Ok(())
    }

    fn focus(&self, client: ClientId) {
        // Windows only lets a process take focus if the last active one agrees.
        #[cfg(windows)]
        unsafe {
            let _ = AllowSetForegroundWindow(ASFW_ANY);
        }
        self.send(client, Message::Focus);
    }

    // ---- commands -------------------------------------------------------

    /// `Ok(None)` means the page answers later.
    fn run(&mut self, client: ClientId, id: u64, command: Command) -> Result<Option<Response>> {
        let done = Ok(Some(Response::Done));
        let browse = |id: &str| json!({ "endpoint": "browse", "body": { "browseId": id } });
        let (message, answer) = match command {
            Command::Hello { role } => {
                self.hello(client, role)?;
                return done;
            }

            Command::Resume | Command::Toggle if self.restore.is_some() => {
                let Some(Restore { watch, position }) = self.restore.take() else {
                    return done;
                };
                (
                    json!({ "cmd": "play", "watch": watch, "position": position }),
                    Answer::Done,
                )
            }
            Command::Pause if self.restore.is_some() => return done,
            Command::Play { .. } => {
                self.restore = None;
                (serde_json::to_value(&command)?, Answer::Done)
            }
            Command::Resume
            | Command::Pause
            | Command::Toggle
            | Command::Next
            | Command::Previous
            | Command::Seek { .. }
            | Command::Volume { .. }
            | Command::Shuffle
            | Command::Repeat { .. }
            | Command::Jump { .. }
            | Command::Enqueue { .. }
            | Command::Remove { .. }
            | Command::Like { .. } => (serde_json::to_value(&command)?, Answer::Done),
            Command::SleepTimer { minutes } => {
                self.set_sleep_timer(minutes);
                return done;
            }

            Command::Home => (api(browse("FEmusic_home")), Answer::Page),
            Command::Library { section } => (
                api(browse(match section {
                    Library::Playlists => "FEmusic_liked_playlists",
                    Library::Songs => "FEmusic_liked_videos",
                    Library::Albums => "FEmusic_liked_albums",
                    Library::Artists => "FEmusic_library_corpus_track_artists",
                    Library::History => "FEmusic_history",
                })),
                Answer::Page,
            ),
            Command::Browse { target } => (
                api(json!({ "endpoint": "browse", "body": target })),
                Answer::Page,
            ),
            Command::Search { query, filter } => {
                let mut body = json!({ "query": query });
                if let Some(params) = search_params(filter) {
                    body["params"] = params.into();
                }
                (
                    api(json!({ "endpoint": "search", "body": body })),
                    Answer::Page,
                )
            }
            Command::More { source, token } => {
                let endpoint = match source {
                    Source::Browse => "browse",
                    Source::Search => "search",
                };
                (
                    api(json!({ "endpoint": endpoint, "body": { "continuation": token } })),
                    Answer::Page,
                )
            }
            Command::Lyrics { .. } => (serde_json::to_value(&command)?, Answer::Lyrics),
            Command::Account => (
                api(json!({ "endpoint": "account/account_menu", "body": {} })),
                Answer::Account,
            ),
            Command::AddToPlaylist {
                playlist_id,
                video_id,
            } => (
                edit_playlist(
                    &playlist_id,
                    json!({ "action": "ACTION_ADD_VIDEO", "addedVideoId": video_id }),
                ),
                Answer::Done,
            ),
            Command::RemoveFromPlaylist {
                playlist_id,
                video_id,
                set_video_id,
            } => (
                edit_playlist(
                    &playlist_id,
                    json!({
                        "action": "ACTION_REMOVE_VIDEO",
                        "removedVideoId": video_id,
                        "setVideoId": set_video_id,
                    }),
                ),
                Answer::Done,
            ),

            Command::Presets => {
                return Ok(Some(Response::Presets(store::load_all(&presets_dir()))));
            }
            Command::UsePreset { name } => {
                let chosen = store::load_all::<Preset>(&presets_dir())
                    .into_iter()
                    .find(|p| p.name == name)
                    .ok_or(texts().no_such_style)?;
                self.use_preset(chosen, true);
                self.remember_preset()?;
                return done;
            }
            Command::PreviewPreset { preset } => {
                self.use_preset(preset.clamped(), false);
                return done;
            }
            Command::SavePreset { preset } => {
                let preset = preset.clamped();
                if preset.name.is_empty() {
                    return Err(texts().style_needs_name.into());
                }
                store::save(&presets_dir(), &preset)?;
                self.use_preset(preset, false);
                self.remember_preset()?;
                return Ok(Some(Response::Presets(store::load_all(&presets_dir()))));
            }
            Command::DeletePreset { name } => {
                store::delete(&presets_dir(), &name)?;
                let all: Vec<Preset> = store::load_all(&presets_dir());
                if self.preset.name == name {
                    self.use_preset(pick(all.clone(), &name), false);
                    self.remember_preset()?;
                }
                return Ok(Some(Response::Presets(all)));
            }

            Command::Themes => {
                return Ok(Some(Response::Themes(store::load_all(&themes_dir()))));
            }
            Command::UseTheme { name } => {
                let chosen = store::load_all::<Theme>(&themes_dir())
                    .into_iter()
                    .find(|t| t.name == name)
                    .ok_or(texts().no_such_theme)?;
                self.use_theme(chosen);
                self.remember_theme()?;
                return done;
            }
            Command::PreviewTheme { theme } => {
                self.use_theme(theme.clamped());
                return done;
            }
            Command::SaveTheme { theme } => {
                let theme = theme.clamped();
                if theme.name.is_empty() {
                    return Err(texts().theme_needs_name.into());
                }
                store::save(&themes_dir(), &theme)?;
                self.use_theme(theme);
                self.remember_theme()?;
                return Ok(Some(Response::Themes(store::load_all(&themes_dir()))));
            }
            Command::DeleteTheme { name } => {
                store::delete(&themes_dir(), &name)?;
                let all: Vec<Theme> = store::load_all(&themes_dir());
                if self.theme.name == name {
                    self.use_theme(pick(all.clone(), &name));
                    self.remember_theme()?;
                }
                return Ok(Some(Response::Themes(all)));
            }

            Command::Widgets => {
                return Ok(Some(Response::Widgets(store::load_all(&widgets_dir()))));
            }
            Command::UseWidget { name } => {
                let chosen = store::load_all::<WidgetStyle>(&widgets_dir())
                    .into_iter()
                    .find(|w| w.name == name)
                    .ok_or(texts().no_such_widget)?;
                self.use_widget(chosen);
                self.remember_widget()?;
                return done;
            }
            Command::PreviewWidget { style } => {
                self.use_widget(style.clamped());
                return done;
            }
            Command::SaveWidget { style } => {
                let style = style.clamped();
                if style.name.is_empty() {
                    return Err(texts().widget_needs_name.into());
                }
                store::save(&widgets_dir(), &style)?;
                self.use_widget(style);
                self.remember_widget()?;
                return Ok(Some(Response::Widgets(store::load_all(&widgets_dir()))));
            }
            Command::DeleteWidget { name } => {
                store::delete(&widgets_dir(), &name)?;
                let all: Vec<WidgetStyle> = store::load_all(&widgets_dir());
                if self.widget.name == name {
                    self.use_widget(pick(all.clone(), &name));
                    self.remember_widget()?;
                }
                return Ok(Some(Response::Widgets(all)));
            }

            Command::SetLanguage { language } => {
                self.set_language(language)?;
                return done;
            }
            Command::SignIn => {
                self.wake()?;
                if let Some(view) = &self.view {
                    view.sign_in()?;
                }
                return done;
            }
            Command::OpenPage => {
                self.wake()?;
                if let Some(view) = &self.view {
                    view.set_visible(true)?;
                    let _ = self.post(&json!({ "cmd": "show" }));
                }
                return done;
            }
            Command::SignOut => {
                self.sign_out()?;
                return done;
            }
            Command::OpenWindow => {
                match self.client_with(Role::Window) {
                    Some(existing) => self.focus(existing),
                    None => open_ui(&[])?,
                }
                return done;
            }
            Command::ToggleWidget => {
                match self.client_with(Role::Widget) {
                    Some(existing) => self.send(existing, Message::Close),
                    None => open_ui(&["--widget"])?,
                }
                return done;
            }
            Command::Quit => {
                self.broadcast(Message::Close);
                #[cfg(windows)]
                unsafe {
                    PostQuitMessage(0)
                };
                #[cfg(target_os = "linux")]
                self.inbox.send(Input::Stop);
                return done;
            }
        };
        self.ask(client, id, message, answer)?;
        Ok(None)
    }

    // ---- page -----------------------------------------------------------

    /// Opens the page if it is closed.
    fn wake(&mut self) -> Result<()> {
        if self.view.is_none() {
            let folder = paths::local_dir()
                .ok_or("Missing application data directory")?
                .join("webview");
            self.page_ready = false;
            self.paused_since = Some(Instant::now());
            self.view_number += 1;
            self.view = Some(WebView::create(
                &folder,
                self.view_number,
                #[cfg(windows)]
                self.inbox.clone(),
                #[cfg(target_os = "linux")]
                &self.tray,
            )?);
            self.broadcast(Message::Sound(self.sound()));
        }
        Ok(())
    }

    /// Closes the page to free its memory. The last state stays on display.
    fn sleep(&mut self) {
        self.remember_position();
        self.view = None;
        self.view_number += 1;
        self.page_ready = false;
        self.state.ready = false;
        self.state.playing = false;
        self.broadcast(Message::Sound(None));
        self.publish_state();
    }

    /// Starts over as somebody who never signed in.
    fn sign_out(&mut self) -> Result<()> {
        self.wake()?;
        if let Some(view) = &self.view {
            view.forget_account()?;
        }
        // Nothing of the old account should come back with the new page.
        self.pending.clear();
        self.fail_waiting();
        self.restore = None;
        self.state = PlayerState {
            volume: self.state.volume,
            ..Default::default()
        };
        self.queue = Queue::default();
        self.broadcast(Message::Queue(self.queue.clone()));
        self.sleep();
        self.retry_wake = self.wake().is_err();
        Ok(())
    }

    /// For when the page that should have answered is gone.
    fn fail_waiting(&mut self) {
        let failed: Vec<_> = self.waiting.drain().map(|(_, w)| w).collect();
        for w in failed {
            self.send(
                w.client,
                Message::reply(w.request, Err(texts().page_restarted.into())),
            );
        }
    }

    /// The process that plays, for windows that show waves.
    fn sound(&self) -> Option<u32> {
        self.view.as_ref().and_then(WebView::process)
    }

    fn remember_position(&mut self) {
        if self.restore.is_some() {
            return;
        }
        let snapshot = self.snapshot();
        if let Some(track) = snapshot.track {
            self.restore = Some(Restore {
                watch: Watch {
                    video_id: Some(track.video_id),
                    playlist_id: snapshot.playlist_id,
                    params: None,
                },
                position: if snapshot.ad { 0.0 } else { snapshot.position },
            });
        }
    }

    fn on_crash(&mut self) {
        let was_playing = self.state.playing;
        self.sleep();
        self.fail_waiting();
        self.crashes
            .retain(|t| t.elapsed() < Duration::from_secs(60));
        self.crashes.push(Instant::now());
        // Beyond the limit, wait until the user asks for something again.
        if self.crashes.len() <= MAX_CRASHES {
            self.retry_wake = self.wake().is_err();
            if was_playing {
                let _ = self.run(0, 0, Command::Resume);
            }
        }
    }

    fn ask(
        &mut self,
        client: ClientId,
        request: u64,
        mut message: Value,
        answer: Answer,
    ) -> Result<()> {
        let id = self.next_id;
        self.next_id += 1;
        message["id"] = id.into();
        message["user"] = true.into();
        self.retry_wake = self.wake().is_err();
        self.waiting.insert(
            id,
            Waiting {
                client,
                request,
                answer,
                since: Instant::now(),
            },
        );
        if self.page_ready {
            self.post(&message)
        } else {
            self.pending.push(message);
            Ok(())
        }
    }

    fn post(&self, message: &Value) -> Result<()> {
        match &self.view {
            Some(view) if self.page_ready => view.post(message),
            _ => Ok(()),
        }
    }

    fn on_page(&mut self, mut message: Value) {
        match message["event"].as_str() {
            #[cfg(target_os = "linux")]
            Some("spectrum") => {
                if let Ok(bands) = serde_json::from_value::<Vec<f32>>(message["bands"].take())
                    && bands.len() == 48
                {
                    self.broadcast(Message::Spectrum(bands));
                }
            }
            Some("ready") => {
                self.page_ready = true;
                let _ = self.post_language();
                let _ = self.post_style();
                for message in std::mem::take(&mut self.pending) {
                    let _ = self.post(&message);
                }
            }
            Some("gone") => {
                // To go on from there after signing in, for example.
                self.remember_position();
                self.page_ready = false;
                self.state.ready = false;
                // Its music went with it, and it can no longer say so.
                self.state.playing = false;
                self.publish_state();
            }
            Some("state") => {
                if let Ok(state) = serde_json::from_value(message["state"].take()) {
                    self.on_state(state);
                }
            }
            Some("queue") if self.restore.is_none() => {
                if let Ok(queue) = serde_json::from_value(message["queue"].take()) {
                    self.queue = queue;
                    self.broadcast(Message::Queue(self.queue.clone()));
                }
            }
            Some("reply") => self.on_reply(message),
            _ => {}
        }
    }

    fn on_reply(&mut self, message: Value) {
        let Some(waiting) = message["id"]
            .as_u64()
            .and_then(|id| self.waiting.remove(&id))
        else {
            return;
        };
        let result = match message["error"].as_str() {
            Some(error) => Err(texts().page_error(error)),
            None => Ok(match waiting.answer {
                Answer::Done => Response::Done,
                Answer::Page => Response::Page(innertube::page(&message["result"])),
                Answer::Lyrics => Response::Lyrics(innertube::lyrics(&message["result"])),
                Answer::Account => Response::Account(innertube::account(&message["result"])),
            }),
        };
        self.send(waiting.client, Message::reply(waiting.request, result));
    }

    fn on_state(&mut self, mut state: PlayerState) {
        // The user may have opened the page to sign in or to switch accounts; put
        // it away afterwards.
        if state.signed_in
            && (!self.state.signed_in || state.account != self.state.account)
            && let Some(view) = &self.view
            && view.is_visible()
        {
            let _ = view.set_visible(false);
        }
        if self.restore.is_some() {
            if state.playing {
                // Started from the page itself.
                self.restore = None;
            } else {
                // Keep showing the track we will return to, not the page's.
                self.state.signed_in = state.signed_in;
                self.state.account = state.account;
                self.state.ready = true;
                self.publish_state();
                return;
            }
        }
        // Between tracks the page briefly has none.
        if state.track.is_none() {
            state.track = self.state.track.take();
        }
        self.state = state;
        self.state_at = Instant::now();
        self.publish_state();
    }

    // ---- state ----------------------------------------------------------

    /// The state as of now, with the position moved along.
    fn snapshot(&self) -> PlayerState {
        let mut state = self.state.clone();
        if state.playing {
            state.position += self.state_at.elapsed().as_secs_f64() * state.rate;
            if state.duration > 0.0 {
                state.position = state.position.min(state.duration);
            }
        }
        state.sleep_in = self
            .sleep_at
            .map(|at| at.saturating_duration_since(Instant::now()).as_secs());
        state
    }

    fn publish_state(&mut self) {
        if self.state.playing {
            self.paused_since = None;
        } else {
            self.paused_since.get_or_insert_with(Instant::now);
        }
        let state = self.snapshot();
        self.tray.update(&state);
        #[cfg(windows)]
        if let Some(media) = &mut self.media {
            let _ = media.update(&state);
        }
        #[cfg(windows)]
        if let Some(board) = &mut self.board {
            board.update(&state);
        }
        self.broadcast(Message::State(state));
    }

    fn on_tick(&mut self) {
        #[cfg(windows)]
        if let Some(since) = &mut self.only_for_board {
            if self.board.as_ref().is_some_and(Board::watched) {
                *since = Instant::now();
            } else if since.elapsed() >= BOARD_LINGER {
                unsafe { PostQuitMessage(0) };
            }
        }
        if self.retry_wake {
            self.retry_wake = self.wake().is_err();
        }
        if self.sleep_at.is_some_and(|at| at <= Instant::now()) {
            self.sleep_at = None;
            let _ = self.run(0, 0, Command::Pause);
            self.publish_state();
        }
        let expired: Vec<u64> = self
            .waiting
            .iter()
            .filter(|(_, w)| w.since.elapsed() > REPLY_TIMEOUT)
            .map(|(id, _)| *id)
            .collect();
        for id in expired {
            self.pending.retain(|m| m["id"] != id);
            if let Some(w) = self.waiting.remove(&id) {
                let error = texts().page_silent.to_owned();
                self.send(w.client, Message::reply(w.request, Err(error)));
            }
        }
        let idle = self
            .paused_since
            .is_some_and(|since| since.elapsed() >= self.idle);
        let in_use =
            !self.waiting.is_empty() || self.view.as_ref().is_some_and(WebView::is_visible);
        if idle && !in_use && self.view.is_some() {
            self.sleep();
        }
    }

    fn set_sleep_timer(&mut self, minutes: u32) {
        self.sleep_at =
            (minutes > 0).then(|| Instant::now() + Duration::from_secs(minutes as u64 * 60));
        self.publish_state();
    }

    // ---- language -------------------------------------------------------

    fn post_language(&self) -> Result<()> {
        self.post(&json!({ "cmd": "language", "code": language::current().code() }))
    }

    fn set_language(&mut self, language: Language) -> Result<()> {
        language.activate();
        self.settings.set_language(language);
        self.tray.translate();
        // Before the windows, which load their pages again.
        let _ = self.post_language();
        self.broadcast(Message::Language(Some(language)));
        self.publish_state();
        self.settings.save()?;
        Ok(())
    }

    // ---- playstyles -----------------------------------------------------

    fn post_style(&self) -> Result<()> {
        let (mode, sound) = (&self.preset.mode, &self.preset.sound);
        self.post(&json!({
            "cmd": "style",
            "style": {
                "speed": mode.speed,
                "fade": mode.fade_ms,
                "radio": mode.radio,
                "eq": sound.eq,
                "bass": sound.bass,
                "normalize": sound.normalize,
                "keepPitch": sound.keep_pitch,
            },
        }))
    }

    /// `chosen` is false for edits, which should not restart timers or touch
    /// shuffle and repeat on every change.
    fn use_preset(&mut self, preset: Preset, chosen: bool) {
        self.preset = preset;
        let _ = self.post_style();
        if chosen {
            let mode = self.preset.mode.clone();
            if self.page_ready {
                if mode.shuffle.is_some_and(|on| on != self.state.shuffle) {
                    let _ = self.post(&json!({ "cmd": "shuffle" }));
                }
                if let Some(mode) = mode.repeat {
                    let _ = self.post(&json!({ "cmd": "repeat", "mode": mode }));
                }
            }
            if mode.sleep_minutes > 0 {
                self.set_sleep_timer(mode.sleep_minutes);
            }
        }
        self.broadcast(Message::Preset(self.preset.clone()));
    }

    fn remember_preset(&mut self) -> Result<()> {
        self.settings.preset = self.preset.name.clone();
        self.settings.save()?;
        Ok(())
    }

    // ---- themes ---------------------------------------------------------

    /// Only the windows care about it.
    fn use_theme(&mut self, theme: Theme) {
        self.theme = theme;
        self.broadcast(Message::Theme(self.theme.clone().into()));
    }

    fn remember_theme(&mut self) -> Result<()> {
        self.settings.theme = self.theme.name.clone();
        self.settings.save()?;
        Ok(())
    }

    // ---- styles of the widget -------------------------------------------

    fn use_widget(&mut self, style: WidgetStyle) {
        self.widget = style;
        self.broadcast(Message::Widget(self.widget.clone().into()));
    }

    fn remember_widget(&mut self) -> Result<()> {
        self.settings.widget = self.widget.name.clone();
        self.settings.save()?;
        Ok(())
    }
}

fn api(mut message: Value) -> Value {
    message["cmd"] = "api".into();
    message
}

fn edit_playlist(playlist_id: &str, action: Value) -> Value {
    api(json!({
        "endpoint": "browse/edit_playlist",
        "body": {
            "playlistId": playlist_id.strip_prefix("VL").unwrap_or(playlist_id),
            "actions": [action],
        },
    }))
}

fn search_params(filter: SearchFilter) -> Option<&'static str> {
    Some(match filter {
        SearchFilter::All => return None,
        SearchFilter::Songs => "EgWKAQIIAWoKEAkQBRAKEAMQBA==",
        SearchFilter::Albums => "EgWKAQIYAWoKEAkQChAFEAMQBA==",
        SearchFilter::Artists => "EgWKAQIgAWoKEAkQChAFEAMQBA==",
        SearchFilter::Playlists => "EgeKAQQoAEABagoQAxAEEAoQCRAF",
    })
}

fn config_dir() -> PathBuf {
    paths::config_dir().unwrap_or_default()
}

fn presets_dir() -> PathBuf {
    config_dir().join("presets")
}

fn themes_dir() -> PathBuf {
    config_dir().join("themes")
}

fn widgets_dir() -> PathBuf {
    config_dir().join(widget::FOLDER)
}

/// The UI ships next to the host and must outlive or predecease it freely.
fn open_ui(args: &[&str]) -> Result<()> {
    let exe =
        std::env::current_exe()?.with_file_name(format!("ytmr{}", std::env::consts::EXE_SUFFIX));
    let mut command = std::process::Command::new(exe);
    #[cfg(windows)]
    {
        unsafe {
            let _ = AllowSetForegroundWindow(ASFW_ANY);
        }
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x8);
    }
    let mut child = command.args(args).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
