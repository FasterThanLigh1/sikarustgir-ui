//! Thin commands that connect the window to the plain Rust modules.

use crate::app_library::{App, AppLibrary, SUPPORTED_EXTENSIONS};
use crate::bottles::{Bottle, find_bottles};
use crate::launcher;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

pub struct AppState {
    pub bottle_folders: Vec<PathBuf>,
    pub log_folder: PathBuf,
    pub library: Mutex<AppLibrary>,
    pub warning: Option<String>,
    pub starting_logs: Mutex<HashSet<PathBuf>>,
    /// When the user last stopped each bottle.
    pub stop_times: Mutex<HashMap<PathBuf, Instant>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    bottles: Vec<BottleView>,
    searched_folders: Vec<PathBuf>,
    app_version: &'static str,
    warning: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BottleView {
    id: String,
    name: String,
    apps: Vec<AppView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppView {
    id: String,
    name: String,
    is_main_program: bool,
    has_log: bool,
}

impl AppState {
    fn find_bottle(&self, bottle_id: &str) -> Result<Bottle, String> {
        find_bottles(&self.bottle_folders)
            .into_iter()
            .find(|bottle| bottle.id() == bottle_id)
            .ok_or_else(|| "This bottle was moved or deleted. Refresh the list.".into())
    }

    fn find_app(&self, bottle: &Bottle, app_id: &str) -> Result<App, String> {
        lock(&self.library)
            .apps(bottle)
            .into_iter()
            .find(|app| app.path == app_id)
            .ok_or_else(|| "This app is no longer in the bottle. Refresh the list.".into())
    }

    fn log_file(&self, bottle: &Bottle, app: &App) -> PathBuf {
        launcher::log_file(&self.log_folder, bottle, app)
    }

    fn bottle_view(&self, bottle: &Bottle) -> BottleView {
        let apps = lock(&self.library).apps(bottle);
        BottleView {
            id: bottle.id(),
            name: bottle.name.clone(),
            apps: apps
                .iter()
                .map(|app| AppView {
                    id: app.path.clone(),
                    name: app.name(),
                    is_main_program: app.is_main_program,
                    has_log: self.log_file(bottle, app).is_file(),
                })
                .collect(),
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[tauri::command(async)]
pub fn get_overview(state: State<'_, AppState>) -> Overview {
    Overview {
        bottles: find_bottles(&state.bottle_folders)
            .iter()
            .map(|bottle| state.bottle_view(bottle))
            .collect(),
        searched_folders: state.bottle_folders.clone(),
        app_version: env!("CARGO_PKG_VERSION"),
        warning: state.warning.clone(),
    }
}

#[tauri::command(async)]
pub fn get_running_bottle_ids(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let processes = launcher::running_processes()?;
    Ok(find_bottles(&state.bottle_folders)
        .iter()
        .filter(|bottle| launcher::has_wine_process(&processes, bottle))
        .map(Bottle::id)
        .collect())
}

/// Lets the user choose a file. Returns the app's ID, or `None` when the user cancels.
#[tauri::command(async)]
pub fn add_app(
    window: WebviewWindow,
    state: State<'_, AppState>,
    bottle_id: String,
) -> Result<Option<String>, String> {
    let bottle = state.find_bottle(&bottle_id)?;
    let chosen = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_directory(bottle.c_drive())
        .add_filter("Windows apps", &SUPPORTED_EXTENSIONS)
        .blocking_pick_file();
    let Some(chosen) = chosen else {
        return Ok(None);
    };
    let file = chosen.into_path().map_err(|error| error.to_string())?;
    lock(&state.library).add(&bottle, &file).map(Some)
}

#[tauri::command(async)]
pub fn remove_app(
    state: State<'_, AppState>,
    bottle_id: String,
    app_id: String,
) -> Result<(), String> {
    let bottle = state.find_bottle(&bottle_id)?;
    lock(&state.library).remove(&bottle, &app_id)
}

#[tauri::command(async)]
pub fn run_app(
    state: State<'_, AppState>,
    bottle_id: String,
    app_id: String,
) -> Result<(), String> {
    let bottle = state.find_bottle(&bottle_id)?;
    let app = state.find_app(&bottle, &app_id)?;
    let log = state.log_file(&bottle, &app);
    let is_already_starting = !lock(&state.starting_logs).insert(log.clone());
    if is_already_starting {
        return Ok(());
    }
    let result = launcher::run(&bottle, &app, &log, launcher::START_TIMEOUT);
    lock(&state.starting_logs).remove(&log);
    result
}

/// Call this after `run_app`. Fails when the app closes by itself soon after it opened.
#[tauri::command(async)]
pub fn watch_app_opening(
    state: State<'_, AppState>,
    bottle_id: String,
    app_id: String,
) -> Result<(), String> {
    let bottle = state.find_bottle(&bottle_id)?;
    let app = state.find_app(&bottle, &app_id)?;
    let watch_start = Instant::now();
    launcher::watch_opening(
        &app,
        launcher::APPEAR_TIMEOUT,
        launcher::OPENING_PERIOD,
        || {
            lock(&state.stop_times)
                .get(&bottle.path)
                .is_some_and(|stop_time| *stop_time >= watch_start)
        },
    )
}

/// Asks for confirmation first. Returns `false` when the user cancels.
#[tauri::command(async)]
pub fn stop_bottle(
    window: WebviewWindow,
    state: State<'_, AppState>,
    bottle_id: String,
) -> Result<bool, String> {
    let bottle = state.find_bottle(&bottle_id)?;
    let is_confirmed = window
        .dialog()
        .message("Every Windows app in this bottle will close. Unsaved work will be lost.")
        .title(format!("Stop {}?", bottle.name))
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Stop".into(),
            "Cancel".into(),
        ))
        .parent(&window)
        .blocking_show();
    if is_confirmed {
        lock(&state.stop_times).insert(bottle.path.clone(), Instant::now());
        launcher::stop(&bottle, launcher::STOP_TIMEOUT)?;
    }
    Ok(is_confirmed)
}

#[tauri::command(async)]
pub fn open_log(
    state: State<'_, AppState>,
    bottle_id: String,
    app_id: String,
) -> Result<(), String> {
    let bottle = state.find_bottle(&bottle_id)?;
    let app = state.find_app(&bottle, &app_id)?;
    let status = Command::new("/usr/bin/open")
        .arg(state.log_file(&bottle, &app))
        .status()
        .map_err(|error| format!("The log could not be opened: {error}"))?;
    if !status.success() {
        return Err("The log could not be opened. Run the app again to make a new one.".into());
    }
    Ok(())
}

#[tauri::command(async)]
pub fn set_enabled_actions(app: AppHandle, actions: Vec<String>) -> Result<(), String> {
    crate::menu::set_enabled_actions(&app, &actions).map_err(|error| error.to_string())
}
