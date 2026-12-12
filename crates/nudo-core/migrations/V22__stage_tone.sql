-- A stage's colour can be a tone or a role of the theme (ADR 0137). `color` and
-- `color_light` stay as the fallback for whoever does not know the tone.
ALTER TABLE project_stages ADD COLUMN tone TEXT;

-- (a) The stages of the template that keep the exact pair they had get their new tone or
-- role, and their fallback is rewritten to that tone's pair. Each one is matched on its own
-- id and its own old pair, before (b) looks at the rest.
UPDATE project_stages SET tone = 'blue', color = 0x5fafff, color_light = 0x005fd7
WHERE id = 'open' AND color = 0x5fffff AND color_light = 0x008787;
UPDATE project_stages SET tone = 'danger'
WHERE id = 'needs-input' AND color = 0xff8787 AND color_light = 0xd70000;
UPDATE project_stages SET tone = 'accent', color = 0x5fffff, color_light = 0x008787
WHERE id = 'planning' AND color = 0xffff00 AND color_light = 0xaf8700;
UPDATE project_stages SET tone = 'success'
WHERE id = 'ready' AND color = 0x00d75f AND color_light = 0x00af00;
UPDATE project_stages SET tone = 'warning', color = 0xffff00, color_light = 0xaf8700
WHERE id = 'in-progress' AND color = 0x5fafff AND color_light = 0x005fd7;
UPDATE project_stages SET tone = 'magenta', color = 0xff87d7, color_light = 0xaf0087
WHERE id = 'on-review'
  AND ((color = 0xff87d7 AND color_light = 0xaf0087)
    -- What V18 seeded, before the template moved on-review to magenta.
    OR (color = 0xffff00 AND color_light = 0xaf8700));

-- (b) Any other stage with one of the six pairs of the template gets that pair's ANSI tone,
-- so it looks the same. A stage with a colour of its own is left alone (c).
UPDATE project_stages SET tone = CASE
    WHEN color = 0x5fffff AND color_light = 0x008787 THEN 'cyan'
    WHEN color = 0xff8787 AND color_light = 0xd70000 THEN 'red'
    WHEN color = 0xffff00 AND color_light = 0xaf8700 THEN 'yellow'
    WHEN color = 0x00d75f AND color_light = 0x00af00 THEN 'green'
    WHEN color = 0x5fafff AND color_light = 0x005fd7 THEN 'blue'
    WHEN color = 0xff87d7 AND color_light = 0xaf0087 THEN 'magenta'
END
WHERE tone IS NULL;
