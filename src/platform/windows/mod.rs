/// Adaptadores específicos de Windows para `kafhe`.
///
/// Todas las implementaciones Win32 viven aquí. Este módulo se compila solo
/// con `#[cfg(target_os = "windows")]`.
pub mod autostart;
pub mod inhibitor;
pub mod ipc;

#[allow(unused_imports)]
pub use autostart::DesktopAutostart;
#[allow(unused_imports)]
pub use inhibitor::SleepInhibitor;
#[allow(unused_imports)]
pub use ipc::{NamedPipeIpc, NamedPipeListener};
