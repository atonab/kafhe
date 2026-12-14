mod inhibitor;
mod timer;
mod tray;

use anyhow::Result;
use inhibitor::SleepInhibitor;
use ksni::TrayService;
use std::time::Duration;
use timer::{Timer, TimerMode};
use tokio::sync::mpsc;
use tray::{KafheTray, TrayCommand};

#[tokio::main]
async fn main() -> Result<()> {
    let mut timer = Timer::new();
    let mut inhibitor = SleepInhibitor::new().await?;

    let (tx, mut rx) = mpsc::unbounded_channel::<TrayCommand>();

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
            Some(cmd) = rx.recv() => {
                match cmd {
                    TrayCommand::StartMinutes(mins) => {
                        timer.start_minutes(mins);
                        if let Err(e) = inhibitor.lock().await {
                            eprintln!("Error bloqueando suspensión: {e}");
                        }
                    }
                    TrayCommand::StartIndefinite => {
                        timer.start_indefinite();
                        if let Err(e) = inhibitor.lock().await {
                            eprintln!("Error bloqueando suspensión: {e}");
                        }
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

            _ = ticker.tick() => {
                if timer.mode == TimerMode::Countdown {
                    let finished = timer.tick();
                    if finished {
                        inhibitor.unlock();
                    }
                    sync_tray(&tray_handle, &timer);
                }
            }
        }
    }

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
