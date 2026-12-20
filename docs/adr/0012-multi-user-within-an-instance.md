# 0012. Multi-user within an instance

- Status: Accepted (not implemented), amended by [0048](0048-devices-pair-with-a-single-use-code.md) and [2026-12-20-users-join-an-instance-by-invitation](2026-12-20-users-join-an-instance-by-invitation.md); refined by [0049](0049-nudod-speaks-plain-http-behind-a-proxy.md). The note about migration `V7` is void: the ownership migration is `V3__multi_user.sql`
- Date: 2026-10-20

## Context

Multi-user support within one `nudod` instance is a prerequisite for notifications ([0013](0013-push-notifications-through-own-gateway.md)). Today there is one global `NUDO_TOKEN`, and the `/events` SSE emits every event to everyone.

## Decision

- **Users and sessions:** a `users` table (with `is_admin`) and a **per-device token** instead of the global `NUDO_TOKEN`: `sessions(token_hash, user_id, device_name, created_at, last_used_at, revoked_at)`. Each device can be revoked without touching the others. Agents use the CLI's token and act as its user. In local mode (loopback) there is an implicit user and no login is needed.
- **Login method, closed by [0048](0048-devices-pair-with-a-single-use-code.md): no passwords, devices pair with a single-use code.** The options considered were: password (`argon2`) with single-use invitations created by the admin, Tailscale whois (tailnet user → nudo user) or OIDC (Authelia, Authentik…). All of them end up issuing the same per-device token, so the rest of the design does not depend on this decision.
- **Shared projects:** each project has an owner and members. Each user has their Inbox and their private projects; sharing a project turns it into a common list that all members see and edit (for example, a team on the same repo).
  ```
  projects(..., owner_id)                      -- key unique per user: UNIQUE(owner_id, key)
  project_members(project_id, user_id, role)   -- role: owner | editor
  project_paths(user_id, machine, path, project_id)
  tasks(..., created_by, assignee_id NULL, completed_by NULL)
  reminders(task_id, from_user, to_user, remind_at, sent_at)
  ```
- **Assigning** a task to a member (`assignee_id`) and **reminders** between users are the events that will generate notifications. `created_by` and `completed_by` make it possible to show who did what.
- **Project resolution:** the key is looked up among the projects accessible to the user, and there can be at most one per key. If the recipient of a shared project already has another with the same key, it is rejected with a clear error; they are not merged, because there is no real use case.
- Sharing **individual tasks** outside a shared project is left for later (`task_shares` and a "Shared with me" view).
- **Code:** `Store` operations receive the acting user and filter by access from a single point (`accessible_projects(user)`). The `nudod` middleware resolves the user from the token. **The `/events` SSE filters events by user**; today it emits them to everyone. "Today" still comes from the client, backups still copy the whole database and, with simultaneous edits, the last write wins (`updated_at`).
- **Migration** (`V7` for the users and sessions, see the note below): creates an initial admin user, and, in the multi-user phase, assigns all existing data to it and changes `UNIQUE(key)` to `UNIQUE(owner_id, key)`. If `NUDO_TOKEN` exists, it becomes a session of that admin, so current clients keep working.
- **Access:** Tailscale (sharing the node) as now, or public HTTPS behind a reverse proxy. The latter becomes reasonable with accounts and per-device tokens, and will probably be the norm for those who use the store apps.
- Federation between instances: out of scope.

Note (2026-11-09, moved from PLAN.md): `V2` was later taken by `V2__project_keys.sql`, so this migration will get the next free number.

Note (2026-11-17): the migration is `V7`, and in the internet phase it only creates `users` and `sessions` ([0048](0048-devices-pair-with-a-single-use-code.md)). Ownership and `UNIQUE(owner_id, key)` need a later migration, in the multi-user phase.

## Consequences

- Not implemented as of 2026-11-09.

## Alternatives considered

- Login method: closed by [0048](0048-devices-pair-with-a-single-use-code.md), which sets aside password with invitations, Tailscale whois and OIDC.
- Merging projects that share a key: rejected, because there is no real use case.
- Federation between instances: out of scope.
