//! Turns YouTube Music responses into [`Page`]s.
//!
//! The format is undocumented and shifts often, so nothing here relies on exact
//! nesting: shelves and items are found wherever they are, and an entry that is
//! not understood is left out instead of failing the page.

use serde_json::Value;

use crate::model::{Account, Item, ItemKind, Lyrics, Page, Shelf, ShelfStyle, Target, Watch};

/// Containers that hold a list of entries, and the field the list is in.
const SHELVES: [(&str, &str); 9] = [
    ("musicCarouselShelfRenderer", "contents"),
    ("musicShelfRenderer", "contents"),
    ("musicPlaylistShelfRenderer", "contents"),
    ("gridRenderer", "items"),
    ("itemSectionRenderer", "contents"),
    ("musicShelfContinuation", "contents"),
    ("musicPlaylistShelfContinuation", "contents"),
    ("gridContinuation", "items"),
    ("appendContinuationItemsAction", "continuationItems"),
];

const HEADERS: [&str; 4] = [
    "musicResponsiveHeaderRenderer",
    "musicImmersiveHeaderRenderer",
    "musicDetailHeaderRenderer",
    "musicVisualHeaderRenderer",
];

pub fn page(response: &Value) -> Page {
    let mut page = Page::default();
    if let Some(header) = HEADERS.iter().find_map(|key| find(response, key)) {
        page.title = text(&header["title"]);
        page.subtitle = [
            &header["straplineTextOne"],
            &header["subtitle"],
            &header["secondSubtitle"],
        ]
        .into_iter()
        .map(text)
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" • ");
        page.thumbnail = thumbnail(header);
        page.watch = find_watch(header);
    }
    collect(response, &mut page);
    // Some headers have no play button of their own, or only one for a radio of
    // similar songs, as with the user's own playlists. The rows know the list.
    let first = page.shelves.first().and_then(|shelf| shelf.items.first());
    let list = first.and_then(|item| item.watch.as_ref()?.playlist_id.clone());
    if let Some(list) = list.filter(|_| !page.title.is_empty()) {
        let radio = format!("RDAMPL{list}");
        let played = page.watch.as_ref().map(|w| w.playlist_id.as_ref());
        if played.is_none_or(|id| id == Some(&radio)) {
            page.watch = Some(Watch {
                playlist_id: Some(list),
                ..Default::default()
            });
        }
    }
    page
}

pub fn lyrics(response: &Value) -> Option<Lyrics> {
    let shelf = find(response, "musicDescriptionShelfRenderer")?;
    let body = text(&shelf["description"]).replace("\r\n", "\n");
    (!body.trim().is_empty()).then(|| Lyrics {
        text: body,
        source: text(&shelf["footer"]),
    })
}

/// Reads the menu behind the user's picture.
pub fn account(response: &Value) -> Option<Account> {
    let header = find(response, "activeAccountHeaderRenderer")?;
    let name = text(&header["accountName"]);
    let detail = [&header["channelHandle"], &header["email"]]
        .into_iter()
        .map(text)
        .find(|t| !t.is_empty())
        .unwrap_or_default();
    (!name.is_empty()).then(|| Account {
        name,
        detail,
        picture: thumbnail(&header["accountPhoto"]),
    })
}

fn collect(value: &Value, page: &mut Page) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                if let Some((_, list)) = SHELVES.iter().find(|(name, _)| name == key) {
                    add_shelf(child, list, page);
                } else if key == "musicCardShelfRenderer" {
                    add_top_result(child, page);
                } else if HEADERS.contains(&key.as_str()) {
                    // Already read; its buttons are not content.
                } else {
                    if let Some(token) = token(key, child) {
                        page.continuation = Some(token);
                    }
                    collect(child, page);
                }
            }
        }
        Value::Array(list) => list.iter().for_each(|child| collect(child, page)),
        _ => {}
    }
}

fn add_shelf(shelf: &Value, list: &str, page: &mut Page) {
    let entries = shelf[list]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut found = Shelf {
        title: shelf_title(shelf),
        style: ShelfStyle::Rows,
        items: Vec::new(),
    };
    for entry in entries {
        if let Some(card) = entry.get("musicTwoRowItemRenderer") {
            found.style = ShelfStyle::Cards;
            found.items.extend(two_row_item(card));
        } else if let Some(row) = entry.get("musicResponsiveListItemRenderer") {
            found.items.extend(list_item(row));
        } else {
            // Nested sections, or the token at the end of a long list.
            collect(entry, page);
        }
    }
    // A grid is the page's only shelf, so its token continues the page. A
    // carousel's own token would not.
    if let Some(token) = shelf
        .get("continuations")
        .and_then(|c| token("continuations", c))
    {
        page.continuation = Some(token);
    }
    if found.items.is_empty() {
        return;
    }
    // Search wraps every single result in an untitled section of its own.
    if let Some(last) = page.shelves.last_mut()
        && found.title.is_empty()
        && last.title.is_empty()
        && last.style == found.style
    {
        last.items.append(&mut found.items);
        return;
    }
    page.shelves.push(found);
}

/// Search shows its best match as a card, sometimes with songs below it.
fn add_top_result(card: &Value, page: &mut Page) {
    let endpoint = &card["title"]["runs"][0]["navigationEndpoint"];
    let mut items = Vec::new();
    items.extend(finish(Item {
        title: text(&card["title"]),
        subtitle: text(&card["subtitle"]),
        thumbnail: thumbnail(card),
        watch: watch(endpoint).or_else(|| find_watch(&card["thumbnailOverlay"])),
        target: target(endpoint),
        kind: kind(endpoint),
        ..Default::default()
    }));
    for entry in card["contents"].as_array().into_iter().flatten() {
        if let Some(row) = entry.get("musicResponsiveListItemRenderer") {
            items.extend(list_item(row));
        }
    }
    if !items.is_empty() {
        page.shelves.push(Shelf {
            title: shelf_title(card),
            style: ShelfStyle::Rows,
            items,
        });
    }
}

fn shelf_title(shelf: &Value) -> String {
    let header = &shelf["header"];
    let direct = text(&shelf["title"]);
    // In a card, `title` is the result itself.
    if !direct.is_empty() && header.is_null() {
        return direct;
    }
    find(header, "title").map(text).unwrap_or_default()
}

fn two_row_item(card: &Value) -> Option<Item> {
    let endpoint = &card["navigationEndpoint"];
    finish(Item {
        title: text(&card["title"]),
        subtitle: text(&card["subtitle"]),
        thumbnail: thumbnail(&card["thumbnailRenderer"]),
        watch: watch(endpoint).or_else(|| find_watch(&card["thumbnailOverlay"])),
        target: target(endpoint),
        kind: kind(endpoint),
        ..Default::default()
    })
}

fn list_item(row: &Value) -> Option<Item> {
    let columns: Vec<&Value> = row["flexColumns"]
        .as_array()?
        .iter()
        .map(|c| &c["musicResponsiveListItemFlexColumnRenderer"]["text"])
        .collect();
    let title = columns.first()?;
    let mut details: Vec<String> = columns[1..]
        .iter()
        .flat_map(|c| text(c).split(" • ").map(str::to_owned).collect::<Vec<_>>())
        .filter(|t| !t.is_empty())
        .collect();
    let mut length =
        text(&row["fixedColumns"][0]["musicResponsiveListItemFixedColumnRenderer"]["text"]);
    // Search results mention the length among the details.
    if let Some(at) = details.iter().position(|t| is_length(t)) {
        length = details.remove(at);
    }
    let subtitle = details.join(" • ");

    let endpoint = if row["navigationEndpoint"].is_object() {
        &row["navigationEndpoint"]
    } else {
        &title["runs"][0]["navigationEndpoint"]
    };
    let mut watch = watch(endpoint)
        .or_else(|| find_watch(&row["overlay"]))
        .or_else(|| watch(&title["runs"][0]["navigationEndpoint"]));
    let data = &row["playlistItemData"];
    if watch.is_none() {
        watch = string(&data["videoId"]).map(|id| Watch {
            video_id: Some(id),
            ..Default::default()
        });
    }
    finish(Item {
        title: text(title),
        subtitle,
        thumbnail: thumbnail(&row["thumbnail"]),
        length,
        watch,
        target: target(endpoint),
        kind: kind(endpoint),
        set_video_id: string(&data["playlistSetVideoId"]),
    })
}

/// Drops entries that lead nowhere, such as "new playlist" buttons.
fn finish(mut item: Item) -> Option<Item> {
    if item.target.is_none() {
        item.kind = ItemKind::Track;
        item.watch.as_ref()?;
    }
    (!item.title.is_empty()).then_some(item)
}

fn kind(endpoint: &Value) -> ItemKind {
    let page_type = find(endpoint, "pageType").and_then(Value::as_str);
    match page_type.map(|t| t.trim_start_matches("MUSIC_PAGE_TYPE_")) {
        Some("ALBUM" | "AUDIOBOOK") => ItemKind::Album,
        Some("PLAYLIST") => ItemKind::Playlist,
        Some("ARTIST" | "LIBRARY_ARTIST" | "USER_CHANNEL") => ItemKind::Artist,
        _ => ItemKind::Other,
    }
}

fn target(endpoint: &Value) -> Option<Target> {
    let browse = endpoint.get("browseEndpoint")?;
    Some(Target {
        browse_id: string(&browse["browseId"])?,
        params: string(&browse["params"]),
    })
}

fn watch(endpoint: &Value) -> Option<Watch> {
    let inner = endpoint
        .get("watchEndpoint")
        .or_else(|| endpoint.get("watchPlaylistEndpoint"))?;
    let watch = Watch {
        video_id: string(&inner["videoId"]),
        playlist_id: string(&inner["playlistId"]),
        params: string(&inner["params"]),
    };
    (watch.video_id.is_some() || watch.playlist_id.is_some()).then_some(watch)
}

fn find_watch(value: &Value) -> Option<Watch> {
    watch(value).or_else(|| match value {
        Value::Object(map) => map.values().find_map(find_watch),
        Value::Array(list) => list.iter().find_map(find_watch),
        _ => None,
    })
}

fn token(key: &str, value: &Value) -> Option<String> {
    match key {
        "continuations" => string(&value[0]["nextContinuationData"]["continuation"]),
        "continuationItemRenderer" => find(value, "token").and_then(string),
        _ => None,
    }
}

/// Smallest image that still looks sharp in a grid; the UI asks the image
/// server for other sizes when it can.
fn thumbnail(value: &Value) -> Option<String> {
    let all = find(value, "thumbnails")?.as_array()?;
    all.iter()
        .find(|t| t["width"].as_u64().unwrap_or(0) >= 200)
        .or(all.last())
        .and_then(|t| string(&t["url"]))
}

fn string(value: &Value) -> Option<String> {
    value.as_str().filter(|s| !s.is_empty()).map(str::to_owned)
}

fn text(value: &Value) -> String {
    match value["runs"].as_array() {
        Some(runs) => runs.iter().filter_map(|r| r["text"].as_str()).collect(),
        None => value["simpleText"].as_str().unwrap_or_default().to_owned(),
    }
}

fn is_length(text: &str) -> bool {
    text.contains(':') && text.chars().all(|c| c.is_ascii_digit() || c == ':')
}

/// First value stored under `key`, at any depth.
fn find<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => map
            .get(key)
            .or_else(|| map.values().find_map(|child| find(child, key))),
        Value::Array(list) => list.iter().find_map(|child| find(child, key)),
        _ => None,
    }
}
