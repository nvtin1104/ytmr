//! Background host: owns the hidden YouTube Music page, the tray icon and the
//! local IPC server. Platform code supplies the event loop and browser.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
#[cfg(windows)]
mod board;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod media;
mod server;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod webview;

use std::{
    sync::mpsc::{Sender, channel},
    time::Duration,
};

use serde_json::Value;
#[cfg(windows)]
use std::{cell::RefCell, sync::mpsc::Receiver};
use tokio::sync::mpsc::UnboundedSender;
#[cfg(windows)]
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
    #[cfg(target_os = "linux")]
    Stop,
}

#[derive(Clone)]
pub struct Inbox {
    tx: Sender<Input>,
    #[cfg(windows)]
    window: isize,
}

impl Inbox {
    pub fn send(&self, input: Input) {
        #[cfg(target_os = "linux")]
        let _ = self.tx.send(input);
        #[cfg(windows)]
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

#[cfg(target_os = "linux")]
fn main() -> Result<()> {
    let (tx, rx) = channel();
    let inbox = Inbox { tx };
    match server::start(inbox.clone()) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Ok(()),
        Err(e) => return Err(e.into()),
    }
    let mut app = App::new(inbox, false)?;
    let mut next = std::time::Instant::now() + Duration::from_secs(1);
    loop {
        if std::time::Instant::now() >= next {
            app.handle(Input::Tick);
            next = std::time::Instant::now() + Duration::from_secs(1);
        }
        match rx.recv_timeout(next.saturating_duration_since(std::time::Instant::now())) {
            Ok(Input::Stop) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            Ok(input) => app.handle(input),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
    // Let connected windows receive Close before the socket shuts down.
    std::thread::sleep(Duration::from_millis(100));
    Ok(())
}

#[cfg(windows)]
struct Pump {
    app: App,
    rx: Receiver<Input>,
}

#[cfg(windows)]
thread_local! {
    static PUMP: RefCell<Option<Pump>> = const { RefCell::new(None) };
}

/// Creating a WebView runs a nested message loop that can land here again. The
/// inner call then finds the state borrowed and leaves its input to the outer.
#[cfg(windows)]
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

#[cfg(windows)]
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
#[cfg(windows)]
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
            w!("YM Wrap"),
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

#[cfg(windows)]
extern "system" fn control_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_APP => {
            pump();
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
