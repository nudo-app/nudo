-- A name the user gives a link, shown in place of its short reference (ADR 0104). Empty
-- until given; a sync never touches it.
ALTER TABLE task_links ADD COLUMN name TEXT NOT NULL DEFAULT '';
