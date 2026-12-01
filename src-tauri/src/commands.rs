//! IPC commands used by the dashboard and the notification.

use crate::core::{Core, NotificationPayload, Snapshot, SETTINGS_FILE};
use crate::hydration::{HydrationLog, MAX_SINGLE_ML};
use crate::settings::Settings;
use crate::tts::{SpeakRequest, VoiceInfo};
use crate::{dashboard, notifier, scheduler, startup};
use chrono::Local;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

type CoreState<'a> = State<'a, Arc<Core>>;

#[tauri::command]
pub fn get_snapshot(core: CoreState) -> Snapshot {
    core.snapshot()
}

#[tauri::command]
pub fn add_water(app: AppHandle, core: CoreState, ml: u32, source: Option<String>) -> Result<Snapshot, String> {
    if ml == 0 || ml > MAX_SINGLE_ML {
        return Err(format!("Please enter an amount between 1 and {MAX_SINGLE_ML} ml."));
    }
    let goal = core.settings().daily_goal_ml;
    let (before, after) = {
        let mut h = core.hydration.lock().unwrap();
        let before = h.today(goal).total_ml;
        h.add(ml, source.as_deref().unwrap_or("dashboard"));
        (before, h.today(goal).total_ml)
    };
    core.save_hydration();
    log::info!("water recorded");

    let today = Local::now().date_naive().to_string();
    let reached = before < goal && after >= goal && {
        let mut rt = core.runtime.lock().unwrap();
        let first = rt.celebrated_date.as_deref() != Some(today.as_str());
        rt.celebrated_date = Some(today);
        first
    };
    if reached {
        core.save_runtime();
        let _ = app.emit("aqua://celebrate", after);
        celebrate_aloud(&core);
    }
    crate::refresh(&app);
    Ok(core.snapshot())
}

/// Say a short celebration line when the daily goal is reached (respecting
/// audio settings and quiet hours).
fn celebrate_aloud(core: &Core) {
    let s = core.settings();
    if !s.audio_enabled || !s.voice_enabled || scheduler::quiet_now(&s, Local::now().time()) {
        return;
    }
    core.tts.say(SpeakRequest {
        text: core.dialogue.celebration(),
        voice_id: s.voice_id.clone(),
        rate: s.speech_rate,
        gain: s.voice_gain_linear(),
        chime: s.chime_enabled,
        speak: true,
    });
}

#[tauri::command]
pub fn undo_last(app: AppHandle, core: CoreState) -> Snapshot {
    if core.hydration.lock().unwrap().undo_today() {
        core.save_hydration();
    }
    crate::refresh(&app);
    core.snapshot()
}

#[tauri::command]
pub fn delete_entry(app: AppHandle, core: CoreState, id: u64) -> Snapshot {
    if core.hydration.lock().unwrap().remove(id) {
        core.save_hydration();
    }
    crate::refresh(&app);
    core.snapshot()
}

#[tauri::command]
pub fn reset_statistics(app: AppHandle, core: CoreState) -> Snapshot {
    *core.hydration.lock().unwrap() = HydrationLog::default();
    core.save_hydration();
    core.runtime.lock().unwrap().celebrated_date = None;
    core.save_runtime();
    log::info!("statistics reset by user");
    crate::refresh(&app);
    core.snapshot()
}

#[tauri::command]
pub fn update_settings(app: AppHandle, core: CoreState, settings: Settings) -> Result<Snapshot, String> {
    let new = settings.validated();
    let old = core.settings();
    if new == old {
        return Ok(core.snapshot());
    }
    *core.settings.lock().unwrap() = new.clone();
    core.store.save(SETTINGS_FILE, &new);

    let mut warning = None;
    if new.autostart != old.autostart {
        if let Err(e) = startup::apply(new.autostart) {
            log::error!("startup registration failed: {e}");
            warning = Some(e);
        }
    }
    let schedule_changed = new.start_time != old.start_time
        || new.end_time != old.end_time
        || new.interval_min != old.interval_min
        || new.jitter_min != old.jitter_min
        || new.quiet_enabled != old.quiet_enabled
        || new.quiet_start != old.quiet_start
        || new.quiet_end != old.quiet_end
        || new.quiet_mode != old.quiet_mode;
    if schedule_changed {
        scheduler::replan(&core);
        core.save_runtime();
    }
    if !new.audio_enabled || !new.voice_enabled {
        core.tts.stop();
    }
    core.wake.notify_one();
    crate::refresh(&app);
    match warning {
        Some(w) => Err(format!("Settings saved, but Windows startup could not be updated: {w}")),
        None => Ok(core.snapshot()),
    }
}

#[tauri::command]
pub fn set_paused(app: AppHandle, core: CoreState, paused: bool) -> Snapshot {
    scheduler::set_paused(&core, paused);
    crate::refresh(&app);
    core.snapshot()
}

#[tauri::command]
pub fn snooze(app: AppHandle, core: CoreState, minutes: u32) -> Snapshot {
    scheduler::snooze(&core, minutes as i64);
    crate::refresh(&app);
    core.snapshot()
}

#[tauri::command]
pub fn preview_notification(app: AppHandle) {
    notifier::fire(&app, "preview");
}

#[tauri::command]
pub fn test_voice(core: CoreState, voice_id: Option<String>, gain_db: Option<f32>, rate: Option<f32>) {
    let s = core.settings();
    let gain_db = gain_db.unwrap_or(s.voice_gain_db).clamp(-30.0, 0.0);
    core.tts.say(SpeakRequest {
        text: "Hi, I'm Aqua. This is how I'll sound when it's time for a sip.".into(),
        voice_id: voice_id.unwrap_or(s.voice_id),
        rate: rate.unwrap_or(s.speech_rate),
        gain: 10f32.powf(gain_db / 20.0),
        chime: false,
        speak: true,
    });
}

#[tauri::command]
pub fn stop_voice(core: CoreState) {
    core.tts.stop();
}

#[tauri::command]
pub async fn list_voices(core: CoreState<'_>) -> Result<Vec<VoiceInfo>, String> {
    Ok(core.tts.voices())
}

#[tauri::command]
pub fn get_notification(core: CoreState) -> Option<NotificationPayload> {
    core.notification.lock().unwrap().clone()
}

#[tauri::command]
pub fn notification_closed(app: AppHandle, core: CoreState, id: u64) {
    let current = core.notification.lock().unwrap().as_ref().map(|p| p.id);
    // Ignore a late close from a popup whose content was already replaced.
    if current.is_none() || current == Some(id) {
        notifier::close(&app);
    }
}

#[tauri::command]
pub fn notification_snooze(app: AppHandle, core: CoreState, minutes: u32) {
    scheduler::snooze(&core, minutes as i64);
    crate::refresh(&app);
}

#[tauri::command]
pub fn open_dashboard(app: AppHandle, tab: Option<String>) {
    dashboard::open(&app, tab.as_deref());
}

#[tauri::command]
pub fn open_data_folder(core: CoreState) {
    open_in_explorer(core.store.dir());
}

#[tauri::command]
pub fn open_log_folder(core: CoreState) {
    open_in_explorer(&core.log_dir);
}

#[tauri::command]
pub fn export_history(core: CoreState) -> Result<String, String> {
    let path = core.store.dir().join(format!("aqua-history-{}.csv", Local::now().format("%Y%m%d")));
    let h = core.hydration.lock().unwrap().clone();
    let mut csv = String::from("date,time,ml,source\n");
    for e in &h.entries {
        if let chrono::LocalResult::Single(t) = chrono::TimeZone::timestamp_millis_opt(&Local, e.ts) {
            csv.push_str(&format!("{},{},{},{}\n", t.format("%Y-%m-%d"), t.format("%H:%M"), e.ml, e.source));
        }
    }
    std::fs::write(&path, csv).map_err(|e| e.to_string())?;
    open_in_explorer(core.store.dir());
    Ok(path.display().to_string())
}

fn open_in_explorer(path: &std::path::Path) {
    let _ = std::fs::create_dir_all(path);
    let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
}
