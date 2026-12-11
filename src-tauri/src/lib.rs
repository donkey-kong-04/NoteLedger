mod db;
mod email_draft;
mod models;

use std::sync::Mutex;
use rusqlite::Connection;
use tauri::{Emitter, Manager, State, WebviewWindow};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use chrono::Local;

use models::settings::UserSettings;
use models::picklist::PicklistValue;
use models::log::Log;
use models::project::Project;
use models::project_link::ProjectLink;
use models::value_link::ValueLink;
use models::person::Person;

pub struct AppState(Mutex<Connection>);

/// Error text for the UI. The repos raise their messages for the user (a
/// missing name, a value still in use…) as `InvalidParameterName(msg)`: show
/// `msg` alone, without rusqlite's "Invalid parameter name: " in front.
fn ui_error(e: rusqlite::Error) -> String {
    match e {
        rusqlite::Error::InvalidParameterName(msg) => msg,
        other => other.to_string(),
    }
}

// ── Settings ──────────────────────────────────────────────────────────────────

#[tauri::command]
fn get_settings(state: State<AppState>) -> Result<UserSettings, String> {
    let conn = state.0.lock().unwrap();
    db::settings_repo::load(&conn).map_err(ui_error)
}

#[tauri::command]
fn save_settings(state: State<AppState>, settings: UserSettings) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::settings_repo::save(&conn, &settings).map_err(ui_error)
}

// ── Picklists ─────────────────────────────────────────────────────────────────

#[tauri::command]
fn get_all_picklists(state: State<AppState>) -> Result<Vec<PicklistValue>, String> {
    let conn = state.0.lock().unwrap();
    db::picklist_repo::list_all(&conn).map_err(ui_error)
}

#[tauri::command]
fn create_picklist_value(state: State<AppState>, picklist_type: String, label: String) -> Result<PicklistValue, String> {
    let conn = state.0.lock().unwrap();
    let id = db::picklist_repo::insert(&conn, &picklist_type, &label).map_err(ui_error)?;
    // Same as the column defaults: on the Calendar, off the timelines.
    Ok(PicklistValue { id, picklist_type, label, show_on_calendar: true, show_on_timeline: false })
}

#[tauri::command]
fn update_picklist_value(state: State<AppState>, id: i64, label: String) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::picklist_repo::update(&conn, id, &label).map_err(ui_error)
}

#[tauri::command]
fn set_log_type_on_calendar(state: State<AppState>, id: i64, show: bool) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::picklist_repo::set_show_on_calendar(&conn, id, show).map_err(ui_error)
}

#[tauri::command]
fn set_log_type_on_timeline(state: State<AppState>, id: i64, show: bool) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::picklist_repo::set_show_on_timeline(&conn, id, show).map_err(ui_error)
}

#[tauri::command]
fn delete_picklist_value(state: State<AppState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::picklist_repo::delete(&conn, id).map_err(ui_error)
}

#[tauri::command]
fn replace_log_type(state: State<AppState>, from_id: i64, to_id: i64) -> Result<usize, String> {
    let conn = state.0.lock().unwrap();
    db::picklist_repo::replace_log_type(&conn, from_id, to_id).map_err(ui_error)
}

// ── Projects ──────────────────────────────────────────────────────────────

#[tauri::command]
fn get_projects(state: State<AppState>) -> Result<Vec<Project>, String> {
    let conn = state.0.lock().unwrap();
    db::project_repo::list(&conn).map_err(ui_error)
}

#[tauri::command]
fn create_project(state: State<AppState>, mut project: Project) -> Result<Project, String> {
    let conn = state.0.lock().unwrap();
    let id = db::project_repo::insert(&conn, &project).map_err(ui_error)?;
    project.id = id;
    Ok(project)
}

#[tauri::command]
fn update_project(state: State<AppState>, project: Project) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::project_repo::update(&conn, &project).map_err(ui_error)
}

#[tauri::command]
fn delete_project(state: State<AppState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::project_repo::delete(&conn, id).map_err(ui_error)
}

#[tauri::command]
fn clone_project(state: State<AppState>, id: i64, new_title: String) -> Result<i64, String> {
    let conn = state.0.lock().unwrap();
    db::project_repo::clone_tree(&conn, id, &new_title).map_err(ui_error)
}

// ── Project Links ─────────────────────────────────────────────────────────────

#[tauri::command]
fn get_project_links(state: State<AppState>) -> Result<Vec<ProjectLink>, String> {
    let conn = state.0.lock().unwrap();
    db::project_link_repo::list_all(&conn).map_err(ui_error)
}

#[tauri::command]
fn create_project_link(state: State<AppState>, mut link: ProjectLink) -> Result<ProjectLink, String> {
    let conn = state.0.lock().unwrap();
    let id = db::project_link_repo::insert(&conn, &link).map_err(ui_error)?;
    link.id = id;
    Ok(link)
}

#[tauri::command]
fn update_project_link(state: State<AppState>, link: ProjectLink) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::project_link_repo::update(&conn, &link).map_err(ui_error)
}

#[tauri::command]
fn delete_project_link(state: State<AppState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::project_link_repo::delete(&conn, id).map_err(ui_error)
}

// ── Category Value Links ──────────────────────────────────────────────────────

#[tauri::command]
fn get_value_links(state: State<AppState>) -> Result<Vec<ValueLink>, String> {
    let conn = state.0.lock().unwrap();
    db::value_link_repo::list_all(&conn).map_err(ui_error)
}

#[tauri::command]
fn create_value_link(state: State<AppState>, mut link: ValueLink) -> Result<ValueLink, String> {
    let conn = state.0.lock().unwrap();
    let id = db::value_link_repo::insert(&conn, &link).map_err(ui_error)?;
    link.id = id;
    Ok(link)
}

#[tauri::command]
fn update_value_link(state: State<AppState>, link: ValueLink) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::value_link_repo::update(&conn, &link).map_err(ui_error)
}

#[tauri::command]
fn delete_value_link(state: State<AppState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::value_link_repo::delete(&conn, id).map_err(ui_error)
}

// ── People ────────────────────────────────────────────────────────────────────
// A record for the user only: nothing is ever sent to these people.

#[tauri::command]
fn get_people(state: State<AppState>) -> Result<Vec<Person>, String> {
    let conn = state.0.lock().unwrap();
    db::people_repo::list_all(&conn).map_err(ui_error)
}

#[tauri::command]
fn create_person(state: State<AppState>, mut person: Person) -> Result<Person, String> {
    let conn = state.0.lock().unwrap();
    let id = db::people_repo::insert(&conn, &person).map_err(ui_error)?;
    person.id = id;
    Ok(person)
}

#[tauri::command]
fn update_person(state: State<AppState>, person: Person) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::people_repo::update(&conn, &person).map_err(ui_error)
}

#[tauri::command]
fn delete_person(state: State<AppState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::people_repo::delete(&conn, id).map_err(ui_error)
}

// ── Logs ──────────────────────────────────────────────────────────────────────

#[tauri::command]
fn get_logs(state: State<AppState>) -> Result<Vec<Log>, String> {
    let conn = state.0.lock().unwrap();
    db::log_repo::list(&conn).map_err(ui_error)
}

#[tauri::command]
fn create_log(state: State<AppState>, mut log: Log) -> Result<Log, String> {
    let conn = state.0.lock().unwrap();
    log.start_date = Local::now().date_naive().to_string();
    let id = db::log_repo::insert(&conn, &log).map_err(ui_error)?;
    log.id = id;
    Ok(log)
}

#[tauri::command]
fn update_log(state: State<AppState>, mut log: Log) -> Result<Log, String> {
    let conn = state.0.lock().unwrap();
    // Auto-manage closed_date
    if log.is_closed && log.closed_date.is_none() {
        log.closed_date = Some(Local::now().date_naive().to_string());
    } else if !log.is_closed {
        log.closed_date = None;
    }
    db::log_repo::update(&conn, &log).map_err(ui_error)?;
    Ok(log)
}

#[tauri::command]
fn delete_log(state: State<AppState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    db::log_repo::delete(&conn, id).map_err(ui_error)
}

// ── Tray icon: "show with logs hidden" ──────────────────────────────────────
// A left-click on the tray icon asks the page to hide the logs (event below);
// once it has, the page calls `show_main_window` to bring the window forward.
// If the page never answers, the window simply stays where it was — the logs
// are never revealed by this path.

const SHOW_LOGS_HIDDEN_EVENT: &str = "show-logs-hidden";

#[tauri::command]
async fn show_main_window(window: WebviewWindow) -> Result<(), String> {
    // Give the webview a moment to paint the logs-hidden layout before the
    // window comes forward.
    std::thread::sleep(std::time::Duration::from_millis(80));
    window.unminimize().map_err(|e| e.to_string())?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

/// Open a new email draft for the `mailto:` link `url` in the email app chosen
/// in Settings → Email (`app`). Nothing is sent. See `email_draft`.
#[tauri::command]
async fn open_email_draft(app: String, url: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || email_draft::open(&app, &url))
        .await
        .map_err(|e| e.to_string())?
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let quit = MenuItem::with_id(app, "quit", "Quit Note Ledger", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&quit])?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Note Ledger — click to show with logs hidden")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            if event.id.as_ref() == "quit" {
                app.exit(0);
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                let _ = tray.app_handle().emit_to("main", SHOW_LOGS_HIDDEN_EVENT, ());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

// ── App setup ─────────────────────────────────────────────────────────────────

fn open_database() -> Result<Connection, String> {
    let data_dir = dirs_next::data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("note-ledger");
    std::fs::create_dir_all(&data_dir).ok();
    let db_path = data_dir.join("note_ledger.db");

    db::open(db_path.to_str().unwrap()).map_err(|e| {
        // Leave a visible trace next to the DB (a bundled app has no console),
        // then refuse to start — the database has not been touched.
        let note = data_dir.join("STARTUP-ERROR.txt");
        let _ = std::fs::write(&note, format!(
            "Note Ledger refused to start at {}.\n\nReason: {}\n\nYour database has NOT been modified. Fix the issue (e.g. free disk space) and relaunch.\n",
            chrono::Local::now(), e
        ));
        format!("Failed to open database: {}", e)
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Only one Note Ledger may run at a time. This plugin must be registered
        // first: when a second copy is launched, it hands over to the running one
        // (which comes to the front, like a taskbar click) and exits before
        // anything else starts. Plugins initialize before `setup`, so the second
        // copy never opens or migrates the database.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app.manage(AppState(Mutex::new(open_database()?)));
            setup_tray(app)?;
            Ok(())
        })
        // The app is meant to stay running (the tray icon lives with it): the
        // window's close button minimizes instead of quitting. Quit from the
        // tray icon's right-click menu.
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.minimize();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_settings, save_settings,
            get_all_picklists, create_picklist_value, update_picklist_value, set_log_type_on_calendar, set_log_type_on_timeline, delete_picklist_value, replace_log_type,
            get_projects, create_project, update_project, delete_project, clone_project,
            get_project_links, create_project_link, update_project_link, delete_project_link,
            get_value_links, create_value_link, update_value_link, delete_value_link,
            get_people, create_person, update_person, delete_person,
            get_logs, create_log, update_log, delete_log,
            show_main_window,
            open_email_draft,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
