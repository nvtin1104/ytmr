//! Local IPC server. Runs on its own thread and only moves lines; all
//! decisions are made on the main thread.

use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(target_os = "linux")]
use tokio::net::UnixListener;
#[cfg(windows)]
use tokio::net::windows::named_pipe::ServerOptions;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    sync::mpsc::{UnboundedSender, unbounded_channel},
};
use ytmr_core::{
    paths,
    protocol::{Message, Request},
};

use crate::{Inbox, Input};

pub type ClientId = u64;

/// Starts listening. Fails when another host already owns the pipe, which is
/// what keeps the host single-instance.
pub fn start(inbox: Inbox) -> std::io::Result<()> {
    let (ready, started) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build();
        let runtime = match runtime {
            Ok(runtime) => runtime,
            Err(e) => {
                let _ = ready.send(Err(e));
                return;
            }
        };
        let local = tokio::task::LocalSet::new();
        local.block_on(&runtime, async move {
            #[cfg(target_os = "linux")]
            {
                let (listener, _lock) = match bind() {
                    Ok(pair) => pair,
                    Err(error) => {
                        let _ = ready.send(Err(error));
                        return;
                    }
                };
                let _ = ready.send(Ok(()));
                while let Ok((client, _)) = listener.accept().await {
                    tokio::task::spawn_local(serve(client, inbox.clone()));
                }
            }
            #[cfg(windows)]
            {
                let first = ServerOptions::new()
                    .first_pipe_instance(true)
                    .create(paths::pipe_name());
                let mut server = match first {
                    Ok(server) => {
                        let _ = ready.send(Ok(()));
                        server
                    }
                    Err(e) => {
                        let _ = ready.send(Err(e));
                        return;
                    }
                };
                loop {
                    let connected = server.connect().await;
                    // Have the next instance waiting before serving this one, so
                    // clients never find the pipe missing.
                    let Ok(next) = ServerOptions::new().create(paths::pipe_name()) else {
                        return;
                    };
                    let client = std::mem::replace(&mut server, next);
                    if connected.is_ok() {
                        tokio::task::spawn_local(serve(client, inbox.clone()));
                    }
                }
            }
        });
    });
    started
        .recv()
        .unwrap_or_else(|_| Err(std::io::ErrorKind::BrokenPipe.into()))
}

// The kernel releases the lock even after a crash. Only the lock holder
// may replace a stale socket, so simultaneous launches cannot steal it.
#[cfg(target_os = "linux")]
fn bind() -> std::io::Result<(UnixListener, std::fs::File)> {
    use std::{
        fs,
        os::unix::fs::{DirBuilderExt, PermissionsExt},
    };
    let path = paths::socket()?;
    let dir = path.parent().unwrap();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    let info = fs::symlink_metadata(dir)?;
    if !info.is_dir() || info.permissions().mode() & 0o077 != 0 {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    let lock = fs::File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.with_extension("lock"))?;
    lock.try_lock().map_err(std::io::Error::from)?;
    if let Err(err) = fs::remove_file(&path)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        return Err(err);
    }
    Ok((UnixListener::bind(path)?, lock))
}

async fn serve(pipe: impl tokio::io::AsyncRead + tokio::io::AsyncWrite, inbox: Inbox) {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (tx, mut outgoing) = unbounded_channel::<Message>();
    inbox.send(Input::Connected(id, tx.clone()));

    let (reader, mut writer) = tokio::io::split(pipe);
    let mut lines = BufReader::new(reader).lines();
    let read = async {
        while let Ok(Some(line)) = lines.next_line().await {
            match serde_json::from_str::<Request>(&line) {
                Ok(request) => inbox.send(Input::Request(id, request)),
                Err(e) => reject(&tx, &line, e),
            }
        }
    };
    let write = async {
        while let Some(message) = outgoing.recv().await {
            if writer
                .write_all(message.to_line().as_bytes())
                .await
                .is_err()
            {
                break;
            }
        }
    };
    tokio::select! {
        () = read => {}
        () = write => {}
    }
    inbox.send(Input::Disconnected(id));
}

fn reject(tx: &UnboundedSender<Message>, line: &str, error: serde_json::Error) {
    let id = serde_json::from_str::<serde_json::Value>(line)
        .ok()
        .and_then(|v| v["id"].as_u64())
        .unwrap_or(0);
    let _ = tx.send(Message::reply(id, Err(error.to_string())));
}
