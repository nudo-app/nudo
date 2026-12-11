-- The stages of each project (ADR 0112). A project without rows has `open` and
-- `needs-input` with their default name and colour, so only configured projects have any.
CREATE TABLE project_stages (
    project_id  TEXT    NOT NULL REFERENCES projects (id),
    id          TEXT    NOT NULL,
    name        TEXT,
    color       INTEGER NOT NULL CHECK (color BETWEEN 0 AND 16777215),
    color_light INTEGER CHECK (color_light BETWEEN 0 AND 16777215),
    blink       INTEGER NOT NULL DEFAULT 0,
    position    INTEGER NOT NULL,
    PRIMARY KEY (project_id, id)
) WITHOUT ROWID;

-- Every project that has a task with a stage besides `open` and `needs-input`, now or
-- when it was completed (deleted tasks included), gets those two and the template, in
-- that order. Their ids are already the new ones: V17 renamed them.
WITH template (id, color, color_light, blink, position) AS (
    VALUES ('open',        0x5fffff, 0x008787, 0, 0),
           ('needs-input', 0xff8787, 0xd70000, 0, 1),
           ('preparing',   0xffff00, 0xaf8700, 0, 2),
           ('ready',       0x00d75f, 0x00af00, 0, 3),
           ('in-progress', 0x5fafff, 0x005fd7, 1, 4),
           ('on-review',   0xffff00, 0xaf8700, 1, 5)
)
INSERT INTO project_stages (project_id, id, color, color_light, blink, position)
SELECT p.id, s.id, s.color, s.color_light, s.blink, s.position
FROM projects p, template s
WHERE EXISTS (
    SELECT 1 FROM tasks t
    WHERE t.project_id = p.id
      AND ((t.stage IS NOT NULL AND t.stage NOT IN ('open', 'needs-input'))
        OR (t.completed_from IS NOT NULL AND t.completed_from NOT IN ('open', 'needs-input')))
);
