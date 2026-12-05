use rusqlite::{Connection, Result, params};
use crate::models::person::Person;

fn invalid(msg: String) -> rusqlite::Error {
    rusqlite::Error::InvalidParameterName(msg)
}

fn count_label(n: i64, word: &str) -> String {
    if n == 1 { format!("1 {}", word) } else { format!("{} {}s", n, word) }
}

/// Everyone, A-Z by name (case-insensitive).
pub fn list_all(conn: &Connection) -> Result<Vec<Person>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, email, position FROM people ORDER BY name COLLATE NOCASE, id"
    )?;
    let rows: Result<Vec<Person>> = stmt.query_map([], |r| {
        Ok(Person { id: r.get(0)?, name: r.get(1)?, email: r.get(2)?, position: r.get(3)? })
    })?.collect();
    rows
}

/// Trimmed name, email and position; the name is required.
fn cleaned(person: &Person) -> Result<(String, String, String)> {
    let name = person.name.trim();
    if name.is_empty() {
        return Err(invalid("A person needs a name.".into()));
    }
    Ok((name.to_string(), person.email.trim().to_string(), person.position.trim().to_string()))
}

pub fn insert(conn: &Connection, person: &Person) -> Result<i64> {
    let (name, email, position) = cleaned(person)?;
    conn.execute(
        "INSERT INTO people (name, email, position) VALUES (?1, ?2, ?3)",
        params![name, email, position],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Changes the person only. The position kept on each of their projects (the
/// one they had when added) is deliberately left as it was.
pub fn update(conn: &Connection, person: &Person) -> Result<()> {
    let (name, email, position) = cleaned(person)?;
    conn.execute(
        "UPDATE people SET name = ?1, email = ?2, position = ?3 WHERE id = ?4",
        params![name, email, position, person.id],
    )?;
    Ok(())
}

/// A person still on a project or assigned to a log can't be deleted: that
/// would erase the record of who was on what. Remove them from those first.
pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    let (projects, logs): (i64, i64) = conn.query_row(
        "SELECT (SELECT COUNT(*) FROM project_people WHERE person_id = ?1),
                (SELECT COUNT(*) FROM log_people WHERE person_id = ?1)",
        params![id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if projects + logs > 0 {
        let mut uses = Vec::new();
        if projects > 0 { uses.push(format!("on {}", count_label(projects, "project"))); }
        if logs > 0 { uses.push(format!("assigned to {}", count_label(logs, "log"))); }
        return Err(invalid(format!(
            "This person is {} and cannot be deleted. Remove them from those first.",
            uses.join(" and ")
        )));
    }
    conn.execute("DELETE FROM people WHERE id = ?1", params![id])?;
    Ok(())
}
