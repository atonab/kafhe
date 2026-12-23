pub mod en;
pub mod es;

use crate::core::timer::TimerMode;
use std::env;
use std::sync::OnceLock;

/// Cadenas de mensajes localizadas para toda la aplicación.
///
/// Algunos campos (prefijados con `err_*_pipe_*`, `err_registry_*`, `err_win32_*`)
/// solo se usan en Windows; en Linux son intencionalmente inactivos.
#[allow(dead_code)]
pub struct Messages {
    // CLI
    pub usage: &'static str,
    pub not_running: &'static str,
    pub already_running: &'static str,
    pub version: &'static str,
    // Tray
    pub tray_title: &'static str,
    pub tray_status_active: &'static str,
    pub tray_status_inactive: &'static str,
    pub tray_menu_status: &'static str,
    pub tray_menu_indefinite: &'static str,
    pub tray_menu_custom: &'static str,
    pub tray_menu_30min: &'static str,
    pub tray_menu_1h: &'static str,
    pub tray_menu_2h: &'static str,
    pub tray_menu_stop: &'static str,
    pub tray_menu_quit: &'static str,
    pub tray_menu_autostart: &'static str,
    // Self-manage
    pub self_uptodate: &'static str,
    pub self_downloading: &'static str,
    pub self_updated: &'static str,
    pub self_uninstalled: &'static str,
    // Errors
    pub err_ipc_not_running: &'static str,
    pub err_ipc_connect: &'static str,
    pub err_ipc_pipe_connect: &'static str,
    pub err_ipc_empty_response: &'static str,
    pub err_invalid_duration: &'static str,
    pub err_autostart_path: &'static str,
    pub err_registry_autostart: &'static str,
    pub err_update: &'static str,
    pub err_uninstall: &'static str,
    pub err_update_github: &'static str,
    pub err_update_release: &'static str,
    pub err_update_parse: &'static str,
    pub err_update_no_tag: &'static str,
    pub err_update_no_asset: &'static str,
    pub err_update_no_bin_dir: &'static str,
    pub err_update_download: &'static str,
    pub err_update_read: &'static str,
    pub err_update_checksum: &'static str,
    pub err_uninstall_no_bin_dir: &'static str,
    pub err_uninstall_autostart: &'static str,
    pub err_io: &'static str,
    pub err_dbus_connect: &'static str,
    pub err_dbus_inhibit: &'static str,
    pub err_win32_inhibit: &'static str,
    pub dbus_why: &'static str,
    // IPC
    pub ipc_reply: &'static str,
    // Timer
    pub timer_inactive: &'static str,
    pub timer_indefinite: &'static str,
    pub timer_format_weeks: &'static str,
    pub timer_format_days: &'static str,
    pub timer_format_hours: &'static str,
    pub timer_format_minutes: &'static str,
    // Autostart desktop
    pub desktop_name: &'static str,
    pub desktop_comment: &'static str,
    // kdialog
    pub kdialog_title: &'static str,
    pub kdialog_inputbox: &'static str,
    pub kdialog_default: &'static str,
}

fn detect_locale() -> &'static str {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = env::var(var) {
            let val = val.to_lowercase();
            if val.starts_with("en") {
                return "en";
            }
        }
    }
    "es"
}

pub fn messages() -> &'static Messages {
    static INSTANCE: OnceLock<&'static Messages> = OnceLock::new();
    INSTANCE.get_or_init(|| {
        if detect_locale() == "en" {
            &en::EN
        } else {
            &es::ES
        }
    })
}

fn format_timer(
    template: &'static str,
    weeks: u8,
    days: u8,
    hours: u8,
    minutes: u8,
    seconds: u8,
) -> String {
    template
        .replace("{weeks}", &weeks.to_string())
        .replace("{days}", &days.to_string())
        .replace("{hours}", &format!("{hours:02}"))
        .replace("{minutes}", &format!("{minutes:02}"))
        .replace("{seconds}", &format!("{seconds:02}"))
}

/// Formatea el texto de estado del temporizador usando plantillas i18n.
pub fn timer_status_text(
    mode: TimerMode,
    weeks: u8,
    days: u8,
    hours: u8,
    minutes: u8,
    seconds: u8,
) -> String {
    let m = messages();
    match mode {
        TimerMode::Inactive => m.timer_inactive.to_string(),
        TimerMode::Indefinite => m.timer_indefinite.to_string(),
        TimerMode::Countdown => {
            if weeks > 0 {
                format_timer(m.timer_format_weeks, weeks, days, hours, minutes, seconds)
            } else if days > 0 {
                format_timer(m.timer_format_days, weeks, days, hours, minutes, seconds)
            } else if hours > 0 {
                format_timer(m.timer_format_hours, weeks, days, hours, minutes, seconds)
            } else {
                format_timer(m.timer_format_minutes, weeks, days, hours, minutes, seconds)
            }
        }
    }
}
