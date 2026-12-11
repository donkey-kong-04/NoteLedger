use super::*;
use crate::models::log::Log;
use crate::models::project::Project;
use crate::models::value_link::ValueLink;
use crate::models::person::Person;
use rusqlite::Connection;

/// Fresh in-memory DB, fully migrated — mirrors what `open()` produces.
fn mem() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    schema::migrate(&conn).unwrap();
    conn
}

fn project(title: &str) -> Project {
    Project {
        id: 0,
        title: title.into(),
        description: String::new(),
        parent_id: None,
        is_closed: false,
        is_template: false,
        date: "2026-01-01".into(),
        start_date: None,
        end_date: None,
        category1_ids: vec![],
        category2_ids: vec![],
        category3_ids: vec![],
        category4_ids: vec![],
        person_ids: vec![],
    }
}

fn log(project_id: i64) -> Log {
    Log {
        id: 0,
        type_id: 1, // seeded "Task" log type
        title: "T".into(),
        description: "d".into(),
        closed_description: String::new(),
        start_date: "2026-01-01".into(),
        due_date: None,
        is_closed: false,
        closed_date: None,
        project_id,
        category1_ids: vec![],
        category2_ids: vec![],
        category3_ids: vec![],
        category4_ids: vec![],
        person_ids: vec![],
    }
}

#[test]
fn fresh_migration_reaches_latest_with_seeds() {
    let conn = mem();
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, schema::LATEST_VERSION);

    let log_types = picklist_repo::list(&conn, "log_type").unwrap();
    let labels: Vec<&str> = log_types.iter().map(|v| v.label.as_str()).collect();
    assert_eq!(labels, vec!["Task", "Decision", "Event"]);
}

#[test]
fn log_categories_round_trip_and_replace_on_update() {
    let conn = mem();
    let pid = project_repo::insert(&conn, &project("P")).unwrap();
    let a = picklist_repo::insert(&conn, "category_1", "A").unwrap();
    let b = picklist_repo::insert(&conn, "category_1", "B").unwrap();
    let c = picklist_repo::insert(&conn, "category_1", "C").unwrap();

    let mut l = log(pid);
    l.category1_ids = vec![a];
    let id = log_repo::insert(&conn, &l).unwrap();

    let loaded = log_repo::list(&conn).unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].category1_ids, vec![a]);

    // Update replaces the category set rather than appending.
    let mut updated = loaded[0].clone();
    updated.id = id;
    updated.category1_ids = vec![b, c];
    log_repo::update(&conn, &updated).unwrap();

    let reloaded = log_repo::list(&conn).unwrap();
    assert_eq!(reloaded[0].category1_ids, vec![b, c]);
}

#[test]
fn deleting_project_with_logs_is_blocked() {
    let conn = mem();
    let pid = project_repo::insert(&conn, &project("Work")).unwrap();
    log_repo::insert(&conn, &log(pid)).unwrap();

    assert!(
        project_repo::delete(&conn, pid).is_err(),
        "a project that still contains logs must not be deletable"
    );

    // Both the project and its log are untouched.
    let still_there: i64 = conn
        .query_row("SELECT COUNT(*) FROM projects WHERE id = ?1", [pid], |r| r.get(0))
        .unwrap();
    assert_eq!(still_there, 1);
    assert_eq!(log_repo::list(&conn).unwrap().len(), 1);
}

#[test]
fn deleting_project_with_no_logs_succeeds() {
    let conn = mem();
    let pid = project_repo::insert(&conn, &project("Empty")).unwrap();
    project_repo::delete(&conn, pid).unwrap();
    // No stray "Others" project created when there was nothing to reassign.
    let others: i64 = conn
        .query_row("SELECT COUNT(*) FROM projects WHERE title = 'Others'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(others, 0);
}

#[test]
fn picklist_value_used_by_project_cannot_be_deleted() {
    let conn = mem();
    let cat = picklist_repo::insert(&conn, "category_1", "X").unwrap();
    let mut p = project("P");
    p.category1_ids = vec![cat];
    project_repo::insert(&conn, &p).unwrap();

    assert!(
        picklist_repo::delete(&conn, cat).is_err(),
        "value attached to a project must be protected from deletion"
    );
}

#[test]
fn log_type_assigned_to_a_log_cannot_be_deleted() {
    let conn = mem();
    let pid = project_repo::insert(&conn, &project("P")).unwrap();
    let mut l = log(pid);
    l.type_id = 1; // seeded "Task" log type
    log_repo::insert(&conn, &l).unwrap();

    assert!(
        picklist_repo::delete(&conn, 1).is_err(),
        "a log type in use by a log must be protected from deletion"
    );
}

#[test]
fn replace_log_type_moves_open_and_closed_logs_then_deletes_old_type() {
    let conn = mem();
    let pid = project_repo::insert(&conn, &project("P")).unwrap();
    let old = picklist_repo::insert(&conn, "log_type", "Old").unwrap();
    let new = picklist_repo::insert(&conn, "log_type", "New").unwrap();

    let mut open = log(pid);
    open.type_id = old;
    log_repo::insert(&conn, &open).unwrap();
    let mut closed = log(pid);
    closed.type_id = old;
    closed.is_closed = true;
    closed.closed_date = Some("2026-01-02".into());
    log_repo::insert(&conn, &closed).unwrap();
    let untouched = log_repo::insert(&conn, &log(pid)).unwrap(); // type 1 (Task)

    assert_eq!(picklist_repo::replace_log_type(&conn, old, new).unwrap(), 2);

    let logs = log_repo::list(&conn).unwrap();
    assert_eq!(logs.iter().filter(|l| l.type_id == new).count(), 2);
    assert_eq!(logs.iter().find(|l| l.id == untouched).unwrap().type_id, 1);
    assert!(picklist_repo::list(&conn, "log_type").unwrap().iter().all(|v| v.id != old));
}

#[test]
fn replace_log_type_rejects_self_and_non_log_type_targets() {
    let conn = mem();
    let cat = picklist_repo::insert(&conn, "category_1", "Cat").unwrap();
    assert!(picklist_repo::replace_log_type(&conn, 1, 1).is_err());
    assert!(picklist_repo::replace_log_type(&conn, 1, cat).is_err());
    assert!(picklist_repo::replace_log_type(&conn, 1, 9999).is_err());
    // nothing was deleted
    assert!(picklist_repo::list(&conn, "log_type").unwrap().iter().any(|v| v.id == 1));
}

#[test]
fn unused_picklist_value_can_be_deleted() {
    let conn = mem();
    let cat = picklist_repo::insert(&conn, "category_2", "Unused").unwrap();
    assert!(picklist_repo::delete(&conn, cat).is_ok());
}

#[test]
fn clone_tree_deep_copies_everything_independently() {
    let conn = mem();

    // Template root with a category, a link, a log, and a child with a log
    let mut root = project("Template");
    root.is_template = true;
    root.category1_ids = vec![picklist_repo::insert(&conn, "category_1", "Cat").unwrap()];
    let root_id = project_repo::insert(&conn, &root).unwrap();

    let mut child = project("Child");
    child.parent_id = Some(root_id);
    let child_id = project_repo::insert(&conn, &child).unwrap();

    log_repo::insert(&conn, &log(root_id)).unwrap();
    log_repo::insert(&conn, &log(child_id)).unwrap();
    conn.execute(
        "INSERT INTO project_links (project_id, label, url) VALUES (?1, 'L', 'https://x')",
        rusqlite::params![root_id],
    ).unwrap();

    let new_id = project_repo::clone_tree(&conn, root_id, "Cloned").unwrap();
    let projects = project_repo::list(&conn).unwrap();

    let new_root = projects.iter().find(|p| p.id == new_id).unwrap();
    assert_eq!(new_root.title, "Cloned");
    assert!(!new_root.is_template, "clones must not be templates");
    assert_eq!(new_root.category1_ids.len(), 1, "categories are copied");

    let new_child = projects.iter().find(|p| p.parent_id == Some(new_id)).unwrap();
    assert_eq!(new_child.title, "Child");
    assert!(!new_child.is_template);

    let logs = log_repo::list(&conn).unwrap();
    assert_eq!(logs.iter().filter(|l| l.project_id == new_id).count(), 1, "root log copied");
    assert_eq!(logs.iter().filter(|l| l.project_id == new_child.id).count(), 1, "child log copied");

    let links: i64 = conn.query_row(
        "SELECT COUNT(*) FROM project_links WHERE project_id = ?1",
        rusqlite::params![new_id], |r| r.get(0),
    ).unwrap();
    assert_eq!(links, 1, "links are copied");

    // Independence: editing the template does not touch the clone
    let mut tpl = projects.iter().find(|p| p.id == root_id).unwrap().clone();
    tpl.title = "Template renamed".into();
    project_repo::update(&conn, &tpl).unwrap();
    let after = project_repo::list(&conn).unwrap();
    assert_eq!(after.iter().find(|p| p.id == new_id).unwrap().title, "Cloned");
}

#[test]
fn sub_project_inherits_template_flag() {
    let conn = mem();
    let mut root = project("Tpl");
    root.is_template = true;
    let root_id = project_repo::insert(&conn, &root).unwrap();

    let mut child = project("Sub");
    child.parent_id = Some(root_id);
    child.is_template = false; // frontend may not set it — must inherit anyway
    let child_id = project_repo::insert(&conn, &child).unwrap();

    let projects = project_repo::list(&conn).unwrap();
    assert!(projects.iter().find(|p| p.id == child_id).unwrap().is_template);
}

#[test]
fn clone_tree_shifts_dates_to_today() {
    let conn = mem();
    let today = chrono::NaiveDate::from_ymd_opt(2026, 7, 4).unwrap();

    // Template: project started 2026-05-01, ends 2026-08-01 (3 months planned).
    // Logs due 2026-06-01 (earliest, in a child), 2026-06-04, 2026-06-07.
    // Project dates: root 2026-05-10, child a week later.
    let mut root = project("Tpl");
    root.is_template = true;
    root.date = "2026-05-10".into();
    root.start_date = Some("2026-05-01".into());
    root.end_date = Some("2026-08-01".into());
    let root_id = project_repo::insert(&conn, &root).unwrap();

    let mut child = project("Child");
    child.parent_id = Some(root_id);
    child.date = "2026-05-17".into();
    let child_id = project_repo::insert(&conn, &child).unwrap();

    let mut l1 = log(child_id); l1.due_date = Some("2026-06-01".into());
    let mut l2 = log(root_id);  l2.due_date = Some("2026-06-04".into());
    let mut l3 = log(root_id);  l3.due_date = Some("2026-06-07".into());
    let mut l4 = log(root_id);  l4.due_date = None; // no due date stays empty
    for l in [&l1, &l2, &l3, &l4] { log_repo::insert(&conn, l).unwrap(); }

    let new_id = project_repo::clone_tree_at(&conn, root_id, "Cloned", today).unwrap();

    let projects = project_repo::list(&conn).unwrap();
    let new_root = projects.iter().find(|p| p.id == new_id).unwrap();
    // Start moves to today; end keeps the original 92-day distance from start.
    assert_eq!(new_root.start_date.as_deref(), Some("2026-07-04"));
    assert_eq!(new_root.end_date.as_deref(), Some("2026-10-04"));

    let new_child = projects.iter().find(|p| p.parent_id == Some(new_id)).unwrap();
    // Root date → today; the child keeps its one-week distance.
    assert_eq!(new_root.date, "2026-07-04");
    assert_eq!(new_child.date, "2026-07-11");

    let logs = log_repo::list(&conn).unwrap();
    let cloned: Vec<&crate::models::log::Log> = logs.iter()
        .filter(|l| l.project_id == new_id || l.project_id == new_child.id)
        .collect();

    // Earliest (06-01) → today (07-04); the others keep their +3/+6 day distance.
    let mut dues: Vec<Option<&str>> = cloned.iter().map(|l| l.due_date.as_deref()).collect();
    dues.sort();
    assert_eq!(dues, vec![None, Some("2026-07-04"), Some("2026-07-07"), Some("2026-07-10")]);

    // "Open since" resets: every cloned log starts today.
    assert!(cloned.iter().all(|l| l.start_date == "2026-07-04"));

    // Template dates untouched.
    let tpl = projects.iter().find(|p| p.id == root_id).unwrap();
    assert_eq!(tpl.start_date.as_deref(), Some("2026-05-01"));
    assert_eq!(tpl.date, "2026-05-10");
}

#[test]
fn project_date_defaults_to_today_on_insert_and_is_required_on_update() {
    let conn = mem();
    let mut p = project("No date");
    p.date = String::new();
    let id = project_repo::insert(&conn, &p).unwrap();

    let today = chrono::Local::now().date_naive().to_string();
    let mut saved = project_repo::list(&conn).unwrap().into_iter().find(|x| x.id == id).unwrap();
    assert_eq!(saved.date, today);

    saved.date = "  ".into();
    assert!(project_repo::update(&conn, &saved).is_err(), "a project can't lose its date");
    saved.date = "2026-12-01".into();
    project_repo::update(&conn, &saved).unwrap();
    let reloaded = project_repo::list(&conn).unwrap().into_iter().find(|x| x.id == id).unwrap();
    assert_eq!(reloaded.date, "2026-12-01");
}

#[test]
fn migration_v12_backfills_project_dates() {
    let conn = mem();
    // Earliest open deadline wins (closed and undated logs are ignored).
    let with_logs = project_repo::insert(&conn, &project("Logs")).unwrap();
    let mut a = log(with_logs); a.due_date = Some("2026-03-10".into());
    let mut b = log(with_logs); b.due_date = Some("2026-03-05".into());
    let mut closed = log(with_logs); closed.due_date = Some("2026-01-01".into()); closed.is_closed = true;
    let undated = log(with_logs);
    for l in [&a, &b, &closed, &undated] { log_repo::insert(&conn, l).unwrap(); }
    // No open deadline → start date.
    let mut started = project("Started");
    started.start_date = Some("2026-02-02".into());
    let started_id = project_repo::insert(&conn, &started).unwrap();
    // Neither → today.
    let bare_id = project_repo::insert(&conn, &project("Bare")).unwrap();

    // Roll the DB back to v11 (no date column) and migrate again.
    conn.execute_batch("ALTER TABLE projects DROP COLUMN date; PRAGMA user_version = 11;").unwrap();
    schema::migrate(&conn).unwrap();

    let today = chrono::Local::now().date_naive().to_string();
    let projects = project_repo::list(&conn).unwrap();
    let date_of = |id: i64| projects.iter().find(|p| p.id == id).unwrap().date.clone();
    assert_eq!(date_of(with_logs), "2026-03-05");
    assert_eq!(date_of(started_id), "2026-02-02");
    assert_eq!(date_of(bare_id), today);
}

fn value_link(value_id: i64, label: &str) -> ValueLink {
    ValueLink { id: 0, value_id, label: label.into(), url: "https://example.com".into() }
}

#[test]
fn value_links_round_trip() {
    let conn = mem();
    let sap = picklist_repo::insert(&conn, "category_2", "SAP").unwrap();
    let id = value_link_repo::insert(&conn, &value_link(sap, "Wiki")).unwrap();

    let links = value_link_repo::list_all(&conn).unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!((links[0].id, links[0].value_id, links[0].label.as_str()), (id, sap, "Wiki"));

    let mut edited = links[0].clone();
    edited.label = "Wiki (prod)".into();
    edited.url = "https://wiki.example.com".into();
    value_link_repo::update(&conn, &edited).unwrap();
    let reloaded = value_link_repo::list_all(&conn).unwrap();
    assert_eq!(reloaded[0].label, "Wiki (prod)");
    assert_eq!(reloaded[0].url, "https://wiki.example.com");

    value_link_repo::delete(&conn, id).unwrap();
    assert!(value_link_repo::list_all(&conn).unwrap().is_empty());
}

#[test]
fn value_links_only_attach_to_category_values_and_need_label_and_url() {
    let conn = mem();
    let cat = picklist_repo::insert(&conn, "category_1", "Acme").unwrap();
    assert!(value_link_repo::insert(&conn, &value_link(1, "On a log type")).is_err(), "log types can't carry links");
    assert!(value_link_repo::insert(&conn, &value_link(9999, "Missing value")).is_err());
    assert!(value_link_repo::insert(&conn, &value_link(cat, "  ")).is_err(), "label required");
    let mut no_url = value_link(cat, "No URL");
    no_url.url = " ".into();
    assert!(value_link_repo::insert(&conn, &no_url).is_err(), "URL required");
    assert!(value_link_repo::list_all(&conn).unwrap().is_empty());

    let id = value_link_repo::insert(&conn, &value_link(cat, "Ok")).unwrap();
    let mut blank = value_link(cat, "");
    blank.id = id;
    assert!(value_link_repo::update(&conn, &blank).is_err(), "an update can't blank the label");
    assert_eq!(value_link_repo::list_all(&conn).unwrap()[0].label, "Ok");
}

#[test]
fn category_value_with_links_cannot_be_deleted() {
    let conn = mem();
    let cat = picklist_repo::insert(&conn, "category_3", "Linked").unwrap();
    let link_id = value_link_repo::insert(&conn, &value_link(cat, "Doc")).unwrap();

    let err = picklist_repo::delete(&conn, cat).unwrap_err().to_string();
    assert!(err.contains("1 link(s)"), "unexpected message: {err}");
    // The foreign key backs the check up for any other delete path.
    assert!(conn.execute("DELETE FROM user_customizable_input WHERE id = ?1", [cat]).is_err());
    assert_eq!(value_link_repo::list_all(&conn).unwrap().len(), 1, "the link survives");

    // Once its links are gone, the (unused) value can be deleted.
    value_link_repo::delete(&conn, link_id).unwrap();
    picklist_repo::delete(&conn, cat).unwrap();
}

#[test]
fn migration_v13_adds_value_links_to_a_v12_db() {
    let conn = mem();
    conn.execute_batch("DROP TABLE category_value_links; PRAGMA user_version = 12;").unwrap();
    schema::migrate(&conn).unwrap();
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, schema::LATEST_VERSION);
    let cat = picklist_repo::insert(&conn, "category_4", "V").unwrap();
    value_link_repo::insert(&conn, &value_link(cat, "L")).unwrap();
    assert_eq!(value_link_repo::list_all(&conn).unwrap().len(), 1);
}

#[test]
fn migration_v14_turns_calendar_display_on_for_existing_log_types() {
    let conn = mem();
    let custom = picklist_repo::insert(&conn, "log_type", "Custom").unwrap();
    // Rebuild the v13 table (no show_on_calendar column) with the same rows.
    conn.execute_batch("
        PRAGMA foreign_keys = OFF;
        CREATE TABLE uci_old (id INTEGER PRIMARY KEY AUTOINCREMENT, type TEXT NOT NULL, label TEXT NOT NULL);
        INSERT INTO uci_old (id, type, label) SELECT id, type, label FROM user_customizable_input;
        DROP TABLE user_customizable_input;
        ALTER TABLE uci_old RENAME TO user_customizable_input;
        PRAGMA foreign_keys = ON;
        PRAGMA user_version = 13;
    ").unwrap();
    schema::migrate(&conn).unwrap();
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, schema::LATEST_VERSION);
    let types = picklist_repo::list(&conn, "log_type").unwrap();
    assert!(types.iter().any(|v| v.id == custom));
    assert!(types.iter().all(|v| v.show_on_calendar), "existing types stay on the calendar");
}

#[test]
fn log_type_calendar_display_can_be_toggled() {
    let conn = mem();
    let t = picklist_repo::insert(&conn, "log_type", "Note").unwrap();
    let get = |conn: &Connection| picklist_repo::list(conn, "log_type").unwrap()
        .into_iter().find(|v| v.id == t).unwrap().show_on_calendar;
    assert!(get(&conn), "new log types show on the calendar");
    picklist_repo::set_show_on_calendar(&conn, t, false).unwrap();
    assert!(!get(&conn));
    picklist_repo::set_show_on_calendar(&conn, t, true).unwrap();
    assert!(get(&conn));

    // Category values are not affected.
    let cat = picklist_repo::insert(&conn, "category_1", "C").unwrap();
    picklist_repo::set_show_on_calendar(&conn, cat, false).unwrap();
    assert!(picklist_repo::list(&conn, "category_1").unwrap()[0].show_on_calendar);
}

#[test]
fn fresh_db_puts_only_the_event_type_on_the_timeline() {
    let conn = mem();
    let types = picklist_repo::list(&conn, "log_type").unwrap();
    let on: Vec<&str> = types.iter().filter(|v| v.show_on_timeline).map(|v| v.label.as_str()).collect();
    assert_eq!(on, vec!["Event"]);
}

#[test]
fn migration_v18_ticks_event_types_for_the_timeline() {
    let conn = mem();
    let plural = picklist_repo::insert(&conn, "log_type", "  events ").unwrap();
    let custom = picklist_repo::insert(&conn, "log_type", "Milestone").unwrap();
    let cat = picklist_repo::insert(&conn, "category_1", "Event").unwrap();
    // Rebuild the v17 table (no show_on_timeline column) with the same rows.
    conn.execute_batch("
        PRAGMA foreign_keys = OFF;
        CREATE TABLE uci_old (id INTEGER PRIMARY KEY AUTOINCREMENT, type TEXT NOT NULL, label TEXT NOT NULL,
            show_on_calendar BOOLEAN NOT NULL DEFAULT 1);
        INSERT INTO uci_old (id, type, label, show_on_calendar)
            SELECT id, type, label, show_on_calendar FROM user_customizable_input;
        DROP TABLE user_customizable_input;
        ALTER TABLE uci_old RENAME TO user_customizable_input;
        PRAGMA foreign_keys = ON;
        PRAGMA user_version = 17;
    ").unwrap();
    schema::migrate(&conn).unwrap();
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, schema::LATEST_VERSION);
    let types = picklist_repo::list(&conn, "log_type").unwrap();
    let on = |id: i64| types.iter().find(|v| v.id == id).unwrap().show_on_timeline;
    let event = types.iter().find(|v| v.label == "Event").unwrap().id;
    assert!(on(event), "the Event type goes on the timeline");
    assert!(on(plural), "so does a type named \"events\" (any case, spaces trimmed)");
    assert!(!on(custom), "other types stay off");
    assert!(types.iter().filter(|v| v.label == "Task" || v.label == "Decision").all(|v| !v.show_on_timeline));
    let cats = picklist_repo::list(&conn, "category_1").unwrap();
    assert!(!cats.iter().find(|v| v.id == cat).unwrap().show_on_timeline, "category values are left alone");
}

#[test]
fn log_type_timeline_display_can_be_toggled() {
    let conn = mem();
    let t = picklist_repo::insert(&conn, "log_type", "Milestone").unwrap();
    let get = |conn: &Connection| picklist_repo::list(conn, "log_type").unwrap()
        .into_iter().find(|v| v.id == t).unwrap().show_on_timeline;
    assert!(!get(&conn), "new log types start off the timeline");
    picklist_repo::set_show_on_timeline(&conn, t, true).unwrap();
    assert!(get(&conn));
    picklist_repo::set_show_on_timeline(&conn, t, false).unwrap();
    assert!(!get(&conn));

    // Category values are not affected.
    let cat = picklist_repo::insert(&conn, "category_1", "C").unwrap();
    picklist_repo::set_show_on_timeline(&conn, cat, true).unwrap();
    assert!(!picklist_repo::list(&conn, "category_1").unwrap()[0].show_on_timeline);
}

// ── People ────────────────────────────────────────────────────────────────────

fn person(name: &str, position: &str) -> Person {
    Person { id: 0, name: name.into(), email: format!("{}@example.com", name.to_lowercase()), position: position.into(), is_me: false }
}

fn people_of(conn: &Connection, project_id: i64) -> Vec<i64> {
    project_repo::list(conn).unwrap().into_iter().find(|p| p.id == project_id).unwrap().person_ids
}

#[test]
fn person_needs_a_name_and_is_stored_trimmed() {
    let conn = mem();
    assert!(people_repo::insert(&conn, &person("   ", "Dev")).is_err());

    let mut p = person("  Alice  ", "  Developer ");
    p.email = " alice@example.com ".into();
    let id = people_repo::insert(&conn, &p).unwrap();
    let stored = people_repo::list_all(&conn).unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].id, id);
    assert_eq!(stored[0].name, "Alice");
    assert_eq!(stored[0].email, "alice@example.com");
    assert_eq!(stored[0].position, "Developer");

    let mut renamed = stored[0].clone();
    renamed.name = " ".into();
    assert!(people_repo::update(&conn, &renamed).is_err(), "an update can't empty the name");
}

#[test]
fn people_are_listed_a_to_z_ignoring_case() {
    let conn = mem();
    for name in ["bob", "Alice", "charlie"] {
        people_repo::insert(&conn, &person(name, "")).unwrap();
    }
    let names: Vec<String> = people_repo::list_all(&conn).unwrap().into_iter().map(|p| p.name).collect();
    assert_eq!(names, vec!["Alice", "bob", "charlie"]);
}

#[test]
fn project_people_round_trip_and_replace_on_update() {
    let conn = mem();
    let alice = people_repo::insert(&conn, &person("Alice", "Developer")).unwrap();
    let bob = people_repo::insert(&conn, &person("Bob", "PM")).unwrap();

    let mut p = project("P");
    // A person listed twice is added once.
    p.person_ids = vec![bob, alice, bob];
    let pid = project_repo::insert(&conn, &p).unwrap();
    assert_eq!(people_of(&conn, pid), vec![alice, bob]);

    let mut saved = project_repo::list(&conn).unwrap().into_iter().find(|x| x.id == pid).unwrap();
    saved.person_ids = vec![bob];
    project_repo::update(&conn, &saved).unwrap();
    assert_eq!(people_of(&conn, pid), vec![bob]);

    saved.person_ids = vec![bob, alice];
    project_repo::update(&conn, &saved).unwrap();
    assert_eq!(people_of(&conn, pid), vec![alice, bob]);
}

#[test]
fn unknown_person_rejects_the_whole_project_save() {
    let conn = mem();
    let mut p = project("P");
    p.person_ids = vec![999];
    assert!(project_repo::insert(&conn, &p).is_err());
    assert!(project_repo::list(&conn).unwrap().is_empty(), "nothing is saved");

    let mut log_with_ghost = log(project_repo::insert(&conn, &project("Q")).unwrap());
    log_with_ghost.person_ids = vec![999];
    assert!(log_repo::insert(&conn, &log_with_ghost).is_err());
    assert!(log_repo::list(&conn).unwrap().is_empty(), "nothing is saved");
}

#[test]
fn log_assignees_round_trip_and_replace_on_update() {
    let conn = mem();
    let pid = project_repo::insert(&conn, &project("P")).unwrap();
    let alice = people_repo::insert(&conn, &person("Alice", "")).unwrap();
    let bob = people_repo::insert(&conn, &person("Bob", "")).unwrap();

    let mut l = log(pid);
    l.person_ids = vec![bob, alice, bob];
    let lid = log_repo::insert(&conn, &l).unwrap();
    let loaded = log_repo::list(&conn).unwrap();
    assert_eq!(loaded[0].person_ids, vec![alice, bob]);

    let mut updated = loaded[0].clone();
    updated.person_ids = vec![bob];
    log_repo::update(&conn, &updated).unwrap();
    assert_eq!(log_repo::list(&conn).unwrap()[0].person_ids, vec![bob]);

    // Deleting the log removes its assignments (and frees Bob for deletion).
    log_repo::delete(&conn, lid).unwrap();
    let left: i64 = conn.query_row("SELECT COUNT(*) FROM log_people", [], |r| r.get(0)).unwrap();
    assert_eq!(left, 0);
    people_repo::delete(&conn, bob).unwrap();
}

#[test]
fn person_on_a_project_or_a_log_cannot_be_deleted() {
    let conn = mem();
    let alice = people_repo::insert(&conn, &person("Alice", "Dev")).unwrap();
    let mut p = project("P");
    p.person_ids = vec![alice];
    let pid = project_repo::insert(&conn, &p).unwrap();
    let mut l = log(pid);
    l.person_ids = vec![alice];
    log_repo::insert(&conn, &l).unwrap();

    let err = people_repo::delete(&conn, alice).unwrap_err().to_string();
    assert!(err.contains("on 1 project and assigned to 1 log"), "{}", err);
    assert_eq!(people_repo::list_all(&conn).unwrap().len(), 1);

    // Off the log, still on the project: still blocked.
    let mut saved = log_repo::list(&conn).unwrap()[0].clone();
    saved.person_ids = vec![];
    log_repo::update(&conn, &saved).unwrap();
    let err = people_repo::delete(&conn, alice).unwrap_err().to_string();
    assert!(err.contains("on 1 project") && !err.contains("log"), "{}", err);

    // Off the project too: can be deleted.
    let mut proj = project_repo::list(&conn).unwrap()[0].clone();
    proj.person_ids = vec![];
    project_repo::update(&conn, &proj).unwrap();
    people_repo::delete(&conn, alice).unwrap();
    assert!(people_repo::list_all(&conn).unwrap().is_empty());
}

#[test]
fn deleting_an_empty_project_removes_its_people() {
    let conn = mem();
    let alice = people_repo::insert(&conn, &person("Alice", "Dev")).unwrap();
    let mut p = project("Empty");
    p.person_ids = vec![alice];
    let pid = project_repo::insert(&conn, &p).unwrap();
    project_repo::delete(&conn, pid).unwrap();
    let left: i64 = conn.query_row("SELECT COUNT(*) FROM project_people", [], |r| r.get(0)).unwrap();
    assert_eq!(left, 0);
    people_repo::delete(&conn, alice).unwrap();
}

#[test]
fn clone_copies_project_people_and_log_assignees() {
    let conn = mem();
    let alice = people_repo::insert(&conn, &person("Alice", "Developer")).unwrap();
    let bob = people_repo::insert(&conn, &person("Bob", "PM")).unwrap();

    let mut tpl = project("Template");
    tpl.is_template = true;
    tpl.person_ids = vec![alice];
    let tpl_id = project_repo::insert(&conn, &tpl).unwrap();
    let mut child = project("Child");
    child.parent_id = Some(tpl_id);
    child.person_ids = vec![bob];
    let child_id = project_repo::insert(&conn, &child).unwrap();
    let mut l = log(child_id);
    l.person_ids = vec![alice, bob];
    log_repo::insert(&conn, &l).unwrap();

    let day = chrono::NaiveDate::from_ymd_opt(2026, 3, 10).unwrap();
    let new_id = project_repo::clone_tree_at(&conn, tpl_id, "Copy", day).unwrap();
    let projects = project_repo::list(&conn).unwrap();

    let root = projects.iter().find(|p| p.id == new_id).unwrap();
    assert_eq!(root.person_ids, vec![alice]);
    let new_child = projects.iter().find(|p| p.parent_id == Some(new_id)).unwrap();
    assert_eq!(new_child.person_ids, vec![bob]);

    let copied_log = log_repo::list(&conn).unwrap().into_iter().find(|l| l.project_id == new_child.id).unwrap();
    assert_eq!(copied_log.person_ids, vec![alice, bob], "assignees are copied");
    assert_eq!(people_of(&conn, tpl_id), vec![alice], "the template keeps its people");
}

#[test]
fn migration_v15_adds_people_to_a_v14_db() {
    let conn = mem();
    conn.execute_batch("
        DROP TABLE log_people; DROP TABLE project_people; DROP TABLE people;
        PRAGMA user_version = 14;
    ").unwrap();
    schema::migrate(&conn).unwrap();
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, schema::LATEST_VERSION);
    let alice = people_repo::insert(&conn, &person("Alice", "Dev")).unwrap();
    let mut p = project("P");
    p.person_ids = vec![alice];
    let pid = project_repo::insert(&conn, &p).unwrap();
    assert_eq!(people_of(&conn, pid), vec![alice]);
}

#[test]
fn migration_v16_drops_the_position_snapshot_and_keeps_project_people() {
    let conn = mem();
    let alice = people_repo::insert(&conn, &person("Alice", "Lead")).unwrap();
    let pid = project_repo::insert(&conn, &project("P")).unwrap();
    // Rebuild project_people as v15 had it, with a snapshot row.
    conn.execute_batch("
        DROP TABLE project_people;
        CREATE TABLE project_people (
            project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
            person_id  INTEGER NOT NULL REFERENCES people(id),
            position   TEXT NOT NULL DEFAULT '',
            added_date TEXT NOT NULL,
            PRIMARY KEY (project_id, person_id)
        );
        CREATE INDEX idx_project_people_person ON project_people(person_id);
        PRAGMA user_version = 15;
    ").unwrap();
    conn.execute(
        "INSERT INTO project_people (project_id, person_id, position, added_date) VALUES (?1, ?2, 'Developer', '2025-01-01')",
        rusqlite::params![pid, alice],
    ).unwrap();

    schema::migrate(&conn).unwrap();
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, schema::LATEST_VERSION);
    let cols: Vec<String> = conn.prepare("SELECT name FROM pragma_table_info('project_people')").unwrap()
        .query_map([], |r| r.get(0)).unwrap().map(|c| c.unwrap()).collect();
    assert_eq!(cols, vec!["project_id", "person_id"]);
    assert_eq!(people_of(&conn, pid), vec![alice], "membership survives the migration");
}

#[test]
fn only_one_person_is_me_and_is_listed_first() {
    let conn = mem();
    let alice = people_repo::insert(&conn, &person("Alice", "")).unwrap();
    people_repo::insert(&conn, &Person { is_me: true, ..person("Zoe", "") }).unwrap();
    let names = |conn: &Connection| -> Vec<(String, bool)> {
        people_repo::list_all(conn).unwrap().into_iter().map(|p| (p.name, p.is_me)).collect()
    };
    assert_eq!(names(&conn), vec![("Zoe".into(), true), ("Alice".into(), false)], "me first, then A-Z");

    // Saving Alice as me takes it off Zoe.
    people_repo::update(&conn, &Person { id: alice, is_me: true, ..person("Alice", "") }).unwrap();
    assert_eq!(names(&conn), vec![("Alice".into(), true), ("Zoe".into(), false)]);

    // A new person saved as me takes it too.
    let bob = people_repo::insert(&conn, &Person { is_me: true, ..person("Bob", "") }).unwrap();
    let me: Vec<i64> = people_repo::list_all(&conn).unwrap().into_iter().filter(|p| p.is_me).map(|p| p.id).collect();
    assert_eq!(me, vec![bob]);

    // Unticking leaves nobody as me; the index refuses two at the database level.
    people_repo::update(&conn, &Person { id: bob, ..person("Bob", "") }).unwrap();
    assert!(people_repo::list_all(&conn).unwrap().iter().all(|p| !p.is_me));
    assert!(conn.execute("UPDATE people SET is_me = 1", []).is_err());
}

#[test]
fn migration_v17_adds_is_me_to_a_v16_db() {
    let conn = mem();
    let alice = people_repo::insert(&conn, &person("Alice", "Dev")).unwrap();
    // Rebuild the v16 people table (no is_me column) with the same rows.
    conn.execute_batch("
        PRAGMA foreign_keys = OFF;
        DROP INDEX idx_people_one_me;
        CREATE TABLE people_old (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL,
            email TEXT NOT NULL DEFAULT '', position TEXT NOT NULL DEFAULT '');
        INSERT INTO people_old (id, name, email, position) SELECT id, name, email, position FROM people;
        DROP TABLE people;
        ALTER TABLE people_old RENAME TO people;
        PRAGMA foreign_keys = ON;
        PRAGMA user_version = 16;
    ").unwrap();
    schema::migrate(&conn).unwrap();
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, schema::LATEST_VERSION);
    let all = people_repo::list_all(&conn).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].id, alice);
    assert!(!all[0].is_me, "nobody is me until the user says so");
    assert!(conn.execute("UPDATE people SET is_me = 1 WHERE id = ?1", [alice]).is_ok());
}
