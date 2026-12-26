use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

pub const DEFAULT_INTERVAL_MINUTES: u64 = 45;
const MIN_INTERVAL_MINUTES: u64 = 1;
const MAX_INTERVAL_MINUTES: u64 = 240;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredData {
    pub interval_minutes: u64,
    pub paused: bool,
    pub muted: bool,
    pub last_date: String,
    pub today_glasses: u32,
    pub streak_days: u32,
    pub last_streak_date: Option<String>,
}

impl Default for StoredData {
    fn default() -> Self {
        Self {
            interval_minutes: DEFAULT_INTERVAL_MINUTES,
            paused: false,
            muted: false,
            last_date: today_string(),
            today_glasses: 0,
            streak_days: 0,
            last_streak_date: None,
        }
    }
}

fn today_naive() -> NaiveDate {
    Local::now().date_naive()
}

fn today_string() -> String {
    today_naive().format("%Y-%m-%d").to_string()
}

fn data_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("kiro_data.json"))
}

pub fn load_data(app: &AppHandle) -> StoredData {
    let mut data = data_path(app)
        .ok()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|raw| serde_json::from_str::<StoredData>(&raw).ok())
        .unwrap_or_default();

    data.interval_minutes = data
        .interval_minutes
        .clamp(MIN_INTERVAL_MINUTES, MAX_INTERVAL_MINUTES);

    if rollover_if_new_day(&mut data) {
        let _ = save_data(app, &data);
    }

    data
}

pub fn save_data(app: &AppHandle, data: &StoredData) -> Result<(), String> {
    let path = data_path(app)?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

/// Resets the daily counter on a new calendar day and clears the streak if a full day was missed.
pub fn rollover_if_new_day(data: &mut StoredData) -> bool {
    let today = today_naive();
    let today_s = today.format("%Y-%m-%d").to_string();

    if data.last_date == today_s {
        return false;
    }

    data.today_glasses = 0;
    data.last_date = today_s;

    let yesterday = today.pred_opt();
    let keep_streak = data
        .last_streak_date
        .as_deref()
        .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        .map(|d| d == today || Some(d) == yesterday)
        .unwrap_or(false);

    if !keep_streak {
        data.streak_days = 0;
    }

    true
}

/// Increments today's glass count and updates the daily streak.
pub fn record_drink(data: &mut StoredData) -> (u32, u32) {
    rollover_if_new_day(data);

    let today = today_naive();
    let today_s = today.format("%Y-%m-%d").to_string();
    data.today_glasses = data.today_glasses.saturating_add(1);

    if data.last_streak_date.as_deref() != Some(today_s.as_str()) {
        let yesterday = today.pred_opt();
        let continued = data
            .last_streak_date
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .map(|d| Some(d) == yesterday)
            .unwrap_or(false);

        data.streak_days = if continued {
            data.streak_days.saturating_add(1)
        } else {
            1
        };
        data.last_streak_date = Some(today_s);
    }

    (data.today_glasses, data.streak_days)
}
