//! Background host: owns the hidden YouTube Music page.
//!
//! For now it is driven by JSON lines on stdin and reports JSON lines on
//! stdout; the named pipe will carry the same messages.

mod webview;

use std::{
    io::{BufRead, Write},
    path::PathBuf,
    sync::mpsc,
    thread,
};

use serde_json::{Value, json};
use windows::Win32::{
    Foundation::{LPARAM, WPARAM},
    System::{
        Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
        Threading::GetCurrentThreadId,
    },
    UI::{
        HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
        WindowsAndMessaging::{
            DispatchMessageW, GetMessageW, MSG, PostQuitMessage, PostThreadMessageW,
            TranslateMessage, WM_APP,
        },
    },
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn data_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("YTMR_DATA_DIR") {
        return Ok(dir.into());
    }
    let base = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;
    Ok(PathBuf::from(base).join("ytmr"))
}

fn emit(message: &Value) {
    // A closed stdout must not take playback down with it.
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{message}");
    let _ = out.flush();
}

fn main() -> Result<()> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)?;
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }

    let visible = std::env::args().any(|a| a == "--show");
    let view = webview::WebView::create(&data_dir()?.join("webview"), visible, |m| emit(&m))?;

    let (tx, rx) = mpsc::channel::<Value>();
    let main_thread = unsafe { GetCurrentThreadId() };
    thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(|l| l.ok()) {
            match serde_json::from_str(&line) {
                Ok(command) => {
                    if tx.send(command).is_err() {
                        break;
                    }
                    unsafe {
                        let _ = PostThreadMessageW(main_thread, WM_APP, WPARAM(0), LPARAM(0));
                    }
                }
                Err(e) => emit(&json!({"event": "error", "message": e.to_string()})),
            }
        }
    });

    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        while let Ok(command) = rx.try_recv() {
            if let Err(e) = handle(&view, &command) {
                emit(&json!({"event": "error", "message": e.to_string()}));
            }
        }
    }
    Ok(())
}

fn handle(view: &webview::WebView, command: &Value) -> Result<()> {
    match command["cmd"].as_str() {
        Some("show") => view.set_visible(true),
        Some("hide") => view.set_visible(false),
        Some("quit") => {
            unsafe { PostQuitMessage(0) };
            Ok(())
        }
        Some(_) => view.post(command),
        None => Err("missing \"cmd\"".into()),
    }
}
