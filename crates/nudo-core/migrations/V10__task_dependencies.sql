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
