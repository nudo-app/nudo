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
