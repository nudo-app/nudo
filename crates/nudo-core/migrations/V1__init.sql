-- Initial nudo schema. Timestamps are UTC text; IDs are UUIDv7 text.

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

CREATE TABLE tasks (
    id           TEXT PRIMARY KEY,
    project_id   TEXT NOT NULL REFERENCES projects (id),
    parent_id    TEXT REFERENCES tasks (id),
    title        TEXT NOT NULL,
    notes_md     TEXT NOT NULL DEFAULT '',
    due_date     TEXT,
    completed_at TEXT,
    position     REAL NOT NULL,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT
);

CREATE INDEX tasks_by_project ON tasks (project_id, deleted_at, completed_at);
CREATE INDEX tasks_by_parent ON tasks (parent_id);
CREATE INDEX tasks_by_due ON tasks (due_date) WHERE due_date IS NOT NULL;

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
