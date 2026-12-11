-- The `preparing` stage is `planning` (ADR 0126): in each project's stages and in its tasks'
-- `stage` and `completed_from`, deleted tasks included, `updated_at` and `stage_entered_at`
-- untouched: the rename is not an edit. A project that already has a `planning` stage of its
-- own keeps both as they are.
UPDATE tasks SET stage = 'planning'
WHERE stage = 'preparing'
  AND NOT EXISTS (SELECT 1 FROM project_stages s
                  WHERE s.project_id = tasks.project_id AND s.id = 'planning');
UPDATE tasks SET completed_from = 'planning'
WHERE completed_from = 'preparing'
  AND NOT EXISTS (SELECT 1 FROM project_stages s
                  WHERE s.project_id = tasks.project_id AND s.id = 'planning');
UPDATE project_stages SET id = 'planning'
WHERE id = 'preparing'
  AND NOT EXISTS (SELECT 1 FROM project_stages s
                  WHERE s.project_id = project_stages.project_id AND s.id = 'planning');
