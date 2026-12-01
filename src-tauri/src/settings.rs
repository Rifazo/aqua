//! User settings: schema, defaults, tolerant loading and validation.

use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    // Startup
    pub autostart: bool,

    // Schedule
    pub start_time: String,
    pub end_time: String,
    pub interval_min: u32,
    pub jitter_min: u32,
    pub notification_duration_s: u32,

    // Smart scheduling
    pub smart_idle: bool,
    pub idle_threshold_min: u32,
    pub respect_fullscreen: bool,

    // Quiet hours
    pub quiet_enabled: bool,
    pub quiet_start: String,
    pub quiet_end: String,
    /// "silent" = show reminders without sound, "skip" = no reminders at all.
    pub quiet_mode: String,

    // Audio
    pub audio_enabled: bool,
    pub voice_enabled: bool,
    pub chime_enabled: bool,
    pub voice_id: String,
    pub voice_gain_db: f32,
    pub speech_rate: f32,

    // Look and feel
    pub personality: String,
    pub minimal_mode: bool,
    /// "primary" or "cursor": which monitor reminders appear on.
    pub monitor: String,

    // Tracking
    pub daily_goal_ml: u32,
}

pub const DEFAULT_VOICE: &str = "piper:en_US-joe-medium";

impl Default for Settings {
    fn default() -> Self {
        Self {
            autostart: true,
            start_time: "08:30".into(),
            end_time: "22:00".into(),
            interval_min: 60,
            jitter_min: 6,
            notification_duration_s: 20,
            smart_idle: true,
            idle_threshold_min: 5,
            respect_fullscreen: true,
            quiet_enabled: false,
            quiet_start: "12:30".into(),
            quiet_end: "13:30".into(),
            quiet_mode: "silent".into(),
            audio_enabled: true,
            voice_enabled: true,
            chime_enabled: true,
            voice_id: DEFAULT_VOICE.into(),
            voice_gain_db: -6.0,
            speech_rate: 1.0,
            personality: "balanced".into(),
            minimal_mode: false,
            monitor: "primary".into(),
            daily_goal_ml: 2000,
        }
    }
}

pub const PERSONALITIES: [&str; 4] = ["balanced", "playful", "gentle", "focused"];

pub fn parse_time(s: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(s.trim(), "%H:%M").ok()
}

impl Settings {
    /// Build settings from whatever JSON was on disk. Fields that are missing
    /// or have the wrong type fall back to their defaults one by one, so a
    /// single bad value never wipes the rest of the user's configuration.
    pub fn from_value_lenient(raw: Option<Value>) -> Self {
        let Some(Value::Object(file)) = raw else {
            return Self::default().validated();
        };
        if let Ok(s) = serde_json::from_value::<Settings>(Value::Object(file.clone())) {
            return s.validated();
        }
        let mut base = serde_json::to_value(Self::default()).expect("defaults serialize");
        for (k, v) in file {
            let mut trial = base.clone();
            if let Value::Object(map) = &mut trial {
                if !map.contains_key(&k) {
                    continue;
                }
                map.insert(k.clone(), v);
            }
            if serde_json::from_value::<Settings>(trial.clone()).is_ok() {
                base = trial;
            } else {
                log::warn!("settings: ignoring invalid value for '{k}'");
            }
        }
        serde_json::from_value::<Settings>(base).unwrap_or_default().validated()
    }

    /// Clamp numbers into sane ranges and repair malformed strings.
    pub fn validated(mut self) -> Self {
        let d = Self::default();
        let fix_time = |s: &mut String, def: &str| {
            match parse_time(s) {
                Some(t) => *s = t.format("%H:%M").to_string(),
                None => *s = def.to_string(),
            }
        };
        fix_time(&mut self.start_time, &d.start_time);
        fix_time(&mut self.end_time, &d.end_time);
        fix_time(&mut self.quiet_start, &d.quiet_start);
        fix_time(&mut self.quiet_end, &d.quiet_end);
        if self.start_time == self.end_time {
            self.start_time = d.start_time.clone();
            self.end_time = d.end_time.clone();
        }
        self.interval_min = self.interval_min.clamp(10, 240);
        self.jitter_min = self.jitter_min.min(self.interval_min / 3).min(20);
        self.notification_duration_s = self.notification_duration_s.clamp(5, 120);
        self.idle_threshold_min = self.idle_threshold_min.clamp(1, 60);
        if !["silent", "skip"].contains(&self.quiet_mode.as_str()) {
            self.quiet_mode = d.quiet_mode.clone();
        }
        if !self.voice_gain_db.is_finite() {
            self.voice_gain_db = d.voice_gain_db;
        }
        self.voice_gain_db = self.voice_gain_db.clamp(-30.0, 0.0);
        if !self.speech_rate.is_finite() {
            self.speech_rate = 1.0;
        }
        self.speech_rate = self.speech_rate.clamp(0.7, 1.4);
        if !PERSONALITIES.contains(&self.personality.as_str()) {
            self.personality = d.personality.clone();
        }
        if !["primary", "cursor"].contains(&self.monitor.as_str()) {
            self.monitor = d.monitor.clone();
        }
        if self.voice_id.trim().is_empty() {
            self.voice_id = d.voice_id.clone();
        }
        self.daily_goal_ml = self.daily_goal_ml.clamp(250, 10_000);
        self
    }

    pub fn start(&self) -> NaiveTime {
        parse_time(&self.start_time).unwrap_or(NaiveTime::from_hms_opt(8, 30, 0).unwrap())
    }

    pub fn end(&self) -> NaiveTime {
        parse_time(&self.end_time).unwrap_or(NaiveTime::from_hms_opt(22, 0, 0).unwrap())
    }

    /// Linear playback gain from the dB setting (-6 dB is about half amplitude).
    pub fn voice_gain_linear(&self) -> f32 {
        10f32.powf(self.voice_gain_db / 20.0)
    }
}

/// True when `t` lies in [start, end), handling ranges that wrap past midnight.
pub fn in_window(t: NaiveTime, start: NaiveTime, end: NaiveTime) -> bool {
    if start <= end {
        t >= start && t < end
    } else {
        t >= start || t < end
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn bad_fields_fall_back_individually() {
        let s = Settings::from_value_lenient(Some(json!({
            "intervalMin": "abc",
            "dailyGoalMl": 2500,
            "startTime": "25:99"
        })));
        assert_eq!(s.interval_min, 60);
        assert_eq!(s.daily_goal_ml, 2500);
        assert_eq!(s.start_time, "08:30");
    }

    #[test]
    fn ranges_are_clamped() {
        let s = Settings { interval_min: 1, voice_gain_db: 12.0, ..Default::default() }.validated();
        assert_eq!(s.interval_min, 10);
        assert_eq!(s.voice_gain_db, 0.0);
    }

    #[test]
    fn minus_six_db_is_about_half() {
        let s = Settings::default();
        assert!((s.voice_gain_linear() - 0.501).abs() < 0.01);
    }

    #[test]
    fn overnight_window() {
        let t = |h, m| NaiveTime::from_hms_opt(h, m, 0).unwrap();
        assert!(in_window(t(23, 0), t(22, 0), t(6, 0)));
        assert!(in_window(t(5, 59), t(22, 0), t(6, 0)));
        assert!(!in_window(t(12, 0), t(22, 0), t(6, 0)));
    }
}
