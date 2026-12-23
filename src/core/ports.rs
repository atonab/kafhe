use async_trait::async_trait;

use crate::core::command::Command;
use crate::core::error::KafheResult;

/// Trait de inhibición del sueño del sistema.
#[async_trait]
#[allow(dead_code)]
pub trait Inhibitor: Send + Sync {
    async fn lock(&mut self) -> KafheResult<()>;
    fn unlock(&mut self);
}

/// Trait de inicio automático del sistema.
pub trait Autostart: Send + Sync {
    fn is_enabled(&self) -> bool;
    fn toggle(&mut self) -> KafheResult<bool>;
}

/// Trait de transporte IPC (envía un comando y obtiene una respuesta).
#[async_trait]
pub trait IpcTransport: Send + Sync {
    async fn send(&self, cmd: &Command) -> KafheResult<String>;
}

/// Acepta conexiones entrantes de IPC (socket Unix o named pipe).
#[async_trait]
pub trait DaemonListener: Send + Sync {
    async fn accept(&mut self) -> KafheResult<Box<dyn IpcStream>>;
}

/// Flujo de IPC bidireccional (lectura/escritura de una línea de texto).
#[async_trait]
pub trait IpcStream: Send + Sync {
    async fn write_all(&mut self, buf: &[u8]) -> KafheResult<()>;
    async fn read_line(&mut self, line: &mut String) -> KafheResult<()>;
}
