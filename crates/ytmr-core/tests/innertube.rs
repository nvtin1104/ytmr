//! Runs the parser over recorded responses, shortened to a few entries per
//! list. In the `library_*`, `history` and `liked` ones every text, id and URL
//! is a placeholder.

use serde_json::{Value, json};
use ytmr_core::{
    innertube,
    model::{ItemKind, Page, ShelfStyle},
};

fn load(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn page(name: &str) -> Page {
    let page = innertube::page(&load(name));
    for item in page.shelves.iter().flat_map(|s| &s.items) {
        assert!(item.watch.is_some() || item.target.is_some(), "{item:?}");
        assert!(!item.title.is_empty(), "{item:?}");
    }
    page
}

fn shape(page: &Page) -> Vec<(&str, ShelfStyle, usize)> {
    page.shelves
        .iter()
        .map(|s| (s.title.as_str(), s.style, s.items.len()))
        .collect()
}

use ShelfStyle::{Cards, Rows};

#[test]
fn home_and_its_continuation() {
    let home = page("home");
    assert_eq!(
        shape(&home),
        [("Song mixes", Rows, 4), ("Long listens", Rows, 4)]
    );
    assert!(home.continuation.is_some());

    let more = page("home_more");
    assert_eq!(more.shelves[0].style, Cards);
    assert_eq!(more.shelves.len(), 3);
    assert!(more.continuation.is_some());
}

#[test]
fn search_finds_every_kind() {
    let search = page("search");
    assert_eq!(shape(&search), [("Queen", Rows, 4), ("", Rows, 3)]);
    assert_eq!(search.shelves[0].items[0].kind, ItemKind::Artist);
    let song = &search.shelves[0].items[1];
    assert_eq!((song.kind, song.length.as_str()), (ItemKind::Track, "5:55"));
    let kinds: Vec<_> = search.shelves[1].items.iter().map(|i| i.kind).collect();
    assert!(kinds.contains(&ItemKind::Album) && kinds.contains(&ItemKind::Playlist));
}

#[test]
fn song_search_and_its_continuation() {
    let songs = page("songs");
    let first = &songs.shelves[0].items[0];
    assert_eq!(first.title, "Bohemian Rhapsody");
    assert_eq!(first.subtitle, "Queen • A Night At The Opera • 2.7B plays");
    assert_eq!(first.length, "5:55");
    assert!(songs.continuation.is_some());

    let more = page("songs_more");
    assert_eq!(more.shelves[0].items.len(), 4);
    assert!(more.continuation.is_some());
}

#[test]
fn artist() {
    let artist = page("artist");
    assert_eq!(artist.title, "Rick Astley");
    assert!(artist.watch.is_some() && artist.thumbnail.is_some());
    let titles: Vec<_> = shape(&artist).iter().map(|s| s.0).collect();
    assert_eq!(titles, ["Top songs", "Albums", "Singles & EPs", "Videos"]);
    assert_eq!(artist.shelves[1].items[0].kind, ItemKind::Album);
}

#[test]
fn album_and_playlist() {
    let album = page("album");
    assert_eq!(album.title, "Bohemian Rhapsody (The Original Soundtrack)");
    assert!(album.subtitle.starts_with("Queen • Album • 2018"));
    assert_eq!(album.shelves[0].items[0].length, "0:26");
    assert!(album.watch.unwrap().playlist_id.is_some());

    let playlist = page("playlist");
    assert_eq!(playlist.shelves[0].items[0].title, "Bohemian Rhapsody");
    assert!(playlist.continuation.is_some());
    assert!(playlist.watch.unwrap().playlist_id.is_some());
}

/// Gives every object with this name `buttons`.
fn add_buttons(value: &mut Value, name: &str, buttons: &Value) {
    match value {
        Value::Object(map) => {
            if let Some(found) = map.get_mut(name) {
                found["buttons"] = buttons.clone();
            }
            map.values_mut().for_each(|v| add_buttons(v, name, buttons));
        }
        Value::Array(list) => list.iter_mut().for_each(|v| add_buttons(v, name, buttons)),
        _ => {}
    }
}

#[test]
fn own_playlist_plays_itself_and_not_its_radio() {
    let mut response = load("playlist");
    let list = innertube::page(&response).watch.unwrap().playlist_id;
    let radio = format!("RDAMPL{}", list.as_ref().unwrap());
    let buttons = json!([{ "watchEndpoint": { "playlistId": radio, "params": "wAEB" } }]);
    add_buttons(&mut response, "musicResponsiveHeaderRenderer", &buttons);
    assert!(response.to_string().contains(&radio));
    let watch = innertube::page(&response).watch.unwrap();
    assert_eq!(watch.playlist_id, list);
    assert_eq!(watch.params, None);
}

#[test]
fn library() {
    // The "new playlist" tile leads nowhere and is left out.
    let playlists = page("library_playlists");
    assert_eq!(shape(&playlists), [("", Cards, 2)]);
    assert_eq!(
        playlists.shelves[0].items[0]
            .target
            .as_ref()
            .unwrap()
            .browse_id,
        "VLLM"
    );
    assert_eq!(page("library_albums"), Page::default());
    assert_eq!(
        page("library_artists").shelves[0].items[0].kind,
        ItemKind::Artist
    );
    assert_eq!(page("library_songs").shelves[0].items[0].length, "3:58");
    assert_eq!(page("history").shelves.len(), 3);
    assert_eq!(page("liked").shelves[0].items.len(), 2);
}

#[test]
fn lyrics() {
    let lyrics = innertube::lyrics(&load("lyrics")).unwrap();
    assert_eq!(lyrics.text, "First line\nSecond line\n\nThird line");
    assert_eq!(lyrics.source, "Source: Musixmatch");
    assert_eq!(innertube::lyrics(&serde_json::Value::Null), None);
}

#[test]
fn unknown_responses_are_empty_pages() {
    for text in [
        "null",
        "[]",
        r#"{"contents":{"musicShelfRenderer":{"contents":[{"x":1}]}}}"#,
    ] {
        let value = serde_json::from_str(text).unwrap();
        assert_eq!(innertube::page(&value), Page::default());
    }
}

#[test]
fn account_menu() {
    // Written by hand: a recorded one would be about a real person.
    let menu = |extra: &str| {
        let text = format!(
            r#"{{ "actions": [{{ "openPopupAction": {{ "popup": {{ "multiPageMenuRenderer": {{
                "header": {{ "activeAccountHeaderRenderer": {{
                    "accountName": {{ "runs": [{{ "text": "Some One" }}] }},
                    "accountPhoto": {{ "thumbnails": [
                        {{ "url": "https://example.com/a=s108", "width": 108, "height": 108 }}
                    ] }}
                    {extra}
                }} }}
            }} }} }} }}] }}"#
        );
        innertube::account(&serde_json::from_str(&text).unwrap()).unwrap()
    };
    let with_handle = menu(
        r#", "email": { "simpleText": "a@example.com" },
             "channelHandle": { "runs": [{ "text": "@someone" }] }"#,
    );
    assert_eq!(with_handle.name, "Some One");
    assert_eq!(with_handle.detail, "@someone");
    assert_eq!(
        with_handle.picture.as_deref(),
        Some("https://example.com/a=s108")
    );
    assert_eq!(
        menu(r#", "email": { "simpleText": "a@example.com" }"#).detail,
        "a@example.com"
    );
    assert_eq!(menu("").detail, "");

    assert_eq!(innertube::account(&load("home")), None);
}
