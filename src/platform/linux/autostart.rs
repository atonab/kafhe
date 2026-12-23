use std::fs;
use std::path::PathBuf;

use crate::core::error::KafheResult;
use crate::core::ports::Autostart;
use crate::i18n;

/// Inicio automático mediante entrada `.desktop` en `~/.config/autostart/`.
pub struct DesktopAutostart {
    exec_path: String,
}

impl DesktopAutostart {
    pub fn new(exec_path: String) -> Self {
        Self { exec_path }
    }

    fn path() -> Option<PathBuf> {
        let config_dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(config_dir.join("autostart").join("kafhe.desktop"))
    }
}

impl Autostart for DesktopAutostart {
    fn is_enabled(&self) -> bool {
        Self::path().map(|p| p.exists()).unwrap_or(false)
    }

    fn toggle(&mut self) -> KafheResult<bool> {
        let path = Self::path().ok_or(crate::core::error::KafheError::AutostartPath)?;

        if path.exists() {
            fs::remove_file(path)?;
            return Ok(false);
        }

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let m = i18n::messages();
        let entry = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name={}\n\
             Comment={}\n\
             Exec={}\n\
             Terminal=false\n\
             StartupNotify=false\n",
            m.desktop_name, m.desktop_comment, self.exec_path
        );
        fs::write(path, entry)?;
        Ok(true)
    }
}
