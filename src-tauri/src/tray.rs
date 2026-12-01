//! System tray icon and its native context menu.

use crate::core::{Core, SchedStatus};
use crate::{dashboard, scheduler};
use chrono::{Local, TimeZone};
use std::sync::Arc;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

const ICON: &[u8] = include_bytes!("../icons/tray.png");
const ICON_PAUSED: &[u8] = include_bytes!("../icons/tray-paused.png");

pub struct Tray {
    icon: TrayIcon<Wry>,
    pause: MenuItem<Wry>,
    resume: MenuItem<Wry>,
    paused_shown: std::sync::Mutex<Option<bool>>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open AQUA", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause reminders", true, None::<&str>)?;
    let resume = MenuItem::with_id(app, "resume", "Resume reminders", false, None::<&str>)?;
    let snooze = MenuItem::with_id(app, "snooze30", "Remind me in 30 minutes", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "exit", "Exit AQUA", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &open,
            &PredefinedMenuItem::separator(app)?,
            &pause,
            &resume,
            &snooze,
            &PredefinedMenuItem::separator(app)?,
            &settings,
            &PredefinedMenuItem::separator(app)?,
            &exit,
        ],
    )?;

    let icon = TrayIconBuilder::with_id("aqua")
        .icon(Image::from_bytes(ICON)?)
        .tooltip("AQUA")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let core = app.state::<Arc<Core>>().inner().clone();
            match event.id().as_ref() {
                "open" => dashboard::open(app, None),
                "settings" => dashboard::open(app, Some("settings")),
                "pause" => {
                    scheduler::set_paused(&core, true);
                    crate::refresh(app);
                }
                "resume" => {
                    scheduler::set_paused(&core, false);
                    crate::refresh(app);
                }
                "snooze30" => {
                    scheduler::snooze(&core, 30);
                    crate::refresh(app);
                }
                "exit" => {
                    log::info!("exit requested from tray");
                    core.tts.stop();
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
            | TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => {
                dashboard::open(tray.app_handle(), None);
            }
            _ => {}
        })
        .build(app)?;

    app.manage(Tray { icon, pause, resume, paused_shown: std::sync::Mutex::new(None) });
    Ok(())
}

/// Keep menu items, tooltip and icon in step with the scheduler.
pub fn update(app: &AppHandle) {
    let Some(tray) = app.try_state::<Tray>() else { return };
    let core = app.state::<Arc<Core>>();
    let (paused, next_due) = {
        let rt = core.runtime.lock().unwrap();
        (rt.paused, rt.next_due)
    };
    let status = *core.status.lock().unwrap();
    let _ = tray.pause.set_enabled(!paused);
    let _ = tray.resume.set_enabled(paused);

    let today = {
        let s = core.settings();
        core.hydration.lock().unwrap().today(s.daily_goal_ml)
    };
    let next = next_due
        .and_then(|ms| Local.timestamp_millis_opt(ms).single())
        .map(|t| {
            if t.date_naive() == Local::now().date_naive() {
                t.format("%H:%M").to_string()
            } else {
                t.format("%a %H:%M").to_string()
            }
        });
    let line = match (paused, status, next) {
        (true, _, _) => "Reminders paused".to_string(),
        (_, SchedStatus::WaitingForUser, _) => "Waiting for you to return".to_string(),
        (_, _, Some(n)) => format!("Next reminder {n}"),
        _ => "Starting".to_string(),
    };
    let tip = format!("AQUA\n{} / {} ml today\n{line}", today.total_ml, today.goal_ml);
    let _ = tray.icon.set_tooltip(Some(tip));

    let mut shown = tray.paused_shown.lock().unwrap();
    if *shown != Some(paused) {
        let bytes = if paused { ICON_PAUSED } else { ICON };
        if let Ok(img) = Image::from_bytes(bytes) {
            let _ = tray.icon.set_icon(Some(img));
        }
        *shown = Some(paused);
    }
}
