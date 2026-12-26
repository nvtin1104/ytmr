//! Background host: owns the hidden YouTube Music page, the tray icon and the
//! Windows media panel, and serves the UI processes over a named pipe.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod board;
mod media;
mod server;
mod tray;
mod webview;

use std::{
    cell::RefCell,
    sync::mpsc::{Receiver, Sender, channel},
    time::Duration,
};

use serde_json::Value;
use tokio::sync::mpsc::UnboundedSender;
use windows::{
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
            LibraryLoader::GetModuleHandleW,
        },
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
            Shell::SetCurrentProcessExplicitAppUserModelID,
            WindowsAndMessaging::*,
        },
    },
    core::w,
};
use ytmr_core::protocol::{Command, Message, Request};

use app::App;
use server::ClientId;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Everything that can happen, from any thread, handled one at a time on the
/// main thread.
pub enum Input {
    /// From the page opened under this number; older pages may still report.
    Page(u64, Value),
    PageCrashed(u64),
    Connected(ClientId, UnboundedSender<Message>),
    Request(ClientId, Request),
    Disconnected(ClientId),
    /// From the tray menu or the media panel.
    Local(Command),
    Tick,
}

#[derive(Clone)]
pub struct Inbox {
    tx: Sender<Input>,
    window: isize,
}

impl Inbox {
    pub fn send(&self, input: Input) {
        if self.tx.send(input).is_ok() {
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(self.window as *mut _)),
                    WM_APP,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    }
}

struct Pump {
    app: App,
    rx: Receiver<Input>,
}

thread_local! {
    static PUMP: RefCell<Option<Pump>> = const { RefCell::new(None) };
}

/// Creating a WebView runs a nested message loop that can land here again. The
/// inner call then finds the state borrowed and leaves its input to the outer.
fn pump() {
    PUMP.with(|cell| {
        let Ok(mut pump) = cell.try_borrow_mut() else {
            return;
        };
        if let Some(pump) = pump.as_mut() {
            while let Ok(input) = pump.rx.try_recv() {
                pump.app.handle(input);
            }
        }
    });
}

fn main() -> Result<()> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)?;
        // An installed package brings its own.
        if !board::packaged() {
            SetCurrentProcessExplicitAppUserModelID(w!("ytmr"))?;
        }
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }

    let (tx, rx) = channel();
    let window = control_window()?;
    let inbox = Inbox {
        tx,
        window: window.0 as isize,
    };
    if server::start(inbox.clone()).is_err() {
        // Another host is serving this user already.
        return Ok(());
    }

    let ticks = inbox.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(1));
            ticks.send(Input::Tick);
        }
    });

    let app = App::new(
        window,
        inbox,
        std::env::args().any(|a| a == board::ARGUMENT),
    )?;
    PUMP.set(Some(Pump { app, rx }));
    pump();

    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    if let Some(pump) = PUMP.take() {
        pump.app.close();
    }
    // Let the pipe thread deliver the goodbye.
    std::thread::sleep(Duration::from_millis(100));
    Ok(())
}

/// Never shown. The media panel and the tray need a top-level window that
/// outlives the page's window.
fn control_window() -> Result<HWND> {
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = WNDCLASSW {
            lpfnWndProc: Some(control_proc),
            hInstance: instance,
            lpszClassName: w!("ytmr-control"),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::from_thread().into());
        }
        Ok(CreateWindowExW(
            Default::default(),
            class.lpszClassName,
            w!("Youtube MWrap"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?)
    }
}

extern "system" fn control_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_APP => {
            pump();
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
