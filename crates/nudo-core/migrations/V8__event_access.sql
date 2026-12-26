-- Whose access to a project each logged write changed: `events` says which project a row is
-- about, not who the change affects, and deleting a project takes its members with it. A
-- client of one of these users that resumes from before `seq` must reload. A row goes with
-- its event when the log is pruned; it has no key into `users`, as a removed user is in it.
CREATE TABLE event_access (
    user_id TEXT NOT NULL,
    seq     INTEGER NOT NULL REFERENCES events (seq) ON DELETE CASCADE,
    PRIMARY KEY (user_id, seq)
) WITHOUT ROWID;

CREATE INDEX event_access_seq ON event_access (seq);
