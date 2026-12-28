//! Connection to the host. Starts the host when it is not running and
//! reconnects when it goes away.

use std::time::Duration;

#[cfg(target_os = "linux")]
use tokio::net::UnixStream as Connection;
#[cfg(windows)]
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient as Connection};

use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
};
use ytmr_core::{
    paths,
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

async fn open() -> Connection {
    let mut tries = 0u32;
    loop {
        #[cfg(windows)]
        let connection = ClientOptions::new().open(paths::pipe_name());
        #[cfg(target_os = "linux")]
        let connection = match paths::socket() {
            Ok(path) => Connection::connect(path).await,
            Err(e) => Err(e),
        };
        match connection {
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
    if let Ok(exe) = std::env::current_exe() {
        let mut command = std::process::Command::new(
            exe.with_file_name(format!("ytmr-host{}", std::env::consts::EXE_SUFFIX)),
        );
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x8); // DETACHED_PROCESS
        #[cfg(target_os = "linux")]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        if let Ok(mut child) = command.spawn() {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
    }
}

async fn serve(
    pipe: Connection,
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
