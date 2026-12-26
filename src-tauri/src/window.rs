use crate::AppState;
use tauri::{AppHandle, Emitter, LogicalPosition, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub const REMINDER_LABEL: &str = "reminder";
pub const WIN_W: f64 = 380.0;
pub const WIN_H: f64 = 360.0;

fn default_position(app: &AppHandle) -> (f64, f64) {
    let bottom_margin = if cfg!(target_os = "macos") {
        76.0
    } else {
        52.0
    };

    if let Ok(Some(monitor)) = app.primary_monitor() {
        let scale = monitor.scale_factor();
        let mon_x = monitor.position().x as f64 / scale;
        let mon_y = monitor.position().y as f64 / scale;
        let mon_w = monitor.size().width as f64 / scale;
        let mon_h = monitor.size().height as f64 / scale;

        let x = (mon_x + mon_w - WIN_W).max(mon_x);
        let y = (mon_y + mon_h - WIN_H - bottom_margin).max(mon_y);
        return (x, y);
    }

    (800.0, 400.0)
}

/// Creates (or restarts) the transparent, frameless, always-on-top reminder window on the main thread.
pub fn open_reminder(app: &AppHandle, is_test: bool) {
    let app_handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(existing) = app_handle.get_webview_window(REMINDER_LABEL) {
            let _ = existing.emit("kiro:restart", is_test);
            let _ = existing.show();
            return;
        }

        let (x, y) = default_position(&app_handle);

        let builder = WebviewWindowBuilder::new(
            &app_handle,
            REMINDER_LABEL,
            WebviewUrl::App("index.html".into()),
        )
        .title("Kiro")
        .inner_size(WIN_W, WIN_H)
        .position(x, y)
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .resizable(false)
        .skip_taskbar(true)
        .shadow(false)
        .focused(false)
        .visible_on_all_workspaces(true);

        match builder.build() {
            Ok(win) => {
                let handle = app_handle.clone();
                win.on_window_event(move |event| {
                    if matches!(event, WindowEvent::Destroyed) {
                        if let Some(state) = handle.try_state::<AppState>() {
                            state.scheduler.on_window_closed();
                        }
                    }
                });
            }
            Err(err) => {
                eprintln!("[Kiro] Could not create reminder window: {err}");
                if let Some(state) = app_handle.try_state::<AppState>() {
                    state.scheduler.on_window_closed();
                }
            }
        }
    });
}

/// Fully destroys the WebView window so memory returns to baseline between reminders.
pub fn destroy_reminder(app: &AppHandle) {
    let app_handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(win) = app_handle.get_webview_window(REMINDER_LABEL) {
            let _ = win.destroy();
        }
    });
}

pub fn get_position(app: &AppHandle) -> Option<(f64, f64)> {
    let win = app.get_webview_window(REMINDER_LABEL)?;
    let pos = win.outer_position().ok()?;
    let scale = win.scale_factor().ok().unwrap_or(1.0);
    Some((pos.x as f64 / scale, pos.y as f64 / scale))
}

pub fn set_position(app: &AppHandle, x: f64, y: f64) {
    if let Some(win) = app.get_webview_window(REMINDER_LABEL) {
        let _ = win.set_position(LogicalPosition::new(x, y));
    }
}

/// Returns the vector from Kiro's eyes to the global OS cursor in logical pixels.
pub fn cursor_offset(app: &AppHandle) -> Option<(f64, f64)> {
    let win = app.get_webview_window(REMINDER_LABEL)?;
    let cursor = app.cursor_position().ok()?;
    let win_pos = win.outer_position().ok()?;
    let size = win.inner_size().ok()?;
    let scale = win.scale_factor().ok().unwrap_or(1.0);

    let eye_cx = win_pos.x as f64 + (size.width as f64 * 0.5);
    let eye_cy = win_pos.y as f64 + (size.height as f64 * 0.49);

    Some(((cursor.x - eye_cx) / scale, (cursor.y - eye_cy) / scale))
}
