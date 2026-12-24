//! The Bottle menu. Each item asks the window to run the same action as its button.

use tauri::menu::{Menu, MenuItem, Submenu};
use tauri::{App, AppHandle, Emitter, Manager, Wry};

const MENU_POSITION_AFTER_EDIT: usize = 3;
const MENU_ACTION_EVENT: &str = "menu-action";

/// Action ID, label and shortcut. The IDs match `ActionId` in `src/actions.ts`.
const ACTIONS: [(&str, &str, &str); 6] = [
    ("run", "Run", "Cmd+Enter"),
    ("stop", "Stop Bottle…", "Cmd+Period"),
    ("add", "Add App…", "Cmd+N"),
    ("remove", "Remove from List", "Cmd+Backspace"),
    ("openLog", "Open Log", "Cmd+L"),
    ("refresh", "Refresh", "Cmd+R"),
];

struct BottleMenu(Submenu<Wry>);

pub fn create(app: &App) -> tauri::Result<()> {
    let bottle_menu = Submenu::new(app, "Bottle", true)?;
    for (id, label, shortcut) in ACTIONS {
        bottle_menu.append(&MenuItem::with_id(app, id, label, false, Some(shortcut))?)?;
    }
    let menu = Menu::default(app.handle())?;
    menu.insert(&bottle_menu, MENU_POSITION_AFTER_EDIT)?;
    app.set_menu(menu)?;
    app.manage(BottleMenu(bottle_menu));
    app.on_menu_event(|app, event| {
        let id = event.id().as_ref();
        if ACTIONS.iter().any(|(action, ..)| *action == id) {
            // Fails only while the window is closing, when the action no longer matters.
            let _ = app.emit(MENU_ACTION_EVENT, id);
        }
    });
    Ok(())
}

pub fn set_enabled_actions(app: &AppHandle, enabled: &[String]) -> tauri::Result<()> {
    for item in app.state::<BottleMenu>().0.items()? {
        if let Some(item) = item.as_menuitem() {
            item.set_enabled(enabled.iter().any(|action| item.id() == action))?;
        }
    }
    Ok(())
}
