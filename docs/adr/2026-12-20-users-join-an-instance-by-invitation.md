# Users join an instance by invitation

- Status: Accepted; amends [0012](0012-multi-user-within-an-instance.md) and [0048](0048-devices-pair-with-a-single-use-code.md). Amended by [2026-12-25-sharing-a-project-invites-the-user](2026-12-25-sharing-a-project-invites-the-user.md)
- Date: 2026-12-20

## Context

[0012](0012-multi-user-within-an-instance.md) decided that one `nudod` serves several users with owners, members and a filtered `/events`, and [0048](0048-devices-pair-with-a-single-use-code.md) left everything about a second user for later (its R7). Today there is one user, the admin: every session belongs to them, projects have no owner, a key is unique in the whole instance and the Inbox is one for the instance. The pairing code of 0048 already is the way a device gets in; a person joining is the same step with a new user behind it.

Two things in the old records are out of date. 0012 says its migration is `V7`, but the schema restarted at V1 ([0153](0153-the-schema-restarts-at-v1-before-the-first-release.md)) and the ownership migration is `V3`. 0048 says in its Consequences that the client is not built, and it is (`nudo login`, `nudo device add`, the QR and the `nudo://pair` link).

## Decision

1. **A user joins by invitation, which is a pairing.** The invitation is a `pairings` row with the name of the new user (`invite_name`) and is redeemed with `POST /pair` like any pairing code. Only the admin creates one. It lasts 24 hours (a pairing for a device of an existing user keeps its 10 minutes), the inviter sets the name, and redeeming it creates the user and their first session. A pairing for a new device of an existing user records that user in `pairings.user_id`.
2. **The admin manages users and never sees other users' data.** The admin invites and removes users and revokes devices; their projects and tasks are as private from the admin as from anyone else. Backups copy the whole database and stay an instance-level operation of whoever runs the server.
3. **Everyone sees the list of names** of the instance's users, so a project can be shared with someone by name.
4. **Roles.** A project has an `owner` (one, its creator, who can share and delete it and move its ownership) and `editor` members (read and write its tasks, labels and comments, but not share, rename or delete the project). Instance-wide routes (`/shutdown`, `/backup`, inviting and removing users) are for the admin only.
5. **A resource without access answers 404, never 403**, so a response does not tell whether someone else's project or task exists.
6. **`/events` is filtered when serving.** Every log row has a `project_id`, so the stream drops what the subscriber cannot see; the log and the cursor do not change. A stream has one set of visible projects, and a change in the members of a project (someone is added or removed, or a project is shared or deleted) sends that stream a `Resync`.
7. **Removing a user.** Their private projects go to the trash of the purge and are deleted for good by it; the projects they share pass to the member who was added first (`added_at`), as owner. Their sessions are revoked and their name becomes free (`users.removed_at`, with the unique name index only over users not removed).
8. **The V3 migration gives everything to the admin.** `V3__multi_user.sql` rebuilds `projects` with `owner_id` and `UNIQUE (owner_id, key)`, `project_keys` with `owner_id`, and `project_paths` with `user_id` in its key; creates `project_members` with a row `owner` for every project; adds `users.removed_at`, the unique index on the name ignoring case, and `pairings.user_id` and `invite_name`. It creates the admin when there is none and assigns every project, key and path to them. `project_remotes` stays global. Nothing filters yet, so a single user works exactly as before; routes and the store start to filter in later parts, and no second user can exist before they do.

## Consequences

- The first step changes no behaviour: the schema, the migration, the inbox looked up by `(owner_id, key)` and a new project written with its owner and member row.
- Names are unique ignoring case among the users not removed, so a person who leaves frees their name.
- The 40 bits of a pairing code and the limit of failed attempts per IP of `POST /pair` make a code that lasts 24 hours safe enough.
- A user sees their own projects with the same key as another user's: keys are no longer unique in the instance, so a project is looked up among the ones the user can access.
- The `Resync` on member changes costs a full reload for the streams of the affected users.
- Sharing individual tasks outside a shared project, assignees and reminders stay as 0012 left them.

## Alternatives considered

- **A password or an account created by the admin.** It brings a credential to leak and to reset; the pairing code already is the way in.
- **The admin sees everything.** It is simpler to build and to recover from, and it was set aside: someone invited to an instance should not have their tasks read by whoever runs it by default.
- **403 for a project the user cannot access.** It would confirm that the project exists.
- **Filtering the log when writing it, one log per user.** The log has one cursor for all; filtering when serving keeps the log and its resume as they are ([2026-12-19-the-events-stream-resumes-from-a-log-in-the-store](2026-12-19-the-events-stream-resumes-from-a-log-in-the-store.md)).
- **Giving a removed user's shared projects to the admin.** The oldest member knows the project; the admin is the fallback only when there is no other member.
