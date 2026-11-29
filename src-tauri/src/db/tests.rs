use super::*;
use crate::models::log::Log;
use crate::models::project::Project;
use crate::models::value_link::ValueLink;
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
    assert_eq!(version, 14);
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
