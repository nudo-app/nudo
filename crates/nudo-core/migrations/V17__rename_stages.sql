-- The stages are free ids (ADR 0112): `ci` folds into `on-review`, `refinement` is
-- `preparing` and `wip` is `in-progress`. Deleted tasks included, in `stage` and in
-- `completed_from`, and `updated_at` untouched: the rename is not an edit.
UPDATE tasks SET stage = 'on-review' WHERE stage = 'ci';
UPDATE tasks SET stage = 'preparing' WHERE stage = 'refinement';
UPDATE tasks SET stage = 'in-progress' WHERE stage = 'wip';
UPDATE tasks SET completed_from = 'on-review' WHERE completed_from = 'ci';
UPDATE tasks SET completed_from = 'preparing' WHERE completed_from = 'refinement';
UPDATE tasks SET completed_from = 'in-progress' WHERE completed_from = 'wip';
