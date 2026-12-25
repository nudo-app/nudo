-- The project the task was in when the version was replaced: only who reaches it reads the
-- version, wherever the task is now. Neither column references its table, because a version
-- outlives the project: once it is gone, `owner_id`, who owned it then, still reads it.
ALTER TABLE task_notes_versions ADD COLUMN project_id TEXT;
ALTER TABLE task_notes_versions ADD COLUMN owner_id TEXT;
-- Where the versions from before were written is not known. In a project of one user it makes
-- no difference; in a shared one they are left to who created the task.
UPDATE task_notes_versions
SET project_id = (
    SELECT t.project_id FROM tasks t
    WHERE t.id = task_notes_versions.task_id
      AND (SELECT count(*) FROM project_members m WHERE m.project_id = t.project_id) < 2
);
UPDATE task_notes_versions
SET owner_id = CASE
    WHEN project_id IS NULL
    THEN (SELECT created_by FROM tasks WHERE id = task_notes_versions.task_id)
    ELSE (
        SELECT user_id FROM project_members m
        WHERE m.project_id = task_notes_versions.project_id AND m.role = 'owner'
    )
END;
