-- The session that asked for a code: revoking it voids the codes nobody has used yet. NULL for
-- one made on the server's own machine, and for those from before.
ALTER TABLE pairings ADD COLUMN created_by_session TEXT REFERENCES sessions (id) ON DELETE SET NULL;
