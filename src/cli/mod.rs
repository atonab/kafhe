use crate::core::command::Command;
use crate::i18n;

pub mod self_manage;

/// Resultado del parseo de argumentos CLI.
pub enum CliAction {
    /// Ejecutar el daemon de bandeja (sin argumentos).
    Daemon,
    /// Enviar un comando al daemon activo vía IPC.
    Command(Command),
    /// Subcomando nativo de autogestión.
    SelfManage(SelfManageCommand),
}

/// Subcomandos nativos de autogestión (no usan IPC del daemon).
pub enum SelfManageCommand {
    Update,
    Uninstall,
}

/// Parsea los argumentos de la línea de comandos.
/// Devuelve `CliAction::Daemon` cuando no hay argumentos.
pub fn parse_args(args: &[String]) -> CliAction {
    if args.is_empty() {
        return CliAction::Daemon;
    }

    match args[0].as_str() {
        "-v" | "-V" | "--version" | "version" | "versión" => {
            let m = i18n::messages();
            println!(
                "{}",
                m.version.replace("{version}", env!("CARGO_PKG_VERSION"))
            );
            std::process::exit(0);
        }
        _ => match args[0].to_lowercase().as_str() {
            "update" | "actualizar" => CliAction::SelfManage(SelfManageCommand::Update),
            "uninstall" | "desinstalar" => CliAction::SelfManage(SelfManageCommand::Uninstall),
            first => match parse_timer_or_control(first, args.get(1)) {
                Some(cmd) => CliAction::Command(cmd),
                None => {
                    let m = i18n::messages();
                    eprintln!("{}", m.usage);
                    std::process::exit(1);
                }
            },
        },
    }
}

fn parse_timer_or_control(first: &str, unit: Option<&String>) -> Option<Command> {
    match first {
        "stop" | "off" | "desactivar" | "detener" => Some(Command::Stop),
        "indefinite" | "indefinido" | "on" | "activar" => Some(Command::StartIndefinite),
        "status" | "estado" => Some(Command::Status),
        "quit" | "salir" => Some(Command::Quit),
        _ => {
            let num: u32 = first.parse().ok()?;
            let unit = unit.map(|s| s.to_lowercase()).unwrap_or_default();
            let mins = match unit.as_str() {
                "h" | "hr" | "hrs" | "hora" | "horas" | "hour" | "hours" => num.saturating_mul(60),
                "d" | "dia" | "dias" | "día" | "días" | "day" | "days" => {
                    num.saturating_mul(60 * 24)
                }
                "w" | "sem" | "semana" | "semanas" | "week" | "weeks" => {
                    num.saturating_mul(60 * 24 * 7)
                }
                _ => num,
            };
            Some(Command::StartMinutes(mins))
        }
    }
}
