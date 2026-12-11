use rusqlite::{Connection, Result};

/// The schema version this build migrates up to. Bump this whenever a new
/// `if version < N` block is added below.
pub const LATEST_VERSION: i64 = 18;

pub fn migrate(conn: &Connection) -> Result<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;

    if version < 1 {
        conn.execute_batch("
            CREATE TABLE IF NOT EXISTS user_settings (
                id              INTEGER PRIMARY KEY CHECK (id = 1),
                category1_label TEXT    NOT NULL DEFAULT 'Category 1',
                category2_label TEXT    NOT NULL DEFAULT 'Category 2',
                category3_label TEXT    NOT NULL DEFAULT 'Category 3',
                category4_label TEXT    NOT NULL DEFAULT 'Category 4',
                dark_mode       BOOLEAN NOT NULL DEFAULT 0
            );

            INSERT OR IGNORE INTO user_settings (id) VALUES (1);

            CREATE TABLE IF NOT EXISTS user_customizable_input (
                id    INTEGER PRIMARY KEY AUTOINCREMENT,
                type  TEXT    NOT NULL CHECK (type IN ('category_1','category_2','category_3','category_4','log_type')),
                label TEXT    NOT NULL
            );

            INSERT INTO user_customizable_input (type, label)
            SELECT 'log_type', 'Task' WHERE NOT EXISTS (SELECT 1 FROM user_customizable_input WHERE type = 'log_type');
            INSERT INTO user_customizable_input (type, label)
            SELECT 'log_type', 'Decision' WHERE NOT EXISTS (SELECT 1 FROM user_customizable_input WHERE type = 'log_type' AND label = 'Decision');
            INSERT INTO user_customizable_input (type, label)
            SELECT 'log_type', 'Event' WHERE NOT EXISTS (SELECT 1 FROM user_customizable_input WHERE type = 'log_type' AND label = 'Event');

            CREATE TABLE IF NOT EXISTS logs (
                id           INTEGER PRIMARY KEY AUTOINCREMENT,
                type_id      INTEGER NOT NULL REFERENCES user_customizable_input(id),
                title        TEXT    NOT NULL,
                description  TEXT,
                start_date   TEXT    NOT NULL,
                due_date     TEXT,
                is_closed    BOOLEAN NOT NULL DEFAULT 0,
                closed_date  TEXT,
                parent_id    INTEGER REFERENCES logs(id),
                category1_id INTEGER REFERENCES user_customizable_input(id),
                category2_id INTEGER REFERENCES user_customizable_input(id),
                category3_id INTEGER REFERENCES user_customizable_input(id),
                category4_id INTEGER REFERENCES user_customizable_input(id)
            );

            PRAGMA user_version = 1;
        ")?;
    }

    if version < 2 {
        conn.execute_batch("
            PRAGMA foreign_keys = OFF;

            CREATE TABLE IF NOT EXISTS log_category_1 (
                log_id   INTEGER NOT NULL REFERENCES logs(id) ON DELETE CASCADE,
                value_id INTEGER NOT NULL REFERENCES user_customizable_input(id),
                PRIMARY KEY (log_id, value_id)
            );
            CREATE TABLE IF NOT EXISTS log_category_2 (
                log_id   INTEGER NOT NULL REFERENCES logs(id) ON DELETE CASCADE,
                value_id INTEGER NOT NULL REFERENCES user_customizable_input(id),
                PRIMARY KEY (log_id, value_id)
            );
            CREATE TABLE IF NOT EXISTS log_category_3 (
                log_id   INTEGER NOT NULL REFERENCES logs(id) ON DELETE CASCADE,
                value_id INTEGER NOT NULL REFERENCES user_customizable_input(id),
                PRIMARY KEY (log_id, value_id)
            );
            CREATE TABLE IF NOT EXISTS log_category_4 (
                log_id   INTEGER NOT NULL REFERENCES logs(id) ON DELETE CASCADE,
                value_id INTEGER NOT NULL REFERENCES user_customizable_input(id),
                PRIMARY KEY (log_id, value_id)
            );
        ")?;

        // Migrate existing single-value data only if the old columns still exist
        let cols: Vec<String> = {
            let mut stmt = conn.prepare("PRAGMA table_info(logs)")?;
            let x: Result<Vec<String>> = stmt.query_map([], |r| r.get::<_, String>(1))?.collect();
            x?
        };
        if cols.iter().any(|c| c == "category1_id") {
            conn.execute_batch("
                INSERT OR IGNORE INTO log_category_1 (log_id, value_id)
                    SELECT id, category1_id FROM logs WHERE category1_id IS NOT NULL;
                INSERT OR IGNORE INTO log_category_2 (log_id, value_id)
                    SELECT id, category2_id FROM logs WHERE category2_id IS NOT NULL;
                INSERT OR IGNORE INTO log_category_3 (log_id, value_id)
                    SELECT id, category3_id FROM logs WHERE category3_id IS NOT NULL;
                INSERT OR IGNORE INTO log_category_4 (log_id, value_id)
                    SELECT id, category4_id FROM logs WHERE category4_id IS NOT NULL;

                ALTER TABLE logs DROP COLUMN category1_id;
                ALTER TABLE logs DROP COLUMN category2_id;
                ALTER TABLE logs DROP COLUMN category3_id;
                ALTER TABLE logs DROP COLUMN category4_id;
            ")?;
        }

        conn.execute_batch("
            PRAGMA foreign_keys = ON;
            PRAGMA user_version = 2;
        ")?;
    }

    if version < 3 {
        conn.execute_batch("
            PRAGMA foreign_keys = OFF;

            CREATE TABLE IF NOT EXISTS projects (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                title       TEXT    NOT NULL,
                description TEXT,
                parent_id   INTEGER REFERENCES projects(id)
            );

            ALTER TABLE logs ADD COLUMN project_id INTEGER REFERENCES projects(id);
        ")?;

        // Migrate parent_id from logs → projects if column still exists
        let cols: Vec<String> = {
            let mut stmt = conn.prepare("PRAGMA table_info(logs)")?;
            let x: Result<Vec<String>> = stmt.query_map([], |r| r.get::<_, String>(1))?.collect();
            x?
        };
        if cols.iter().any(|c| c == "parent_id") {
            conn.execute_batch("
                INSERT INTO projects (title)
                    SELECT DISTINCT l2.title FROM logs l1
                    JOIN logs l2 ON l1.parent_id = l2.id;

                UPDATE logs SET project_id = (
                    SELECT p.id FROM projects p
                    JOIN logs parent ON parent.title = p.title
                    WHERE parent.id = logs.parent_id
                ) WHERE parent_id IS NOT NULL;

                ALTER TABLE logs DROP COLUMN parent_id;
            ")?;
        }

        conn.execute_batch("
            PRAGMA foreign_keys = ON;
            PRAGMA user_version = 3;
        ")?;
    }

    if version < 4 {
        conn.execute_batch("
            CREATE TABLE IF NOT EXISTS project_category_1 (
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                value_id   INTEGER NOT NULL REFERENCES user_customizable_input(id),
                PRIMARY KEY (project_id, value_id)
            );
            CREATE TABLE IF NOT EXISTS project_category_2 (
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                value_id   INTEGER NOT NULL REFERENCES user_customizable_input(id),
                PRIMARY KEY (project_id, value_id)
            );
            CREATE TABLE IF NOT EXISTS project_category_3 (
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                value_id   INTEGER NOT NULL REFERENCES user_customizable_input(id),
                PRIMARY KEY (project_id, value_id)
            );
            CREATE TABLE IF NOT EXISTS project_category_4 (
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                value_id   INTEGER NOT NULL REFERENCES user_customizable_input(id),
                PRIMARY KEY (project_id, value_id)
            );
            PRAGMA user_version = 4;
        ")?;
    }

    if version < 5 {
        conn.execute_batch("
            ALTER TABLE user_settings ADD COLUMN density TEXT NOT NULL DEFAULT 'normal';
            PRAGMA user_version = 5;
        ")?;
    }

    if version < 6 {
        conn.execute_batch("PRAGMA foreign_keys = OFF;")?;

        // Create "Others" project for any logs not yet assigned to a project
        let orphans: i64 = conn.query_row(
            "SELECT COUNT(*) FROM logs WHERE project_id IS NULL",
            [],
            |r| r.get(0),
        )?;
        if orphans > 0 {
            conn.execute(
                "INSERT INTO projects (title) SELECT 'Others' WHERE NOT EXISTS (SELECT 1 FROM projects WHERE title = 'Others')",
                [],
            )?;
            conn.execute(
                "UPDATE logs SET project_id = (SELECT id FROM projects WHERE title = 'Others' LIMIT 1) WHERE project_id IS NULL",
                [],
            )?;
        }

        // Rebuild logs table with project_id NOT NULL
        conn.execute_batch("
            CREATE TABLE logs_new (
                id           INTEGER PRIMARY KEY AUTOINCREMENT,
                type_id      INTEGER NOT NULL REFERENCES user_customizable_input(id),
                title        TEXT    NOT NULL,
                description  TEXT,
                start_date   TEXT    NOT NULL,
                due_date     TEXT,
                is_closed    BOOLEAN NOT NULL DEFAULT 0,
                closed_date  TEXT,
                project_id   INTEGER NOT NULL REFERENCES projects(id)
            );

            INSERT INTO logs_new SELECT id, type_id, title, description, start_date, due_date,
                                         is_closed, closed_date, project_id FROM logs;

            DROP TABLE logs;
            ALTER TABLE logs_new RENAME TO logs;

            PRAGMA foreign_keys = ON;
            PRAGMA user_version = 6;
        ")?;
    }

    if version < 7 {
        conn.execute_batch("
            ALTER TABLE projects ADD COLUMN is_closed BOOLEAN NOT NULL DEFAULT 0;
            PRAGMA user_version = 7;
        ")?;
    }

    if version < 8 {
        conn.execute_batch("
            ALTER TABLE projects ADD COLUMN start_date TEXT;
            ALTER TABLE projects ADD COLUMN end_date TEXT;
            PRAGMA user_version = 8;
        ")?;
    }

    if version < 9 {
        conn.execute_batch("
            CREATE TABLE IF NOT EXISTS project_links (
                id        INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                label     TEXT NOT NULL,
                url       TEXT NOT NULL
            );
            PRAGMA user_version = 9;
        ")?;
    }

    if version < 10 {
        conn.execute_batch("
            ALTER TABLE projects ADD COLUMN is_template BOOLEAN NOT NULL DEFAULT 0;
            PRAGMA user_version = 10;
        ")?;
    }

    if version < 11 {
        // UI shows `description` as "Open Points" and this new column as
        // "Closed Points"; existing descriptions are left in place.
        conn.execute_batch("
            ALTER TABLE logs ADD COLUMN closed_description TEXT;
            PRAGMA user_version = 11;
        ")?;
    }

    if version < 12 {
        // Mandatory project date: the Calendar view places projects on it.
        // Existing projects land on their earliest open log deadline, else
        // their start date, else today.
        conn.execute_batch("
            ALTER TABLE projects ADD COLUMN date TEXT NOT NULL DEFAULT '';
            UPDATE projects SET date = COALESCE(
                (SELECT MIN(l.due_date) FROM logs l
                  WHERE l.project_id = projects.id AND l.is_closed = 0
                    AND l.due_date IS NOT NULL AND l.due_date <> ''),
                NULLIF(start_date, ''),
                date('now', 'localtime')
            );
            PRAGMA user_version = 12;
        ")?;
    }

    if version < 13 {
        // Links attached to a category value, shown on every project that
        // carries the value. No ON DELETE CASCADE: a value that still has
        // links can't be deleted (picklist_repo::delete explains why first).
        conn.execute_batch("
            CREATE TABLE IF NOT EXISTS category_value_links (
                id       INTEGER PRIMARY KEY AUTOINCREMENT,
                value_id INTEGER NOT NULL REFERENCES user_customizable_input(id),
                label    TEXT NOT NULL,
                url      TEXT NOT NULL
            );
            PRAGMA user_version = 13;
        ")?;
    }

    if version < 14 {
        // Per log type: are its open logs listed on the Calendar? Defaults to
        // yes so the Calendar looks the same after the update. Only read for
        // log types; category values carry it too but ignore it.
        let has_col: i64 = conn.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('user_customizable_input') WHERE name = 'show_on_calendar'",
            [], |r| r.get(0),
        )?;
        if has_col == 0 {
            conn.execute_batch(
                "ALTER TABLE user_customizable_input ADD COLUMN show_on_calendar BOOLEAN NOT NULL DEFAULT 1;"
            )?;
        }
        conn.execute_batch("PRAGMA user_version = 14;")?;
    }

    if version < 15 {
        // People the user works with — a record for the user only, nothing is
        // ever sent to them.
        // - project_people: who is on a project. `position` is the person's
        //   position when they were added (a snapshot: later changes to the
        //   person don't rewrite it), `added_date` the day they were added.
        //   Both dropped in v16.
        // - log_people: who a log is assigned to (any number of people).
        // No ON DELETE CASCADE on person_id: a person still on a project or a
        // log can't be deleted (people_repo::delete explains why first).
        conn.execute_batch("
            CREATE TABLE IF NOT EXISTS people (
                id       INTEGER PRIMARY KEY AUTOINCREMENT,
                name     TEXT NOT NULL,
                email    TEXT NOT NULL DEFAULT '',
                position TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS project_people (
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                person_id  INTEGER NOT NULL REFERENCES people(id),
                position   TEXT NOT NULL DEFAULT '',
                added_date TEXT NOT NULL,
                PRIMARY KEY (project_id, person_id)
            );
            CREATE INDEX IF NOT EXISTS idx_project_people_person ON project_people(person_id);
            CREATE TABLE IF NOT EXISTS log_people (
                log_id    INTEGER NOT NULL REFERENCES logs(id) ON DELETE CASCADE,
                person_id INTEGER NOT NULL REFERENCES people(id),
                PRIMARY KEY (log_id, person_id)
            );
            CREATE INDEX IF NOT EXISTS idx_log_people_person ON log_people(person_id);
            PRAGMA user_version = 15;
        ")?;
    }

    if version < 16 {
        // project_people no longer keeps a snapshot of the person's position
        // or the day they were added: a project just lists its people, like a
        // log, and shows each one's position from the People page. Only the
        // columns that exist are dropped (a table created as it is today has
        // neither).
        for col in ["position", "added_date"] {
            let exists: bool = conn.query_row(
                "SELECT COUNT(*) > 0 FROM pragma_table_info('project_people') WHERE name = ?1",
                [col], |r| r.get(0),
            )?;
            if exists {
                conn.execute_batch(&format!("ALTER TABLE project_people DROP COLUMN {};", col))?;
            }
        }
        conn.execute_batch("PRAGMA user_version = 16;")?;
    }

    if version < 17 {
        // `is_me`: the person who is the user (set on the People page), shown
        // in its own color wherever they appear and offered as "Assign me" in
        // the Log Editor. At most one person: the partial unique index refuses
        // a second (people_repo clears the old one first).
        let has_col: bool = conn.query_row(
            "SELECT COUNT(*) > 0 FROM pragma_table_info('people') WHERE name = 'is_me'",
            [], |r| r.get(0),
        )?;
        if !has_col {
            conn.execute_batch("ALTER TABLE people ADD COLUMN is_me BOOLEAN NOT NULL DEFAULT 0;")?;
        }
        conn.execute_batch("
            CREATE UNIQUE INDEX IF NOT EXISTS idx_people_one_me ON people(is_me) WHERE is_me = 1;
            PRAGMA user_version = 17;
        ")?;
    }

    if version < 18 {
        // Per log type: do its logs (open and closed) show on the event
        // timelines (under each project on the Project view, and the Timeline
        // page)? Ticked for the "Event" type only — the seeded type for
        // important dates (go-live, migration…); new types start unticked.
        // Only read for log types; category values carry it too but ignore it.
        let has_col: bool = conn.query_row(
            "SELECT COUNT(*) > 0 FROM pragma_table_info('user_customizable_input') WHERE name = 'show_on_timeline'",
            [], |r| r.get(0),
        )?;
        if !has_col {
            conn.execute_batch(
                "ALTER TABLE user_customizable_input ADD COLUMN show_on_timeline BOOLEAN NOT NULL DEFAULT 0;"
            )?;
        }
        conn.execute_batch("
            UPDATE user_customizable_input SET show_on_timeline = 1
             WHERE type = 'log_type' AND lower(trim(label)) IN ('event', 'events');
            PRAGMA user_version = 18;
        ")?;
    }

    Ok(())
}
