/// Adaptadores específicos de Windows para `kafhe`.
///
/// Todas las implementaciones Win32 viven aquí. Este módulo se compila solo
/// con `#[cfg(target_os = "windows")]`.
pub mod autostart;
pub mod inhibitor;
pub mod ipc;

pub use autostart::DesktopAutostart;
pub use inhibitor::SleepInhibitor;
pub use ipc::{NamedPipeIpc, NamedPipeListener};
