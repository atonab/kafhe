mod cli;
mod core;
mod i18n;
mod platform;

#[cfg(target_os = "linux")]
mod tray;

use anyhow::Result;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc;

use cli::{CliAction, SelfManageCommand};
use core::command::Command;
#[cfg(target_os = "linux")]
use core::ports::Autostart;
use core::ports::{DaemonListener, IpcTransport};
use core::timer::Timer;
use i18n::{messages, timer_status_text};
#[cfg(target_os = "linux")]
use platform::DesktopAutostart;
use platform::{PlatformDaemonListener, PlatformIpcTransport, SleepInhibitor};

#[cfg(target_os = "linux")]
use ksni::Handle as KsniHandle;
#[cfg(target_os = "linux")]
use tray::KafheTray;

fn socket_path() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
        PathBuf::from(runtime_dir).join("kafhe.sock")
    }
    #[cfg(target_os = "windows")]
    {
        PathBuf::from(r"\\.\pipe\kafhe")
    }
}

async fn send_ipc_command(cmd: &Command) -> Result<String> {
    let path = socket_path();
    let transport = PlatformIpcTransport::new(path);
    transport
        .send(cmd)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
}

async fn run_self_manage(action: SelfManageCommand) -> Result<()> {
    match action {
        SelfManageCommand::Update => cli::self_manage::update()
            .await
            .map_err(|e| anyhow::anyhow!("{e}")),
        SelfManageCommand::Uninstall => cli::self_manage::uninstall()
            .await
            .map_err(|e| anyhow::anyhow!("{e}")),
    }
}

async fn run_daemon() -> Result<()> {
    let m = messages();
    let path = socket_path();

    #[cfg(target_os = "linux")]
    {
        if path.exists() {
            if send_ipc_command(&Command::Status).await.is_ok() {
                eprintln!("{}", m.already_running);
                return Ok(());
            }
            let _ = std::fs::remove_file(&path);
        }
    }

    let mut listener = {
        #[cfg(target_os = "linux")]
        {
            PlatformDaemonListener::new(path.to_string_lossy().into_owned())?
        }
        #[cfg(target_os = "windows")]
        {
            PlatformDaemonListener::new(path.to_string_lossy().into_owned())
        }
    };
    let mut timer = Timer::new();
    let mut inhibitor = SleepInhibitor::new().await?;

    let (tx, mut rx) = mpsc::unbounded_channel::<Command>();

    #[cfg(target_os = "linux")]
    let tray_handle: KsniHandle<KafheTray> = {
        let autostart: Box<dyn Autostart> = Box::new(DesktopAutostart::new(
            std::env::current_exe()?.to_string_lossy().into_owned(),
        ));
        let tray_service = ksni::TrayService::new(KafheTray::new(tx.clone(), autostart));
        let tray_handle = tray_service.handle();
        tray_service.spawn();
        tray_handle
    };
    #[cfg(target_os = "windows")]
    let _tray_handle: () = ();

    let mut ticker = tokio::time::interval(Duration::from_secs(1));

    loop {
        tokio::select! {
            Some(cmd) = rx.recv() => {
                match cmd {
                    Command::StartMinutes(mins) => {
                        timer.start_minutes(mins);
                        let _ = inhibitor.lock().await;
                    }
                    Command::StartIndefinite => {
                        timer.start_indefinite();
                        let _ = inhibitor.lock().await;
                    }
                    Command::AskCustomTime => {
                        let tx_clone = tx.clone();
                        tokio::spawn(async move {
                            let output = tokio::process::Command::new("kdialog")
                                .args([
                                    "--title",
                                    messages().kdialog_title,
                                    "--inputbox",
                                    messages().kdialog_inputbox,
                                    messages().kdialog_default,
                                ])
                                .output()
                                .await;

                            if let Ok(out) = output
                                && out.status.success()
                            {
                                let text = String::from_utf8_lossy(&out.stdout);
                                if let Ok(mins) = text.trim().parse::<u32>()
                                    && mins > 0
                                {
                                    let _ = tx_clone.send(Command::StartMinutes(mins));
                                }
                            }
                        });
                    }
                    Command::Stop => {
                        timer.stop();
                        inhibitor.unlock();
                    }
                    Command::Quit => {
                        inhibitor.unlock();
                        break;
                    }
                    Command::Status => {}
                }
                #[cfg(target_os = "linux")]
                sync_tray(&tray_handle, &timer);
            }

            Ok(mut stream) = listener.accept() => {
                let mut line = String::new();
                if stream.read_line(&mut line).await.is_ok() {
                    let msg = line.trim();
                    let mut should_quit = false;

                    if let Some(cmd) = parse_ipc_message(msg) {
                        match cmd {
                            Command::StartMinutes(mins) => {
                                timer.start_minutes(mins);
                                let _ = inhibitor.lock().await;
                            }
                            Command::StartIndefinite => {
                                timer.start_indefinite();
                                let _ = inhibitor.lock().await;
                            }
                            Command::AskCustomTime => {
                                // No se soporta diálogo kdialog vía IPC
                            }
                            Command::Stop => {
                                timer.stop();
                                inhibitor.unlock();
                            }
                            Command::Quit => {
                                inhibitor.unlock();
                                should_quit = true;
                            }
                            Command::Status => {}
                        }
                    }

                    #[cfg(target_os = "linux")]
                    sync_tray(&tray_handle, &timer);
                    let status = timer_status_text(
                        timer.mode,
                        timer.weeks,
                        timer.days,
                        timer.hours,
                        timer.minutes,
                        timer.seconds,
                    );
                    let reply = m.ipc_reply.replace("{status}", &status);
                    let _ = stream.write_all(format!("{reply}\n").as_bytes()).await;

                    if should_quit {
                        break;
                    }
                }
            }

            _ = ticker.tick() => {
                if timer.mode == core::timer::TimerMode::Countdown {
                    if timer.tick() {
                        inhibitor.unlock();
                    }
                    #[cfg(target_os = "linux")]
                    sync_tray(&tray_handle, &timer);
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let _ = std::fs::remove_file(&path);
    }
    Ok(())
}

fn parse_ipc_message(msg: &str) -> Option<Command> {
    let msg = msg.trim();
    if let Some(rest) = msg.strip_prefix("MINS:")
        && let Ok(mins) = rest.parse::<u32>()
    {
        return Some(Command::StartMinutes(mins));
    }
    match msg {
        "INDEFINITE" => Some(Command::StartIndefinite),
        "STOP" => Some(Command::Stop),
        "QUIT" => Some(Command::Quit),
        "STATUS" => Some(Command::Status),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
fn sync_tray(handle: &KsniHandle<KafheTray>, timer: &Timer) {
    let active = timer.is_active();
    let status = timer_status_text(
        timer.mode,
        timer.weeks,
        timer.days,
        timer.hours,
        timer.minutes,
        timer.seconds,
    );

    handle.update(move |tray| {
        tray.active = active;
        tray.status_label = status.clone();
    });
}

#[cfg(target_os = "windows")]
#[allow(dead_code)]
fn sync_tray(_handle: &(), _timer: &Timer) {}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let action = cli::parse_args(&args);

    match action {
        CliAction::Daemon => run_daemon().await,
        CliAction::Command(cmd) => {
            if let Ok(resp) = send_ipc_command(&cmd).await {
                println!("{resp}");
                return Ok(());
            }

            // Si no hay daemon y se pide un temporizador, arrancar en segundo plano
            if matches!(cmd, Command::StartMinutes(_) | Command::StartIndefinite) {
                let exe = std::env::current_exe()?;
                std::process::Command::new(exe)
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()?;

                for _ in 0..20 {
                    tokio::time::sleep(Duration::from_millis(50)).await;
                    if let Ok(resp) = send_ipc_command(&cmd).await {
                        println!("{resp}");
                        return Ok(());
                    }
                }
            } else {
                let m = messages();
                println!("{}", m.not_running);
            }
            Ok(())
        }
        CliAction::SelfManage(action) => run_self_manage(action).await,
    }
}
