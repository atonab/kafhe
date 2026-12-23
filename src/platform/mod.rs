#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub use linux::autostart::DesktopAutostart;
#[cfg(target_os = "linux")]
pub use linux::inhibitor::SleepInhibitor;
#[cfg(target_os = "linux")]
pub use linux::ipc::{UnixIpc as PlatformIpcTransport, UnixListener as PlatformDaemonListener};

#[cfg(target_os = "windows")]
pub use windows::autostart::DesktopAutostart;
#[cfg(target_os = "windows")]
pub use windows::inhibitor::SleepInhibitor;
#[cfg(target_os = "windows")]
pub use windows::ipc::{
    NamedPipeIpc as PlatformIpcTransport, NamedPipeListener as PlatformDaemonListener,
};
