-- The stage of a task (ADR 0072): `grooming`, `ready`, `wip`, `on-review`, `ci` or
-- `needs-input`, or NULL for none. No CHECK: a new stage would need a table rebuild. The
-- store refuses to write a stage it does not know and reads one as `unknown`.
ALTER TABLE tasks ADD COLUMN stage TEXT;
