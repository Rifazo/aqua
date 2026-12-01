//! The reminder popup.
//!
//! A small borderless, transparent, always-on-top window placed in the
//! bottom-right corner of the monitor's *work area* (the screen minus the
//! taskbar, wherever the taskbar is). It is created on demand and destroyed
//! when dismissed, so no hidden webview sits in memory between reminders.
//! It is shown without activation (WS_EX_NOACTIVATE), so typing in another
//! app is never interrupted.

use crate::core::{Core, NotificationPayload};
use crate::scheduler;
use crate::tts::SpeakRequest;
use chrono::Local;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};

pub const LABEL: &str = "notify";
static SHOW_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
/// Logical size of the popup window (the card plus room for its shadow).
const WIDTH: f64 = 420.0;
const HEIGHT: f64 = 200.0;
/// Gap between the window edge and the work-area edge, in logical pixels.
const EDGE: f64 = 4.0;

struct Placement {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
}

/// Bottom-right of the chosen monitor's work area, in physical pixels.
fn placement(monitor: &str) -> Placement {
    unsafe {
        let hmon = if monitor == "cursor" {
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST)
        } else {
            MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
        };
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let ok = GetMonitorInfoW(hmon, &mut info).as_bool();
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let scale = dx.max(96) as f64 / 96.0;
        let w = (WIDTH * scale).round() as u32;
        let h = (HEIGHT * scale).round() as u32;
        let edge = (EDGE * scale).round() as i32;
        if !ok {
            return Placement { x: 100, y: 100, w, h };
        }
        let wa = info.rcWork;
        Placement { x: wa.right - w as i32 - edge, y: wa.bottom - h as i32 - edge, w, h }
    }
}

fn make_unobtrusive(win: &tauri::WebviewWindow) {
    let Ok(raw) = win.hwnd() else { return };
    let hwnd = HWND(raw.0 as _);
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let ex = ex | (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0 | WS_EX_TOPMOST.0) as isize;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
}

fn show_window(app: &AppHandle, payload: &NotificationPayload, monitor: &str) -> Result<(), String> {
    if app.get_webview_window(LABEL).is_some() {
        // A popup is already up: swap its content instead of stacking windows.
        app.emit_to(LABEL, "aqua://notification", payload).map_err(|e| e.to_string())?;
        return Ok(());
    }
    let p = placement(monitor);
    let win = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("notify.html".into()))
        .title("AQUA")
        .inner_size(WIDTH, HEIGHT)
        .position(-32000.0, -32000.0)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(true)
        .build()
        .map_err(|e| format!("cannot create notification window: {e}"))?;
    // Physical placement (works across monitors with different scaling).
    let _ = win.set_position(PhysicalPosition::new(p.x, p.y));
    let _ = win.set_size(PhysicalSize::new(p.w, p.h));
    let _ = win.set_position(PhysicalPosition::new(p.x, p.y));
    make_unobtrusive(&win);
    Ok(())
}

/// Show a reminder (or preview/celebration), and speak it if allowed.
pub fn fire(app: &AppHandle, kind: &str) {
    let core: Arc<Core> = app.state::<Arc<Core>>().inner().clone();
    let s = core.settings();
    let now = Local::now();
    let today = now.date_naive().to_string();

    let (greeting, text, category) = if kind == "celebration" {
        ("Goal reached!".to_string(), core.dialogue.celebration(), "celebration".to_string())
    } else {
        let mut rt = core.runtime.lock().unwrap();
        let first_today = rt.last_notify_date.as_deref() != Some(today.as_str());
        let picked = core.dialogue.pick(&s.personality, &rt.recent_messages, first_today);
        rt.recent_messages.push(picked.id.clone());
        let keep = core.dialogue.history_len();
        if rt.recent_messages.len() > keep {
            let cut = rt.recent_messages.len() - keep;
            rt.recent_messages.drain(..cut);
        }
        rt.last_notify_date = Some(today.clone());
        (picked.greeting, picked.text, picked.category)
    };
    core.save_runtime();

    let today_ml = core.hydration.lock().unwrap().today(s.daily_goal_ml).total_ml;
    let id = {
        let mut seq = core.notification_seq.lock().unwrap();
        *seq += 1;
        *seq
    };
    let payload = NotificationPayload {
        id,
        kind: kind.to_string(),
        greeting: greeting.clone(),
        text: text.clone(),
        category,
        today_ml,
        goal_ml: s.daily_goal_ml,
        duration_s: s.notification_duration_s,
        minimal: s.minimal_mode,
    };
    *core.notification.lock().unwrap() = Some(payload.clone());

    // Window creation must not run on the main thread inside an event handler
    // (it deadlocks on Windows), so it always happens on the async runtime.
    {
        let (h, pl, mon) = (app.clone(), payload.clone(), s.monitor.clone());
        tauri::async_runtime::spawn(async move {
            let _guard = SHOW_LOCK.lock().await;
            if let Err(e) = show_window(&h, &pl, &mon) {
                // The reminder could not be drawn; the voice still delivers it.
                log::error!("{e}");
            }
        });
    }

    // Sound rules: never while paused, during "silent" quiet hours (scheduled
    // reminders only), or when audio/voice is switched off.
    let paused = core.runtime.lock().unwrap().paused;
    let quiet = kind == "reminder" && scheduler::quiet_now(&s, now.time());
    let sound_ok = s.audio_enabled && !quiet && !(paused && kind == "reminder");
    core.tts.say(SpeakRequest {
        text: if s.minimal_mode { text.clone() } else { format!("{greeting} {text}") },
        voice_id: s.voice_id.clone(),
        rate: s.speech_rate,
        gain: s.voice_gain_linear(),
        chime: sound_ok && s.chime_enabled,
        speak: sound_ok && s.voice_enabled,
    });
    log::info!("{kind} shown (sound={sound_ok}, voice={})", sound_ok && s.voice_enabled);

    // Safety net: if the page never reports back (renderer crash), remove the
    // window anyway so a stuck popup can never linger on screen.
    let handle = app.clone();
    let limit = std::time::Duration::from_secs(s.notification_duration_s as u64 + 180);
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(limit).await;
        let core = handle.state::<Arc<Core>>();
        let current = core.notification.lock().unwrap().as_ref().map(|p| p.id);
        if current == Some(id) {
            log::warn!("notification {id} did not close itself; removing it");
            close(&handle);
        }
    });
}

pub fn close(app: &AppHandle) {
    let core = app.state::<Arc<Core>>();
    *core.notification.lock().unwrap() = None;
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.destroy();
    }
}
