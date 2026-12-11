use rusqlite::{Connection, Result, params};
use crate::models::picklist::PicklistValue;

pub fn list(conn: &Connection, picklist_type: &str) -> Result<Vec<PicklistValue>> {
    let mut stmt = conn.prepare(
        "SELECT id, type, label, show_on_calendar, show_on_timeline FROM user_customizable_input WHERE type = ?1 ORDER BY id"
    )?;
    let rows = stmt.query_map(params![picklist_type], |row| {
        Ok(PicklistValue {
            id: row.get(0)?,
            picklist_type: row.get(1)?,
            label: row.get(2)?,
            show_on_calendar: row.get(3)?,
            show_on_timeline: row.get(4)?,
        })
    })?;
    rows.collect()
}

pub fn list_all(conn: &Connection) -> Result<Vec<PicklistValue>> {
    let mut stmt = conn.prepare(
        "SELECT id, type, label, show_on_calendar, show_on_timeline FROM user_customizable_input ORDER BY type, id"
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(PicklistValue {
            id: row.get(0)?,
            picklist_type: row.get(1)?,
            label: row.get(2)?,
            show_on_calendar: row.get(3)?,
            show_on_timeline: row.get(4)?,
        })
    })?;
    rows.collect()
}

pub fn insert(conn: &Connection, picklist_type: &str, label: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO user_customizable_input (type, label) VALUES (?1, ?2)",
        params![picklist_type, label],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, label: &str) -> Result<()> {
    conn.execute(
        "UPDATE user_customizable_input SET label = ?1 WHERE id = ?2",
        params![label, id],
    )?;
    Ok(())
}

pub fn set_show_on_calendar(conn: &Connection, id: i64, show: bool) -> Result<()> {
    conn.execute(
        "UPDATE user_customizable_input SET show_on_calendar = ?1 WHERE id = ?2 AND type = 'log_type'",
        params![show, id],
    )?;
    Ok(())
}

pub fn set_show_on_timeline(conn: &Connection, id: i64, show: bool) -> Result<()> {
    conn.execute(
        "UPDATE user_customizable_input SET show_on_timeline = ?1 WHERE id = ?2 AND type = 'log_type'",
        params![show, id],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    let in_use: i64 = conn.query_row(
        "SELECT
            (SELECT COUNT(*) FROM logs WHERE type_id = ?1)
          + (SELECT COUNT(*) FROM log_category_1 WHERE value_id = ?1)
          + (SELECT COUNT(*) FROM log_category_2 WHERE value_id = ?1)
          + (SELECT COUNT(*) FROM log_category_3 WHERE value_id = ?1)
          + (SELECT COUNT(*) FROM log_category_4 WHERE value_id = ?1)
          + (SELECT COUNT(*) FROM project_category_1 WHERE value_id = ?1)
          + (SELECT COUNT(*) FROM project_category_2 WHERE value_id = ?1)
          + (SELECT COUNT(*) FROM project_category_3 WHERE value_id = ?1)
          + (SELECT COUNT(*) FROM project_category_4 WHERE value_id = ?1)",
        params![id],
        |row| row.get(0),
    )?;
    if in_use > 0 {
        return Err(rusqlite::Error::InvalidParameterName(
            format!("This value is used by {} item(s) and cannot be deleted.", in_use)
        ));
    }
    // Its links would be lost with it: they must be deleted first, on purpose.
    let links: i64 = conn.query_row(
        "SELECT COUNT(*) FROM category_value_links WHERE value_id = ?1",
        params![id],
        |row| row.get(0),
    )?;
    if links > 0 {
        return Err(rusqlite::Error::InvalidParameterName(
            format!("This value has {} link(s). Delete them first (Settings → Category Links).", links)
        ));
    }
    conn.execute("DELETE FROM user_customizable_input WHERE id = ?1", params![id])?;
    Ok(())
}

/// Moves every log (open, closed and template) of log type `from_id` to `to_id`,
/// then deletes `from_id`. Runs in one transaction, so it either fully happens
/// or nothing changes. Returns how many logs were moved.
pub fn replace_log_type(conn: &Connection, from_id: i64, to_id: i64) -> Result<usize> {
    if from_id == to_id {
        return Err(rusqlite::Error::InvalidParameterName(
            "A log type cannot be replaced by itself.".into()
        ));
    }
    let count_log_type = |id: i64| -> Result<i64> {
        conn.query_row(
            "SELECT COUNT(*) FROM user_customizable_input WHERE id = ?1 AND type = 'log_type'",
            params![id],
            |row| row.get(0),
        )
    };
    if count_log_type(from_id)? == 0 || count_log_type(to_id)? == 0 {
        return Err(rusqlite::Error::InvalidParameterName(
            "Both values must be existing log types.".into()
        ));
    }
    let tx = conn.unchecked_transaction()?;
    let moved = tx.execute(
        "UPDATE logs SET type_id = ?1 WHERE type_id = ?2",
        params![to_id, from_id],
    )?;
    tx.execute("DELETE FROM user_customizable_input WHERE id = ?1", params![from_id])?;
    tx.commit()?;
    Ok(moved)
}
