use crate::i18n::{Messages, es::ES};

/// Cadenas en inglés (idioma secundario).
/// Las traducciones faltantes heredan automáticamente del español mediante `..ES`.
pub const EN: Messages = Messages {
    // CLI
    usage: "Usage: kafhe [minutes | X mins | X hours | indefinite | stop | status | quit | update | uninstall]",
    not_running: "Kafhe is not running.",
    already_running: "Kafhe is already running in the system tray.",
    version: "kafhe {version}",
    // Tray
    tray_status_active: "Active",
    tray_status_inactive: "Inactive",
    tray_menu_status: "Status: {status}",
    tray_menu_indefinite: "Activate indefinite",
    tray_menu_custom: "Custom time...",
    tray_menu_30min: "30 minutes",
    tray_menu_1h: "1 hour",
    tray_menu_2h: "2 hours",
    tray_menu_stop: "Deactivate",
    tray_menu_quit: "Quit",
    tray_menu_autostart: "Start with system",
    // Self-manage
    self_uptodate: "Kafhe is up to date (v{version}).",
    self_downloading: "Downloading v{version}...",
    self_updated: "Kafhe updated to v{version}.",
    self_uninstalled: "Kafhe uninstalled.",
    // Errors
    err_ipc_not_running: "The Kafhe daemon is not running.",
    err_ipc_connect: "Could not connect to the IPC socket.",
    err_ipc_pipe_connect: "Could not connect to Kafhe's named pipe.",
    err_ipc_empty_response: "Empty response from the Kafhe daemon.",
    err_invalid_duration: "Invalid duration: {0}",
    err_autostart_path: "Could not determine the autostart desktop path.",
    err_registry_autostart: "Could not access the Windows autostart registry: {0}",
    err_update: "Error updating: {0}",
    err_uninstall: "Error uninstalling: {0}",
    err_update_github: "Error querying GitHub: {0}",
    err_update_release: "Release not available: {0}",
    err_update_parse: "Error parsing release: {0}",
    err_update_no_tag: "Release without tag_name.",
    err_update_no_asset: "Asset kafhe-linux-x86_64 not found.",
    err_update_no_bin_dir: "Could not get the binary directory.",
    err_update_download: "Error downloading: {0}",
    err_update_read: "Error reading download: {0}",
    err_update_checksum: "SHA256 verification failed.",
    err_uninstall_no_bin_dir: "Could not get the binary directory.",
    err_uninstall_autostart: "Could not remove autostart entry: {0}",
    err_io: "{0}",
    err_dbus_connect: "Could not connect to the system D-Bus.",
    err_dbus_inhibit: "Error requesting inhibition from systemd-logind.",
    err_win32_inhibit: "Error requesting sleep inhibition from Win32.",
    // IPC
    ipc_reply: "Kafhe -> {status}",
    // Timer
    timer_inactive: "Inactive",
    timer_indefinite: "Active: Indefinite",
    timer_format_weeks: "{weeks}w {days}d {hours}:{minutes}:{seconds}",
    timer_format_days: "{days}d {hours}:{minutes}:{seconds}",
    timer_format_hours: "{hours}:{minutes}:{seconds}",
    timer_format_minutes: "{minutes}:{seconds}",
    // Autostart desktop
    desktop_comment: "Inhibits system sleep and idle states via D-Bus (systemd-logind).",
    // kdialog
    kdialog_inputbox: "Minutes to block (max 10080 = 1 week):",
    ..ES
};
