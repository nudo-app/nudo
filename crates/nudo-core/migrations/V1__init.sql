-- The nudo schema. Timestamps are UTC text; IDs are UUIDv7 text. The schema restarted at V1
-- before the first release (ADR 0153); from here on a change is a new V<n>__<name>.sql.

CREATE TABLE projects (
    id          TEXT PRIMARY KEY,
    key         TEXT NOT NULL UNIQUE,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('git', 'dir', 'inbox')),
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    archived_at TEXT
);

-- Known paths of each project, per machine. A path points to a single project.
CREATE TABLE project_paths (
    machine    TEXT NOT NULL,
    path       TEXT NOT NULL,
    project_id TEXT NOT NULL REFERENCES projects (id),
    PRIMARY KEY (machine, path)
);

-- More keys of a project, besides `projects.key`: the other remotes of a repo. A key points
-- to a single project.
CREATE TABLE project_keys (
    key        TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id)
);

CREATE TABLE tasks (
    id               TEXT PRIMARY KEY,
    project_id       TEXT NOT NULL REFERENCES projects (id),
    parent_id        TEXT REFERENCES tasks (id),
    title            TEXT NOT NULL,
    notes_md         TEXT NOT NULL DEFAULT '',
    due_date         TEXT,
    completed_at     TEXT,
    position         REAL NOT NULL,
    created_at       TEXT NOT NULL,
    updated_at       TEXT NOT NULL,
    deleted_at       TEXT,
    -- The local wall-clock time of the day a task is due, `HH:MM:SS`; NULL means all day.
    -- Only set when `due_date` is (ADR 0054).
    due_time         TEXT,
    -- The stage of a task (ADR 0072): a free id (ADR 0112), or NULL for none. No CHECK: the
    -- store refuses to write a stage it does not know and reads one as `unknown`.
    stage            TEXT,
    -- The stage the task had when it was completed.
    completed_from   TEXT,
    -- When the task entered its current stage (ADR 0117): it orders the tasks within each
    -- stage section, the last one in first. It changes if and only if the stage changes, and
    -- is null if and only if the stage is.
    stage_entered_at TEXT
);

-- The queries by project filter by a prefix of these columns; `due_date` makes the overdue
-- count of `list_projects` answer from the index alone (ADR 0088). The activity index is
-- separate because one with `updated_at` after `due_date` makes `max(updated_at)` walk a
-- range instead of a single entry.
CREATE INDEX tasks_by_project ON tasks (project_id, deleted_at, completed_at, due_date);
CREATE INDEX tasks_by_project_activity ON tasks (project_id, deleted_at, updated_at);
CREATE INDEX tasks_by_parent ON tasks (parent_id);
CREATE INDEX tasks_by_due ON tasks (due_date) WHERE due_date IS NOT NULL;

-- Labels of tasks (ADR 0029). A label belongs to a project, and its name is unique there,
-- ignoring ASCII case. `color` is 0xRRGGBB.
CREATE TABLE labels (
    id          TEXT PRIMARY KEY,
    project_id  TEXT NOT NULL REFERENCES projects (id),
    name        TEXT NOT NULL,
    color       INTEGER NOT NULL CHECK (color BETWEEN 0 AND 16777215),
    description TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE UNIQUE INDEX labels_by_name ON labels (project_id, name COLLATE NOCASE);

-- The labels each task has. A label and its task are always in the same project.
CREATE TABLE task_labels (
    task_id  TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    label_id TEXT NOT NULL REFERENCES labels (id) ON DELETE CASCADE,
    PRIMARY KEY (task_id, label_id)
);

CREATE INDEX task_labels_by_label ON task_labels (label_id);

-- Comments on tasks (ADR 0030): Markdown, newest last. They go with their task.
CREATE TABLE comments (
    id           TEXT PRIMARY KEY,
    task_id      TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    body_md      TEXT NOT NULL,
    created_at   TEXT NOT NULL,
    -- Who wrote the comment (ADR 0040): the name as shown.
    author       TEXT NOT NULL DEFAULT '',
    kind         TEXT NOT NULL DEFAULT 'note',
    options      TEXT NOT NULL DEFAULT '[]', -- JSON array
    reply_to     TEXT REFERENCES comments (id) ON DELETE SET NULL,
    withdrawn_at TEXT
);

CREATE INDEX comments_by_task ON comments (task_id, created_at);
CREATE INDEX comments_by_reply ON comments (reply_to) WHERE reply_to IS NOT NULL;

-- Links of tasks to issues and pull requests of forges (ADR 0038, amended by 0039). A
-- remote item belongs to its task for good: a detached link stays as a tombstone, and the
-- rows go with their task. `project_remotes` says where a sync imports.
CREATE TABLE task_links (
    id                TEXT PRIMARY KEY,
    task_id           TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    source            TEXT NOT NULL,
    kind              TEXT NOT NULL,
    remote_id         TEXT NOT NULL,
    url               TEXT NOT NULL,
    title             TEXT NOT NULL DEFAULT '',
    state             TEXT NOT NULL DEFAULT '',
    state_at          TEXT,
    completed_task_at TEXT,
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL,
    detached_at       TEXT,
    -- A name the user gives a link, shown in place of its short reference (ADR 0104). Empty
    -- until given; a sync never touches it.
    name              TEXT NOT NULL DEFAULT ''
);

-- Several tasks can link the same item; one task links it once (ADR 0094, point 4).
CREATE UNIQUE INDEX task_links_by_task_and_remote
    ON task_links (task_id, source, kind, remote_id);
CREATE INDEX task_links_by_remote ON task_links (source, kind, remote_id);

CREATE TABLE project_remotes (
    source     TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id) ON DELETE CASCADE
);

-- Users and per-device sessions (ADR 0048). There is one user, the admin, who owns
-- everything; the multi-user machinery (owners, members) is not here (ADR 0012).
CREATE TABLE users (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    is_admin   INTEGER NOT NULL,
    created_at TEXT NOT NULL
);

-- A session is one device's login. Only the SHA-256 of its token is stored.
-- `from_env` marks the session that `NUDO_TOKEN` is imported as.
CREATE TABLE sessions (
    id           TEXT PRIMARY KEY,
    user_id      TEXT NOT NULL REFERENCES users(id),
    token_hash   BLOB NOT NULL UNIQUE,
    device_name  TEXT NOT NULL,
    from_env     INTEGER NOT NULL DEFAULT 0,
    created_at   TEXT NOT NULL,
    last_used_at TEXT,
    revoked_at   TEXT
);

-- Single-use codes that pair a new device (ADR 0048). Only the SHA-256 of the normalised
-- code is stored. A code is redeemed once (`used_at`) before `expires_at`, and the device
-- name is stored with it, because the redemption takes the code only.
CREATE TABLE pairings (
    id          TEXT PRIMARY KEY,
    code_hash   BLOB NOT NULL UNIQUE,
    device_name TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    expires_at  TEXT NOT NULL,
    used_at     TEXT
);

-- Dependencies between tasks (ADR 0059): `task_id` waits for `depends_on_id`. The pair is the
-- identity. Both ends cascade, so purging a task or deleting a project removes its rows;
-- soft-deleting a task leaves them, and reads skip the tasks that are deleted.
CREATE TABLE task_dependencies (
    task_id       TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    depends_on_id TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    created_at    TEXT NOT NULL,
    PRIMARY KEY (task_id, depends_on_id),
    CHECK (task_id <> depends_on_id)
) WITHOUT ROWID;

CREATE INDEX task_dependencies_by_dependency ON task_dependencies (depends_on_id);

-- The stages of each project (ADR 0112). A project without rows has `open` and
-- `needs-input` with their default name and colour, so only configured projects have any.
-- `tone` is a tone or a role of the theme (ADR 0137); `color` and `color_light` stay as the
-- fallback for whoever does not know the tone.
CREATE TABLE project_stages (
    project_id  TEXT    NOT NULL REFERENCES projects (id),
    id          TEXT    NOT NULL,
    name        TEXT,
    color       INTEGER NOT NULL CHECK (color BETWEEN 0 AND 16777215),
    color_light INTEGER CHECK (color_light BETWEEN 0 AND 16777215),
    blink       INTEGER NOT NULL DEFAULT 0,
    position    INTEGER NOT NULL,
    tone        TEXT,
    PRIMARY KEY (project_id, id)
) WITHOUT ROWID;

-- The previous versions of a task's notes (ADR 0116): one row for each change, numbered per
-- task and never reused, so that the history can be listed and a version put back. They go
-- with their task, and only the last few are kept.
CREATE TABLE task_notes_versions (
    task_id     TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    seq         INTEGER NOT NULL,
    notes_md    TEXT NOT NULL,
    replaced_at TEXT NOT NULL,
    replaced_by TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (task_id, seq)
);

-- Full-text search over title and notes (external-content table kept in sync by triggers).
CREATE VIRTUAL TABLE tasks_fts USING fts5 (
    title, notes_md,
    content = 'tasks', content_rowid = 'rowid',
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER tasks_fts_insert AFTER INSERT ON tasks BEGIN
    INSERT INTO tasks_fts (rowid, title, notes_md) VALUES (new.rowid, new.title, new.notes_md);
END;

CREATE TRIGGER tasks_fts_delete AFTER DELETE ON tasks BEGIN
    INSERT INTO tasks_fts (tasks_fts, rowid, title, notes_md)
    VALUES ('delete', old.rowid, old.title, old.notes_md);
END;

CREATE TRIGGER tasks_fts_update AFTER UPDATE OF title, notes_md ON tasks BEGIN
    INSERT INTO tasks_fts (tasks_fts, rowid, title, notes_md)
    VALUES ('delete', old.rowid, old.title, old.notes_md);
    INSERT INTO tasks_fts (rowid, title, notes_md) VALUES (new.rowid, new.title, new.notes_md);
END;
