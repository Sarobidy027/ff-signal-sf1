// ============================================================
// ff-signal-sf1 — Killzone Manager (London, NY, Asian)
// ============================================================

use chrono::{DateTime, Datelike, NaiveTime, Timelike, Utc, Weekday};

pub struct KillzoneManager {
    timezone_offset: i32,
}

impl KillzoneManager {
    pub fn new() -> Self {
        Self { timezone_offset: 0 }
    }

    pub fn with_timezone(mut self, offset_hours: i32) -> Self {
        self.timezone_offset = offset_hours;
        self
    }

    pub fn is_active(&self) -> bool {
        let now = Utc::now();
        let weekday = now.weekday();

        if weekday == Weekday::Sat || weekday == Weekday::Sun {
            return false;
        }

        let hour = now.hour();
        let minute = now.minute();
        let time_minutes = hour as i32 * 60 + minute as i32;

        self.is_london_open(time_minutes)
            || self.is_new_york_am(time_minutes)
            || self.is_asian_session(time_minutes)
    }

    fn is_london_open(&self, time_minutes: i32) -> bool {
        let london_open = 7 * 60;
        let london_close = 9 * 60;
        time_minutes >= london_open && time_minutes <= london_close
    }

    fn is_new_york_am(&self, time_minutes: i32) -> bool {
        let ny_open = 12 * 60;
        let ny_close = 14 * 60;
        time_minutes >= ny_open && time_minutes <= ny_close
    }

    fn is_asian_session(&self, time_minutes: i32) -> bool {
        let asian_open = 0 * 60;
        let asian_close = 3 * 60;
        time_minutes >= asian_open && time_minutes <= asian_close
    }

    pub fn current_killzone(&self) -> Option<&str> {
        let now = Utc::now();
        let time_minutes = now.hour() as i32 * 60 + now.minute() as i32;

        if self.is_london_open(time_minutes) {
            Some("London_Open")
        } else if self.is_new_york_am(time_minutes) {
            Some("New_York_AM")
        } else if self.is_asian_session(time_minutes) {
            Some("Asian")
        } else {
            None
        }
    }

    pub fn is_weekend(&self) -> bool {
        let now = Utc::now();
        now.weekday() == Weekday::Sat || now.weekday() == Weekday::Sun
    }
}

impl Default for KillzoneManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_active_during_london() {
        let manager = KillzoneManager::new();
        let now = Utc::now();
        let london_hour = 8;
        let is_london = now.hour() == london_hour;
        if is_london && !manager.is_weekend() {
            assert!(manager.is_active());
        }
    }
}