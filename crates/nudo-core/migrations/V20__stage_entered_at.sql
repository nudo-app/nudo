-- When a task entered its current stage (ADR 0117): it orders the tasks within each stage
-- section, the last one in first. It changes if and only if the stage changes, and is null
-- if and only if the stage is. There is no history of stage changes, so the tasks that
-- have a stage take their last update, copied as it is stored so that both compare alike.
ALTER TABLE tasks ADD COLUMN stage_entered_at TEXT;
UPDATE tasks SET stage_entered_at = updated_at WHERE stage IS NOT NULL;
