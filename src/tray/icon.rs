/// Renderizado ARGB32 del icono de taza y detección de tema claro/oscuro.
pub fn render_icon(active: bool) -> ksni::Icon {
    let size = 24usize;
    let mut data = vec![0u8; size * size * 4];

    let (r, g, b, base_alpha) = if !active {
        (0x88u8, 0x88u8, 0x88u8, 0.55f32)
    } else if is_dark_theme() {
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

fn is_dark_theme() -> bool {
    if let Ok(home) = std::env::var("HOME") {
        let path = format!("{home}/.config/kdeglobals");
        if let Ok(content) = std::fs::read_to_string(path) {
            return content.to_lowercase().contains("dark");
        }
    }
    true
}
