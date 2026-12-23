use tokio::sync::mpsc::UnboundedSender;

use crate::core::command::Command;
use crate::core::ports::Autostart;
use crate::i18n;
use crate::tray::icon::render_icon;
use crate::tray::menu::build_menu;

pub mod icon;
pub mod menu;

pub struct KafheTray {
    pub active: bool,
    pub status_label: String,
    pub tx: UnboundedSender<Command>,
    pub autostart: Box<dyn Autostart>,
}

impl KafheTray {
    pub fn new(tx: UnboundedSender<Command>, autostart: Box<dyn Autostart>) -> Self {
        let m = i18n::messages();
        Self {
            active: false,
            status_label: m.timer_inactive.to_string(),
            tx,
            autostart,
        }
    }
}

impl ksni::Tray for KafheTray {
    fn id(&self) -> String {
        "kafhe-inhibitor".into()
    }

    fn status(&self) -> ksni::Status {
        ksni::Status::Active
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::ApplicationStatus
    }

    fn title(&self) -> String {
        i18n::messages().tray_title.into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![render_icon(self.active)]
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        let m = i18n::messages();
        ksni::ToolTip {
            title: m.tray_title.into(),
            description: self.status_label.clone(),
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let cmd = if self.active {
            Command::Stop
        } else {
            Command::StartIndefinite
        };
        let _ = self.tx.send(cmd);
    }

    fn menu(&self) -> Vec<ksni::menu::MenuItem<Self>> {
        build_menu(self)
    }
}
