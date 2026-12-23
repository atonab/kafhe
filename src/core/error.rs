use crate::i18n;

/// Errores de dominio de kafhe, 100% agnósticos al SO.
#[derive(Debug)]
#[allow(dead_code)]
pub enum KafheError {
    IpcConnect(String),
    IpcEmptyResponse,
    IpcNotRunning,
    InvalidDuration(String),
    AutostartPath,
    Update(String),
    Uninstall(String),
    Io(std::io::Error),
}

impl std::fmt::Display for KafheError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let m = i18n::messages();
        match self {
            KafheError::IpcConnect(path) => write!(f, "{} {}", m.err_ipc_connect, path),
            KafheError::IpcEmptyResponse => write!(f, "{}", m.err_ipc_empty_response),
            KafheError::IpcNotRunning => write!(f, "{}", m.err_ipc_not_running),
            KafheError::InvalidDuration(dur) => write!(f, "{} {dur}", m.err_invalid_duration),
            KafheError::AutostartPath => write!(f, "{}", m.err_autostart_path),
            KafheError::Update(msg) => write!(f, "{} {msg}", m.err_update),
            KafheError::Uninstall(msg) => write!(f, "{} {msg}", m.err_uninstall),
            KafheError::Io(err) => write!(f, "{} {err}", m.err_io),
        }
    }
}

impl std::error::Error for KafheError {}

impl From<std::io::Error> for KafheError {
    fn from(err: std::io::Error) -> Self {
        KafheError::Io(err)
    }
}

pub type KafheResult<T> = Result<T, KafheError>;
