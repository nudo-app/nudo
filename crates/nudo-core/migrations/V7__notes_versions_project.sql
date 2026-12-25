-- The project the task was in when the version was replaced: only who reaches it reads the
-- version, wherever the task is now. For those from before, the project it is in today. It
-- references nothing: a version of a project that is gone is read by nobody.
ALTER TABLE task_notes_versions ADD COLUMN project_id TEXT;
UPDATE task_notes_versions
SET project_id = (SELECT project_id FROM tasks WHERE id = task_notes_versions.task_id);
