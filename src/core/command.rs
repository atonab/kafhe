use core::fmt;

/// Comando compartido entre CLI, IPC y bandeja del sistema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    StartMinutes(u32),
    StartIndefinite,
    AskCustomTime,
    Stop,
    Quit,
    Status,
}

impl Command {
    pub fn as_str(&self) -> &'static str {
        match self {
            Command::StartMinutes(_) => "MINS",
            Command::StartIndefinite => "INDEFINITE",
            Command::AskCustomTime => "CUSTOM",
            Command::Stop => "STOP",
            Command::Quit => "QUIT",
            Command::Status => "STATUS",
        }
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Command::StartMinutes(mins) => write!(f, "MINS:{mins}"),
            _ => write!(f, "{}", self.as_str()),
        }
    }
}

impl From<&Command> for String {
    fn from(cmd: &Command) -> Self {
        cmd.to_string()
    }
}
