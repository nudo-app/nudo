-- The local wall-clock time of the day a task is due, `HH:MM:SS`; NULL means all day.
-- Only set when `due_date` is (ADR 0054).
ALTER TABLE tasks ADD COLUMN due_time TEXT;
