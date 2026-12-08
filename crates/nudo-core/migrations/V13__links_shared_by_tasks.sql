-- Several tasks can link the same item; one task links it once (ADR 0094, point 4).
DROP INDEX task_links_by_remote;
CREATE UNIQUE INDEX task_links_by_task_and_remote
    ON task_links (task_id, source, kind, remote_id);
CREATE INDEX task_links_by_remote ON task_links (source, kind, remote_id);
-- Covered by the prefix of the new unique index.
DROP INDEX task_links_by_task;
