# 0054. A due date with a time is a local wall-clock time

- Status: Accepted
- Date: 2026-11-17

## Context

`due_date` is only a day, and `parse_due` does not take a time, so a task cannot say "tomorrow at 10:00". An exact time is the groundwork for notifications ([0012](0012-multi-user-within-an-instance.md), [0013](0013-push-notifications-through-own-gateway.md)): nudo will notify at that time, or ahead of it, instead of only marking the day (#626).

Storing the instant in UTC was considered and rejected. The server does not know the client's time zone ("today" comes from the client), so it could not move the instant when a task is postponed, and a stored UTC instant next to `due_date` would be a second truth about the same day. The instant of a notification (`remind_at`, [0012](0012-multi-user-within-an-instance.md)) is computed by whoever creates the reminder, with the notified user's time zone, which does not exist yet.

## Decision

1. **A second field.** `tasks.due_time` (`TEXT`, `HH:MM:SS`, migration `V9`) is an optional local wall-clock time, with minute precision, next to `due_date`. It is "floating": 10:00 stays 10:00 if the user changes time zone. `due_date` keeps its type and meaning: the day for views, sections, filters, ordering and the overdue count.
2. **No time without a day.** A `due_time` with no `due_date` is `invalid`; removing the date removes the time.
3. **A patch that does not carry the time keeps it**, even when it changes `due_date`. Postponing, "today" and old clients do not lose it. `TaskPatch::due_time` is `Option<Option<NaiveTime>>`: absent leaves it, `null` clears it, a value sets it.
4. **`--due` writes the whole value.** A text without a time sends `due_time: null`, so it removes the time. There is no `--no-due-time`; `--no-due` removes both.
5. **Minute precision.** Seconds or fractions other than 0 are `invalid` in the store. On the wire a time is chrono's default text (`"10:00:00"`); `"10:00"` is read too.
6. **Parsing.** `nudo_core::due::parse_due_at` takes what `parse_due` takes, followed by a 24-hour `H:MM` or `HH:MM` time (`mañana 10:00`, `2026-11-20 18:30`, `2026-11-20T18:30`), or a bare time, which is today even if it has passed. It does not take an RFC 3339 instant with an offset. `parse_due` stays as it is.
7. **Overdue stays per day.** A time already past today changes neither the colour nor the sections, nor `--overdue`, nor the counter, and nothing wakes up at that time.

## Consequences

- Old clients and servers keep working: the field is optional on every wire type (`#[serde(default)]`).
- The CLI shows the time after the day in the list and in the detail (`cli-due-with-time`). The TUI follows in a second change.
- A task cannot be sorted by time within a day, and the time in the `@` suffix of quick add is not read yet.

## Alternatives considered

- **A UTC instant.** Rejected: see the context.
- **Truncating seconds.** Rejected in favour of refusing them, so what is stored is what was typed.
- **An absolute deadline with a time zone** ("the flight leaves at 18:30 CET"): a different concept, out of scope.
