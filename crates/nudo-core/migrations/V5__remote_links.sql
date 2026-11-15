-- Links of tasks to issues and pull requests of forges (ADR 0038, amended by 0039). A
-- remote item belongs to one task for good: a detached link stays as a tombstone, and the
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
    detached_at       TEXT
);
CREATE UNIQUE INDEX task_links_by_remote ON task_links (source, kind, remote_id);
CREATE INDEX task_links_by_task ON task_links (task_id);

CREATE TABLE project_remotes (
    source     TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects (id) ON DELETE CASCADE
);
