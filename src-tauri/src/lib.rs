mod app_library;
mod bottles;
mod commands;
#[cfg(test)]
mod fake_bottle;
mod launcher;
mod menu;

use app_library::AppLibrary;
use commands::AppState;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use tauri::{App, Manager};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = create_state(app)?;
            app.manage(state);
            menu::create(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_overview,
            commands::get_running_bottle_ids,
            commands::add_app,
            commands::remove_app,
            commands::run_app,
            commands::watch_app_opening,
            commands::stop_bottle,
            commands::open_log,
            commands::set_enabled_actions,
        ])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}

fn create_state(app: &App) -> tauri::Result<AppState> {
    let paths = app.path();
    let user_applications = paths.home_dir()?.join("Applications");
    let (library, warning) = AppLibrary::open(paths.app_data_dir()?.join("apps.json"));
    Ok(AppState {
        bottle_folders: vec![
            user_applications.join("Sikarugir"),
            user_applications,
            "/Applications".into(),
        ],
        log_folder: paths.app_log_dir()?,
        library: Mutex::new(library),
        warning,
        starting_logs: Mutex::new(HashSet::new()),
        stop_times: Mutex::new(HashMap::new()),
    })
}
