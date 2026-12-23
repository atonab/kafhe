use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

use crate::core::command::Command;
use crate::core::error::KafheResult;
use crate::core::ports::{DaemonListener, IpcStream, IpcTransport};

/// Socket Unix en `$XDG_RUNTIME_DIR/kafhe.sock`.
pub struct UnixIpc {
    socket_path: std::path::PathBuf,
}

impl UnixIpc {
    pub fn new(socket_path: std::path::PathBuf) -> Self {
        Self { socket_path }
    }
}

#[async_trait::async_trait]
impl IpcTransport for UnixIpc {
    async fn send(&self, cmd: &Command) -> KafheResult<String> {
        let mut stream = UnixStream::connect(&self.socket_path)
            .await
            .map_err(|_| crate::core::error::KafheError::IpcNotRunning)?;
        stream
            .write_all(format!("{cmd}\n").as_bytes())
            .await
            .map_err(crate::core::error::KafheError::Io)?;

        let mut reader = BufReader::new(stream);
        let mut response = String::new();
        reader
            .read_line(&mut response)
            .await
            .map_err(crate::core::error::KafheError::Io)?;
        Ok(response.trim().to_string())
    }
}

/// Aceptador de conexiones Unix para el daemon (implementa `DaemonListener`).
pub struct UnixListener {
    listener: tokio::net::UnixListener,
}

impl UnixListener {
    pub fn new(socket_path: String) -> KafheResult<Self> {
        let listener = tokio::net::UnixListener::bind(&socket_path)
            .map_err(|_| crate::core::error::KafheError::IpcConnect(socket_path))?;
        Ok(Self { listener })
    }
}

#[async_trait::async_trait]
impl DaemonListener for UnixListener {
    async fn accept(&mut self) -> KafheResult<Box<dyn IpcStream>> {
        let (stream, _) = self.listener.accept().await.map_err(|_| {
            crate::core::error::KafheError::IpcConnect("unix listener accept".to_string())
        })?;
        Ok(Box::new(UnixStreamStream { stream }))
    }
}

/// Flujo de IPC sobre socket Unix.
pub struct UnixStreamStream {
    stream: tokio::net::UnixStream,
}

#[async_trait::async_trait]
impl IpcStream for UnixStreamStream {
    async fn write_all(&mut self, buf: &[u8]) -> KafheResult<()> {
        self.stream
            .write_all(buf)
            .await
            .map_err(crate::core::error::KafheError::Io)
    }

    async fn read_line(&mut self, line: &mut String) -> KafheResult<()> {
        let mut reader = BufReader::new(&mut self.stream);
        reader
            .read_line(line)
            .await
            .map_err(crate::core::error::KafheError::Io)?;
        Ok(())
    }
}
