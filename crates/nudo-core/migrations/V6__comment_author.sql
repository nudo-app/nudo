-- Who wrote a comment (ADR 0040): the name as shown. Comments written before this
-- have none.
ALTER TABLE comments ADD COLUMN author TEXT NOT NULL DEFAULT '';
