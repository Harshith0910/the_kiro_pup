mod fullscreen;
mod storage;
mod timer;
mod tray_icon;
mod window;

use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use storage::StoredData;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, Wry};
use timer::Scheduler;

const TRAY_ID: &str = "kiro-tray";
const INTERVAL_OPTIONS: &[u64] = &[15, 30, 45, 60, 90];
const SNOOZE_SECS: u64 = 5 * 60;

pub struct TrayHandles {
    pub stats: MenuItem<Wry>,
    pub pause: CheckMenuItem<Wry>,
    pub mute: CheckMenuItem<Wry>,
    pub intervals: Vec<(u64, CheckMenuItem<Wry>)>,
}

pub struct AppState {
    pub data: Mutex<StoredData>,
    pub scheduler: Scheduler,
    pub tray: Mutex<Option<TrayHandles>>,
    pub quitting: AtomicBool,
}

#[derive(Serialize)]
struct InitialState {
    today_glasses: u32,
    interval_minutes: u64,
    muted: bool,
    paused: bool,
}

#[derive(Serialize)]
struct StatsPayload {
    today_glasses: u32,
}

fn format_stats_label(glasses: u32) -> String {
    let unit = if glasses == 1 { "glass" } else { "glasses" };
    format!("Today: {glasses} {unit}")
}

fn refresh_tray(app: &AppHandle, state: &AppState) {
    let snapshot = {
        let mut data = state.data.lock().unwrap();
        if storage::rollover_if_new_day(&mut data) {
            let _ = storage::save_data(app, &data);
        }
        data.clone()
    };

    if let Some(handles) = state.tray.lock().unwrap().as_ref() {
        let _ = handles
            .stats
            .set_text(format_stats_label(snapshot.today_glasses));
        let _ = handles.pause.set_checked(snapshot.paused);
        let _ = handles.mute.set_checked(snapshot.muted);
        for (mins, item) in &handles.intervals {
            let _ = item.set_checked(*mins == snapshot.interval_minutes);
        }
    }

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let tooltip = if snapshot.paused {
            format!("Kiro — Paused ({} today)", snapshot.today_glasses)
        } else {
            format!(
                "Kiro — Every {}m ({} today)",
                snapshot.interval_minutes, snapshot.today_glasses
            )
        };
        let _ = tray.set_tooltip(Some(tooltip));
    }
}

fn trigger_manual_reminder(app: &AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        state.scheduler.mark_reminder_opened_manual();
    }
    window::open_reminder(app, true);
}

#[tauri::command]
fn get_initial_state(app: AppHandle, state: State<'_, AppState>) -> InitialState {
    let snapshot = {
        let mut data = state.data.lock().unwrap();
        if storage::rollover_if_new_day(&mut data) {
            let _ = storage::save_data(&app, &data);
        }
        data.clone()
    };
    InitialState {
        today_glasses: snapshot.today_glasses,
        interval_minutes: snapshot.interval_minutes,
        muted: snapshot.muted,
        paused: snapshot.paused,
    }
}

#[tauri::command]
fn record_drink(app: AppHandle, state: State<'_, AppState>) -> StatsPayload {
    let (today_glasses, copy) = {
        let mut data = state.data.lock().unwrap();
        let (glasses, _) = storage::record_drink(&mut data);
        (glasses, data.clone())
    };
    let _ = storage::save_data(&app, &copy);
    state.scheduler.schedule_after_drink();
    refresh_tray(&app, &state);
    StatsPayload { today_glasses }
}

#[tauri::command]
fn snooze_reminder(state: State<'_, AppState>) {
    state.scheduler.schedule_snooze(SNOOZE_SECS);
}

#[tauri::command]
fn dismiss_reminder(app: AppHandle) {
    window::destroy_reminder(&app);
}

#[tauri::command]
fn get_reminder_position(app: AppHandle) -> Option<(f64, f64)> {
    window::get_position(&app)
}

#[tauri::command]
fn move_reminder_window(app: AppHandle, x: f64, y: f64) {
    window::set_position(&app, x, y);
}

#[tauri::command]
fn get_cursor_offset(app: AppHandle) -> Option<(f64, f64)> {
    window::cursor_offset(&app)
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let handle = app.handle();
    let state = handle.state::<AppState>();
    let snapshot = state.data.lock().unwrap().clone();

    let stats_item = MenuItem::with_id(
        handle,
        "stats",
        format_stats_label(snapshot.today_glasses),
        false,
        None::<&str>,
    )?;
    let sep1 = PredefinedMenuItem::separator(handle)?;
    let test_item = MenuItem::with_id(handle, "test", "Test reminder", true, None::<&str>)?;
    let pause_item = CheckMenuItem::with_id(
        handle,
        "pause",
        "Pause reminders",
        true,
        snapshot.paused,
        None::<&str>,
    )?;
    let mute_item = CheckMenuItem::with_id(
        handle,
        "mute",
        "Mute sounds",
        true,
        snapshot.muted,
        None::<&str>,
    )?;

    let mut interval_pairs = Vec::new();
    for &mins in INTERVAL_OPTIONS {
        let item = CheckMenuItem::with_id(
            handle,
            format!("interval_{mins}"),
            format!("Every {mins} minutes"),
            true,
            snapshot.interval_minutes == mins,
            None::<&str>,
        )?;
        interval_pairs.push((mins, item));
    }

    let interval_refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> = interval_pairs
        .iter()
        .map(|(_, item)| item as &dyn tauri::menu::IsMenuItem<Wry>)
        .collect();
    let interval_menu = Submenu::with_id_and_items(
        handle,
        "intervals",
        "Reminder interval",
        true,
        &interval_refs,
    )?;

    let sep2 = PredefinedMenuItem::separator(handle)?;
    let quit_item = MenuItem::with_id(handle, "quit", "Quit Kiro", true, None::<&str>)?;

    let menu = Menu::with_items(
        handle,
        &[
            &stats_item,
            &sep1,
            &test_item,
            &pause_item,
            &mute_item,
            &interval_menu,
            &sep2,
            &quit_item,
        ],
    )?;

    *state.tray.lock().unwrap() = Some(TrayHandles {
        stats: stats_item,
        pause: pause_item,
        mute: mute_item,
        intervals: interval_pairs,
    });

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(tray_icon::build_tray_icon())
        .tooltip(format!(
            "Kiro — Every {}m ({} today)",
            snapshot.interval_minutes, snapshot.today_glasses
        ))
        .menu(&menu)
        .on_menu_event(|app, event| {
            let state = app.state::<AppState>();
            let id = event.id().as_ref();

            if id == "test" {
                trigger_manual_reminder(app);
            } else if id == "pause" {
                let (next_paused, copy) = {
                    let mut data = state.data.lock().unwrap();
                    data.paused = !data.paused;
                    (data.paused, data.clone())
                };
                let _ = storage::save_data(app, &copy);
                state.scheduler.set_paused(next_paused);
                if next_paused {
                    window::destroy_reminder(app);
                }
                refresh_tray(app, &state);
            } else if id == "mute" {
                let (next_muted, copy) = {
                    let mut data = state.data.lock().unwrap();
                    data.muted = !data.muted;
                    (data.muted, data.clone())
                };
                let _ = storage::save_data(app, &copy);
                let _ = app.emit("kiro:mute-changed", next_muted);
                refresh_tray(app, &state);
            } else if let Some(raw_mins) = id.strip_prefix("interval_") {
                if let Ok(mins) = raw_mins.parse::<u64>() {
                    let copy = {
                        let mut data = state.data.lock().unwrap();
                        data.interval_minutes = mins;
                        data.clone()
                    };
                    let _ = storage::save_data(app, &copy);
                    state.scheduler.set_interval(mins);
                    refresh_tray(app, &state);
                }
            } else if id == "quit" {
                state.quitting.store(true, Ordering::SeqCst);
                state.scheduler.stop();
                app.exit(0);
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                // On Windows/Linux, left-clicking summons Kiro right away; right-click opens the menu.
                #[cfg(not(target_os = "macos"))]
                trigger_manual_reminder(tray.app_handle());
                let _ = tray;
            }
        })
        .build(app)?;

    refresh_tray(handle, &state);
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let data = storage::load_data(app.handle());
            let scheduler = Scheduler::new(data.interval_minutes, data.paused);
            let bg_scheduler = scheduler.clone();

            app.manage(AppState {
                data: Mutex::new(data),
                scheduler,
                tray: Mutex::new(None),
                quitting: AtomicBool::new(false),
            });

            setup_tray(app)?;
            bg_scheduler.spawn(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_initial_state,
            record_drink,
            snooze_reminder,
            dismiss_reminder,
            get_reminder_position,
            move_reminder_window,
            get_cursor_offset,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Kiro")
        .run(|app_handle, event| {
            // Keep Kiro alive in the tray after the reminder window is destroyed.
            if let tauri::RunEvent::ExitRequested { api, code, .. } = event {
                let quitting = app_handle
                    .try_state::<AppState>()
                    .map(|s| s.quitting.load(Ordering::SeqCst))
                    .unwrap_or(false);
                if code.is_none() && !quitting {
                    api.prevent_exit();
                }
            }
        });
}