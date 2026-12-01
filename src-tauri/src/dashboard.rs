//! The dashboard window: created when opened, destroyed when closed, so it
//! costs nothing while AQUA sits in the tray.

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "dashboard";
static OPEN_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Open (or focus) the dashboard. Safe to call from any thread or event
/// handler: creating a webview inside a main-thread event handler deadlocks
/// on Windows, so the work always happens on the async runtime.
pub fn open(app: &AppHandle, tab: Option<&str>) {
    let app = app.clone();
    let tab = tab.map(str::to_string);
    tauri::async_runtime::spawn(async move {
        let _guard = OPEN_LOCK.lock().await;
        open_now(&app, tab.as_deref());
    });
}

fn open_now(app: &AppHandle, tab: Option<&str>) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        if let Some(t) = tab {
            let _ = app.emit_to(LABEL, "aqua://navigate", t);
        }
        return;
    }
    let url = match tab {
        Some(t) => format!("index.html#{t}"),
        None => "index.html".to_string(),
    };
    let built = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(url.into()))
        .title("AQUA")
        .inner_size(960.0, 660.0)
        .min_inner_size(840.0, 600.0)
        .decorations(false)
        .shadow(true)
        .center()
        .background_color(tauri::window::Color(14, 16, 20, 255))
        .focused(true)
        .build();
    match built {
        Ok(w) => {
            let _ = w.center();
            let _ = w.set_focus();
        }
        Err(e) => log::error!("cannot open dashboard: {e}"),
    }
}
