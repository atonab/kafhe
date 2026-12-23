use crate::core::error::KafheResult;
use crate::i18n;

const ES_CONTINUOUS: u32 = 0x80000000;
const ES_SYSTEM_REQUIRED: u32 = 0x00000001;
const ES_DISPLAY_REQUIRED: u32 = 0x00000002;

#[link(name = "kernel32", kind = "dylib")]
unsafe extern "system" {
    fn SetThreadExecutionState(es_flags: u32) -> u32;
}

/// Inhibición del sueño y la pantalla del sistema vía Win32 (`SetThreadExecutionState`).
///
/// RAII: al soltar el inhibidor (o al hacer `Drop`), se restaura `ES_CONTINUOUS`
/// y el sistema vuelve a su comportamiento normal de suspensión.
pub struct SleepInhibitor {
    active: bool,
}

impl SleepInhibitor {
    pub async fn new() -> KafheResult<Self> {
        Ok(Self { active: false })
    }

    pub async fn lock(&mut self) -> KafheResult<()> {
        if self.active {
            return Ok(());
        }

        unsafe {
            SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED);
        }
        self.active = true;
        Ok(())
    }

    pub fn unlock(&mut self) {
        if self.active {
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
            self.active = false;
        }
    }
}

impl Drop for SleepInhibitor {
    fn drop(&mut self) {
        self.unlock();
    }
}

#[allow(dead_code)]
fn _ensure_i18n_used() {
    let _ = i18n::messages().err_win32_inhibit;
}
