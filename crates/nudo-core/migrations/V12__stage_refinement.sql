-- The `grooming` stage is called `refinement` (ADR 0082). Deleted tasks included, and
-- `updated_at` untouched: the rename is not an edit.
UPDATE tasks SET stage = 'refinement' WHERE stage = 'grooming';
