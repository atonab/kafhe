use crate::i18n::Messages;

/// Cadenas en español (idioma oficial y única fuente de verdad).
pub const ES: Messages = Messages {
    // CLI
    usage: "Uso: kafhe [minutos | X mins | X horas | indefinido | stop | status | quit | update | uninstall]",
    not_running: "Kafhe no está en ejecución.",
    already_running: "Kafhe ya está corriendo en la bandeja del sistema.",
    // Tray
    tray_title: "Kafhe",
    tray_status_active: "Activo",
    tray_status_inactive: "Inactivo",
    tray_menu_status: "Estado: {status}",
    tray_menu_indefinite: "Activar indefinido",
    tray_menu_custom: "Tiempo personalizado...",
    tray_menu_30min: "30 minutos",
    tray_menu_1h: "1 hora",
    tray_menu_2h: "2 horas",
    tray_menu_stop: "Desactivar",
    tray_menu_quit: "Salir",
    tray_menu_autostart: "Iniciar con sistema",
    // Self-manage
    self_uptodate: "Kafhe ya está actualizado (v{version}).",
    self_downloading: "Descargando v{version}...",
    self_updated: "Kafhe actualizado a v{version}.",
    self_uninstalled: "Kafhe desinstalado.",
    // Errors
    err_ipc_not_running: "El daemon de Kafhe no está en ejecución.",
    err_ipc_connect: "No se pudo conectar al socket IPC.",
    err_ipc_pipe_connect: "No se pudo conectar al canal con nombre (named pipe) de Kafhe.",
    err_ipc_empty_response: "Respuesta vacía del daemon de Kafhe.",
    err_invalid_duration: "Duración inválida: {0}",
    err_autostart_path: "No se pudo determinar la ruta del escritorio de autostart.",
    err_registry_autostart: "No se pudo acceder al registro de autostart de Windows: {0}",
    err_update: "Error al actualizar: {0}",
    err_uninstall: "Error al desinstalar: {0}",
    err_update_github: "Error consultando GitHub: {0}",
    err_update_release: "Release no disponible: {0}",
    err_update_parse: "Error parseando release: {0}",
    err_update_no_tag: "Release sin tag_name.",
    err_update_no_asset: "Asset kafhe-linux-x86_64 no encontrado.",
    err_update_no_bin_dir: "No se pudo obtener el directorio del binario.",
    err_update_download: "Error descargando: {0}",
    err_update_read: "Error leyendo la descarga: {0}",
    err_update_checksum: "Verificación SHA256 fallida.",
    err_uninstall_no_bin_dir: "No se pudo obtener el directorio del binario.",
    err_uninstall_autostart: "No se pudo eliminar la entrada de autostart: {0}",
    err_io: "{0}",
    err_dbus_connect: "No se pudo conectar al bus D-Bus del sistema.",
    err_dbus_inhibit: "Error al solicitar inhibición a systemd-logind.",
    err_win32_inhibit: "Error al solicitar inhibición de suspensión a Win32.",
    dbus_why: "Bloqueo manual desde la bandeja del sistema",
    // IPC
    ipc_reply: "Kafhe -> {status}",
    // Timer
    timer_inactive: "Inactivo",
    timer_indefinite: "Activo: Indefinido",
    timer_format_weeks: "{weeks}w {days}d {hours}:{minutes}:{seconds}",
    timer_format_days: "{days}d {hours}:{minutes}:{seconds}",
    timer_format_hours: "{hours}:{minutes}:{seconds}",
    timer_format_minutes: "{minutes}:{seconds}",
    // Autostart desktop
    desktop_name: "Kafhe",
    desktop_comment: "Inhibe la suspensión y el reposo del sistema mediante D-Bus (systemd-logind).",
    // kdialog
    kdialog_title: "Kafhe",
    kdialog_inputbox: "Minutos a bloquear (máx. 10080 = 1 semana):",
    kdialog_default: "45",
};
