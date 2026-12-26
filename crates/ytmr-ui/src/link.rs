//! Connection to the host. Starts the host when it is not running and
//! reconnects when it goes away.

use std::{os::windows::process::CommandExt, time::Duration};

use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::windows::named_pipe::{ClientOptions, NamedPipeClient},
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
};
use ytmr_core::{
    paths::pipe_name,
    protocol::{Command, Message, Request, Role},
};

pub enum Event {
    Connected,
    /// This window is already open in another process.
    Refused,
    Lost,
    Message(Box<Message>),
}

/// Reserved for the greeting; windows count their requests from one.
const HELLO: u64 = 0;

#[derive(Clone)]
pub struct Host(UnboundedSender<Request>);

impl Host {
    pub fn send(&self, id: u64, command: Command) {
        let _ = self.0.send(Request { id, command });
    }
}

/// Events are delivered on a background thread.
pub fn connect(role: Role, deliver: impl Fn(Event) + Send + 'static) -> Host {
    let (tx, mut rx) = unbounded_channel();
    std::thread::spawn(move || {
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            deliver(Event::Lost);
            return;
        };
        runtime.block_on(async {
            loop {
                let pipe = open().await;
                serve(pipe, role, &mut rx, &deliver).await;
                deliver(Event::Lost);
                // Whatever was asked of the old host is void.
                while rx.try_recv().is_ok() {}
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        });
    });
    Host(tx)
}

async fn open() -> NamedPipeClient {
    let mut tries = 0u32;
    loop {
        match ClientOptions::new().open(pipe_name()) {
            Ok(pipe) => return pipe,
            Err(_) => {
                // Give a freshly started host time before starting another. An
                // extra one would notice the first and exit.
                if tries.is_multiple_of(50) {
                    start_host();
                }
                tries += 1;
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    }
}

fn start_host() {
    const DETACHED_PROCESS: u32 = 0x8;
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe.with_file_name("ytmr-host.exe"))
            .creation_flags(DETACHED_PROCESS)
            .spawn();
    }
}

async fn serve(
    pipe: NamedPipeClient,
    role: Role,
    requests: &mut UnboundedReceiver<Request>,
    deliver: &impl Fn(Event),
) {
    let (reader, mut writer) = tokio::io::split(pipe);
    let mut lines = BufReader::new(reader).lines();
    let hello = Request {
        id: HELLO,
        command: Command::Hello { role },
    };
    if writer.write_all(hello.to_line().as_bytes()).await.is_err() {
        return;
    }
    loop {
        tokio::select! {
            line = lines.next_line() => {
                let Ok(Some(line)) = line else { return };
                match serde_json::from_str(&line) {
                    Ok(Message::Reply { id: HELLO, error, .. }) => deliver(match error {
                        None => Event::Connected,
                        Some(_) => Event::Refused,
                    }),
                    Ok(message) => deliver(Event::Message(Box::new(message))),
                    // Written by another version; skip what we do not know.
                    Err(_) => {}
                }
            }
            Some(request) = requests.recv() => {
                if writer.write_all(request.to_line().as_bytes()).await.is_err() {
                    return;
                }
            }
        }
    }
}
