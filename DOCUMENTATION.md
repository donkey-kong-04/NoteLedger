# Note Ledger - Business goal
The objective of Note Ledger is to be able to track and remember everything that happen at work, I call it a log:
* Decision taken
* Important dates (Go live, migration, etc.)
* Tasks
* Etc.

Everyone organize differently in their mind, so it's important to give each people a way to organize the way they wish by:
* Letting them customize the type of logs (Decision taken, Important dates, etc.)
* Letting them define 4 customizable categories that can be assigned to each log — **each log can hold multiple values per category (many-to-many)**

Logs can be grouped inside **Projects**. A project can be nested inside another project (no circular references allowed). Projects are a separate concept from logs.

**Projects can also have category values assigned to them.** A log inherits its project's categories (recursively up the ancestor chain), so filtering by a category value will surface all logs belonging to a project that carries that value — even if the individual log doesn't have it explicitly set.

**Category values can carry links** (e.g. a client's SharePoint, an application's wiki): a value's links show on the card of every project that has the value — itself or through a parent project, so a value set on a top project shows its links on every sub-project too (since 1.0.17) — shown as grey link cards (in the category color until 1.0.23) — defined once, visible on every project concerned (see [`category_value_links`](#table-category_value_links)).

**People** (since 1.0.20): a personal list of the people you work with — name, email, position (see [People Page](#people-page)). They can be **added to projects** and **logs can be assigned to one or more people**; both always show each person's current position. One of them can be marked **"This is me"** (since 1.0.29): you then stand out in your own color (fuchsia) on the Project view and the Calendar, and the Log Editor gets a one-click **Assign me** button. **Nobody is ever notified of anything**: it's just for you. **Email** buttons on projects and logs open a new draft addressed to those people in the email app chosen in Settings (Outlook by default on Windows), without sending anything (see [Email buttons](#email-buttons-mail-drafts)).

**Events** (since 1.0.30): a project's big dates (go-live, migration, steering committee…) are the logs of the types ticked **On timeline** in Settings → Log Types (the **Event** type by default). They show on a timeline under each project on the Project view, and on the **Timeline** page, one row per project, to see what's coming for which project at a glance (see [Timeline Page](#timeline-page)).

# Development instruction
The application is developed using:
* **Rust** + **Tauri v2** for the backend and desktop shell
* **SQLite** via `rusqlite` (bundled feature) for the database
* **SvelteKit** for the user interface

**App name:** `Note Ledger` (productName in `tauri.conf.json`)
**App identifier:** `com.martinchalot.noteledger`
**Project location:** `note-ledger-tauri-new/`
**DB location:** `~/Library/Application Support/note-ledger/note_ledger.db` (macOS) / `%APPDATA%\note-ledger\note_ledger.db` (Windows)
**Dev command:** `npm run tauri dev` (port 1420)
**Window:** Opens maximized. Title is set in `src-tauri/tauri.conf.json`.
**Icon:** Custom NLedger book icon — dark indigo spine (left), lighter indigo body, pages strip (right), "NLedger" text rotated vertically on body. Source PNG at `src-tauri/icons/app-icon-source.png`.

## Security
- **CSP enabled** in `src-tauri/tauri.conf.json` (`app.security.csp` + `devCsp`): scripts/assets restricted to `'self'`, Tauri IPC allowed via `ipc:`/`http://ipc.localhost`, inline `style=` attributes allowed. Tauri auto-adds hashes for its own injected scripts in bundled assets. `dangerousDisableAssetCspModification: ["style-src"]` stops Tauri from adding a style hash in release builds — a hash in `style-src` makes WebKit ignore `'unsafe-inline'` (and WKWebView doesn't support `style-src-attr`), which silently blocked all rich-text inline styles (bold/italic/color) in packaged apps. Do not remove without retesting formatting in a packaged build.
- **HTML sanitization** (`src/lib/sanitize.ts`, DOMPurify): log/project descriptions are stored as rich-text HTML. Every path that turns that HTML into DOM goes through `sanitizeHtml()` — the `{@html}` render sites (LogCard, LogList), the RichTextEditor load (`editor.innerHTML`), its `syncValue()` save, and pasted `text/html`. Allowlist: formatting tags, lists, tables, spans/font with `href`/`style`/`color` attributes, and `<img>` with `src`/`alt` — an `afterSanitizeAttributes` hook removes any `<img>` whose `src` isn't a `data:image/…;base64` URL.
- **URL opening** (`openLink()` in `src/lib/types.ts`): only `http:`, `https:` and `mailto:` URLs are passed to the opener plugin; anything else (e.g. `file:`) is refused with a console warning. The capability file grants only `opener:allow-open-url` + default-URL scope.
- **Email drafts** (`open_email_draft` command, `src-tauri/src/email_draft.rs`, since 1.0.21): only `mailto:` links are accepted, and none holding `"` or control characters — the link is passed inside quotes on classic Outlook's command line, so it can't add switches of its own. Unknown email app ids are refused. See [Email buttons](#email-buttons-mail-drafts).
- **SQL**: all queries use parameterized statements; the only interpolated identifiers are compile-time constant junction-table names.

## Testing & CI
- **Rust:** `cd src-tauri && cargo test --lib` — in-memory SQLite tests covering migrations and repository data-integrity rules (`src-tauri/src/db/tests.rs`), and the email-draft link checks (`src-tauri/src/email_draft.rs`; the tests never open an email app).
- **Windows-only Rust code** (`src-tauri/src/email_draft/windows_launch.rs`) isn't compiled by the `rust` job (macOS) — only by the Windows `build` job. To check it from a Mac: `rustup target add x86_64-pc-windows-msvc`, then a scratch crate whose `lib.rs` is `#[path = "<repo>/note-ledger-tauri-new/src-tauri/src/email_draft.rs"] pub mod email_draft;`, with the same `[target.'cfg(windows)'.dependencies] windows = …` entry as `src-tauri/Cargo.toml`, and `cargo check --target x86_64-pc-windows-msvc` (and `cargo clippy`). `email_draft.rs` and its Windows file use only std and the `windows` crate for that reason. The whole app can't be cross-checked this way (rusqlite's bundled C code).
- **Frontend:** `npm test` (vitest) — pure filter/visibility logic extracted to `src/lib/filters.ts` (`src/lib/filters.test.ts`), log search in `src/lib/search.ts` (`search.test.ts`), Calendar view date helpers in `src/lib/calendar.ts` (`calendar.test.ts`) and which links a project card shows, in what order, in `src/lib/links.ts` (`links.test.ts`) the people helpers (sorting, search, the Email buttons' `mailto:` links) in `src/lib/people.ts` (`people.test.ts`) and the email apps offered per platform, with the stored choice's fallback, in `src/lib/emailApp.ts` (`emailApp.test.ts`), the event timelines (which logs are events and their dates, the time range, the zoom levels, the circles and the placing of the cards on their row) in `src/lib/timeline.ts` (`timeline.test.ts`), and when the project cards show their closed logs side and their logs' Closed Points, in `src/lib/store.ts` (`store.test.ts`).
- **Type-check:** `npm run check` (svelte-check) must report 0 errors.
- CI (`.github/workflows/build.yml`) runs all three in `frontend`/`rust` jobs that must pass before the `build` matrix job produces the installer artifact: **Windows only, NSIS `.exe` only** (since 1.0.5 — `--bundles nsis`; until 1.0.4 it also built the Windows `.msi`, a macOS `.dmg` and Linux deb/AppImage). The artifact is `NoteLedger-windows-latest`. `tauri.conf.json` keeps `"targets": "all"`, so a local `npm run tauri build` still produces the platform's usual bundles (e.g. the macOS `.dmg`). To build other platforms in CI again, add entries to the `build` matrix (see the comment there).

# Data Model

### DB Migration versioning
Schema is managed via `PRAGMA user_version` in `src-tauri/src/db/schema.rs`. Each migration block runs only once per database file. Current version: **18** (tracked by `schema::LATEST_VERSION`; v15 added the people tables, since 1.0.20; v16 removed the position snapshot from `project_people`, since 1.0.28; v17 added `people.is_me`, since 1.0.29; v18 added `user_customizable_input.show_on_timeline`, since 1.0.30).

Before any pending migration runs, `db::open` copies the existing database file to `note_ledger.db.backup-v{N}-{timestamp}` (same folder as the DB) and **verifies** the copy (size match + backup opens as SQLite at the expected schema version). If the WAL flush, copy, or verification fails, **the app refuses to start and the migration does not run** — the database is left untouched, and a `STARTUP-ERROR.txt` explaining the reason is written next to the DB (a bundled app has no console). Skipped for a brand-new database or one already at the latest version.

### Table: `user_settings`
Stores application-wide preferences.

| Field | Type | Nullable | Default | Description |
|---|---|---|---|---|
| category1_label | TEXT | No | — | Display label for Category 1 |
| category2_label | TEXT | No | — | Display label for Category 2 |
| category3_label | TEXT | No | — | Display label for Category 3 |
| category4_label | TEXT | No | — | Display label for Category 4 |
| dark_mode | BOOLEAN | No | FALSE | Whether the UI is in dark mode |
| density | TEXT | No | 'normal' | Layout density: `compact`, `normal`, or `comfortable` (picklist only — no free-form values) |

### Table: `user_customizable_input`
Picklist values for each user-customizable input (four categories + log type).

| Field | Type | Nullable | Default | Description |
|---|---|---|---|---|
| id | INTEGER | No | autoincrement | Primary key |
| type | TEXT | No | — | One of: category_1, category_2, category_3, category_4, log_type |
| label | TEXT | No | — | Display label |
| show_on_calendar | BOOLEAN | No | 1 | **Log types only** (v14): whether open logs of this type are listed on the Calendar view. Set per type in Settings → Log Types; category values carry the column but ignore it (`set_show_on_calendar` only updates log types). Existing types were migrated to 1, so the Calendar looked the same after the update |
| show_on_timeline | BOOLEAN | No | 0 | **Log types only** (v18): whether this type's logs, **open and closed**, are *events*, shown on the event timelines (under each project on the Project view, and on the [Timeline page](#timeline-page)). Set per type in Settings → Log Types; `set_show_on_timeline` only updates log types. The v18 migration ticked it only for a type named **Event** or **Events** (any case), so renaming that type later doesn't take it off the timeline; other and new types start unticked |

#### Notes
- A picklist value (log type or category value) can only be deleted if **nothing references it** — no log uses it as a type or category, and no project uses it as a category (enforced server-side). The error reports how many items still use it.
- A category value that still has **links** ([`category_value_links`](#table-category_value_links)) can't be deleted either, even when unused: its links must be deleted first (Settings → Category Links). Checked after the usage rule; the error reports how many links it has.
- A **log type** in use can instead be **replaced by** another log type (`replace_log_type` command → `picklist_repo::replace_log_type`): in one transaction, every log of the old type — open, closed and template logs — is switched to the new type, then the old type is deleted. Replacing a type by itself, or by a value that is not a log type, is refused and changes nothing.
- Values are always displayed in alphabetical order.

### Table: `projects`
A project groups logs together and can be nested under a parent project.

| Field | Type | Nullable | Default | Description |
|---|---|---|---|---|
| id | INTEGER | No | autoincrement | Primary key |
| title | TEXT | No | — | Project name |
| description | TEXT | Yes | NULL | Optional description |
| parent_id | INTEGER | Yes | NULL | FK → projects.id (self-referencing, for nesting) |
| is_closed | BOOLEAN | No | FALSE | Whether the project is closed |
| is_template | BOOLEAN | No | FALSE | Template projects live on the Templates page only (v10) |
| date | TEXT | No | '' | **Mandatory** project date (ISO 8601) — places the project on the Calendar view (v12). Defaults to today for new projects |
| start_date | TEXT | Yes | NULL | Optional start date (ISO 8601, no logic enforced); pre-filled with today when a project is created from the UI |
| end_date | TEXT | Yes | NULL | Optional end date (ISO 8601, no logic enforced) |

#### Notes
- Application logic prevents circular parent references.
- Deleting a project is blocked if it has sub-projects or logs.
- Closed projects are hidden in the unfiltered view and included whenever any filter is active (see [Closed Items](#closed-items)).
- Projects can have category values assigned (see junction tables below).
- `date` is mandatory (since 1.0.3, migration v12): the Project Editor requires it (pre-filled with today), `project_repo::insert` falls back to today when it's empty and `project_repo::update` rejects an empty date. **Migration v12 backfill**: each existing project got the **earliest due date among its open logs**, else its start date, else today (unit-tested in `migration_v12_backfills_project_dates`).
- `is_template` is fixed at creation time (not updatable). A sub-project always inherits its parent's flag at insert (enforced in `project_repo::insert`), so a template tree stays consistently marked. Template projects and their logs are excluded from the Project view.

### Tables: `project_category_1`, `project_category_2`, `project_category_3`, `project_category_4`
Junction tables for many-to-many category assignments on projects.

| Field | Type | Description |
|---|---|---|
| project_id | INTEGER | FK → projects.id (ON DELETE CASCADE) |
| value_id | INTEGER | FK → user_customizable_input.id |

Categories assigned to a project are inherited by all logs in that project and all descendant sub-projects (recursive ancestor traversal at filter time).

### Table: `project_links`
Labelled URLs attached to a project.

| Field | Type | Nullable | Default | Description |
|---|---|---|---|---|
| id | INTEGER | No | autoincrement | Primary key |
| project_id | INTEGER | No | — | FK → projects.id (ON DELETE CASCADE) |
| label | TEXT | No | — | Display label shown on the link card |
| url | TEXT | No | — | Full URL (e.g. `https://…`) |

Links are displayed in the project card body, above the logs, **sorted alphabetically by label** (case-insensitive, natural number order — e.g. "Doc 2" before "Doc 10") — on their own row, **below** the row of the project's category value links (see below; since 1.0.19). Clicking opens the URL in the system default browser.

### Table: `category_value_links`
Labelled URLs attached to a **category value** (migration v13, since 1.0.11). A value's links show on the card of every project that carries the value — itself, or inherited from a parent project (since 1.0.17; before, only the project carrying it itself) — (Project view and Templates page), as grey link cards (highlighted in the category color until 1.0.23) — see the links in [Project Tree](#project-tree-main-area).

| Field | Type | Nullable | Default | Description |
|---|---|---|---|---|
| id | INTEGER | No | autoincrement | Primary key |
| value_id | INTEGER | No | — | FK → user_customizable_input.id — a **category** value only (`category_1`…`category_4`, never a log type; checked in `value_link_repo::insert`) |
| label | TEXT | No | — | Display label shown on the link card (required, also server-side) |
| url | TEXT | No | — | Full URL (e.g. `https://…`) (required, also server-side) |

#### Notes
- **No `ON DELETE CASCADE`**: a category value that still has links can't be deleted — `picklist_repo::delete` refuses with the number of links, and the foreign key also blocks any other delete path. Delete the links first (Settings → Category Links).
- An update changes the label and URL only: a link stays on the value it was created on.
- Managed from the project cards (**＋ Link** → *Attach to*, ✎ on a link) and from **Settings → Category Links**. Commands: `get_value_links`, `create_value_link`, `update_value_link`, `delete_value_link` (`src-tauri/src/db/value_link_repo.rs`).
- Cloning a template doesn't copy them: they belong to the value, and the clone carries the same category values, so it shows the same links.

### Table: `logs`
A single log entry.

| Field | Type | Nullable | Default | Description |
|---|---|---|---|---|
| id | INTEGER | No | autoincrement | Primary key |
| type_id | INTEGER | No | — | FK → user_customizable_input.id (log_type) |
| title | TEXT(255) | No | — | Title of the log |
| description | TEXT | Yes | NULL | Rich text "Open Points" (HTML from contenteditable; shown as **Open Points** in the UI) |
| closed_description | TEXT | Yes | NULL | Rich text "Closed Points" (added in migration v11; hidden by default in views, expandable) |
| start_date | DATE | No | current date | Set automatically at creation |
| due_date | DATE | Yes | NULL | Due date — nullable in the DB (legacy rows), but **mandatory in the Log Editor**: existing logs without one must get a due date on their next edit |
| is_closed | BOOLEAN | No | FALSE | Whether the log is closed |
| closed_date | DATE | Yes | NULL | Auto-set when closed; reset to NULL when re-opened |
| project_id | INTEGER | No | — | FK → projects.id (required — every log must belong to a project) |

#### Notes
- A log must always be assigned to a project. An "Others" project is created automatically (migration v6) to hold any pre-existing orphan logs.

### Tables: `log_category_1`, `log_category_2`, `log_category_3`, `log_category_4`
Junction tables for many-to-many category assignments on logs.

| Field | Type | Description |
|---|---|---|
| log_id | INTEGER | FK → logs.id |
| value_id | INTEGER | FK → user_customizable_input.id |

Each log can have **multiple values** assigned per category slot.

### Table: `people`
The people you work with (migration v15, since 1.0.20) — a list just for you: nobody is ever notified of anything.

| Field | Type | Nullable | Default | Description |
|---|---|---|---|---|
| id | INTEGER | No | autoincrement | Primary key |
| name | TEXT | No | — | Name — required (also server-side: *"A person needs a name."*), stored trimmed |
| email | TEXT | No | '' | Email address (optional; used by the [Email buttons](#email-buttons-mail-drafts)) |
| position | TEXT | No | '' | Their **current** position (optional) |
| is_me | BOOLEAN | No | 0 | This person is **you** (migration v17, since 1.0.29) — at most one person |

#### Notes
- **"Me"**: at most one person has `is_me = 1`. Saving someone as me (create or update) first clears it from whoever had it, in the same transaction (`people_repo::clear_me_except`); a partial unique index (`idx_people_one_me ON people(is_me) WHERE is_me = 1`) refuses a second one at the database level. Nobody is me until you tick it. The frontend reads it through the `me` store (`src/lib/store.ts`) and `includesMe()` (`src/lib/people.ts`); the "me" colors are the `--me` (fuchsia `#c026d3`, chip backgrounds and bars), `--me-text` (text: `#a21caf` light / `#f0abfc` dark) and `--me-soft` (tints) variables on `.app-shell` in `+layout.svelte`, picked apart from the accent indigo, the due-date colors and the category colors.
- Listed with **me first**, then A-Z by name, case-insensitive (`people_repo::list_all`; `comparePeople()` in `src/lib/people.ts` sorts the same way, so me also comes first in chip lists and the person picker). Commands: `get_people`, `create_person`, `update_person`, `delete_person` (`src-tauri/src/db/people_repo.rs`).
- Projects and logs store only who is on them, never a position: they always show the person's position from this table.

### Table: `project_people`
The people on a project (v15).

| Field | Type | Description |
|---|---|---|
| project_id | INTEGER | FK → projects.id (ON DELETE CASCADE) |
| person_id | INTEGER | FK → people.id — **no** cascade: a person on a project can't be deleted |

Primary key `(project_id, person_id)`; index on `person_id`. Saved with the project (`person_ids` on the `Project` model; `project_repo::sync_people` replaces the set in the same transaction as the project insert/update). An unknown person id fails the foreign key and rejects the whole save. Like a log, a project shows each person's current position.

Until 1.0.27 (schema v15) the table also kept a **snapshot** of the person's position and the day they were added (`position`, `added_date`); migration v16 dropped both columns (the people stay on their projects).

### Table: `log_people`
The people a log is assigned to (v15) — any number of them.

| Field | Type | Description |
|---|---|---|
| log_id | INTEGER | FK → logs.id (ON DELETE CASCADE) |
| person_id | INTEGER | FK → people.id — **no** cascade |

Primary key `(log_id, person_id)`; index on `person_id`. Saved with the log (`person_ids` on the `Log` model; `log_repo::sync_people` replaces the set on every save). A log shows each person's current position.

### Deletion rules (history preservation)

To keep the record intact, the structural entities are protected from deletion server-side; only logs are freely deletable. Closing (`is_closed`) is the non-destructive alternative for logs and projects.

| Entity | Can be deleted when… | Blocked when… |
|---|---|---|
| Log | always | — |
| Project | it has no sub-projects **and** no logs | it has sub-projects, or it still contains logs |
| Log type | no log uses it | any log is of that type — use **Replace by…** instead (moves its logs to another type, then deletes it) |
| Category value | no log **and** no project uses it, **and** it has no links | any log or project has it assigned, or it still has links (delete them first in Settings → Category Links) |
| Person | they're on no project (templates included) **and** assigned to no log, open or closed | they're on a project or assigned to a log — the error says how many (e.g. *"This person is on 1 project and assigned to 2 logs and cannot be deleted. Remove them from those first."*); remove them in the Project Editor / Log Editor first |

Deleting a project (once it has no logs or sub-projects) or a log removes its people links with it (cascade).

All blocks are enforced in the repository layer and surfaced as inline error text in the relevant editor (Project Editor / Settings page / Person Editor). Since 1.0.20 the message is shown on its own: it used to start with rusqlite's *"Invalid parameter name:"*, which the repositories' error type adds — the commands now pass their errors through `ui_error()` in `lib.rs`, which drops it.

## User Interface

### Layout Overview

The app has a global **navigation bar** at the very top (shared by every page via the layout): a "Note Ledger" text wordmark sits at the left edge (bold, theme text color — dark in light mode, light in dark mode; no icon), followed by the **app version** in smaller muted text (e.g. "Note Ledger 0.4.5") — read at build time from `package.json` via a Vite JSON import in `+layout.svelte`, so it updates automatically with every version bump. A centered segmented tab control (`NavTabs.svelte`) switches between the views — **Calendar view | Project view | Timeline | Templates | People | Settings** (People since 1.0.20, Timeline since 1.0.30; a flat "Table view" page of all logs existed until it was removed in 1.0.0 as redundant with the project cards' log tables). The active tab is highlighted as a solid accent-colored pill with white text; the strip background is a darker surface shade for contrast. New pages are added by appending to the `tabs` array in `NavTabs.svelte`.

The app opens on the **Calendar view** (the `/` route, the default view since 1.0.0 — see [Calendar View Page](#calendar-view-page)). The **Project view** (the `/projects` route — historically "homepage", and the `/` route before 1.0.0) is divided into three zones:

- **Menu bar (top)**: split into two groups.
  - **Left group**: the **filter funnel icon** and the active-filter **chips** (see Filter Drawer below).
  - **Right group** (`nav`): **"Fold all / Unfold all"** toggle button, "+ New Project" button. No dark mode toggle here — it lives only in Settings.
- **Main area**: Project cards in a vertical tree list (full width — there is no permanent sidebar anymore). Inside each card, open logs are on the left and closed logs on the right, in a side collapsed by default (see [Project Tree](#project-tree-main-area)).
- **Filter drawer**: slides in from the left when the funnel icon is clicked, **pushing the page content to the right** (the whole app shell, navigation bar included, shifts by the drawer width) rather than covering it.

All spacing in the menu bar, main grid, log/project cards, settings page, and log/project editors is controlled by the **Layout density** setting (see Settings Page).

### Filter Drawer

All filters live in a single component, `FilterPanel.svelte`, used by the Project view (the Calendar view has no filters). It renders these things:

1. **Funnel icon button** (left side of the page header). Clicking toggles the drawer. When any drawer filter is active (log type, category values), the icon is accent-colored and carries a **count badge** with their number. The project filter is not counted — it shows in its own lookup (next item).
2. **Project lookup** ("Search project…", 240px, folder icon), right of the funnel, **always visible** — not part of the drawer (it replaced the old quick-search magnifier button in 1.0.2). Same look as the log search; while a project is selected, its title shows in the input (accent border) with an **×** to clear it. See [Project Lookup](#project-lookup).
3. **Log search input** ("Search logs…", 240px), right of the project lookup, **always visible** — not part of the drawer. Searches each log's **title**, **Open Points** and **Closed Points** (rich text is searched as displayed text, not HTML). Logic lives in `src/lib/search.ts` (unit-tested in `search.test.ts`):
   - The query is split on whitespace into **tokens**; each token matches **case-insensitively as a substring** — `abc ghi` matches "abc def ghi" and also "abcdefghi". Duplicate tokens are ignored; regex characters are literal.
   - **AND logic at the log level**: a log is shown only if **every** token is found, but each token may sit in **any** of the three fields (one in the title, another in the open points, another in the closed points is a match). A single token never matches across two fields.
   - It combines with all other filters (AND). In the Project view, projects with no matching logs are hidden while a search is active (like a category filter).
   - **Closed items are always searched**: like every filter, a search includes closed projects — only those with a matching log appear, still greyed out as closed — and opens the closed logs side of every card, so closed logs that match are on screen (see [Closed Items](#closed-items)).
   - **Highlighting**: every occurrence of every token is wrapped in a yellow `<mark class="search-hit">` (global style in `+layout.svelte`, same yellow + dark text in both themes) — in log titles and inside the open/closed points rich text. Overlapping tokens merge into one highlight; a match spanning formatting (e.g. a half-bold word) is still highlighted. Highlighting is done after sanitizing, with DOM APIs (no markup injected). Not applied on the Templates page.
   - **Closed points auto-expand**: while a search is active, every log's Closed Points are shown, whether or not a token matched there; per-log See more/less choices are reset when the search starts and ends. Clearing the search collapses them again; See less still works during a search.
   - **×** button inside the input (or **Escape**) clears the search. The search is cleared by **Clear all**, and cleared when a newly created project/log is focused.
4. **✕ Clear all button** (red outline), right of the log search, visible **only while a project or drawer filter is active**. Clears every filter at once: project, log type, all category selections and the log search. (This used to live in the drawer header; it is now always reachable without opening the drawer.)
5. **Active-filter chips**, shown next to the buttons at all times (even with the drawer closed) so active filters are never hidden state. One chip per active drawer filter — log type, and each selected category value (tinted with its category color). Each chip has an **×** that clears just that filter.
6. **The drawer** itself: a non-modal panel (440px) that slides in from the left edge and **pushes the page content to the right** instead of overlaying it (the app shell gets matching left padding, animated in sync), so the main view stays fully visible and updates live as filters are toggled. Closed via the funnel icon, the ✕ button, **Escape**, or clicking anywhere outside the drawer. Open state lives in the `filterDrawerOpen` store so the layout can react; it resets when navigating to a page without filters. Header row: "Filters" title and the close button. Body sections:
   - **Log filters** — the log type single-select.
   - **Category filters** — the four category filter groups in a **2×2 grid** (1/2 on the first row, 3/4 on the second). Each group's value list is capped at **3 badge rows and scrolls internally** (use the search to narrow long lists), so long lists never stretch the drawer. Category labels remain editable in place here, and the "Add or search" badge management works exactly as before.

The filter *behaviors* below are unchanged from the previous top-bar/sidebar design — only their location moved into the drawer.

### Closed Items

There is no "Show closed" toggle (removed in 0.4.14) — closed items appear through filtering:
- **No filter active**: closed **projects** are hidden. Closed **logs** of visible projects sit in each card's **closed logs column**, the right half of the card, **folded by default** (the column keeps its space, showing only "› N closed logs · Show") — click it to show them (greyed out at 60% opacity). See the logs in [Project Tree](#project-tree-main-area).
- **Any filter active** — project, log type, a category value or the log search (`filtersActive` store in `store.ts`): closed projects (rendered at 55% opacity) and closed logs are included, and the closed logs side of **every card is shown**. With a log-narrowing filter (log type, category, search), a closed project only appears if its subtree has a matching log. To see one closed project, pick it in the project lookup.

### Project Lookup

A search-style lookup **always visible in the Project view header**, left of the log search (in the drawer's "Project filters" section until 1.0.1). The project filter can also be set straight from a project card via the funnel icon next to its title (see project card header row). Behavior:
- **Click** the input → clears any active project filter and shows all projects in a floating dropdown, sorted A-Z with sub-projects indented (4 spaces per depth level) immediately below their parent.
- **Type to filter** — token search, case-insensitive, order-independent (e.g. "api back" matches "Backend API"). The dropdown narrows in real time.
- **Closed projects** are shown dimmed with a "Closed" pill so their status is immediately visible.
- **Selecting a project** filters the main view to that project and its descendants. Pressing **Enter** selects the first option in the dropdown; **Escape** closes it without selecting.
- To clear the project filter, click the input again, click the **×** inside it, or use **✕ Clear all**.

Filter logic once a project is selected:
- Shows the selected project and all its descendants.
- Ancestor projects (parent chain up to root) are shown as context-only — their header is visible but their logs are hidden.
- When no category filter is active, **all descendants are shown** including closed ones, regardless of whether they have logs.
- When category filters are active, descendants are only shown if their subtree contains matching logs (closed ones included).

### Log Type Filter

A **basic single-select dropdown** in the drawer's **Log filters** section, defaulting to **"All types"** and listing every configured log type. Selecting a type narrows the view to logs of that type only; it highlights in the accent color when active. Unlike the category filters (multi-select badges), this is a plain picklist — one type at a time. It composes (AND) with the category and project filters, and like them, projects whose subtree has no matching logs are hidden while it is active. Reset via "All types", the chip's ×, or the drawer's **✕ Clear all** button.

### Clearing Filters

Two ways to clear:
- **Per filter**: every active filter has a chip in the page header with an × — one click removes just that filter, without opening the drawer.
- **All at once**: the **✕ Clear all** button in the drawer header resets everything (categories, project, log type, search). It appears only while at least one filter is active — with no filters there is nothing to clear, and the funnel badge/chips already make the "nothing is filtered" state obvious.

### Settings Page

A **full page** at `/settings`, reached via the **Settings** tab in the navigation bar (no longer a modal or gear button). Same design as before the conversion: a page header, a left-side section nav, and a content area on the right. Sections:
1. **Appearance** — dark/light mode toggle; **Layout density** picklist (Compact / Normal / Comfortable) controlling spacing app-wide
2. **Email** (since 1.0.21) — **Email app**: which app opens the [Email buttons](#email-buttons-mail-drafts)' drafts. On Windows: **Outlook (new)** (default), **Outlook (classic)**, **Windows default email app**; on macOS: **Default email app** (default), **Microsoft Outlook**; elsewhere only the default app. The description under the label says what the selected choice does. The choice is **saved on this computer only** (`localStorage`, key `noteledger.emailApp` — not in the database, since the apps differ between computers); a stored value that isn't offered on this platform falls back to its default (`resolveEmailApp()` in `src/lib/emailApp.ts`). **Test → Open a test draft** opens an empty draft (subject *"Note Ledger — test draft"*) in the chosen app, then says *"Opened in {app}…"*, or shows in red why it couldn't (e.g. *"Microsoft Outlook isn't installed on this computer…"*).
3. **Category Labels** — rename the 4 category labels
4. **Category Links** (since 1.0.11) — every category value, grouped by category (header in the category color) and sorted A-Z, one row each: the value badge, its links (the same grey link cards as on the project cards — click opens the URL, ✎ opens the Link Editor to edit or delete), how many projects carry the value (`N projects`, templates not counted; sub-projects inheriting it from a parent count, since 1.0.17) and a **+ Link** button that opens the Link Editor for that value. A **Filter values or links…** box at the top narrows the list as you type (case-insensitive; matches value names and link labels; Escape clears it). Rows are denser than the other settings rows, since categories can hold many values. Values themselves are still created, renamed and deleted from the filter drawer and the Log/Project editors.
5. **Log Types** — one row per type, all rows the same height and style: name, usage count (open, closed and template logs), an **On calendar** checkbox, an **On timeline** checkbox (since 1.0.30), and one action button. **On calendar** (ticked by default, new types included) sets whether the type's open logs are listed on the Calendar view; it is saved on click (`set_log_type_on_calendar` command). **On timeline** sets whether the type's logs, **open and closed**, are *events*, shown on the event timelines: under each project on the Project view (see [Project Tree](#project-tree-main-area)) and on the [Timeline page](#timeline-page). Unticked by default, new types included (the update to 1.0.30 ticked it for the **Event** type only); saved on click (`set_log_type_on_timeline` command). The section's description explains both checkboxes. A type **in use** shows **Replace by…** (disabled with a tooltip if it is the only type), which turns the row into `Move N logs from {type} to [type ▾] [Replace & delete] [Cancel]`: confirming moves all of its logs to the chosen type and deletes it. An **unused** type shows **Delete** instead (same button style, red on hover). Click a name to rename it inline (Enter/blur saves, Esc cancels). **+ Add log type** opens a row of the same shape — name input + **Add** / **Cancel** (Enter adds, Esc or clicking away cancels). Rows being edited (add, rename, replace) get an accent border; hovering a row only outlines it. The first type (lowest id) is the default for new logs.
6. **Projects** — add, rename, delete projects with parent picker

Each section has a title and a short description above its controls. Settings rows use a consistent `label + description` on the left, control on the right pattern.

### Category Filters

All four categories sit in the drawer's **Category filters** section (2×2 grid), acting as quick filters.

- **Label**: editable in place — clicking allows the user to rename the category.
- **Values**: shown as clickable badges arranged **horizontally with wrapping**; clicking filters the main view. Values are sorted alphabetically. The list is capped at **180px high and scrolls internally** when a category has more values than fit.
- **Edit/Delete buttons**: visible only when a badge is **selected** (not on hover) — ✎ edit (inline rename) and × delete (blocked if any log or project uses the value).
- **Add or search**: an **"Add or search"** button appears **before** the badges. Clicking it opens an inline search input (border color matches the category color) that simultaneously filters visible badges (case-insensitive substring match as you type) and allows creating new values. Pressing Enter with an exact match toggles that value; with no match, creates a new value and auto-selects it. Clicking a badge selects/deselects it and clears the search text. After any selection (badge click or Enter) the search input of that same category stays open and focused, so the next value can be typed right away. Escape or clicking away closes the input. The same control appears in the Log Editor and Project Editor category sections, whose value boxes are likewise capped at 3 badge rows with internal scrolling.

**Filter logic:**
- Selecting multiple values within the **same category** → **AND** (the log+project combined must carry ALL selected values)
- Selecting values across **different categories** → **AND** (log must match all active category filters)
- A log's **effective category set** = its own categories **∪** all ancestor project categories (recursive)
- The **log type filter** (menu-bar picklist) further restricts to a single log type, AND-ed with the category filters
- When any log-narrowing filter (category or log type) is active, projects whose entire subtree has no matching logs are **hidden automatically**
- Closed projects are included whenever any filter is active (only those whose subtree has matching logs, as above) and hidden in the unfiltered view
- When a project is selected in the dropdown with no category filter active, all descendant projects are shown (including closed ones)

**Filters after creation:** creating a new project or log auto-adjusts the filters so the new item is immediately visible (instead of vanishing behind active filters): all category filters and the log type filter are cleared, and the project filter is set to the new project (or, for a log, the project it belongs to). This happens only on creation — editing an existing item leaves the filters untouched.

| Category | Position (drawer grid) | Arrangement | Color |
|---|---|---|---|
| Category 1 | Row 1, left | Values horizontal, wrapping | Amber `#d97706` (was indigo `#6366f1` until 1.0.14 — too close to the app accent, so category links looked like project links) |
| Category 2 | Row 1, right | Values horizontal, wrapping | Emerald `#10b981` |
| Category 3 | Row 2, left | Values horizontal, wrapping | Rose `#e11d48` |
| Category 4 | Row 2, right | Values horizontal, wrapping | Cyan `#06b6d4` |

Badge style:
- **Unselected**: colored text + border, background matches theme
- **Selected**: colored background, text auto-contrasts (black or white)

### Project Tree (Main Area)

Projects are displayed as a vertical tree list (not a grid). Each level of nesting is indented 24px to the right relative to its parent, giving a visual hierarchy without drawing tree lines.

**Folding hides logs only.** A folded project card hides its **logs** (open and closed sides) — its header, its **links**, its **people**, its **events timeline** (since 1.0.30) and its **sub-projects** (themselves folded or not) stay visible, so folding gives an overview of the project tree, its links and its coming events. The **"Fold all / Unfold all"** button in the menu bar folds every project card (including nested sub-projects) in one click, then toggles to unfold them all again. Each card's **chevron** (tooltip "Hide logs" / "Show logs") folds/unfolds just that card's logs in between — the button re-broadcasts the global state on each press. Cards that appear later (e.g. revealed by a filter change) start from the global fold state. (Before 0.4.14, folding collapsed a card to its header and hid its links and sub-projects too.)

Each **project card** contains:
- **Header row**: fold chevron (hides/shows the card's logs) | project title (clickable → opens Project Editor) | **filter icon** (small funnel — sets the project filter to this project, same as picking it in the project lookup; clicking it again on the filtered project clears the filter; shown in accent color while active; hidden on the Templates page via `filterable={false}`) | assigned category values (inline, wrapping) as plain grey chips — no category colors (since 1.0.23: categories are there for filtering, and colors draw the eye; tooltip = `{category label}: {value}`) | "Closed" pill (if closed) | open/total log count badge | **＋ Sub-project** button | **＋ Link** button | **+** button
- **Body** (shown when the project has logs, links or people): no tabs — links and logs are shown together, **links always first**, then the project's **people**, then its **events timeline**, then the logs. Each section only appears when it has content (no empty-state placeholders). Sub-projects render below the card.
  - **Links**: Confluence-style cards (chain icon + label), flowing horizontally with wrapping across the full width, directly above the logs: the **project's own links** (accent-colored text) and, since 1.0.11, the **links of the project's category values** ([`category_value_links`](#table-category_value_links)), **as plain grey cards** — grey background, grey chain icon, plain text, so they never look like project links (accent text on a plain surface); no category color since 1.0.23 (until then: tinted background and a solid left bar in the category color) — categories are for filtering, and colors draw the eye; hovering one shows its value and category. The two kinds sit on **two separate rows** (since 1.0.19; before, they were mixed in one list): **category links first, on their own row**, then the **project's own links on the row below** — each row wraps on its own and only appears when it has links. Each row is ordered **alphabetically by link label only** (case-insensitive, natural number order — e.g. "ABC", "ARB folder", "Doc 2", "Doc 10"); in the category row that's whatever their category, and on identical labels category 1 → 4 comes first, then value name. The values assigned to the project itself (the badges in its header) **and those it inherits from its parent projects, at any depth**, count — so a category set only on the top project shows its links on every sub-project (since 1.0.17; before, inherited values added no links). A value carried by several levels shows its links once. Values that only its logs carry add no links to its card. Clicking a card opens the URL in the system default browser. Each card's ✎ button opens the Link Editor to edit or delete it — for a category value link, the change applies on every project that has the value. Link cards are `LinkChip.svelte`; which links show and their order come from `src/lib/links.ts` (unit-tested).
  - **People** (since 1.0.20): when the project has people ([`project_people`](#table-project_people)), a row below the links: a person icon, one chip per person, A-Z (**you first**) — their name and position; **your chip is solid fuchsia with white text** (since 1.0.29) — then an **Email** button opening a draft to all of them, with the **project path** as subject (e.g. "Client X › Phase 1"; see [Email buttons](#email-buttons-mail-drafts)). Hovering a chip shows their name, position and email. People are added and removed in the Project Editor. Sub-projects don't inherit them: each project has its own people.
  - **Events timeline** (since 1.0.30): when the project has **events** — its logs of the types ticked **On timeline** in Settings → Log Types (*Event* by default), **open and closed** — a strip above the logs shows them under a time axis (month header, week ticks, an accent **Today** line), opened **centered on today**. It is always **two lines high**, however many events there are: a **line with a circle on each event's day**, and under it **one row of cards**, each linked to its circle. It scrolls left and right: scrollbar (always shown, thin), trackpad, Shift + wheel, or **press and drag** like a map. The axis covers whole months from just before the first event to well after the last one, and always at least half a view on each side of today.
    - **Header**: calendar icon, **Events** with their count, **Next: {date} · {title}** (the first open event due today or later), the zoom and a **Today** button that brings today back to the middle.
    - **Zoom**: **Weeks** (24 px a day, a label on each Monday), **Months** (8 px a day, the default) or **Quarters** (3 px a day). One setting for every strip and the Timeline page, remembered on this computer (`localStorage`, key `noteledger.timeline.zoom`). Zooming or resizing the window keeps the day in the middle where it is.
    - **Circles** (the "line"): one per event, on its day, colored by due date with the deadline colors (red / orange / yellow / green, see below); **closed events stay**, as a hollow grey circle; an event **without a due date** sits on the log's creation day, in grey. All circles are the same size (16 px). Events less than a circle apart — the same day at the Weeks zoom, up to 2 days apart at Months, about a week at Quarters — **share one circle showing how many** they are ("2"), colored like its most urgent event.
    - **Cards** (the row under the line): the title on one line (cut with "…" past 180 px — the full title is in the tooltip), the date ("Tue, Dec 15"; the year is added when it isn't this year, *No due date* in italics for an undated one) and an accent **≡ icon when the log has a description** (Open or Closed Points with text), with a left bar in the circle's color; closed cards are greyed out. Each card is **centered under its circle when there's room** and linked to it by a thin line. **Cards of events close together line up next to each other**, in date order, as close to their circles as they can (the block centers on its circles), their links slanting to them. Hovering a card shows the title, the full date, the type, open/closed, and *"Has a description · click to open it"*, and lights up its circle and link.
    - **Hovering a circle brings its card right under it** (its cards, for a shared circle, side by side): the other cards make way on each side, and the circle, its links and its cards light up in the accent color. They stay there while the pointer is on the timeline — so the card can be reached and clicked — until another circle is hovered or the pointer leaves the timeline. Tabbing to a circle does the same.
    - **Clicking a card opens the Log Editor**, and so does clicking a circle that holds one event (a shared circle only brings its cards). A drag that starts on a card or a circle scrolls and doesn't open it (a press only becomes a drag past 5 px).
    - **When it shows**: on every card with events, **folded or not** (folding hides the log lists only, so **Fold all** gives an overview of every project's events) — but not in Logs hidden mode, not on a context-only ancestor card, and only on the Project view (not on Templates: the `showTimeline` prop of `ProjectCard`). It uses the same logs as the log lists, so the **filters and the log search apply** (search matches are highlighted in the titles). Events **also stay in the open/closed log lists**.
    - Code: `ProjectTimeline.svelte` (the strip), `TimelineAxis.svelte` (month header), `TimelineTrack.svelte` (the line, its circles and the row of cards), `ZoomSwitch.svelte`; pure logic in `src/lib/timeline.ts` (unit-tested); browser-only helpers (measuring titles with a canvas, drag to scroll, keeping the middle day on re-layout) in `src/lib/timelineDom.ts`.
  - **Logs, open on the left, closed on the right** (since 1.0.22 on the Project view; one list holding both until then): each side is a list of **log cards** (`LogList.svelte`, see *Log cards* below).
    - **The closed column always takes the right half of the card**, **folded or not** (since 1.0.23; until then it collapsed to a narrow vertical `«` handle at the card's right edge), **even when the project has no closed log** (since 1.0.26; until then a card without closed logs gave its open logs the full width), so every card is split the same way. It is a dashed-bordered area with a toggle row at the top: `›` **N closed log(s)** … **Show**. **Folded** (the default), the column stays empty below that row and the whole area is clickable to unfold it. **Unfolded**, the row reads `⌄` N closed log(s) … **Hide** and the closed log cards show below it. Tooltip: *"Show N closed logs"* / *"Hide closed logs"*.
    - **While any filter is active** (project, log type, category or search — `filtersActive`), **every card's closed column is unfolded**, so closed logs that match are never hidden. A card can still be collapsed (or opened) by hand while filtering; those per-card choices are forgotten when filtering starts or ends (`closedSidesFlipped` / `closedSideShown` / `toggleClosedSide` in `store.ts`, unit-tested in `store.test.ts`) and never saved.
    - **A card with closed logs but no open one** reads *"No open logs."* on the left — or *"No open logs matching the filters."* when the project has open logs that the filters hide.
    - **A card with open logs but no closed one** keeps the empty dashed column on the right, reading *"No closed logs."* (not clickable, nothing to unfold) — or *"No closed logs matching the filters."* when the project has closed logs that the filters hide.
    - **Order** (`compareLogs()` in `types.ts`): open logs with due date ASC, then open logs without due date; closed logs with due date **DESC** (most recent deadline first), then closed logs without due date.
    - **On the Templates page** there is no split: closed logs stay in the same list, after the open ones (the `closedApart` prop of `ProjectCard` is set only by the Project view).
    - **Log cards** (since 1.0.23; table rows with columns Title / Deadline / Description until then) are laid out like a compact dialog (after Bootstrap's dialog, with about half its padding), stacked one under the other with a short **vertical dotted separator** (⋮), centered in the gap between two cards — up to three parts divided by thin lines:
      - **Header**, on a tinted band (light grey; a stronger accent tint than the rest of the card on hover; a darker grey on closed logs): the log title, followed on the same line (wrapping when needed) by a muted `{log type} · Open since {N} days` (open logs only — "Open since today" / "1 day" / "N days", computed from the log's creation/start date; closed logs show just the log type), and the **deadline** at the right (colored pill, tooltip "Deadline").
      - **Body** (only when there is something to show): the description (Open Points, always fully visible — no hover needed), then the Closed Points link (see *Closed Points in the views*).
      - **Footer** (only when the log has people or category values), one row each, every row an icon followed by chips of the same pill shape:
        - **People** (since 1.0.20): a person icon, their names as grey chips (A-Z, you first; tooltip = name — position) and an **Email** button at the right, opening a draft to them with the **log title** as subject. **Your chip is solid fuchsia** (since 1.0.29), and a log assigned to you has a **4px fuchsia bar down its left edge**, so your logs stand out across the page (open and closed sides).
        - **Categories**, on the line below (since 1.0.23; in the body above the description until then): a tag icon, then the log's category values as grey chips, styled like the people chips — no category colors on log cards (category 1 to 4 order; tooltip = `{category label}: {value}`).
      - Closed log cards are greyed out (grey background, 60% opacity; a darker grey on hover; their deadline is plain muted text, no colored pill). Hovering an **open** card tints it with the accent color (`--row-hover`, never grey) so it can't be mistaken for a closed one. **Clicking anywhere on a log card opens the Log Editor** — except a link inside the description (opens that link in the browser), the Email button (only opens the email draft) and See more / See less (only toggles the closed points).
- Sub-projects rendered nested below the body: each sub-project is connected to its parent by **tree connector lines** (a vertical trunk plus an elbow into each child's header, colored like the project headers), making the hierarchy path visually explicit.

The **＋ Sub-project** button opens the Project Editor pre-filled with the current project as the parent. The **＋ Link** button opens the **Link Editor** (slide-in panel, 400px wide) to add a labelled URL to the project — or, through its **Attach to** choice, to one of the project's category values (shown on every project with that value). The **+** button opens a **type picker** dropdown (purple background, white text). Selecting a log type opens the Log Editor pre-filled with that type and the project.

The log count badge always shows `open / total` (e.g. `2 / 5`). It is always visible next to the `+` button.

Closed projects render at 55% opacity. The "Closed" pill appears in the header.

Project header bars use a dedicated `--project-header` color (a clearly darker blue-grey in light mode, a lighter grey in dark mode) so they stand out from the page background; the tree connector lines use the same color.

When a project has no logs to display:
- **No filters active**: shows *"No logs yet — click + to add one."*
- **Filters active and the project has logs but none match**: shows *"No logs matching the filters."*

When there are **no projects at all**, the page shows a page-level empty state: *"No projects yet. Click + New Project to get started."* (a project must exist before any log can be created).

**Deadline color rules** (the deadline pill in the header of the project card log cards, and the log titles on the Calendar view; closed logs are never color-coded). Computed by `deadlineLevel()` in `types.ts` (unit-tested), on the **local** date — since 1.0.3; it used to parse the date as UTC, which made a log due this Sunday show yellow in Europe. The Calendar view's header legend reads *Logs due: today or earlier · this week · next week · later · no date*:

| Color | Condition |
|---|---|
| 🔴 Red | Due date is today or earlier (overdue) |
| 🟠 Orange | Due date is later this calendar week (tomorrow up to and including this Sunday) — since 1.0.16; before, these were red too |
| 🟡 Yellow | Due date falls in next calendar week (Mon–Sun) |
| 🟢 Green | Due date is beyond next week |
| — | No due date, or log is closed |

### Link Editor (slide-in panel, 400px wide)

Handles both kinds of links: **project links** (one project) and **category value links** (a category value, shown on every project that has it).

Fields:
- **Attach to** — only for a new link from a project card whose project has category values: **This project** (accent pill, selected by default) or one of the project's category values — its own or inherited from a parent project (since 1.0.17) — as badges in their category colors; one is selected at a time. A hint below says where the link will show: *"Shown only on this project."* or *"Shown on every project with {value} ({category}) — N projects today."* A project without category values gets no Attach to row (just Label and URL, as before).
- **Category value** — when editing a category value link, or adding one from Settings → Category Links: the value's badge and its category name, with the same hint (*"… — none yet."* when no project has the value); when editing a link that several projects share, it adds *"Changes apply to all of them."* A link stays where it was created: to move one between a project and a value, delete it and create it again.
- Label (required) — display name for the link
- URL (required) — the full URL (e.g. `https://…`); **Enter** in this field saves

The subtitle shows the project the editor was opened from (from the Settings page: `{category} · {value}`). Supports create, edit, and delete (**Delete** → **Confirm delete?**). Project counts in the hints count non-template projects carrying the value themselves. Links open in the system default browser via `opener:allow-default-urls`.

### Calendar View Page

A week-by-week calendar of **projects with open logs, placed on their date**, each with its **open logs listed below it** — the app's **default view**, at the `/` route (**"Calendar view"**, the first tab in the navigation bar, `src/routes/+page.svelte`). Since 1.0.3 it is **project-focused**: before, every open log sat on its own due date, which got overwhelming.

- **Continuous scroll of weeks**: the calendar is **one scrolling list of full weeks**, top to bottom — just scroll up/down to move through time (no paging). **A week is always one row**, whichever months its days belong to (since 1.0.25 — before, each month was its own block and a week spanning two months was split over two rows, each half in its month's block). **Month titles** (e.g. "October 2026", accent-colored for the current month) sit between weeks: a week goes under the month of its **last visible day** (Friday, or Sunday with weekends shown), so each title sits right above the row where that month starts — e.g. the row Mon Nov 30 – Fri Dec 4 is under "December" (`groupWeeksByMonth()` in `calendar.ts`, unit-tested). The **weekday header** (Mon–Fri, or Mon–Sun with weekends) stays pinned at the top while scrolling, and each **month title** stays pinned under it until the next month's title pushes it away.
- **Weeks listed**: from the **current week** to the **end of next month** (only one month ahead — or up to the end of the month of the latest project date, when a project is dated later than that). **The past only shows where projects are**: a past week (any week before the current one — including earlier weeks of the current month) is shown only if one of its days has a project, whichever month that day is in, and a month title with no week left under it disappears (`weeksBetween()` + `shownWeeks()` in `calendar.ts`, unit-tested). So past-dated projects are never out of reach, while empty past weeks never take space. When weeks or months appear/disappear above the viewport (e.g. after moving old projects), the first visible day keeps its place on screen. The page opens scrolled to the **current month**'s title (or to the current week's, when the current week sits under the previous month's title).
- **Grid**: one row per week; each day is a small card, and **every day of the week is shown** (no blank cells). The day number also shows the **month on the 1st** of a month and on the **first cell under each month title** (e.g. "Nov 30", "Dec 1", 2, 3…), so a row spanning two months reads clearly. The **current week** (Monday–Sunday) stands out: all its days get an accent-tinted background and an accent border (weekend days keep their read-only shade under the tint). Today's card has the strongest accent outline and its date is an accent-colored pill. Date helpers live in `src/lib/calendar.ts` (unit-tested).
- **Weekends**: a **"Show weekends"** checkbox in the page header, **off by default** (remembered per machine in `localStorage`, key `noteledger.calendar.showWeekends`). Off → **Monday–Friday** (5 columns); on → **Monday–Sunday** (7 columns). **Safety rule**: weekends are always shown while **any displayed project is dated on a Saturday or Sunday**, whatever the checkbox says, so a project put on a wrong date is never hidden (no extra warning: the weekend columns appearing is the signal). Weekend days use a **darker, muted background** (`--weekend-bg`: `#dde1e7` light / `#0e1420` dark, muted day number and header) that reads as a read-only input, and they are **not drop targets** (see drag & drop).
- **This week** button (right of the page header): jumps back to the **current week** from anywhere in the list — it scrolls the week to the middle of the view and briefly flashes all its days with an accent glow. There are no previous/next month buttons — just scroll.
- **Which logs**: only **open** logs whose **log type** has **On calendar** ticked (Settings → Log Types, `show_on_calendar`; on by default). Logs of an unticked type are left off every card. The filter is `calendarLogsByProject()` in `calendar.ts` (unit-tested).
- **Which projects**: every **open** project **with at least one open log of its own** of a type shown on the calendar, placed on its **date** (the mandatory project field). A project without open logs — just created, all logs closed, or a parent whose logs all sit in sub-projects — is **not shown** until it gets one (add the first log from the Project view). Closed projects (or under a closed ancestor — hidden like in the unfiltered Project view, via `computeVisibility()` + `displayedProjectIds()` in `filters.ts`) and template projects are not shown. A **sub-project has its own card** on its own date. A project whose open logs are all of unticked types has no card.
- **One card per project**: cards of a day are sorted A-Z by **project path** (ancestors joined with `›`, e.g. "Client X › Phase 1"). Each card (tinted background + colored left bar) shows the **project path on top** (small, muted, 12px) with a small **+** button at its right, then **one row per open log of that project** (14px title; sub-projects' logs are on the sub-project's own card), **whatever the log's due date** — past, this week, months ahead or none — separated by thin lines. Logs are ordered by due date (earliest first, no date last), titles A-Z on ties (`compareLogs()`). Closed logs are never shown. Cards show only the project and the log titles (with a people icon on assigned logs, see below) — no type, categories or points. Long titles and paths are **never truncated**: they wrap over as many lines as needed, and the day card grows to fit. Cards dated **before today** are tinted red (until moved); others use the accent color.
- **Log titles are colored by due date** — the same rules as the Project view's deadline pills (see the Deadline color rules under [Project Tree](#project-tree-main-area)): **red** = due this calendar week (up to Sunday) or earlier, **yellow** = next week, **green** = later; logs **without a due date** are muted grey. The text colors are darkened in light mode (`#dc2626` / `#b45309` / `#15803d`) and lightened in dark mode (`#f87171` / `#fbbf24` / `#4ade80`) to stay readable on the tinted cards. A small **legend** in the page header reads "Logs due: this week · next week · later · no date" in those colors. Hovering a log shows its title and its due date, and who it's assigned to when it is (e.g. "Due Fri, Oct 30 · assigned to Alice Martin, Bob Durand · click to edit · right-click to move the log by weeks").
- **People icon** (since 1.0.24): a log assigned to **at least one person** shows a small **person icon before its title** (the same icon as the people row of the Project view's log cards), in the title's due-date color; a long title wraps under it. Logs assigned to no one have no icon. The names are in the tooltip (above), yours followed by *(you)*.
- **Me** (since 1.0.29, once someone is set as *This is me* on the People page): a log **assigned to you** shows a **filled fuchsia "me" icon** instead of the outline one, and its row is tinted fuchsia with a 3px fuchsia bar on its left (the title keeps its due-date color). A project **you are on** shows the same icon before its path on the card (tooltip: *"… · you are on this project"*). The header legend ends with that icon and **me**. Hidden with the logs in screen-sharing mode.
- **Clicking a log** opens the **Log Editor** for it; saving updates the calendar (closing the log removes it from the card; changing its project moves it to that project's card).
- **+ next to the project name** opens the **Log Editor** for a **new log in that project** (project preselected; due date pre-filled with today). **Clicking an empty spot of a day does nothing** (since 1.0.3 — it used to create a log due that day); projects are created from the Project view.
- **Click a project name** (the path at the top of a card; underlined on hover) to open the **Project view filtered on that project** (all other filters cleared — same `pendingProjectFocus` handoff as cloning a template).
- **Drag & drop to move a project**: press anywhere on a project card (its path or a log row — not the **+**) and drag it onto another day to change the **project's date** (saved immediately; nothing else changes — its logs keep their due dates). The drop target is outlined in the accent color; a copy showing the project path and its open-log count follows the pointer and the original card is dimmed. **Only weekdays accept drops** — weekend days show a "not allowed" cursor; a project already on a weekend can be dragged out to a weekday. Dragging near the top or bottom edge **auto-scrolls** to reach other weeks. **Escape** cancels the drag; dropping on the same day does nothing. A press only turns into a drag after moving ~5px, so a plain click still opens the log or the Project view. Built on pointer events (not HTML5 drag & drop, which the Tauri webview can intercept on Windows); the store's `moveProjectDate()` (wrapping `moveProjectsDates()`) updates the project optimistically, then reloads from the DB (which also reverts it if the save fails).
- **Right-click menu (log or project)**: right-clicking opens a small menu at the pointer with **Move to next week** and **Move in 2 weeks**, each showing the target date (e.g. "Tue, Nov 3"). **What moves depends on where you click**: on a **log row** → that **log's due date** moves 1 or 2 weeks after its own due date (or after **today** when it has none), via the store's `moveLogDueDate()`; anywhere else on the card (the **project path**) → the **project's date** moves 1 or 2 weeks after its own date, via the same `moveProjectDate()` as drag & drop. The menu's first line names the target ("Log: …" or "Project: …") so it's clear what will move. Moves keep the weekday (`addWeeks()` in `calendar.ts`, unit-tested) and are saved immediately (optimistic, reloaded from the DB). A moved log stays on its project's card — only its color changes with its new due date. The menu stays inside the window near its edges; **Escape**, a click elsewhere or scrolling closes it without changes (that dismissing click does nothing else — it doesn't open a log or the Project view).
- **Move old projects**: a button in the page header (with a count pill) that brings past-dated projects into the current week. It is **shown only while past weeks still hold projects** — hidden otherwise. **"Old" projects** = the projects the calendar shows whose date is **before the current week** — any past week (the week runs Monday–Sunday; Sunday still belongs to the current week, Monday starts a new one). Each project lands on **its own weekday of the current week** — a Tuesday project goes to this week's Tuesday, whichever week it came from (`sameWeekdayInWeekOf()` in `calendar.ts`). Their logs keep their due dates. Clicking opens a **confirmation dialog** ("Are you sure?") previewing every move by project path (e.g. "Tue, Jul 7 → Tue, Oct 27"); moves landing on a day of this week that has **already passed** are shown in red, with a note that they stay in the past. **Move N projects** (focused, so Enter confirms) applies it; **Cancel**, **Escape** or a click outside closes without changes. Uses the same `moveProjectsDates()` store function as drag & drop (project dates only, optimistic, reloaded from the DB; a save error is shown in the dialog). (Before 1.0.3 this was **Move old logs**, which also moved logs without a due date to Friday; those logs now simply show on their project's card.)
- **No filters**: the Calendar view has no filter bar or drawer — it always shows **every open project with open logs** (of types ticked **On calendar**) as described above. The Project view's filters don't affect it. Page header: **Move old projects** and the due-date legend on the left; **Show weekends** and **This week** on the right.

### Timeline Page

(since 1.0.30) **Every project's events on one time axis**, at `/timeline` — the **Timeline** tab, right after Project view (`src/routes/timeline/+page.svelte`) — to see which big events are coming for which project in one look.

- **One row per project with events** — logs of the types ticked **On timeline**, open and closed, the same as the [strips on the project cards](#project-tree-main-area). **Every row has the same height**: the project's line of circles, and its one row of cards under it. Rows are sorted A-Z by **project path**, so sub-projects follow their parent. Closed projects (or under a closed ancestor) and templates are left out, like on the Calendar view. **No filters**: the Project view's filters and search don't apply here.
- **Project column** (240 px, pinned while scrolling sideways): the project path (parent projects muted, then `›` and the project's own name in bold) — **click it to open the Project view filtered on that project** (all other filters cleared, same `pendingProjectFocus` handoff as the Calendar view) — and below, *"N events · next {date}"*. The column header reads **Project** with the number of rows.
- **Time axis**: the month header stays pinned at the top while scrolling down; the **Today** line runs across every row. **All rows share one scale and one range** (whole months, from just before the earliest event of all rows to well after the latest, and at least half a view on each side of today), so a date is at the same place on every row. The page opens **centered on today** (in the part right of the project column) and scrolls both ways: scrollbars, trackpad, wheel / Shift + wheel, or press and drag (up/down too).
- **Header**: the legend on the left — *Events:* the circle colors (today or earlier · this week · next week · later), a hollow one for *closed*, a numbered one for *2 events close together*, and the description icon (its tooltip explains hovering a circle); on the right the zoom (**Weeks / Months / Quarters**, shared with the strips and remembered) and **Today**.
- **Circles and cards** work as on the strips (shared circles with a count, one row of cards linked to their circles, **hovering a circle brings its card right under it**). **Clicking a card opens the Log Editor** (or a circle holding one event); saving updates the page (closing an event greys it, changing its due date moves it, changing its type to one off the timeline removes it).
- **Empty states**: no log type ticked → *"No log type is on the timeline. Tick On timeline for a type in Settings → Log Types."*; no event yet → *"No events yet. Logs of type Event show here — one row per project, on their due date."* (naming the ticked types).
- **Logs hidden mode**: the rows and project names stay, the events and the counts are hidden, and the header reads *"Events are hidden while logs are hidden — show them again with Logs hidden on the Project view."*

### Templates Page

At `/templates`, via the **Templates** tab. Behaves like the Project view — same project cards (links above the logs, fold all, ＋ Sub-project / ＋ Link / + log buttons, editors), "+ New Template" button — **except there are no filters** (no filter drawer/funnel icon, no project lookup, no log type filter; closed template content is always visible: a card's closed logs stay in its log list, after the open ones, with no closed side to open). Only **template projects** (`is_template = 1`) are shown here, and they appear nowhere else in the app.

**Cloning**: top-level template cards have an accent **⧉ Clone** button. It opens a small dialog asking for the new project's title (pre-filled with the template's title). Confirming deep-copies the entire tree — logs, links, sub-projects, and their logs/links recursively (`clone_project` command → `project_repo::clone_tree`). The copy:
- is a **regular project** (never a template) that appears in the Project view;
- is **fully independent** — later edits to the template never affect projects cloned from it, and vice versa;
- carries the same category values, so it shows the same **category value links** (those belong to the values and are not copied);
- has the same **people** as the template (since 1.0.20), and every copied log keeps its assignees;
- after cloning, the app navigates to the Project view (`/projects`) with all filters cleared and the project filter set to the new project (handed off via the `pendingProjectFocus` store).

**Date re-anchoring on clone** (template dates are typically in the past):
- **Log due dates** shift as a group: the earliest due date anywhere in the template tree lands on **today**, all others keep their relative distance (e.g. today 04/07: logs due 01/06, 04/06, 07/06 become 04/07, 07/07, 10/07). Logs without a due date stay empty.
- **Log start dates** ("Open since") reset to today.
- **Project dates** (the mandatory calendar date) shift as a group: the cloned root's date becomes **today** and every sub-project keeps its distance to it (e.g. a sub-project dated a week after the root lands a week after today).
- **Project start dates** become today; **end dates** shift by the same per-project amount so planned duration is preserved. An end date without a start date falls back to the global log shift.
- Closed state / closed dates are copied unchanged; the template's own dates are untouched.

### People Page

At `/people`, via the **People** tab (since 1.0.20; `src/routes/people/+page.svelte`): the people you work with — see [`people`](#table-people). **Just for you: nobody is ever notified of anything.**

- **Header**: title, the number of people, a **search** box and **+ New Person**. The search matches name, email and position: every word typed must appear in one of them, case-insensitive (words may match different fields — "ann dev" finds Ann, Developer). Accents count ("chloe" doesn't find "Chloé"), like the log search.
- **Table**, me first, then A-Z by name: **Name**, **Position** (today's), **Email**, **Projects** (how many projects they're on) and **Open logs** (how many open logs are assigned to them) — template projects and their logs aren't counted. Clicking a row opens the **Person Editor**. A footnote recalls that nobody is notified; while nobody is set as me, it adds *"Open your own entry and tick This is me to see your projects and logs in color."*
- **Your row** (since 1.0.29): tinted in the "me" color with a bar on its left, the name in that color and a **ME** badge after it.
- Empty states: *"No people yet. Click + New Person to add someone you work with — then add them to projects and assign them logs."*; a search without match shows *"No one matches "…"."*

**Person Editor** (slide-in panel, 480px wide; `PersonEditor.svelte`):
- **Name** (required) / **Position** on one row, then **Email**. **Enter** in a field saves. The Name field is focused on open.
- **This is me** (since 1.0.29): a checkbox card under the email. Ticked, it turns fuchsia. Its hint says what it does (*"Shown in its own color on projects, logs and the Calendar, with an Assign me button in the Log Editor."*), or, when someone else is me, *"{name} is set as you now."* — and once ticked, *"Saving moves "me" from {name} to this person."* Saved with **Save** like the other fields; unticking it on your own entry leaves nobody as me.
- For an existing person, two lists:
  - **Projects** (with their count): each project they're on — its path and *Template* / *Closed* tags. Clicking one opens the **Project view filtered on that project** (same `pendingProjectFocus` handoff as the Calendar); template projects aren't clickable.
  - **Assigned logs** ("N open / total"): the logs assigned to them, sorted like the project cards' logs — title, *Closed* tag, project path, due date (colored like the deadline pills while open). Clicking one opens its project in the Project view; template logs aren't clickable.
- **Delete** → **Confirm delete?** — refused while they're on a project or assigned to a log (see [Deletion rules](#deletion-rules-history-preservation)); the reason shows at the top of the panel.

### Log Editor (slide-in panel, 780px wide)

Fields, in layout order:
- Row 1 — **Title** (required) / **Log Type** (required)
- Row 2 — **Due Date** (required; **pre-filled with today** for a new log since 1.0.8, like the Project Editor's date) / **Status** (open/closed toggle). Due Date has **quick-date badges** below the picker: `Today · Next Mon. · Next Fri. · +1 wk · +2 wk` — one click fills the date field (nothing saved until Save/Create). Since 1.0.9, every badge except `Today` counts from the **date currently in the field** (or from **today** when the field is empty), not from the log's saved due date — so clicking one again keeps moving forward: `Next Mon.` / `Next Fri.` = the first Monday / Friday **strictly after** that date (e.g. from Mon, Nov 23: `Next Mon.` → Mon, Nov 30, again → Mon, Dec 7; `Next Fri.` → Fri, Nov 27, again → Fri, Dec 4); `+1 wk` / `+2 wk` = 1 or 2 weeks after that date, same weekday (clicking `+1 wk` twice adds up to 2 weeks). The helpers are `nextWeekday()` and `addWeeks()` in `calendar.ts` (unit-tested). Tooltips show the resolved date. On click the date input flashes accent-colored for 300ms as feedback. Dates are computed in local time (not UTC) to avoid day-shift near midnight.
- Row 3 — **Project** (dropdown, full width — required; directly below Due Date / Status since 1.0.0, it used to be the last field)
- **Assigned to** (since 1.0.20; optional, any number of people — [`log_people`](#table-log_people)): one chip per assigned person (name, today's position, **×** to unassign; yours first, tinted fuchsia with a **ME** tag), then a search box to add someone (see [Person picker](#person-picker)); its placeholder reads *"Assign to someone…"*, then *"Assign someone else…"*. **Assign me** (since 1.0.29): a fuchsia button at the right of the search box assigns the log to you in one click; it shows only when someone is set as *This is me* and you aren't assigned yet (unassign with the chip's **×**). Like the rest, it's saved with **Save**. Once someone is assigned, an **Email** button appears next to the label (a draft to them, with the log title as subject — see [Email buttons](#email-buttons-mail-drafts)).
- **Categories** — 2×2 grid of badge toggles, one group per category; multiple values selectable per category; values sorted alphabetically; **"+ Add" button in each group** to create new category values on the fly (auto-selected after creation, race-condition safe via `pendingAdd` promise tracking; a failed creation is caught so it can't break Save)
- **Open Points** (rich text — see Rich Text Editor section; the log's main description, DB column `description`)
- **Closed Points** (rich text; DB column `closed_description`) — notes on resolved/done items, hidden by default in the views (see below)

Validation: **Title, Log Type, Due Date and Project are mandatory** — empty mandatory inputs get a red border, and Save/Create stays disabled until all are filled. Due Date is enforced UI-side only: legacy logs without one keep their NULL until edited, at which point a date must be set.

**Closed Points in the views** (project card log cards): when a log has Closed Points content, a thin separator line and an italic "**See more…**" link render below the open points. Clicking it expands the closed points inline (indented, left-bordered) and turns into "See less"; clicking doesn't open the Log Editor. Closed points are collapsed by default and all expanded while a log search is active (see the log search; the per-log choices are `closedPointsFlipped` / `toggleClosedPoints` in `store.ts`, never saved — on the Templates page, which has no search, they're always collapsed by default); there is no global expand toggle (the "Closed points" header button was removed in 0.4.14). Empty-but-saved rich text (e.g. `<p><br></p>`) is not treated as content (`hasRichText()` in `types.ts`).

### Project Editor (slide-in panel, 480px wide)

Fields:
- **Title** (required) / **Date** (required — same row, Title takes 2× width). Date is pre-filled with **today** for every new project (top-level, sub-project, template, Settings quick-add) and places the project on the Calendar view; an emptied Date gets a red border and **Create/Save stays disabled** until one is set.
- Description
- Start Date, End Date (optional, no logic enforced — same row). A **new project's Start Date is pre-filled with today** (since 1.0.8 — also for sub-projects and projects quick-added from Settings); End Date starts empty
- Parent Project + Closed checkbox (same row; parent takes 3× width)
- **People** (since 1.0.20 — [`project_people`](#table-project_people)): one row per person on the project, A-Z — name, current position and **✕** to remove them; your row (you first) is tinted fuchsia with a **ME** tag (since 1.0.29). No *Assign me* button here: use the picker. Below, a search box adds someone (see [Person picker](#person-picker)). With at least one person, an **Email everyone** button sits next to the section title (subject = the project path, as on the card, built from the title and parent being edited). Nothing is saved until **Save**.
- **Default Categories** — 2×2 grid of badge toggles; categories assigned here are inherited by all logs in this project and descendant sub-projects; includes "**+ Add**" inline creation per category
- Delete (blocked if sub-projects or logs exist — move or delete the logs first)

### Person Picker

The search box that adds a person in the Project Editor (People) and the Log Editor (Assigned to) — `PersonPicker.svelte`. People are created on the People page, not here.
- Focusing it opens the list of everyone not added yet, A-Z (you first, your name in fuchsia with a **ME** tag), each with their position and email; typing narrows it (same matching as the [People page](#people-page) search).
- **↑ / ↓** move the highlight, **Enter** or a click adds the highlighted person, **Escape** clears the text and leaves the box. The box stays focused after a pick, so several people can be added in a row.
- When the list is empty it says why: *"No people yet — add them in the People tab."*, *"No one matches "…"."* or *"Everyone is already added."*
- The list sits in the page flow under the box (not floating). The component has a single root element: as two siblings directly in the editors' flex-column panel body, the scrollable list was squashed to a thin line.

### Rich Text Editor

**Link color**: links inside rich text (log open/closed points in the Project view, and inside the editor) use a theme token `--link` defined in `+layout.svelte` — blue `#2563eb` in light mode, light blue `#60a5fa` in dark mode (the browser default dark blue was unreadable on the dark background). Applied with `!important` so links pasted with an inline color (e.g. Outlook's dark blue) follow the theme too.

Built on `contenteditable` with `document.execCommand`. The same toolbar appears **above and below** the text area (identical buttons, shared state — e.g. Bold highlights in both), so long notes can be formatted without scrolling back up. The bottom toolbar's table picker opens upward. Toolbar:
- **B** / *I* toggle buttons (highlights when active)
- **Bullet list** / **Numbered list** toggle buttons (highlight when cursor is inside a list; click again to remove)
- Font size selector (Small / Normal / Large / Huge)
- **Table** button: opens a hover grid picker (up to 6×6) to choose dimensions; inserts a table whose first row is a header
- **Clear formatting** button: strips bold/italic/color/font-size and background colors (e.g. highlights pasted from Outlook, Word or a web page) from the selection; lists and links are kept. It runs `removeFormat`, then removes `background`/`background-color`/`background-image` from every element holding selected text, ancestors included: Chromium's `removeFormat` (WebView2 on Windows) leaves backgrounds on blocks (`<p>`, `<div>`, `<td>`…). A neighbor that only touches the selection's edge keeps its background. On Windows, a partial selection inside a highlighted block clears the whole block's highlight; on Mac (WebKit) only the selected part loses it
- **Default color** swatch (empty circle with a slash) — removes any applied text color so the text follows the theme again (light/dark). Works on a selection, or with a collapsed caret for the next typed text. `execCommand` has no "remove color", so it applies a throwaway marker color (forcing the browser to split colored ancestors around the selection) and immediately strips it
- 8 color swatches
- When the cursor is inside a table, four contextual buttons appear at the end of the toolbar: **+ Row** (below current), **− Row**, **+ Col** (after current), **− Col**. Removing the last remaining row or column deletes the table.

Additional behaviors:
- **Pasting a bare URL** (`https://...`) automatically converts it to a clickable `<a>` link
- **Pasting an image** (a screenshot, or a picture copied from an app or web page) embeds it as a `data:image/…;base64` `<img>` in the HTML, shown at most the width of the editor/card. `onPaste` reads the clipboard image file with `FileReader`; left to the webview, the image became a temporary `blob:`/`webkit-fake-url:` URL that the sanitizer stripped, so it showed until save and was gone on reopen. When the clipboard also has HTML with text (Word/Outlook add a picture of the whole selection), the HTML wins. The sanitizer keeps an `<img>` only when its `src` is a `data:image/` URL (the only image source the CSP allows besides the app); images pasted inside HTML with `http`/`file`/`cid` sources are dropped. Images are stored full size in the DB column (no downscaling).
- **Clicking a link** (Ctrl/Cmd+click in the editor, or click in the log card description) opens it in the system default browser via `opener:allow-default-urls`
- **Tab** inside a list item indents it (creates a nested sub-list); **Shift+Tab** outdents it. This also works inside a table cell — when the caret is in a list within the cell, list indentation takes priority. Otherwise, inside a table, **Tab/Shift+Tab** move to the next/previous cell, and Tab in the last cell appends a new row. Outside both, Tab inserts 4 spaces.
- Tables are stored as plain `<table>/<tr>/<th>/<td>` HTML (allowed by the DOMPurify sanitizer along with `colspan`/`rowspan`) and rendered with themed borders in the editor, project cards and log cards.

### Links

Links in the rich text editor and log card descriptions open in the **system default browser** via `@tauri-apps/plugin-opener` (`openUrl`). Permission: `opener:allow-open-url` in `src-tauri/capabilities/default.json`.

### Email buttons (mail drafts)

Since 1.0.20, projects and logs with people have an **Email** button (`EmailButton.svelte`): on the project card's people row and in the Project Editor (**Email everyone** — everyone on the project), and on a log's assignee line and in the Log Editor (the people assigned to the log). It **opens a new email draft in the email app chosen in [Settings → Email](#settings-page)** — by default the **new Outlook** on Windows and the default email app on macOS — addressed to those people, with a subject: the **project path** (e.g. "Client X › Phase 1") or the **log title**. **Nothing is sent**: you write and send the email yourself; nobody is notified by the app.

- The draft is a `mailto:` link (`mailtoUrl()` in `src/lib/people.ts`, unit-tested). The addresses are separated by **`;` on Windows** (Outlook's usual separator — classic Outlook rejects `,`) and by `,` elsewhere (`mailtoSeparator()`, from `navigator.platform`). Addresses are trimmed, blank ones skipped and duplicates (case-insensitive) dropped; only the subject is set (no body).
- **Opening it** (since 1.0.21): the button calls the Rust command `open_email_draft(app, url)` (`openEmailDraft()` in `src/lib/emailApp.ts`; the command is in `src-tauri/src/email_draft.rs`, run off the main thread). Until 1.0.20 the link always went to the system's default app for email links, which on some Windows PCs is a **browser**: clicking opened the browser and nothing else. The Outlook choices now launch Outlook itself, whatever that default is:
  - **Outlook (new)** (Windows): the new Outlook is a Store app (package family `Microsoft.OutlookForWindows_8wekyb3d8bbwe`). Its app id is read from the package installed for the current user (when Windows can't list packages, `Microsoft.OutlookForWindows_8wekyb3d8bbwe!Microsoft.OutlookforWindows` is tried), then Windows is asked to activate it for the link (`IApplicationActivationManager::ActivateForProtocol`) — what Windows does itself when the new Outlook is the default for email links. Not installed → error.
  - **Outlook (classic)** (Windows): `outlook.exe /c ipm.note /m "<mailto link>"` — the command classic Outlook registers with Windows for email links; `outlook.exe` is found through its *App Paths* entry. Not installed → error.
  - **Windows default email app** / **Default email app** (macOS): the link goes to the system, which opens the app set for email links — on Windows *Settings → Apps → Default apps → MAILTO* (if that's a browser, the browser opens); on macOS Mail → Settings → General → *Default email reader*.
  - **Microsoft Outlook** (macOS): `open -b com.microsoft.Outlook <mailto link>`. Not installed → error.
  - The Windows launches (`src-tauri/src/email_draft/windows_launch.rs`, `windows` crate) each run on a thread of their own with COM initialized (single-threaded apartment), as ShellExecuteEx and the activation manager require.
- **When the app can't be opened** (not installed, launch refused…), a red bubble under the button gives the reason (with Windows' error code when there is one) and suggests another app in Settings → Email. It's attached to the app's outer element (`.app-shell`, which holds the theme colors), so no card or panel clips it, and closes on the next click anywhere on the page or with **×**. While the app is being opened the button is disabled, so a double click can't open two drafts.
- People without an email address are left out: the tooltip names them. When nobody has one, the button is disabled (tooltip *"No email address for the people on this project"*).
- Clicking the button never opens the editor or the log behind it.

### Tray Icon & "Logs hidden" Mode (screen sharing)

The app puts an icon in the system tray (Windows notification area / macOS menu bar), built in `setup_tray()` in `src-tauri/src/lib.rs` (Tauri `tray-icon` feature). It lets the user bring NoteLedger up during a screen share to pick a link without showing their logs.

- **Left-click on the tray icon**: turns on **Logs hidden** mode and switches to the **Project view** (where the links are), whatever page was open, then brings the window to the front (restored if minimized). Order matters so the logs are never on screen on the way: Rust emits `show-logs-hidden` to the page; the listener in `+layout.svelte` sets the `logsHidden` store, navigates to `/projects`, waits for Svelte to apply it (`tick()`), then calls the `show_main_window` command, which waits ~80 ms for a paint and only then unminimizes, shows and focuses the window. If the page doesn't answer, the window stays where it was.
- **Right-click on the tray icon**: a menu with **Quit Note Ledger** only — the way to quit the app.
- **The window's close button minimizes** the window to the taskbar instead of quitting (`on_window_event` → `CloseRequested` → `prevent_close()` + `minimize()` in `lib.rs`), so the app and its tray icon keep running. Click the app in the taskbar to bring it back as usual.
- **Opening the app normally** (taskbar, Alt+Tab, Dock) doesn't change the mode.
- **Only one Note Ledger can run at a time** (`tauri-plugin-single-instance`, registered first in `run()` in `lib.rs`). Launching it again — Start menu, desktop shortcut, Dock — while it's already running (even minimized) doesn't open a second copy: the running window is restored and brought to the front, exactly like a taskbar click (Logs hidden mode isn't touched), and the new copy exits at once. The database is opened in `setup` (`open_database()`), which runs only after the plugin has checked, so a second copy never opens, backs up or migrates the database.
- **What's hidden** while the mode is on: every log list on project cards, open and closed sides included (Project view and Templates, as if all cards were folded; the fold chevron is disabled), the log rows on Calendar cards (project names stay), the event timelines (the strips on the project cards; on the Timeline page, the events and their counts — project names stay), the "+" add-log buttons and the empty-state messages about logs. An open Log Editor is hidden too, but stays mounted, so an unsaved edit reappears intact when the mode is turned off. The people assigned to logs go with the log rows, and the Person Editor's **Assigned logs** list reads *"Logs are hidden."* (its count stays). Projects, their category badges, links, **people** (since 1.0.20) and log counts stay visible — including the People page's *Open logs* numbers.
- **The "Hide logs" toggle**: in the Project view menu bar, right after the log search (the place for immediate filters), an eye button switches the mode on and off by hand. While the mode is on it reads **"Logs hidden"** in amber. It's the only way to turn the mode off; "Clear all" doesn't reset it, and other views show no indicator.
- The mode is never saved: the app always starts with logs visible.
- Window previews (taskbar hover, Alt+Tab) show whatever the window last displayed, so open the app from the tray icon, not the taskbar, while sharing.
