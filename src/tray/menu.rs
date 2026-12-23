use crate::core::command::Command;
use crate::i18n;
use crate::tray::KafheTray;

/// Construye el menú contextual de la bandeja usando cadenas i18n.
pub fn build_menu(tray: &KafheTray) -> Vec<ksni::menu::MenuItem<KafheTray>> {
    let m = i18n::messages();
    let status_label = if tray.active {
        m.tray_status_active
    } else {
        m.tray_status_inactive
    };

    vec![
        ksni::menu::StandardItem {
            label: m.tray_menu_status.replace("{status}", status_label),
            enabled: false,
            ..Default::default()
        }
        .into(),
        ksni::menu::MenuItem::Separator,
        ksni::menu::StandardItem {
            label: m.tray_menu_indefinite.into(),
            activate: Box::new(|this: &mut KafheTray| {
                let _ = this.tx.send(Command::StartIndefinite);
            }),
            ..Default::default()
        }
        .into(),
        ksni::menu::StandardItem {
            label: m.tray_menu_custom.into(),
            activate: Box::new(|this: &mut KafheTray| {
                let _ = this.tx.send(Command::StartMinutes(0)); // 0 = diálogo personalizado
            }),
            ..Default::default()
        }
        .into(),
        ksni::menu::MenuItem::Separator,
        ksni::menu::StandardItem {
            label: m.tray_menu_30min.into(),
            activate: Box::new(|this: &mut KafheTray| {
                let _ = this.tx.send(Command::StartMinutes(30));
            }),
            ..Default::default()
        }
        .into(),
        ksni::menu::StandardItem {
            label: m.tray_menu_1h.into(),
            activate: Box::new(|this: &mut KafheTray| {
                let _ = this.tx.send(Command::StartMinutes(60));
            }),
            ..Default::default()
        }
        .into(),
        ksni::menu::StandardItem {
            label: m.tray_menu_2h.into(),
            activate: Box::new(|this: &mut KafheTray| {
                let _ = this.tx.send(Command::StartMinutes(120));
            }),
            ..Default::default()
        }
        .into(),
        ksni::menu::MenuItem::Separator,
        ksni::menu::StandardItem {
            label: m.tray_menu_stop.into(),
            enabled: tray.active,
            activate: Box::new(|this: &mut KafheTray| {
                let _ = this.tx.send(Command::Stop);
            }),
            ..Default::default()
        }
        .into(),
        ksni::menu::StandardItem {
            label: m.tray_menu_quit.into(),
            activate: Box::new(|this: &mut KafheTray| {
                let _ = this.tx.send(Command::Quit);
            }),
            ..Default::default()
        }
        .into(),
        ksni::menu::MenuItem::Separator,
        ksni::menu::CheckmarkItem {
            label: m.tray_menu_autostart.into(),
            checked: tray.autostart.is_enabled(),
            activate: Box::new(|this: &mut KafheTray| {
                let _ = this.autostart.toggle();
            }),
            ..Default::default()
        }
        .into(),
    ]
}
