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
