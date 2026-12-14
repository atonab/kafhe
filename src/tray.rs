use ksni::menu::{MenuItem, StandardItem};
use tokio::sync::mpsc::UnboundedSender;

#[derive(Debug, Clone)]
pub enum TrayCommand {
    StartMinutes(u32),
    StartIndefinite,
    Stop,
    Quit,
}

pub struct KafheTray {
    pub active: bool,
    pub status_label: String,
    pub tx: UnboundedSender<TrayCommand>,
}

impl ksni::Tray for KafheTray {
    fn id(&self) -> String {
        "kafhe-inhibitor".into()
    }

    fn icon_name(&self) -> String {
        if self.active {
            // Icono de taza activa en Plasma/Breeze
            "caffeine-cup-full".into()
        } else {
            // Icono en reposo
            "caffeine-cup-empty".into()
        }
    }

    fn title(&self) -> String {
        self.status_label.clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: "Kafhe — Control de suspensión".into(),
            description: self.status_label.clone(),
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        // Clic izquierdo alterna entre indefinido y apagado
        let cmd = if self.active {
            TrayCommand::Stop
        } else {
            TrayCommand::StartIndefinite
        };
        let _ = self.tx.send(cmd);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: self.status_label.clone(),
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Activar indefinido".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::StartIndefinite);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Activar 30 minutos".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::StartMinutes(30));
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Activar 1 hora".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::StartMinutes(60));
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Activar 2 horas".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::StartMinutes(120));
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Desactivar".into(),
                enabled: self.active,
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::Stop);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Salir".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}
