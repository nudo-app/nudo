-- Who created and who completed each task, and who wrote each comment (ADR 0040, point 7),
-- for shared projects. The server fills them with the acting user; a row written by nobody
-- (a sync with a forge, a database from before this migration restored from a backup) has
-- none. Everything that exists was written by the admin, the only user so far.

ALTER TABLE tasks ADD COLUMN created_by TEXT REFERENCES users (id);
ALTER TABLE tasks ADD COLUMN completed_by TEXT REFERENCES users (id);
ALTER TABLE comments ADD COLUMN created_by TEXT REFERENCES users (id);

CREATE TEMP TABLE admin_for_v4 AS
SELECT id FROM users WHERE is_admin = 1 ORDER BY created_at, id LIMIT 1;

UPDATE tasks SET created_by = (SELECT id FROM admin_for_v4);
UPDATE tasks SET completed_by = (SELECT id FROM admin_for_v4) WHERE completed_at IS NOT NULL;
UPDATE comments SET created_by = (SELECT id FROM admin_for_v4);

DROP TABLE admin_for_v4;
