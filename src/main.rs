mod inhibitor;
mod timer;
mod tray;

use anyhow::Result;
use inhibitor::SleepInhibitor;
use ksni::TrayService;
use std::path::PathBuf;
use std::time::Duration;
use timer::{Timer, TimerMode};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::mpsc;
use tray::{KafheTray, TrayCommand};

fn socket_path() -> PathBuf {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(runtime_dir).join("kafhe.sock")
}

/// Parsea argumentos de terminal como:
/// `kafhe 30 mins`, `kafhe 45`, `kafhe 2 hours`, `kafhe stop`, `kafhe indefinido`, `kafhe status`
fn parse_cli_args(args: &[String]) -> Option<String> {
    if args.is_empty() {
        return None;
    }

    let first = args[0].to_lowercase();
    match first.as_str() {
        "stop" | "off" | "desactivar" => Some("STOP".to_string()),
        "indefinite" | "indefinido" | "on" => Some("INDEFINITE".to_string()),
        "status" | "estado" => Some("STATUS".to_string()),
        "quit" | "salir" => Some("QUIT".to_string()),
        _ => {
            if let Ok(num) = first.parse::<u32>() {
                let unit = args.get(1).map(|s| s.to_lowercase()).unwrap_or_default();
                let mins = match unit.as_str() {
                    "h" | "hr" | "hrs" | "hora" | "horas" | "hour" | "hours" => {
                        num.saturating_mul(60)
                    }
                    "d" | "dia" | "dias" | "día" | "días" | "day" | "days" => {
                        num.saturating_mul(60 * 24)
                    }
                    "w" | "sem" | "semana" | "semanas" | "week" | "weeks" => {
                        num.saturating_mul(60 * 24 * 7)
                    }
                    _ => num, // Por defecto minutos ("m", "min", "mins", "minutos", o sin unidad)
                };
                Some(format!("MINS:{mins}"))
            } else {
                eprintln!("Uso: kafhe [minutos | X mins | X horas | indefinido | stop | status]");
                std::process::exit(1);
            }
        }
    }
}

async fn send_ipc_command(cmd_line: &str) -> Result<String> {
    let path = socket_path();
    let mut stream = UnixStream::connect(&path).await?;
    stream.write_all(format!("{cmd_line}\n").as_bytes()).await?;

    let mut reader = BufReader::new(stream);
    let mut response = String::new();
    reader.read_line(&mut response).await?;
    Ok(response.trim().to_string())
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // Modo cliente CLI si se pasaron argumentos
    if let Some(cli_cmd) = parse_cli_args(&args) {
        if let Ok(resp) = send_ipc_command(&cli_cmd).await {
            println!("{resp}");
            return Ok(());
        }

        // Si el daemon no estaba corriendo y pediste activar algo, lo lanzamos en segundo plano
        if cli_cmd.starts_with("MINS:") || cli_cmd == "INDEFINITE" {
            let exe = std::env::current_exe()?;
            std::process::Command::new(exe)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()?;

            for _ in 0..20 {
                tokio::time::sleep(Duration::from_millis(50)).await;
                if let Ok(resp) = send_ipc_command(&cli_cmd).await {
                    println!("{resp}");
                    return Ok(());
                }
            }
        } else {
            println!("Kafhe no está en ejecución.");
        }
        return Ok(());
    }

    // Modo Daemon (Bandeja del sistema + servidor Unix Socket)
    let sock_path = socket_path();
    if sock_path.exists() {
        // Si ya hay una instancia viva, salimos sin duplicar icono
        if send_ipc_command("STATUS").await.is_ok() {
            eprintln!("Kafhe ya está corriendo en la bandeja del sistema.");
            return Ok(());
        }
        let _ = std::fs::remove_file(&sock_path);
    }

    let listener = UnixListener::bind(&sock_path)?;
    let mut timer = Timer::new();
    let mut inhibitor = SleepInhibitor::new().await?;

    let (tx, mut rx) = mpsc::unbounded_channel::<TrayCommand>();
    let tx_for_dialog = tx.clone();

    let tray_service = TrayService::new(KafheTray {
        active: false,
        status_label: timer.status_text(),
        tx,
    });

    let tray_handle = tray_service.handle();
    tray_service.spawn();

    let mut ticker = tokio::time::interval(Duration::from_secs(1));

    loop {
        tokio::select! {
            // 1. Comandos desde la bandeja o kdialog
            Some(cmd) = rx.recv() => {
                match cmd {
                    TrayCommand::StartMinutes(mins) => {
                        timer.start_minutes(mins);
                        let _ = inhibitor.lock().await;
                    }
                    TrayCommand::StartIndefinite => {
                        timer.start_indefinite();
                        let _ = inhibitor.lock().await;
                    }
                    TrayCommand::AskCustomTime => {
                        let tx_clone = tx_for_dialog.clone();
                        tokio::spawn(async move {
                            let output = tokio::process::Command::new("kdialog")
                                .args([
                                    "--title",
                                    "Kafhe",
                                    "--inputbox",
                                    "Minutos a bloquear (máx. 10080 = 1 semana):",
                                    "45",
                                ])
                                .output()
                                .await;

                            if let Ok(out) = output {
                                if out.status.success() {
                                    let text = String::from_utf8_lossy(&out.stdout);
                                    if let Ok(mins) = text.trim().parse::<u32>() {
                                        if mins > 0 {
                                            let _ = tx_clone.send(TrayCommand::StartMinutes(mins));
                                        }
                                    }
                                }
                            }
                        });
                    }
                    TrayCommand::Stop => {
                        timer.stop();
                        inhibitor.unlock();
                    }
                    TrayCommand::Quit => {
                        inhibitor.unlock();
                        break;
                    }
                }
                sync_tray(&tray_handle, &timer);
            }

            // 2. Comandos desde CLI (`kafhe 30 mins`, `kafhe stop`, etc.)
            Ok((mut stream, _)) = listener.accept() => {
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                if reader.read_line(&mut line).await.is_ok() {
                    let msg = line.trim();
                    let mut should_quit = false;

                    if let Some(mins_str) = msg.strip_prefix("MINS:") {
                        if let Ok(mins) = mins_str.parse::<u32>() {
                            timer.start_minutes(mins);
                            let _ = inhibitor.lock().await;
                        }
                    } else if msg == "INDEFINITE" {
                        timer.start_indefinite();
                        let _ = inhibitor.lock().await;
                    } else if msg == "STOP" {
                        timer.stop();
                        inhibitor.unlock();
                    } else if msg == "QUIT" {
                        inhibitor.unlock();
                        should_quit = true;
                    }

                    sync_tray(&tray_handle, &timer);
                    let reply = format!("Kafhe -> {}\n", timer.status_text());
                    let _ = stream.write_all(reply.as_bytes()).await;

                    if should_quit {
                        break;
                    }
                }
            }

            // 3. Reloj de 1 segundo
            _ = ticker.tick() => {
                if timer.mode == TimerMode::Countdown {
                    if timer.tick() {
                        inhibitor.unlock();
                    }
                    sync_tray(&tray_handle, &timer);
                }
            }
        }
    }

    let _ = std::fs::remove_file(&sock_path);
    Ok(())
}

fn sync_tray(handle: &ksni::Handle<KafheTray>, timer: &Timer) {
    let active = timer.mode != TimerMode::Inactive;
    let label = timer.status_text();

    handle.update(move |tray| {
        tray.active = active;
        tray.status_label = label;
    });
}
