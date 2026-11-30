use std::io;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::task::JoinHandle;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const CONNECT_RETRY: Duration = Duration::from_millis(50);

#[cfg(unix)]
type Stream = tokio::net::UnixStream;
#[cfg(windows)]
type Stream = tokio::net::windows::named_pipe::NamedPipeClient;

#[derive(Debug, PartialEq, Eq)]
pub enum PlayerCommand {
    Play(String),
    Pause(bool),
    Stop,
    Quit,
}

pub struct Player {
    tx: UnboundedSender<PlayerCommand>,
    task: Option<JoinHandle<()>>,
}

impl Player {
    /// Starts mpv in the background; failures arrive as status messages.
    pub fn spawn(errors: UnboundedSender<String>) -> Self {
        let (tx, rx) = unbounded_channel();
        Self {
            tx,
            task: Some(tokio::spawn(actor(rx, errors))),
        }
    }

    pub fn play(&self, url: &str) {
        let _ = self.tx.send(PlayerCommand::Play(url.to_string()));
    }

    pub fn pause(&self, paused: bool) {
        let _ = self.tx.send(PlayerCommand::Pause(paused));
    }

    pub fn stop(&self) {
        let _ = self.tx.send(PlayerCommand::Stop);
    }

    /// Asks mpv to quit and waits for it, so no orphan process or socket is left.
    pub async fn shutdown(mut self) {
        let _ = self.tx.send(PlayerCommand::Quit);
        if let Some(task) = self.task.take() {
            let _ = task.await;
        }
    }
}

async fn actor(mut rx: UnboundedReceiver<PlayerCommand>, errors: UnboundedSender<String>) {
    let path = socket_path();
    let mut child = match Command::new("mpv")
        .arg("--no-video")
        .arg("--idle=yes")
        .arg("--no-terminal")
        .arg(format!("--input-ipc-server={}", path.display()))
        .kill_on_drop(true)
        .stdin(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => {
            let _ = errors.send(match e.kind() {
                io::ErrorKind::NotFound => "mpv tidak ditemukan di PATH".to_string(),
                _ => format!("gagal menjalankan mpv: {e}"),
            });
            return;
        }
    };

    let stream = match connect(&path).await {
        Ok(stream) => stream,
        Err(e) => {
            let _ = errors.send(format!("tidak bisa terhubung ke IPC mpv: {e}"));
            return;
        }
    };
    let (mut reader, mut writer) = tokio::io::split(stream);
    // Drain mpv events; M4 starts reading them.
    tokio::spawn(async move {
        let mut buf = [0u8; 4096];
        while let Ok(n) = reader.read(&mut buf).await {
            if n == 0 {
                break;
            }
        }
    });

    while let Some(command) = rx.recv().await {
        let quit = command == PlayerCommand::Quit;
        if let Err(e) = write_line(&mut writer, &command_json(&command)).await {
            let _ = errors.send(format!("mpv IPC: {e}"));
            break;
        }
        if quit {
            break;
        }
    }

    let _ = child.kill().await;
    let _ = child.wait().await;
    #[cfg(unix)]
    let _ = std::fs::remove_file(&path);
}

fn command_json(command: &PlayerCommand) -> Value {
    match command {
        PlayerCommand::Play(url) => json!({"command": ["loadfile", url, "replace"]}),
        PlayerCommand::Pause(paused) => json!({"command": ["set_property", "pause", paused]}),
        PlayerCommand::Stop => json!({"command": ["stop"]}),
        PlayerCommand::Quit => json!({"command": ["quit"]}),
    }
}

async fn write_line<W: AsyncWriteExt + Unpin>(writer: &mut W, value: &Value) -> io::Result<()> {
    let mut line = serde_json::to_string(value).map_err(io::Error::other)?;
    line.push('\n');
    writer.write_all(line.as_bytes()).await?;
    writer.flush().await
}

fn socket_path() -> PathBuf {
    let name = format!("tui-music-mpv-{}", std::process::id());
    #[cfg(unix)]
    {
        std::env::temp_dir().join(format!("{name}.sock"))
    }
    #[cfg(windows)]
    {
        PathBuf::from(format!(r"\\.\pipe\{name}"))
    }
}

#[cfg(unix)]
async fn connect(path: &PathBuf) -> io::Result<Stream> {
    let deadline = tokio::time::Instant::now() + CONNECT_TIMEOUT;
    loop {
        match tokio::net::UnixStream::connect(path).await {
            Ok(stream) => return Ok(stream),
            Err(_) if tokio::time::Instant::now() < deadline => {
                tokio::time::sleep(CONNECT_RETRY).await;
            }
            Err(e) => return Err(e),
        }
    }
}

#[cfg(windows)]
async fn connect(path: &PathBuf) -> io::Result<Stream> {
    use tokio::net::windows::named_pipe::ClientOptions;
    let deadline = tokio::time::Instant::now() + CONNECT_TIMEOUT;
    loop {
        match ClientOptions::new().open(path) {
            Ok(client) => return Ok(client),
            Err(_) if tokio::time::Instant::now() < deadline => {
                tokio::time::sleep(CONNECT_RETRY).await;
            }
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_ipc_commands() {
        assert_eq!(
            command_json(&PlayerCommand::Play("https://x/y".to_string())),
            json!({"command": ["loadfile", "https://x/y", "replace"]})
        );
        assert_eq!(
            command_json(&PlayerCommand::Pause(true)),
            json!({"command": ["set_property", "pause", true]})
        );
        assert_eq!(
            command_json(&PlayerCommand::Stop),
            json!({"command": ["stop"]})
        );
        assert_eq!(
            command_json(&PlayerCommand::Quit),
            json!({"command": ["quit"]})
        );
    }

    #[test]
    fn socket_path_is_unique_per_process() {
        let path = socket_path().to_string_lossy().to_string();
        assert!(path.contains(&std::process::id().to_string()));
    }
}
