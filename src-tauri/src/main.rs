// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity;
mod commands;
mod core;
mod dashboard;
mod dialogue;
mod hydration;
mod logging;
mod notifier;
mod scheduler;
mod settings;
mod startup;
mod storage;
mod tray;
mod tts;

use crate::core::Core;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, RunEvent};

/// Push the current state to every open window and the tray.
pub fn refresh(app: &AppHandle) {
    let core = app.state::<Arc<Core>>();
    let _ = app.emit("aqua://state", core.snapshot());
    tray::update(app);
}

fn main() {
    let autostarted = std::env::args().any(|a| a == startup::AUTOSTART_ARG);

    let app = tauri::Builder::default()
        // Must be first: a second launch hands over to the running instance and exits.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if args.iter().any(|a| a == "--preview") {
                // `AQUA.exe --preview` shows a reminder right away (troubleshooting).
                notifier::fire(app, "preview");
            } else if let Some(tab) = args.iter().find_map(|a| a.strip_prefix("--open=")) {
                // `AQUA.exe --open=stats` / `--open=settings` opens a dashboard page.
                dashboard::open(app, Some(tab));
            } else if !args.iter().any(|a| a == startup::AUTOSTART_ARG) {
                dashboard::open(app, None);
            }
        }))
        .setup(move |app| {
            let handle = app.handle().clone();
            let data_dir = app.path().app_data_dir()?;
            let log_dir = app.path().app_log_dir()?;
            logging::init(&log_dir);
            log::info!(
                "AQUA {} starting ({})",
                env!("CARGO_PKG_VERSION"),
                if autostarted { "Windows startup" } else { "manual launch" }
            );
            std::panic::set_hook(Box::new(|info| log::error!("panic: {info}")));

            let resource_dir = app.path().resource_dir().ok();
            let core = Arc::new(Core::load(data_dir, log_dir, resource_dir.as_deref()));
            let settings = core.settings();
            let first_run = core.first_run;
            app.manage(core);

            if let Err(e) = startup::apply(settings.autostart) {
                log::error!("startup registration: {e}");
            }
            if let Err(e) = tray::create(&handle) {
                log::error!("tray icon could not be created: {e}");
            }
            tauri::async_runtime::spawn(scheduler::run(handle.clone()));

            // Silent at Windows startup; a manual launch (or first run) opens the dashboard.
            if !autostarted || first_run {
                dashboard::open(&handle, None);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::add_water,
            commands::undo_last,
            commands::delete_entry,
            commands::reset_statistics,
            commands::update_settings,
            commands::set_paused,
            commands::snooze,
            commands::preview_notification,
            commands::test_voice,
            commands::stop_voice,
            commands::list_voices,
            commands::get_notification,
            commands::notification_closed,
            commands::notification_snooze,
            commands::open_dashboard,
            commands::open_data_folder,
            commands::open_log_folder,
            commands::export_history,
        ])
        .build(tauri::generate_context!())
        .expect("failed to build AQUA");

    app.run(|_app, event| {
        // Closing the dashboard must not end AQUA; only "Exit AQUA" does (it passes an exit code).
        if let RunEvent::ExitRequested { api, code, .. } = event {
            if code.is_none() {
                api.prevent_exit();
            }
        }
    });
}
