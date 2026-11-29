use rusqlite::{Connection, Result, params};
use crate::models::value_link::ValueLink;

fn invalid(msg: &str) -> rusqlite::Error {
    rusqlite::Error::InvalidParameterName(msg.into())
}

fn require_label_and_url(link: &ValueLink) -> Result<()> {
    if link.label.trim().is_empty() || link.url.trim().is_empty() {
        return Err(invalid("A link needs a label and a URL."));
    }
    Ok(())
}

pub fn list_all(conn: &Connection) -> Result<Vec<ValueLink>> {
    let mut stmt = conn.prepare(
        "SELECT id, value_id, label, url FROM category_value_links ORDER BY value_id, id"
    )?;
    let rows: Result<Vec<ValueLink>> = stmt.query_map([], |r| {
        Ok(ValueLink { id: r.get(0)?, value_id: r.get(1)?, label: r.get(2)?, url: r.get(3)? })
    })?.collect();
    rows
}

/// Links hang off category values only — never off a log type.
pub fn insert(conn: &Connection, link: &ValueLink) -> Result<i64> {
    require_label_and_url(link)?;
    let is_category_value: i64 = conn.query_row(
        "SELECT COUNT(*) FROM user_customizable_input
          WHERE id = ?1 AND type IN ('category_1', 'category_2', 'category_3', 'category_4')",
        params![link.value_id],
        |r| r.get(0),
    )?;
    if is_category_value == 0 {
        return Err(invalid("A link can only be attached to an existing category value."));
    }
    conn.execute(
        "INSERT INTO category_value_links (value_id, label, url) VALUES (?1, ?2, ?3)",
        params![link.value_id, link.label, link.url],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Changes the label and URL; a link stays on the value it was created on.
pub fn update(conn: &Connection, link: &ValueLink) -> Result<()> {
    require_label_and_url(link)?;
    conn.execute(
        "UPDATE category_value_links SET label = ?1, url = ?2 WHERE id = ?3",
        params![link.label, link.url, link.id],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM category_value_links WHERE id = ?1", params![id])?;
    Ok(())
}
