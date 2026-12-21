use ksni::menu::{MenuItem, StandardItem};
use std::fs;
use std::path::PathBuf;
use tokio::sync::mpsc::UnboundedSender;

#[derive(Debug, Clone)]
pub enum TrayCommand {
    StartMinutes(u32),
    StartIndefinite,
    AskCustomTime,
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

    fn status(&self) -> ksni::Status {
        ksni::Status::Active
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::ApplicationStatus
    }

    fn title(&self) -> String {
        "kafhe".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![render_smooth_cup_icon(self.active)]
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: "Kafhe".into(),
            description: self.status_label.clone(),
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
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
                label: format!("Estado: {}", self.status_label),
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
                label: "Tiempo personalizado...".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::AskCustomTime);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "30 minutos".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::StartMinutes(30));
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "1 hora".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayCommand::StartMinutes(60));
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "2 horas".into(),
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
            MenuItem::Separator,
            ksni::menu::CheckmarkItem {
                label: "Iniciar con sistema".into(),
                checked: is_autostart_enabled(),
                activate: Box::new(|_| {
                    let _ = toggle_autostart();
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

fn render_smooth_cup_icon(active: bool) -> ksni::Icon {
    let size = 24usize;
    let mut data = vec![0u8; size * size * 4];

    let (r, g, b, base_alpha) = if !active {
        (0x88u8, 0x88u8, 0x88u8, 0.55f32)
    } else if is_kde_dark_theme() {
        (0xFFu8, 0xFFu8, 0xFFu8, 1.0f32)
    } else {
        (0x18u8, 0x18u8, 0x1Bu8, 1.0f32)
    };

    let inside_shape = |x: f32, y: f32| -> bool {
        let in_cup = if (4.0..=16.0).contains(&x) && (8.0..=18.0).contains(&y) {
            if y > 14.0 {
                let cx = x.clamp(8.0, 12.0);
                let cy = 14.0;
                ((x - cx).powi(2) + (y - cy).powi(2)) <= 16.0
            } else {
                true
            }
        } else {
            false
        };

        let dx_h = x - 16.0;
        let dy_h = y - 12.5;
        let dist_h = (dx_h * dx_h + dy_h * dy_h).sqrt();
        let in_handle = x >= 16.0 && (1.8..=3.5).contains(&dist_h);

        let in_saucer = (3.0..=17.0).contains(&x) && (19.3..=20.8).contains(&y);

        let steam1 = (3.0..=6.5).contains(&y) && (x - (7.0 + (y * 0.9).sin() * 0.6)).abs() <= 0.65;
        let steam2 = (2.5..=6.5).contains(&y) && (x - (10.0 + (y * 0.9).sin() * 0.6)).abs() <= 0.65;
        let steam3 = (3.0..=6.5).contains(&y) && (x - (13.0 + (y * 0.9).sin() * 0.6)).abs() <= 0.65;

        in_cup || in_handle || in_saucer || steam1 || steam2 || steam3
    };

    for py in 0..size {
        for px in 0..size {
            let mut hits = 0u32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let fx = px as f32 + (sx as f32 + 0.5) / 4.0;
                    let fy = py as f32 + (sy as f32 + 0.5) / 4.0;
                    if inside_shape(fx, fy) {
                        hits += 1;
                    }
                }
            }

            if hits > 0 {
                let coverage = (hits as f32 / 16.0) * base_alpha;
                let a = (coverage * 255.0).round() as u8;
                let idx = (py * size + px) * 4;
                data[idx] = a;
                data[idx + 1] = r;
                data[idx + 2] = g;
                data[idx + 3] = b;
            }
        }
    }

    ksni::Icon {
        width: size as i32,
        height: size as i32,
        data,
    }
}

fn is_kde_dark_theme() -> bool {
    if let Ok(home) = std::env::var("HOME") {
        let path = format!("{home}/.config/kdeglobals");
        if let Ok(content) = std::fs::read_to_string(path) {
            return content.to_lowercase().contains("dark");
        }
    }
    true
}

fn autostart_path() -> Option<PathBuf> {
    let config_dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(config_dir.join("autostart").join("kafhe.desktop"))
}

fn is_autostart_enabled() -> bool {
    autostart_path().map(|p| p.exists()).unwrap_or(false)
}

fn toggle_autostart() -> Result<bool, std::io::Error> {
    let path = autostart_path().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "HOME / XDG_CONFIG_HOME not set",
        )
    })?;

    if path.exists() {
        fs::remove_file(path)?;
        return Ok(false);
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    // Usa APPIMAGE si se ejecuta desde un AppImage; si no, la ruta del binario actual
    let exec_path = std::env::var("APPIMAGE")
        .or_else(|_| std::env::current_exe().map(|p| p.to_string_lossy().into_owned()))
        .map_err(std::io::Error::other)?;

    let desktop_entry = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Kafhe\n\
         Comment=Inhibit system sleep and idle states via systemd-logind D-Bus\n\
         Exec={}\n\
         Terminal=false\n\
         StartupNotify=false\n",
        exec_path
    );

    fs::write(path, desktop_entry)?;
    Ok(true)
}
