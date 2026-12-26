//! The widget on the Windows 11 Widgets board (Win+W).
//!
//! Windows finds and starts the provider through the package manifest, so this
//! only works when installed from the MSIX package. All talking to the board
//! happens on one thread of its own, which may block without holding up
//! playback.

#[rustfmt::skip]
mod bindings;

use std::{
    collections::HashMap,
    ffi::c_void,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    thread::JoinHandle,
};

use base64::prelude::{BASE64_STANDARD, Engine};
use bindings::Microsoft::Windows::Widgets::Providers::{
    IWidgetProvider, IWidgetProvider_Impl, WidgetActionInvokedArgs, WidgetContext,
    WidgetContextChangedArgs, WidgetManager, WidgetUpdateRequestOptions,
};
use serde_json::{Map, Value, json};
use windows::{
    Win32::{
        Foundation::{CLASS_E_NOAGGREGATION, E_POINTER, ERROR_INSUFFICIENT_BUFFER},
        Storage::Packaging::Appx::GetCurrentPackageFullName,
        System::Com::{
            CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED, CoInitializeEx, CoRegisterClassObject,
            IClassFactory, IClassFactory_Impl, REGCLS_MULTIPLEUSE,
        },
    },
    core::{BOOL, GUID, HSTRING, IUnknown, Interface, Ref, implement},
};
use ytmr_core::{
    language::{fill, texts},
    model,
    model::PlayerState,
    protocol::Command,
};

use crate::{Inbox, Input};

/// Same as in `packaging/AppxManifest.xml`.
const CLASS: GUID = GUID::from_u128(0x7a1d3f52_9c0e_4b7a_8d46_2f5be0c1a937);
/// Resolved by the board, which knows the size; only the data changes.
const TEMPLATE: &str = include_str!("card.json");
/// Drawn by `packaging/draw-images.ps1`. Text symbols would show up as emoji.
const ICONS: [(&str, &[u8]); 6] = [
    ("play", include_bytes!("icons/play.png")),
    ("pause", include_bytes!("icons/pause.png")),
    ("previousLight", include_bytes!("icons/previous-light.png")),
    ("previousDark", include_bytes!("icons/previous-dark.png")),
    ("nextLight", include_bytes!("icons/next-light.png")),
    ("nextDark", include_bytes!("icons/next-dark.png")),
];
/// Command line of a host that Windows starts for the board.
pub const ARGUMENT: &str = "--board";

enum Event {
    Show(String),
    /// Pinned or looked at.
    Opened(HSTRING),
    /// No longer looked at.
    Left(HSTRING),
    Deleted(HSTRING),
    Stop,
}

pub struct Board {
    tx: Sender<Event>,
    watched: Arc<AtomicBool>,
    shown: String,
    thread: Option<JoinHandle<()>>,
}

/// Whether this process runs from an installed package.
pub fn packaged() -> bool {
    let mut length = 0;
    unsafe { GetCurrentPackageFullName(&mut length, None) == ERROR_INSUFFICIENT_BUFFER }
}

impl Board {
    pub fn start(inbox: Inbox) -> Self {
        let (tx, rx) = channel();
        let watched = Arc::new(AtomicBool::new(false));
        let thread = std::thread::spawn({
            let (tx, watched) = (tx.clone(), watched.clone());
            move || {
                // Without the board everything else still works.
                let _ = serve(inbox, tx, rx, &watched);
            }
        });
        let shown = data(&PlayerState::default());
        let _ = tx.send(Event::Show(shown.clone()));
        Self {
            tx,
            watched,
            shown,
            thread: Some(thread),
        }
    }

    pub fn update(&mut self, state: &PlayerState) {
        let data = data(state);
        if data != self.shown {
            let _ = self.tx.send(Event::Show(data.clone()));
            self.shown = data;
        }
    }

    /// Whether the user is looking at the widget.
    pub fn watched(&self) -> bool {
        self.watched.load(Ordering::Relaxed)
    }

    /// Shows playback as stopped, since the card stays on the board.
    pub fn stop(mut self, state: &PlayerState) {
        self.update(&PlayerState {
            playing: false,
            ..state.clone()
        });
        let _ = self.tx.send(Event::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// What the card shows. The position is left out: the board is not made for
/// something that changes every second.
fn data(state: &PlayerState) -> String {
    let t = texts();
    let track = state.track.as_ref();
    let cover = track.and_then(|t| t.thumbnail.as_deref());
    let icons: Map<String, Value> = ICONS
        .iter()
        .map(|(name, png)| {
            let url = format!("data:image/png;base64,{}", BASE64_STANDARD.encode(png));
            (name.to_string(), url.into())
        })
        .collect();
    json!({
        "hasTrack": track.is_some(),
        "title": track.map_or(t.nothing_playing, |t| &t.title),
        "artist": match track {
            Some(_) if state.ad => t.ad,
            Some(t) => &t.artist,
            None => "",
        },
        "cover": cover.map(|url| model::sized_picture(url, 420)).unwrap_or_default(),
        "playing": state.playing,
        "icons": icons,
        "text": {
            "open": t.open_app,
            "play": t.play,
            "pause": t.pause,
            "next": t.next,
            "previous": t.previous,
            "cover": track.map(|track| fill(t.cover_of, &track.title)).unwrap_or_default(),
        },
    })
    .to_string()
}

fn command(verb: &str) -> Option<Command> {
    Some(match verb {
        "toggle" => Command::Toggle,
        "next" => Command::Next,
        "previous" => Command::Previous,
        "open" => Command::OpenWindow,
        _ => return None,
    })
}

fn serve(
    inbox: Inbox,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    watched: &AtomicBool,
) -> windows::core::Result<()> {
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
    let manager = WidgetManager::GetDefault()?;
    // Pinned widgets outlive the host. The value tells who is looked at.
    let mut widgets = HashMap::new();
    for info in manager.GetWidgetInfos()?.iter().flatten() {
        widgets.insert(info.WidgetContext()?.Id()?, false);
    }
    let factory: IClassFactory = Factory { inbox, tx }.into();
    unsafe { CoRegisterClassObject(&CLASS, &factory, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE)? };

    let show = |id: &HSTRING, data: &HSTRING| -> windows::core::Result<()> {
        let update = WidgetUpdateRequestOptions::CreateInstance(id)?;
        update.SetTemplate(&HSTRING::from(TEMPLATE))?;
        update.SetData(data)?;
        manager.UpdateWidget(&update)
    };
    let mut data = HSTRING::new();
    for event in rx {
        match event {
            Event::Show(new) => {
                data = new.into();
                for id in widgets.keys() {
                    let _ = show(id, &data);
                }
            }
            Event::Opened(id) => {
                let _ = show(&id, &data);
                widgets.insert(id, true);
            }
            Event::Left(id) => {
                widgets.insert(id, false);
            }
            Event::Deleted(id) => {
                widgets.remove(&id);
            }
            Event::Stop => break,
        }
        watched.store(widgets.values().any(|w| *w), Ordering::Relaxed);
    }
    Ok(())
}

#[implement(IClassFactory)]
struct Factory {
    inbox: Inbox,
    tx: Sender<Event>,
}

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        iid: *const GUID,
        object: *mut *mut c_void,
    ) -> windows::core::Result<()> {
        if iid.is_null() || object.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe { *object = std::ptr::null_mut() };
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let provider: IWidgetProvider = Provider {
            inbox: self.inbox.clone(),
            tx: self.tx.clone(),
        }
        .into();
        unsafe { provider.query(iid, object).ok() }
    }

    /// The host decides itself when to leave.
    fn LockServer(&self, _: BOOL) -> windows::core::Result<()> {
        Ok(())
    }
}

/// Called by the board on any thread; only passes things on.
#[implement(IWidgetProvider)]
struct Provider {
    inbox: Inbox,
    tx: Sender<Event>,
}

impl Provider {
    fn tell(&self, event: Event) -> windows::core::Result<()> {
        let _ = self.tx.send(event);
        Ok(())
    }
}

impl IWidgetProvider_Impl for Provider_Impl {
    fn CreateWidget(&self, context: Ref<WidgetContext>) -> windows::core::Result<()> {
        self.tell(Event::Opened(context.ok()?.Id()?))
    }

    fn DeleteWidget(&self, id: &HSTRING, _: &HSTRING) -> windows::core::Result<()> {
        self.tell(Event::Deleted(id.clone()))
    }

    fn OnActionInvoked(&self, args: Ref<WidgetActionInvokedArgs>) -> windows::core::Result<()> {
        if let Some(command) = command(&args.ok()?.Verb()?.to_string_lossy()) {
            self.inbox.send(Input::Local(command));
        }
        Ok(())
    }

    fn OnWidgetContextChanged(
        &self,
        args: Ref<WidgetContextChangedArgs>,
    ) -> windows::core::Result<()> {
        self.tell(Event::Opened(args.ok()?.WidgetContext()?.Id()?))
    }

    fn Activate(&self, context: Ref<WidgetContext>) -> windows::core::Result<()> {
        self.tell(Event::Opened(context.ok()?.Id()?))
    }

    fn Deactivate(&self, id: &HSTRING) -> windows::core::Result<()> {
        self.tell(Event::Left(id.clone()))
    }
}

#[cfg(test)]
mod tests {
    use ytmr_core::model::Track;

    use super::*;

    fn playing() -> PlayerState {
        PlayerState {
            track: Some(Track {
                title: "Bài \"một\"".into(),
                artist: "Ca sĩ".into(),
                thumbnail: Some("https://lh3.googleusercontent.com/a=w60-h60-l90-rj".into()),
                ..Default::default()
            }),
            playing: true,
            ..Default::default()
        }
    }

    #[test]
    fn data_describes_the_track() {
        let shown: Value = serde_json::from_str(&data(&playing())).unwrap();
        assert_eq!(shown["title"], "Bài \"một\"");
        assert_eq!(shown["artist"], "Ca sĩ");
        assert_eq!(shown["playing"], true);
        assert_eq!(
            shown["cover"],
            "https://lh3.googleusercontent.com/a=w420-h420-l90-rj"
        );
        let nothing: Value = serde_json::from_str(&data(&PlayerState::default())).unwrap();
        assert_eq!(nothing["hasTrack"], false);
    }

    #[test]
    fn every_button_does_something() {
        fn verbs(value: &Value, found: &mut Vec<String>) {
            match value {
                Value::Object(map) => {
                    if let Some(verb) = map.get("verb") {
                        found.push(verb.as_str().unwrap().into());
                    }
                    map.values().for_each(|v| verbs(v, found));
                }
                Value::Array(all) => all.iter().for_each(|v| verbs(v, found)),
                _ => {}
            }
        }
        let mut found = Vec::new();
        verbs(&serde_json::from_str(TEMPLATE).unwrap(), &mut found);
        assert!(!found.is_empty());
        for verb in found {
            assert!(command(&verb).is_some(), "{verb}");
        }
    }

    #[test]
    fn data_has_every_text_of_the_card() {
        let data: Value = serde_json::from_str(&data(&playing())).unwrap();
        let mut used = TEMPLATE.split("${text.").skip(1).peekable();
        assert!(used.peek().is_some());
        for rest in used {
            let name = rest.split_once('}').unwrap().0;
            assert!(data["text"][name].is_string(), "{name}");
        }
    }

    #[test]
    fn windows_reaches_the_provider_through_the_factory() {
        let (inputs, _inputs) = channel();
        let (tx, rx) = channel();
        let inbox = Inbox {
            tx: inputs,
            window: 0,
        };
        let factory: IClassFactory = Factory { inbox, tx }.into();
        let provider: IWidgetProvider = unsafe { factory.CreateInstance(None) }.unwrap();
        provider.Deactivate(&HSTRING::from("7")).unwrap();
        assert!(matches!(rx.try_recv(), Ok(Event::Left(id)) if id == "7"));
    }

    #[test]
    fn manifest_names_this_class() {
        let manifest = include_str!("../../../../packaging/AppxManifest.xml").to_lowercase();
        let class = format!("{CLASS:?}").to_lowercase();
        assert_eq!(manifest.matches(&class).count(), 2);
        assert!(manifest.contains(&format!("arguments=\"{ARGUMENT}\"")));
    }
}
