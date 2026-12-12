-- `list_projects` summarises every project from its task rows: open and overdue counts,
-- the newest `updated_at` and the newest `completed_at`. With these two indexes every one
-- of those searches is answered from the index alone (COVERING INDEX), without reading
-- the task rows.
--
-- `tasks_by_project` gains `due_date` for the overdue count; the queries that used it
-- (completions, ADR 0088) filter by a prefix and stay covered. The activity index is
-- separate because one with `updated_at` after `due_date` makes `max(updated_at)` walk
-- a range instead of a single entry.
DROP INDEX tasks_by_project;
CREATE INDEX tasks_by_project ON tasks (project_id, deleted_at, completed_at, due_date);
CREATE INDEX tasks_by_project_activity ON tasks (project_id, deleted_at, updated_at);
