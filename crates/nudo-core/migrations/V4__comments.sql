-- Comments on tasks (ADR 0030): Markdown, newest last. They go with their task.
CREATE TABLE comments (
    id         TEXT PRIMARY KEY,
    task_id    TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    body_md    TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX comments_by_task ON comments (task_id, created_at);
