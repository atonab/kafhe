/// Máquina de estados de cuenta regresiva, límites y formateo.
/// 100% agnóstico al SO.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerMode {
    Inactive,
    Indefinite,
    Countdown,
}

#[derive(Debug, Clone)]
pub struct Timer {
    pub mode: TimerMode,
    pub weeks: u8,
    pub days: u8,
    pub hours: u8,
    pub minutes: u8,
    pub seconds: u8,
}

const MAX_MINUTES: u32 = 7 * 24 * 60; // Límite máximo: 1 semana (10,080 min)

impl Timer {
    pub fn new() -> Self {
        Self {
            mode: TimerMode::Inactive,
            weeks: 0,
            days: 0,
            hours: 0,
            minutes: 0,
            seconds: 0,
        }
    }

    pub fn start_minutes(&mut self, requested_minutes: u32) {
        let clamped = requested_minutes.clamp(1, MAX_MINUTES);
        self.mode = TimerMode::Countdown;

        let total_days = clamped / (60 * 24);
        self.weeks = (total_days / 7) as u8;
        self.days = (total_days % 7) as u8;
        self.hours = ((clamped / 60) % 24) as u8;
        self.minutes = (clamped % 60) as u8;
        self.seconds = 0;
    }

    pub fn start_indefinite(&mut self) {
        self.stop();
        self.mode = TimerMode::Indefinite;
    }

    pub fn stop(&mut self) {
        self.mode = TimerMode::Inactive;
        self.weeks = 0;
        self.days = 0;
        self.hours = 0;
        self.minutes = 0;
        self.seconds = 0;
    }

    /// Avanza 1 segundo. Devuelve `true` si llegó a cero.
    pub fn tick(&mut self) -> bool {
        if self.mode != TimerMode::Countdown {
            return false;
        }

        if self.seconds > 0 {
            self.seconds -= 1;
            return false;
        }

        if self.minutes > 0 {
            self.minutes -= 1;
            self.seconds = 59;
            return false;
        }

        if self.hours > 0 {
            self.hours -= 1;
            self.minutes = 59;
            self.seconds = 59;
            return false;
        }

        if self.days > 0 {
            self.days -= 1;
            self.hours = 23;
            self.minutes = 59;
            self.seconds = 59;
            return false;
        }

        if self.weeks > 0 {
            self.weeks -= 1;
            self.days = 6;
            self.hours = 23;
            self.minutes = 59;
            self.seconds = 59;
            return false;
        }

        self.stop();
        true
    }

    #[cfg_attr(target_os = "windows", allow(dead_code))]
    pub fn is_active(&self) -> bool {
        self.mode != TimerMode::Inactive
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_to_max_minutes() {
        let mut t = Timer::new();
        t.start_minutes(u32::MAX);
        assert_eq!(t.mode, TimerMode::Countdown);
        assert_eq!(t.weeks, 1);
        assert_eq!(t.days, 0);
        assert_eq!(t.hours, 0);
        assert_eq!(t.minutes, 0);
    }

    #[test]
    fn clamps_to_min_minute() {
        let mut t = Timer::new();
        t.start_minutes(0);
        assert_eq!(t.minutes, 1);
    }

    #[test]
    fn tick_reaches_zero() {
        let mut t = Timer::new();
        t.start_minutes(1);
        assert!(!t.tick());
        assert_eq!(t.seconds, 59);
        assert!(!t.tick());
        assert_eq!(t.seconds, 58);
        // Advance to zero
        for _ in 0..58 {
            t.tick();
        }
        assert!(t.tick());
        assert_eq!(t.mode, TimerMode::Inactive);
    }

    #[test]
    fn indefinite_is_active() {
        let mut t = Timer::new();
        t.start_indefinite();
        assert!(t.is_active());
        t.stop();
        assert!(!t.is_active());
    }
}
