use ksni::menu::{MenuItem, StandardItem};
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

    // Siempre Active + title fijo = KDE Plasma nunca lo mueve de posición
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
        ]
    }
}

/// Renderiza una taza minimalista de 24x24 con anti-aliasing (supersampling 4x4)
fn render_smooth_cup_icon(active: bool) -> ksni::Icon {
    let size = 24usize;
    let mut data = vec![0u8; size * size * 4];

    let (r, g, b, base_alpha) = if !active {
        (0x88u8, 0x88u8, 0x88u8, 0.55f32) // Gris suave cuando está inactivo
    } else if is_kde_dark_theme() {
        (0xFFu8, 0xFFu8, 0xFFu8, 1.0f32) // Blanco puro en tema oscuro
    } else {
        (0x18u8, 0x18u8, 0x1Bu8, 1.0f32) // Negro en tema claro
    };

    // Evaluador geométrico (SDF) en coordenadas normalizadas [0.0, 24.0]
    let inside_shape = |x: f32, y: f32| -> bool {
        // 1. Cuerpo de la taza: rectángulo redondeado en la base (x: 4..16, y: 8..18)
        let in_cup = if x >= 4.0 && x <= 16.0 && y >= 8.0 && y <= 18.0 {
            if y > 14.0 {
                // Esquinas inferiores redondeadas (radio 4)
                let cx = if x < 8.0 {
                    8.0
                } else if x > 12.0 {
                    12.0
                } else {
                    x
                };
                let cy = 14.0;
                ((x - cx).powi(2) + (y - cy).powi(2)) <= 16.0
            } else {
                true
            }
        } else {
            false
        };

        // 2. Asa derecha en forma de anillo (centro: 16.0, 12.5, radio ext 3.5, int 1.8)
        let dx_h = x - 16.0;
        let dy_h = y - 12.5;
        let dist_h = (dx_h * dx_h + dy_h * dy_h).sqrt();
        let in_handle = x >= 16.0 && dist_h <= 3.5 && dist_h >= 1.8;

        // 3. Platillo inferior (x: 3..17, y: 19.3..20.8)
        let in_saucer = x >= 3.0 && x <= 17.0 && y >= 19.3 && y <= 20.8;

        // 4. Líneas de vapor curvas (solo visibles o más marcadas)
        let steam1 = (y >= 3.0 && y <= 6.5) && (x - (7.0 + (y * 0.9).sin() * 0.6)).abs() <= 0.65;
        let steam2 = (y >= 2.5 && y <= 6.5) && (x - (10.0 + (y * 0.9).sin() * 0.6)).abs() <= 0.65;
        let steam3 = (y >= 3.0 && y <= 6.5) && (x - (13.0 + (y * 0.9).sin() * 0.6)).abs() <= 0.65;

        in_cup || in_handle || in_saucer || steam1 || steam2 || steam3
    };

    // Supersampling 4x4 por píxel para bordes completamente lisos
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
