//! Shared application core: settings, runtime state, hydration log, dialogue
//! and voice. One instance lives in Tauri's managed state for the whole
//! process lifetime; windows come and go, the core stays.

use crate::dialogue::Dialogue;
use crate::hydration::{HydrationLog, Stats, Today};
use crate::settings::Settings;
use crate::storage::Store;
use crate::tts::Tts;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tokio::sync::Notify;

pub const SETTINGS_FILE: &str = "settings.json";
pub const STATE_FILE: &str = "state.json";
pub const HYDRATION_FILE: &str = "hydration.json";

/// Scheduler state that must survive restarts.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Runtime {
    pub paused: bool,
    /// Unix ms. Set while a snooze is pending.
    pub snooze_until: Option<i64>,
    /// Unix ms of the next planned reminder.
    pub next_due: Option<i64>,
    pub last_fired: Option<i64>,
    pub recent_messages: Vec<String>,
    pub last_notify_date: Option<String>,
    pub celebrated_date: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SchedStatus {
    Starting,
    Scheduled,
    Snoozed,
    Paused,
    WaitingForUser,
    Busy,
    OutsideHours,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationPayload {
    pub id: u64,
    /// "reminder", "preview" or "celebration"
    pub kind: String,
    pub greeting: String,
    pub text: String,
    pub category: String,
    pub today_ml: u32,
    pub goal_ml: u32,
    pub duration_s: u32,
    pub minimal: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub settings: Settings,
    pub paused: bool,
    pub snooze_until: Option<i64>,
    pub next_due: Option<i64>,
    pub status: SchedStatus,
    pub today: Today,
    pub stats: Stats,
    pub celebrated_today: bool,
    pub voice_error: Option<String>,
    pub neural_voice: bool,
    pub message_count: usize,
    pub version: String,
    pub data_dir: String,
    pub first_run: bool,
}

pub struct Core {
    pub store: Store,
    pub log_dir: PathBuf,
    pub settings: Mutex<Settings>,
    pub runtime: Mutex<Runtime>,
    pub hydration: Mutex<HydrationLog>,
    pub status: Mutex<SchedStatus>,
    pub notification: Mutex<Option<NotificationPayload>>,
    pub notification_seq: Mutex<u64>,
    pub dialogue: Dialogue,
    pub tts: Tts,
    pub wake: Notify,
    pub first_run: bool,
}

impl Core {
    pub fn load(data_dir: PathBuf, log_dir: PathBuf, resource_dir: Option<&Path>) -> Self {
        let store = Store::new(data_dir.clone());
        let first_run = !data_dir.join(SETTINGS_FILE).exists() && !data_dir.join(format!("{SETTINGS_FILE}.bak")).exists();
        let settings = Settings::from_value_lenient(store.load_value(SETTINGS_FILE));
        let mut runtime: Runtime = store.load(STATE_FILE);
        let mut hydration: HydrationLog = store.load(HYDRATION_FILE);
        hydration.repair();
        // A snooze that ended while AQUA was not running is simply over.
        if runtime.snooze_until.is_some_and(|t| t < Local::now().timestamp_millis()) {
            runtime.snooze_until = None;
        }
        store.save(SETTINGS_FILE, &settings);
        log::info!(
            "core loaded: {} drink entries, paused={}, first_run={first_run}",
            hydration.entries.len(),
            runtime.paused
        );
        Self {
            dialogue: Dialogue::load(&data_dir),
            tts: Tts::new(resource_dir, &data_dir),
            store,
            log_dir,
            settings: Mutex::new(settings),
            runtime: Mutex::new(runtime),
            hydration: Mutex::new(hydration),
            status: Mutex::new(SchedStatus::Starting),
            notification: Mutex::new(None),
            notification_seq: Mutex::new(0),
            wake: Notify::new(),
            first_run,
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn save_runtime(&self) {
        let rt = self.runtime.lock().unwrap().clone();
        self.store.save(STATE_FILE, &rt);
    }

    pub fn save_hydration(&self) {
        let h = self.hydration.lock().unwrap().clone();
        self.store.save(HYDRATION_FILE, &h);
    }

    pub fn set_status(&self, s: SchedStatus) -> bool {
        let mut cur = self.status.lock().unwrap();
        let changed = *cur != s;
        *cur = s;
        changed
    }

    pub fn snapshot(&self) -> Snapshot {
        let settings = self.settings();
        let rt = self.runtime.lock().unwrap().clone();
        let (today, stats) = {
            let h = self.hydration.lock().unwrap();
            (h.today(settings.daily_goal_ml), h.stats(settings.daily_goal_ml))
        };
        let today_str = Local::now().date_naive().to_string();
        Snapshot {
            paused: rt.paused,
            snooze_until: rt.snooze_until,
            next_due: if rt.paused { None } else { rt.next_due },
            status: *self.status.lock().unwrap(),
            celebrated_today: rt.celebrated_date.as_deref() == Some(today_str.as_str()),
            today,
            stats,
            voice_error: self.tts.last_error(),
            neural_voice: self.tts.has_piper(),
            message_count: self.dialogue.count(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            data_dir: self.store.dir().display().to_string(),
            first_run: self.first_run,
            settings,
        }
    }
}
