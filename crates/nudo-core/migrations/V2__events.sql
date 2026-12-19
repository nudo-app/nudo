-- The log of announced events, by reference: which entity changed, never its content, so a
-- row is about 100 bytes and nothing here is JSON. `seq` is never reused, not even after the
-- log is pruned; `tag` is random per row, so a cursor into a database restored from a backup
-- (whose `seq`s are reused by other events) is told apart from one into this history.
CREATE TABLE events (
    seq        INTEGER PRIMARY KEY AUTOINCREMENT,
    tag        INTEGER NOT NULL,
    at         INTEGER NOT NULL, -- unix ms, only to prune by age
    kind       TEXT NOT NULL CHECK (kind IN ('task', 'comment', 'project', 'labels')),
    project_id TEXT NOT NULL,
    task_id    TEXT,
    comment_id TEXT,
    parent_id  TEXT,
    created    INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX events_at ON events (at);
