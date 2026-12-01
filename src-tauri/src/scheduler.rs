//! Hydration scheduler.
//!
//! The plan is a single wall-clock timestamp (`next_due`), persisted to disk.
//! The loop sleeps until that moment, but never longer than 60 s at a time, so
//! it notices wall-clock jumps (sleep, hibernate, clock changes) and the local
//! midnight rollover. Settings changes, snooze and pause wake it immediately.
//!
//! Rules:
//! * Reminders only happen inside the active window (default 08:30-22:00),
//!   with a small random variation so they never feel mechanical.
//! * A reminder that is badly overdue (PC was asleep or off) is never replayed.
//!   Only the next appropriate reminder is planned, a few minutes out.
//! * If the user is away, the reminder waits and appears shortly after they return.
//! * Full-screen apps and presentations postpone the reminder by a few minutes.
//! * Quiet hours either silence reminders or skip them, per the user's choice.

use crate::activity;
use crate::core::{Core, SchedStatus};
use crate::settings::{in_window, parse_time, Settings};
use chrono::{DateTime, Duration, Local, NaiveTime, TimeZone};
use rand::Rng;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

/// A reminder more than this late is treated as missed, not replayed.
const MISSED_AFTER_MIN: i64 = 20;
/// Longest a reminder waits for a full-screen app to finish.
const MAX_BUSY_HOLD_MIN: i64 = 30;
const MAX_NAP: std::time::Duration = std::time::Duration::from_secs(60);

fn at_local(date: chrono::NaiveDate, t: NaiveTime) -> Option<DateTime<Local>> {
    Local.from_local_datetime(&date.and_time(t)).earliest()
}

/// The first moment at or after `from` whose local time is `t`.
fn next_occurrence(from: DateTime<Local>, t: NaiveTime) -> DateTime<Local> {
    let today = at_local(from.date_naive(), t);
    match today {
        Some(d) if d >= from => d,
        _ => at_local(from.date_naive() + Duration::days(1), t)
            .unwrap_or_else(|| from + Duration::days(1)),
    }
}

fn jitter(settings: &Settings) -> Duration {
    let j = settings.jitter_min as i64 * 60;
    if j == 0 {
        Duration::zero()
    } else {
        Duration::seconds(rand::thread_rng().gen_range(-j..=j))
    }
}

pub fn quiet_now(settings: &Settings, t: NaiveTime) -> bool {
    if !settings.quiet_enabled {
        return false;
    }
    match (parse_time(&settings.quiet_start), parse_time(&settings.quiet_end)) {
        (Some(s), Some(e)) if s != e => in_window(t, s, e),
        _ => false,
    }
}

pub fn active_now(settings: &Settings, t: NaiveTime) -> bool {
    in_window(t, settings.start(), settings.end())
}

/// Move `t` forward until it lands inside the active window and outside
/// skipped quiet hours.
pub fn normalize(settings: &Settings, mut t: DateTime<Local>) -> DateTime<Local> {
    let mut rng = rand::thread_rng();
    for _ in 0..4 {
        if !active_now(settings, t.time()) {
            // First reminder of the day: shortly after the start time.
            let spread = (settings.jitter_min.max(2) as i64) * 60;
            t = next_occurrence(t, settings.start()) + Duration::seconds(rng.gen_range(30..=spread.max(60)));
            continue;
        }
        if settings.quiet_mode == "skip" && quiet_now(settings, t.time()) {
            if let Some(end) = parse_time(&settings.quiet_end) {
                t = next_occurrence(t, end) + Duration::seconds(rng.gen_range(60..=240));
                continue;
            }
        }
        break;
    }
    t
}

/// Plan the reminder after one that happened (or would have happened) at `from`.
pub fn compute_next(settings: &Settings, from: DateTime<Local>) -> DateTime<Local> {
    let t = from + Duration::minutes(settings.interval_min as i64) + jitter(settings);
    normalize(settings, t)
}

/// Re-plan after a settings change, keeping the rhythm of the last reminder
/// where possible but never producing a reminder in the past.
pub fn replan(core: &Core) {
    let s = core.settings();
    let now = Local::now();
    let mut rt = core.runtime.lock().unwrap();
    if rt.paused {
        return;
    }
    if let Some(snooze) = rt.snooze_until.and_then(|ms| Local.timestamp_millis_opt(ms).single()) {
        if snooze > now {
            rt.next_due = Some(snooze.timestamp_millis());
            return;
        }
    }
    let base = rt.last_fired.and_then(|ms| Local.timestamp_millis_opt(ms).single()).unwrap_or(now);
    let mut next = compute_next(&s, base.min(now));
    if next < now + Duration::minutes(1) {
        next = normalize(&s, now + Duration::minutes(rand::thread_rng().gen_range(2..=5)));
    }
    rt.next_due = Some(next.timestamp_millis());
    log::info!("next reminder planned for {}", next.format("%a %H:%M"));
}

/// An explicit "remind me in N minutes" is honoured exactly, even if it lands
/// just after the end of active hours: the user asked for it.
pub fn snooze(core: &Core, minutes: i64) {
    let until = Local::now() + Duration::minutes(minutes.clamp(1, 24 * 60));
    {
        let mut rt = core.runtime.lock().unwrap();
        rt.paused = false;
        rt.snooze_until = Some(until.timestamp_millis());
        rt.next_due = Some(until.timestamp_millis());
    }
    log::info!("snoozed for {minutes} min");
    core.save_runtime();
    core.wake.notify_one();
}

pub fn set_paused(core: &Core, paused: bool) {
    {
        let mut rt = core.runtime.lock().unwrap();
        if rt.paused == paused {
            return;
        }
        rt.paused = paused;
        rt.snooze_until = None;
        if paused {
            rt.next_due = None;
        } else {
            // Resume the normal rhythm from now: no catch-up burst of missed reminders.
            let s = core.settings();
            rt.next_due = Some(compute_next(&s, Local::now()).timestamp_millis());
        }
    }
    log::info!("reminders {}", if paused { "paused" } else { "resumed" });
    core.save_runtime();
    core.wake.notify_one();
}

async fn nap(core: &Core, d: std::time::Duration) {
    tokio::select! {
        _ = tokio::time::sleep(d.min(MAX_NAP)) => {}
        _ = core.wake.notified() => {}
    }
}

pub async fn run(app: AppHandle) {
    let core: Arc<Core> = app.state::<Arc<Core>>().inner().clone();
    let mut last_date = Local::now().date_naive();
    let mut was_away = false;
    let mut busy_since: Option<DateTime<Local>> = None;

    // Startup: an old plan from before a shutdown is not replayed.
    {
        let s = core.settings();
        let now = Local::now();
        let mut rt = core.runtime.lock().unwrap();
        if !rt.paused {
            // A saved plan that no longer fits the current settings (e.g. the
            // active hours were edited while AQUA was closed) is re-fitted.
            if rt.snooze_until.is_none() {
                if let Some(d) = rt.next_due.and_then(|ms| Local.timestamp_millis_opt(ms).single()) {
                    if d > now && !active_now(&s, d.time()) {
                        rt.next_due = Some(normalize(&s, d).timestamp_millis());
                    }
                }
            }
            let stale = rt.next_due.map_or(true, |ms| ms < now.timestamp_millis());
            if stale {
                // A gentle first reminder a while after login, inside the active window.
                let first = normalize(&s, now + Duration::minutes(rand::thread_rng().gen_range(12..=25)));
                let regular = compute_next(&s, now);
                let pick = if rt.next_due.is_none() { regular.min(first) } else { first };
                rt.next_due = Some(pick.timestamp_millis());
            }
        }
    }
    core.save_runtime();
    crate::refresh(&app);

    loop {
        let now = Local::now();
        if now.date_naive() != last_date {
            last_date = now.date_naive();
            log::info!("new day");
            crate::refresh(&app);
        }

        let settings = core.settings();
        let (paused, due, snoozed) = {
            let rt = core.runtime.lock().unwrap();
            (rt.paused, rt.next_due, rt.snooze_until.is_some())
        };

        if paused {
            if core.set_status(SchedStatus::Paused) {
                crate::refresh(&app);
            }
            nap(&core, MAX_NAP).await;
            continue;
        }

        let due = match due.and_then(|ms| Local.timestamp_millis_opt(ms).single()) {
            Some(d) => d,
            None => {
                let next = compute_next(&settings, now);
                core.runtime.lock().unwrap().next_due = Some(next.timestamp_millis());
                core.save_runtime();
                crate::refresh(&app);
                continue;
            }
        };

        if now < due {
            let status = if snoozed {
                SchedStatus::Snoozed
            } else if !active_now(&settings, now.time()) {
                SchedStatus::OutsideHours
            } else {
                SchedStatus::Scheduled
            };
            if core.set_status(status) {
                crate::refresh(&app);
            }
            let wait = (due - now).to_std().unwrap_or(MAX_NAP);
            nap(&core, wait).await;
            continue;
        }

        // The reminder is due.
        let late = now - due;
        if late > Duration::minutes(MISSED_AFTER_MIN) && !was_away {
            // The PC was asleep/off or the clock jumped: never replay missed reminders.
            let next = normalize(&settings, now + Duration::minutes(rand::thread_rng().gen_range(3..=8)));
            log::info!("missed reminder ({} min late); next at {}", late.num_minutes(), next.format("%H:%M"));
            {
                let mut rt = core.runtime.lock().unwrap();
                rt.next_due = Some(next.timestamp_millis());
                rt.snooze_until = None;
            }
            core.save_runtime();
            crate::refresh(&app);
            continue;
        }

        // Regular reminders respect active hours and skipped quiet hours; a
        // snooze the user asked for is delivered regardless.
        if !snoozed
            && (!active_now(&settings, now.time())
                || (settings.quiet_mode == "skip" && quiet_now(&settings, now.time())))
        {
            let next = normalize(&settings, now);
            core.runtime.lock().unwrap().next_due = Some(next.timestamp_millis());
            core.save_runtime();
            crate::refresh(&app);
            continue;
        }

        if settings.smart_idle {
            let idle = activity::idle_seconds();
            if idle >= settings.idle_threshold_min as u64 * 60 {
                if !was_away {
                    log::info!("user away; holding reminder");
                }
                was_away = true;
                if core.set_status(SchedStatus::WaitingForUser) {
                    crate::refresh(&app);
                }
                // Cheap check (one Win32 call) while a reminder is waiting.
                nap(&core, std::time::Duration::from_secs(15)).await;
                continue;
            }
            if was_away {
                // Welcome back: give them a minute to settle in first.
                was_away = false;
                let next = now + Duration::seconds(rand::thread_rng().gen_range(60..=120));
                core.runtime.lock().unwrap().next_due = Some(next.timestamp_millis());
                core.save_runtime();
                crate::refresh(&app);
                continue;
            }
        }
        was_away = false;

        // Full screen holds a reminder, but never for longer than MAX_BUSY_HOLD:
        // some apps make Windows report "busy" permanently, and a companion
        // that silently stops reminding is worse than one that interrupts once.
        let busy = settings.respect_fullscreen && activity::user_is_busy();
        if !busy {
            busy_since = None;
        }
        let held_long = busy_since.is_some_and(|t| now - t > Duration::minutes(MAX_BUSY_HOLD_MIN));
        if busy && !held_long {
            if busy_since.is_none() {
                busy_since = Some(now);
                log::info!("full-screen app or presentation detected; holding reminder");
            }
            if core.set_status(SchedStatus::Busy) {
                crate::refresh(&app);
            }
            // Keep the reminder "fresh" so it isn't treated as missed later.
            core.runtime.lock().unwrap().next_due = Some((now + Duration::minutes(4)).timestamp_millis());
            core.save_runtime();
            continue;
        }

        if held_long {
            log::info!("full screen for over {MAX_BUSY_HOLD_MIN} min; showing the reminder anyway");
        }
        busy_since = None;
        crate::notifier::fire(&app, "reminder");
        {
            let mut rt = core.runtime.lock().unwrap();
            rt.last_fired = Some(now.timestamp_millis());
            rt.snooze_until = None;
            rt.next_due = Some(compute_next(&settings, now).timestamp_millis());
        }
        core.save_runtime();
        crate::refresh(&app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(h: u32, m: u32) -> DateTime<Local> {
        at_local(Local::now().date_naive(), NaiveTime::from_hms_opt(h, m, 0).unwrap()).unwrap()
    }

    #[test]
    fn next_is_inside_window() {
        let s = Settings::default();
        for _ in 0..200 {
            let n = compute_next(&s, at(21, 30));
            assert!(active_now(&s, n.time()), "{n}");
            assert!(n > at(21, 30));
        }
    }

    #[test]
    fn late_evening_rolls_to_next_morning() {
        let s = Settings::default();
        let n = compute_next(&s, at(21, 50));
        assert!(n.date_naive() > at(21, 50).date_naive() || n.time() < NaiveTime::from_hms_opt(22, 0, 0).unwrap());
        if n.date_naive() > at(21, 50).date_naive() {
            assert!(n.time() >= NaiveTime::from_hms_opt(8, 30, 0).unwrap());
            assert!(n.time() <= NaiveTime::from_hms_opt(8, 45, 0).unwrap());
        }
    }

    #[test]
    fn interval_with_jitter() {
        let s = Settings { jitter_min: 5, ..Default::default() };
        for _ in 0..200 {
            let gap = (compute_next(&s, at(10, 0)) - at(10, 0)).num_seconds();
            assert!((55 * 60..=65 * 60).contains(&gap), "{gap}");
        }
    }

    #[test]
    fn skip_quiet_hours() {
        let s = Settings {
            quiet_enabled: true,
            quiet_mode: "skip".into(),
            quiet_start: "12:00".into(),
            quiet_end: "13:00".into(),
            jitter_min: 0,
            ..Default::default()
        };
        let n = compute_next(&s, at(11, 30));
        assert!(n.time() >= NaiveTime::from_hms_opt(13, 0, 0).unwrap(), "{n}");
    }
}
