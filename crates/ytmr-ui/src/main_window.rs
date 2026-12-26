//! Controller of the main window. Lives on the UI thread.

use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

use slint::{
    Color, ComponentHandle, Global, Model, ModelRc, SharedString, Timer, TimerMode, VecModel,
};
use ytmr_core::{
    model::{
        Item as Entry, ItemKind, Like, Page, PlayerState, Queue, Repeat, ShelfStyle, Target, Watch,
    },
    preset::Layout,
    protocol::{Command, Library, Message, Response, Role, SearchFilter, Source},
};

use crate::{
    App, Item, MainWindow, Row, RowKind, Section, Style, clock, desktop,
    link::{self, Event, Host},
    palette::{self, Palette},
    pictures, quit, raise,
    style::Styles,
};

type Reply = Result<Response, String>;
type OnReply = Box<dyn FnOnce(&mut Controller, Reply)>;

const LIBRARY: [Library; 5] = [
    Library::Playlists,
    Library::Songs,
    Library::Albums,
    Library::Artists,
    Library::History,
];
const FILTERS: [SearchFilter; 5] = [
    SearchFilter::All,
    SearchFilter::Songs,
    SearchFilter::Albums,
    SearchFilter::Artists,
    SearchFilter::Playlists,
];

#[derive(Clone, PartialEq)]
enum Place {
    Home,
    Search(String, usize),
    Library(usize),
    Detail(Target),
}

impl Place {
    fn section(&self) -> Section {
        match self {
            Self::Home => Section::Home,
            Self::Search(..) => Section::Search,
            Self::Library(_) => Section::Library,
            Self::Detail(_) => Section::Detail,
        }
    }
}

struct View {
    place: Place,
    page: Page,
    loading: bool,
    error: Option<String>,
}

impl View {
    fn new(place: Place) -> Self {
        Self {
            place,
            page: Page::default(),
            loading: false,
            error: None,
        }
    }
}

struct Playlist {
    id: String,
    name: String,
}

struct Controller {
    window: MainWindow,
    host: Host,
    waiting: HashMap<u64, OnReply>,
    next_id: u64,

    view: View,
    /// Changes whenever another page is shown, to drop late answers.
    visit: u64,
    history: Vec<View>,
    rows: Rc<VecModel<Row>>,
    playlists: Vec<Playlist>,

    state: PlayerState,
    state_at: Instant,
    notice: Timer,

    styles: Styles,
    /// A preview is on its way; what the host reports meanwhile is outdated.
    previewing: bool,
    preview_again: bool,
    cover: Option<Color>,
    cover_url: String,
    /// Track the lyrics on screen belong to.
    lyrics_of: String,
}

/// Pages kept for going back.
const HISTORY: usize = 20;

thread_local! {
    static CONTROLLER: RefCell<Option<Controller>> = const { RefCell::new(None) };
}

fn with(f: impl FnOnce(&mut Controller)) {
    CONTROLLER.with_borrow_mut(|c| {
        if let Some(c) = c {
            f(c);
        }
    });
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    desktop::select_backend(|attributes| {
        let position = desktop::centered(1120.0, 690.0);
        attributes.with_position(position)
    })?;
    let window = MainWindow::new()?;
    let host = link::connect(Role::Window, |event| {
        let _ = slint::invoke_from_event_loop(move || with(|c| c.on_event(event)));
    });

    let weak = window.as_weak();
    pictures::start(32 * 1024 * 1024, 3, move || {
        if let Some(window) = weak.upgrade() {
            let app = App::get(&window);
            app.set_pictures(app.get_pictures().wrapping_add(1));
        }
        with(|c| c.read_cover());
    });

    bind(&window);
    let rows = Rc::new(VecModel::default());
    App::get(&window).set_rows(ModelRc::from(rows.clone()));
    window.show()?;
    let styles = Styles::new(&window);
    CONTROLLER.set(Some(Controller {
        window,
        host,
        waiting: HashMap::new(),
        next_id: 1,
        view: View::new(Place::Home),
        visit: 0,
        history: Vec::new(),
        rows,
        playlists: Vec::new(),
        state: PlayerState::default(),
        state_at: Instant::now(),
        notice: Timer::default(),
        styles,
        previewing: false,
        preview_again: false,
        cover: None,
        cover_url: String::new(),
        lyrics_of: String::new(),
    }));

    let clock = Timer::default();
    clock.start(TimerMode::Repeated, Duration::from_millis(500), || {
        with(|c| c.show_position());
    });
    slint::run_event_loop()?;
    CONTROLLER.take();
    Ok(())
}

fn bind(window: &MainWindow) {
    let app = App::get(window);
    app.on_picture(|url, size, _| pictures::get(&url, size.max(1) as u32));

    app.on_toggle(|| with(|c| c.command(Command::Toggle)));
    app.on_next(|| with(|c| c.command(Command::Next)));
    app.on_previous(|| with(|c| c.command(Command::Previous)));
    app.on_seek(|position| with(|c| c.seek(position as f64)));
    app.on_set_volume(|value| with(|c| c.set_volume(value as f64)));
    app.on_toggle_shuffle(|| with(|c| c.command(Command::Shuffle)));
    app.on_cycle_repeat(|| with(|c| c.cycle_repeat()));
    app.on_toggle_like(|| with(|c| c.toggle_like()));
    app.on_sleep_timer(|minutes| {
        with(|c| {
            c.command(Command::SleepTimer {
                minutes: minutes.max(0) as u32,
            })
        })
    });
    app.on_jump(|index| with(|c| c.command(Command::Jump { index: at(index) })));
    app.on_remove(|index| with(|c| c.command(Command::Remove { index: at(index) })));

    app.on_go(|section| with(|c| c.go(section)));
    app.on_back(|| with(|c| c.back()));
    app.on_search(|| with(|c| c.search()));
    app.on_open_library(|tab| with(|c| c.visit(Place::Library(at(tab)))));
    app.on_open(|shelf, index| with(|c| c.open(at(shelf), at(index))));
    app.on_play(|shelf, index| with(|c| c.play(at(shelf), at(index))));
    app.on_play_page(|| {
        with(|c| {
            if let Some(watch) = c.view.page.watch.clone() {
                c.command(Command::Play { watch });
            }
        })
    });
    // Asked for while the list is being laid out, so finish that first.
    app.on_load_more(|| Timer::single_shot(Duration::ZERO, || with(|c| c.load_more())));
    app.on_enqueue(|shelf, index, next| with(|c| c.enqueue(at(shelf), at(index), next)));
    app.on_add_to_playlist(|shelf, index, playlist| {
        with(|c| c.add_to_playlist(at(shelf), at(index), at(playlist)))
    });
    app.on_remove_from_playlist(|shelf, index| {
        with(|c| c.remove_from_playlist(at(shelf), at(index)))
    });
    app.on_sign_in(|| with(|c| c.command(Command::SignIn)));
    app.on_toggle_widget(|| with(|c| c.command(Command::ToggleWidget)));

    let style = Style::get(window);
    style.on_edited(|| {
        with(|c| {
            c.styles.read();
            c.preview();
        })
    });
    style.on_set_eq(|band, gain| {
        with(|c| {
            c.styles.set_eq(at(band), gain as f64);
            c.preview();
        })
    });
    style.on_flat_eq(|| {
        with(|c| {
            for band in 0..c.styles.draft.sound.eq.len() {
                c.styles.set_eq(band, 0.0);
            }
            c.preview();
        })
    });
    style.on_choose(|index| with(|c| c.choose_style(at(index))));
    style.on_save(|| with(|c| c.save_style()));
    style.on_delete(|| with(|c| c.delete_style()));
}

/// Indexes come from our own models; anything odd simply finds nothing.
fn at(index: i32) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}

impl Controller {
    fn app(&self) -> App<'_> {
        App::get(&self.window)
    }

    // ---- host -----------------------------------------------------------

    fn ask(&mut self, command: Command, reply: impl FnOnce(&mut Self, Reply) + 'static) {
        let id = self.next_id;
        self.next_id += 1;
        self.waiting.insert(id, Box::new(reply));
        self.host.send(id, command);
    }

    /// For commands whose effect shows up in the state; only errors matter.
    fn command(&mut self, command: Command) {
        self.ask(command, |c, reply| {
            if let Err(e) = reply {
                c.notify(&e);
            }
        });
    }

    fn on_event(&mut self, event: Event) {
        match event {
            Event::Connected => {
                self.app().set_connected(true);
                if self.view.page.shelves.is_empty() {
                    self.load();
                }
                self.load_playlists();
                self.load_styles();
            }
            Event::Refused => quit(),
            Event::Lost => {
                self.app().set_connected(false);
                self.state.playing = false;
                for (_, reply) in std::mem::take(&mut self.waiting) {
                    reply(self, Err("Mất kết nối với trình phát nền".into()));
                }
            }
            Event::Message(message) => self.on_message(*message),
        }
    }

    fn on_message(&mut self, message: Message) {
        match message {
            Message::Reply { id, ok, error } => {
                if let Some(reply) = self.waiting.remove(&id) {
                    let result = ok.ok_or_else(|| error.unwrap_or_default());
                    reply(self, result);
                }
            }
            Message::State(state) => self.on_state(state),
            Message::Queue(queue) => self.show_queue(queue),
            Message::Preset(preset) => {
                if !self.previewing {
                    self.styles.set_current(preset);
                    self.show_theme();
                }
            }
            Message::Focus => raise(self.window.window()),
            Message::Close => quit(),
        }
    }

    fn notify(&mut self, text: &str) {
        self.app().set_notice(text.into());
        self.notice
            .start(TimerMode::SingleShot, Duration::from_secs(4), || {
                with(|c| c.app().set_notice(SharedString::new()));
            });
    }

    // ---- player ---------------------------------------------------------

    fn on_state(&mut self, state: PlayerState) {
        let signed_in = state.ready && state.signed_in && !self.state.signed_in;
        let was_known = self.state.ready;
        self.state = state;
        self.state_at = Instant::now();
        let s = &self.state;
        let app = self.app();
        app.set_ready(s.ready);
        if s.ready {
            app.set_signed_in(s.signed_in);
        }
        let track = s.track.clone().unwrap_or_default();
        app.set_video_id(track.video_id.into());
        app.set_title(track.title.into());
        app.set_artist(track.artist.into());
        let thumb = track.thumbnail.unwrap_or_default();
        app.set_thumb(thumb.as_str().into());
        app.set_playing(s.playing);
        app.set_ad(s.ad);
        app.set_volume(s.volume as f32);
        app.set_shuffle(s.shuffle);
        app.set_liked(s.like == Like::Like);
        app.set_repeat(match s.repeat {
            Repeat::None => 0,
            Repeat::All => 1,
            Repeat::One => 2,
        });
        self.show_position();
        if self.cover_url != thumb {
            self.cover_url = thumb;
            self.read_cover();
        }
        self.load_lyrics();
        // Signing in changes everything that was loaded before.
        if signed_in && was_known {
            self.history.clear();
            self.load();
            self.load_playlists();
        }
    }

    fn show_position(&self) {
        let s = &self.state;
        let elapsed = self.state_at.elapsed().as_secs_f64();
        let mut position = s.position;
        if s.playing {
            position = (position + elapsed * s.rate).min(s.duration.max(position));
        }
        let app = self.app();
        app.set_position(position as f32);
        app.set_duration(s.duration as f32);
        app.set_position_text(clock(position).into());
        app.set_duration_text(clock(s.duration).into());
        app.set_sleep_text(match s.sleep_in {
            Some(left) => format!("Tắt sau {}", clock((left as f64 - elapsed).max(0.0))).into(),
            None => SharedString::new(),
        });
    }

    fn seek(&mut self, position: f64) {
        // Show it right away; the host confirms shortly after.
        self.state.position = position;
        self.state_at = Instant::now();
        self.show_position();
        self.command(Command::Seek { position });
    }

    fn set_volume(&mut self, value: f64) {
        let value = value.clamp(0.0, 100.0).round();
        if value != self.state.volume {
            self.state.volume = value;
            self.app().set_volume(value as f32);
            self.command(Command::Volume { value });
        }
    }

    fn cycle_repeat(&mut self) {
        let mode = match self.state.repeat {
            Repeat::None => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::None,
        };
        self.command(Command::Repeat { mode });
    }

    fn toggle_like(&mut self) {
        let Some(track) = &self.state.track else {
            return;
        };
        let status = match self.state.like {
            Like::Like => Like::Indifferent,
            _ => Like::Like,
        };
        let video_id = track.video_id.clone();
        self.command(Command::Like { video_id, status });
    }

    fn show_queue(&self, queue: Queue) {
        let items: Vec<Item> = queue
            .tracks
            .into_iter()
            .map(|t| Item {
                title: t.title.into(),
                subtitle: t.artist.into(),
                length: t.length.into(),
                thumb: t.thumbnail.unwrap_or_default().into(),
                video_id: t.video_id.into(),
                ..Default::default()
            })
            .collect();
        let app = self.app();
        app.set_queue_current(queue.current.map_or(-1, |i| i as i32));
        // Moving to the next track leaves the list alone; keep the scroll.
        let shown = app.get_queue();
        if shown.row_count() != items.len() || !shown.iter().eq(items.iter().cloned()) {
            app.set_queue(ModelRc::new(VecModel::from(items)));
        }
    }

    // ---- playstyle ------------------------------------------------------

    fn load_styles(&mut self) {
        self.ask(Command::Presets, Self::show_styles);
    }

    fn show_styles(&mut self, reply: Reply) {
        match reply {
            Ok(Response::Presets(all)) => self.styles.set_all(all),
            Ok(_) => {}
            Err(e) => self.notify(&e),
        }
    }

    /// Finds the main color once the cover has arrived.
    fn read_cover(&mut self) {
        // Small enough to be quick, and rarely more than one of them.
        const SIZE: u32 = 48;
        if self.cover_url.is_empty() {
            self.cover = None;
        } else {
            let picture = pictures::get(&self.cover_url, SIZE);
            let Some(pixels) = picture.to_rgb8().filter(|p| p.width() > 0) else {
                // Keep the old colors until then.
                return;
            };
            self.cover = palette::main_color(pixels.as_slice());
        }
        self.show_theme();
    }

    fn show_theme(&mut self) {
        self.styles
            .apply_theme(Palette::new(&self.styles.draft.look, self.cover));
        self.load_lyrics();
    }

    /// Lets the host play what the page shows. One at a time, so that dragging
    /// a slider does not queue up hundreds.
    fn preview(&mut self) {
        self.show_theme();
        if self.previewing {
            self.preview_again = true;
            return;
        }
        self.previewing = true;
        let preset = self.styles.draft.clone();
        self.ask(Command::PreviewPreset { preset }, |c, reply| {
            c.previewing = false;
            if let Err(e) = reply {
                c.preview_again = false;
                c.notify(&e);
            } else if std::mem::take(&mut c.preview_again) {
                c.preview();
            }
        });
    }

    fn choose_style(&mut self, index: usize) {
        if let Some(name) = self.styles.name_at(index) {
            self.command(Command::UsePreset { name });
        }
    }

    fn save_style(&mut self) {
        let name = Style::get(&self.window).get_new_name().trim().to_owned();
        let mut preset = self.styles.draft.clone();
        preset.name = name;
        self.ask(Command::SavePreset { preset }, |c, reply| {
            let saved = reply.is_ok();
            c.show_styles(reply);
            if saved {
                c.notify("Đã lưu playstyle");
            }
        });
    }

    fn delete_style(&mut self) {
        let name = self.styles.draft.name.clone();
        self.ask(Command::DeletePreset { name }, Self::show_styles);
    }

    /// Fetches the lyrics if they are on screen and not there yet.
    fn load_lyrics(&mut self) {
        let video_id = match &self.state.track {
            Some(track) => track.video_id.clone(),
            None => return,
        };
        let app = self.app();
        let shown =
            app.get_section() == Section::Player && self.styles.draft.look.layout == Layout::Lyrics;
        if !shown || self.lyrics_of == video_id {
            return;
        }
        app.set_lyrics(SharedString::new());
        app.set_lyrics_status("Đang tải lời…".into());
        self.lyrics_of = video_id.clone();
        let asked = video_id.clone();
        self.ask(Command::Lyrics { video_id }, move |c, reply| {
            if c.lyrics_of != asked {
                return;
            }
            let app = c.app();
            match reply {
                Ok(Response::Lyrics(Some(lyrics))) => {
                    app.set_lyrics(lyrics.text.into());
                    app.set_lyrics_source(lyrics.source.into());
                }
                Ok(_) => app.set_lyrics_status("Bài này chưa có lời.".into()),
                Err(e) => app.set_lyrics_status(e.into()),
            }
        });
    }

    // ---- pages ----------------------------------------------------------

    fn go(&mut self, section: Section) {
        if matches!(section, Section::Player | Section::Style) {
            self.app().set_section(section);
            self.show_back();
            self.load_lyrics();
            return;
        }
        // Coming back from the player: the page is still there.
        if self.view.place.section() == section && self.app().get_section() != section {
            self.app().set_section(section);
            self.show_back();
            return;
        }
        self.visit(match section {
            Section::Search => {
                let app = self.app();
                Place::Search(app.get_search_text().into(), at(app.get_search_filter()))
            }
            Section::Library => Place::Library(at(self.app().get_library_tab())),
            _ => Place::Home,
        });
    }

    fn visit(&mut self, place: Place) {
        // Switching tabs or repeating a search is not a step to go back over.
        let sideways =
            place.section() == self.view.place.section() && place.section() != Section::Detail;
        let old = std::mem::replace(&mut self.view, View::new(place));
        if !sideways && !old.page.shelves.is_empty() {
            self.history.push(old);
            if self.history.len() > HISTORY {
                self.history.remove(0);
            }
        }
        self.show_view();
        self.load();
    }

    fn back(&mut self) {
        let section = self.app().get_section();
        if section == self.view.place.section() {
            let Some(view) = self.history.pop() else {
                return;
            };
            self.view = view;
        }
        self.show_view();
        if self.view.page.shelves.is_empty() {
            self.load();
        }
    }

    fn search(&mut self) {
        let app = self.app();
        let place = Place::Search(
            app.get_search_text().trim().into(),
            at(app.get_search_filter()),
        );
        self.visit(place);
    }

    /// Requests the current page from its beginning.
    fn load(&mut self) {
        let command = match self.view.place.clone() {
            Place::Home => Command::Home,
            Place::Search(query, _) if query.is_empty() => {
                self.show_view();
                return;
            }
            Place::Search(query, filter) => Command::Search {
                query,
                filter: FILTERS.get(filter).copied().unwrap_or_default(),
            },
            Place::Library(tab) => Command::Library {
                section: LIBRARY.get(tab).copied().unwrap_or(Library::Playlists),
            },
            Place::Detail(target) => Command::Browse { target },
        };
        self.view.page = Page::default();
        self.view.error = None;
        self.rows.set_vec(Vec::new());
        self.request_page(command);
    }

    fn load_more(&mut self) {
        if self.view.loading {
            return;
        }
        let Some(token) = self.view.page.continuation.take() else {
            return;
        };
        let source = match self.view.place {
            Place::Search(..) => Source::Search,
            _ => Source::Browse,
        };
        self.request_page(Command::More { source, token });
    }

    fn request_page(&mut self, command: Command) {
        self.view.loading = true;
        self.visit += 1;
        let visit = self.visit;
        self.show_status();
        self.ask(command, move |c, reply| {
            if c.visit != visit {
                return;
            }
            c.view.loading = false;
            match reply {
                Ok(Response::Page(page)) => c.add_page(page),
                Ok(_) => {}
                Err(e) if c.view.page.shelves.is_empty() => c.view.error = Some(e),
                Err(e) => c.notify(&e),
            }
            c.show_status();
        });
    }

    fn add_page(&mut self, mut page: Page) {
        let first_shelf = self.view.page.shelves.len();
        // The line that asked for more gives way to what it asked for.
        if first_shelf > 0
            && let Some(last) = self.rows.row_count().checked_sub(1)
        {
            self.rows.remove(last);
        }
        let lines = self.lines(&page, first_shelf);
        if first_shelf == 0 {
            self.rows.set_vec(lines);
            self.view.page = page;
        } else {
            self.rows.extend(lines);
            self.view.page.continuation = page.continuation.take();
            self.view.page.shelves.append(&mut page.shelves);
        }
    }

    /// Flattens shelves into lines; the first is number `first_shelf`.
    fn lines(&self, page: &Page, first_shelf: usize) -> Vec<Row> {
        let own = self.shown_playlist().is_some();
        let mut lines = Vec::new();
        if first_shelf == 0 && !page.title.is_empty() {
            lines.push(Row {
                kind: RowKind::Header,
                title: page.title.as_str().into(),
                subtitle: page.subtitle.as_str().into(),
                playable: page.watch.is_some(),
                item: Item {
                    thumb: page.thumbnail.clone().unwrap_or_default().into(),
                    ..Default::default()
                },
                ..Default::default()
            });
        }
        for (i, shelf) in page.shelves.iter().enumerate() {
            let number = (first_shelf + i) as i32;
            if !shelf.title.is_empty() {
                lines.push(Row {
                    kind: RowKind::Title,
                    title: shelf.title.as_str().into(),
                    ..Default::default()
                });
            }
            let items = shelf.items.iter().map(|e| to_item(e, own));
            match shelf.style {
                ShelfStyle::Cards => lines.push(Row {
                    kind: RowKind::Cards,
                    shelf: number,
                    cards: ModelRc::new(VecModel::from_iter(items)),
                    ..Default::default()
                }),
                ShelfStyle::Rows => lines.extend(items.enumerate().map(|(i, item)| Row {
                    kind: RowKind::Item,
                    shelf: number,
                    index: i as i32,
                    item,
                    ..Default::default()
                })),
            }
        }
        if page.continuation.is_some() {
            lines.push(Row {
                kind: RowKind::More,
                ..Default::default()
            });
        }
        lines
    }

    fn show_view(&self) {
        let app = self.app();
        app.set_section(self.view.place.section());
        match &self.view.place {
            Place::Library(tab) => app.set_library_tab(*tab as i32),
            Place::Search(query, filter) => {
                app.set_search_text(query.into());
                app.set_search_filter(*filter as i32);
            }
            _ => {}
        }
        self.rows.set_vec(self.lines(&self.view.page, 0));
        self.show_status();
        self.show_back();
    }

    fn show_back(&self) {
        let app = self.app();
        let elsewhere = app.get_section() != self.view.place.section();
        app.set_can_go_back(elsewhere || !self.history.is_empty());
    }

    fn show_status(&self) {
        let app = self.app();
        app.set_loading(self.view.loading);
        app.set_empty_text(match (&self.view.error, &self.view.place) {
            (Some(error), _) => error.as_str().into(),
            (_, Place::Search(query, _)) if query.is_empty() => {
                "Nhập từ khóa rồi nhấn Enter.".into()
            }
            (_, Place::Search(..)) => "Không tìm thấy kết quả nào.".into(),
            (_, Place::Library(_)) if !self.state.signed_in => {
                "Đăng nhập để xem thư viện của bạn.".into()
            }
            (_, Place::Library(_)) => "Mục này chưa có gì.".into(),
            _ => "Không có nội dung.".into(),
        });
    }

    // ---- entries --------------------------------------------------------

    fn entry(&self, shelf: usize, index: usize) -> Option<&Entry> {
        self.view.page.shelves.get(shelf)?.items.get(index)
    }

    fn open(&mut self, shelf: usize, index: usize) {
        let Some(entry) = self.entry(shelf, index) else {
            return;
        };
        match (&entry.target, &entry.watch) {
            (Some(target), _) if entry.kind != ItemKind::Track => {
                let place = Place::Detail(target.clone());
                self.visit(place);
            }
            (_, Some(watch)) => {
                let watch = watch.clone();
                self.command(Command::Play { watch });
            }
            _ => {}
        }
    }

    fn play(&mut self, shelf: usize, index: usize) {
        match self.entry(shelf, index).map(|e| e.watch.clone()) {
            Some(Some(watch)) => self.command(Command::Play { watch }),
            // Artists have nothing to play from a list; their page does.
            Some(None) => self.open(shelf, index),
            None => {}
        }
    }

    fn enqueue(&mut self, shelf: usize, index: usize, next: bool) {
        let Some(video_id) = self.entry(shelf, index).and_then(video_id) else {
            return;
        };
        self.ask(Command::Enqueue { video_id, next }, move |c, reply| {
            c.notify(&match reply {
                Ok(_) if next => "Sẽ phát tiếp theo".to_owned(),
                Ok(_) => "Đã thêm vào hàng đợi".to_owned(),
                Err(e) => e,
            });
        });
    }

    // ---- playlists ------------------------------------------------------

    fn load_playlists(&mut self) {
        let section = Library::Playlists;
        self.ask(Command::Library { section }, |c, reply| {
            let Ok(Response::Page(page)) = reply else {
                return;
            };
            c.playlists = page
                .shelves
                .into_iter()
                .flat_map(|s| s.items)
                .filter_map(|e| {
                    let id = e.target?.browse_id;
                    // Liked songs and saved episodes cannot be edited directly.
                    (id.starts_with("VLPL")).then_some(Playlist { id, name: e.title })
                })
                .collect();
            let names: Vec<SharedString> =
                c.playlists.iter().map(|p| p.name.as_str().into()).collect();
            c.app().set_playlists(ModelRc::new(VecModel::from(names)));
        });
    }

    /// Id of the playlist on screen if it is in the user's library.
    fn shown_playlist(&self) -> Option<String> {
        let Place::Detail(target) = &self.view.place else {
            return None;
        };
        self.playlists
            .iter()
            .find(|p| p.id == target.browse_id)
            .map(|p| p.id.clone())
    }

    fn add_to_playlist(&mut self, shelf: usize, index: usize, playlist: usize) {
        let (Some(video_id), Some(playlist)) = (
            self.entry(shelf, index).and_then(video_id),
            self.playlists.get(playlist),
        ) else {
            return;
        };
        let name = playlist.name.clone();
        let command = Command::AddToPlaylist {
            playlist_id: playlist.id.clone(),
            video_id,
        };
        self.ask(command, move |c, reply| match reply {
            Ok(_) => c.notify(&format!("Đã thêm vào {name}")),
            Err(e) => c.notify(&e),
        });
    }

    fn remove_from_playlist(&mut self, shelf: usize, index: usize) {
        let Some(entry) = self.entry(shelf, index) else {
            return;
        };
        let (Some(playlist_id), Some(video_id), Some(set_video_id)) = (
            self.shown_playlist(),
            video_id(entry),
            entry.set_video_id.clone(),
        ) else {
            return;
        };
        let command = Command::RemoveFromPlaylist {
            playlist_id,
            video_id,
            set_video_id: set_video_id.clone(),
        };
        self.ask(command, move |c, reply| match reply {
            Ok(_) => {
                for shelf in &mut c.view.page.shelves {
                    shelf
                        .items
                        .retain(|e| e.set_video_id.as_deref() != Some(&set_video_id));
                }
                c.rows.set_vec(c.lines(&c.view.page, 0));
                c.notify("Đã xóa khỏi playlist");
            }
            Err(e) => c.notify(&e),
        });
    }
}

fn video_id(entry: &Entry) -> Option<String> {
    match (&entry.kind, &entry.watch) {
        (ItemKind::Track, Some(Watch { video_id, .. })) => video_id.clone(),
        _ => None,
    }
}

fn to_item(entry: &Entry, own_playlist: bool) -> Item {
    Item {
        title: entry.title.as_str().into(),
        subtitle: entry.subtitle.as_str().into(),
        length: entry.length.as_str().into(),
        thumb: entry.thumbnail.clone().unwrap_or_default().into(),
        video_id: video_id(entry).unwrap_or_default().into(),
        round: entry.kind == ItemKind::Artist,
        removable: own_playlist && entry.set_video_id.is_some(),
    }
}
