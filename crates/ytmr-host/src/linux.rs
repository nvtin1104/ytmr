//! Qt owns the browser and tray in a child process. Only the two local
//! processes share these pipes; web content can send page events, never
//! tray commands. UI sockets and all application state stay in Rust.
use std::{
    cell::RefCell,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{ChildStdin, Stdio},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use serde_json::{Value, json};
use ytmr_core::{
    language::{self, APP_NAME, texts},
    model::PlayerState,
    protocol::Command,
};

use crate::{Inbox, Input, Result};

#[derive(Clone)]
struct Browser {
    stdin: Rc<RefCell<ChildStdin>>,
    visible: Arc<AtomicBool>,
    pid: u32,
}

impl Browser {
    fn send(&self, data: Value) -> Result<()> {
        writeln!(self.stdin.borrow_mut(), "{data}")?;
        Ok(())
    }
}

pub struct Tray {
    browser: Browser,
    playing: bool,
}

impl Tray {
    pub fn new(inbox: Inbox) -> Result<Self> {
        let mut child = std::process::Command::new("/usr/bin/python3")
            .args(["-I", "-u", "-c", include_str!("linux_browser.py")])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let visible = Arc::new(AtomicBool::new(false));
        let browser = Browser {
            stdin: Rc::new(RefCell::new(child.stdin.take().unwrap())),
            visible: visible.clone(),
            pid: child.id(),
        };
        let output = child.stdout.take().unwrap();
        std::thread::spawn(move || {
            for line in BufReader::new(output)
                .lines()
                .map_while(std::result::Result::ok)
            {
                let Ok(mut msg) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };
                if let Some(number) = msg["view"].as_u64() {
                    if let Some(shown) = msg["visible"].as_bool() {
                        visible.store(shown, Ordering::Relaxed);
                    } else if msg["crashed"] == true {
                        inbox.send(Input::PageCrashed(number));
                    } else {
                        inbox.send(Input::Page(number, msg["page"].take()));
                    }
                } else if let Ok(command) = serde_json::from_value::<Command>(msg) {
                    inbox.send(Input::Local(command));
                }
            }
            let _ = child.wait();
            inbox.send(Input::Local(Command::Quit));
        });
        let tray = Self {
            browser,
            playing: false,
        };
        tray.translate();
        Ok(tray)
    }

    pub fn translate(&self) {
        let t = texts();
        let _ = self.browser.send(json!({"menu": {
            "openWindow": t.open_app, "toggle": if self.playing { t.pause } else { t.play },
            "next": t.next, "previous": t.previous, "toggleWidget": t.toggle_widget,
            "openPage": t.open_page, "quit": t.quit,
        }}));
    }

    pub fn update(&mut self, state: &PlayerState) {
        if self.playing != state.playing {
            self.playing = state.playing;
            self.translate();
        }
        let title = state.track.as_ref().map_or_else(
            || APP_NAME.to_owned(),
            |t| format!("{} — {}", t.title, t.artist),
        );
        let _ = self.browser.send(json!({"title": title}));
    }
}

pub struct WebView(Browser);

impl WebView {
    pub fn create(folder: &Path, number: u64, tray: &Tray) -> Result<Self> {
        let browser = tray.browser.clone();
        browser.visible.store(false, Ordering::Relaxed);
        browser.send(
            json!({"open": number, "profile": folder, "bridge": include_str!("../js/bridge.js")}),
        )?;
        Ok(Self(browser))
    }

    pub fn set_visible(&self, visible: bool) -> Result<()> {
        self.0.send(json!({"show": visible}))
    }
    pub fn is_visible(&self) -> bool {
        self.0.visible.load(Ordering::Relaxed)
    }
    pub fn sign_in(&self) -> Result<()> {
        self.0.send(json!({"signin": language::current().code()}))
    }
    pub fn forget_account(&self) -> Result<()> {
        self.0.send(json!({"forget": true}))
    }
    pub fn post(&self, message: &Value) -> Result<()> {
        self.0.send(json!({"post": message}))
    }
    pub fn process(&self) -> Option<u32> {
        Some(self.0.pid)
    }
}

impl Drop for WebView {
    fn drop(&mut self) {
        let _ = self.0.send(json!({"close": true}));
    }
}
