# The TUI checks for a newer version every two hours

- Status: Accepted; amends [0161](0161-the-tui-says-when-a-newer-version-exists.md) §4 and its consequences
- Date: 2026-12-18

## Context

ADR 0161 limits the check for a newer version to one request a day, made when the TUI starts. A release is then noticed the next day at the latest, and a TUI that stays open for days, such as the panel of the Herdr mod, never asks again until it is restarted.

## Decision

1. **At most one request every two hours.** A check is due when the last one is two hours old or more, or from the future (the clock was set back). A failed request counts as a check: the next one is two hours away, and it is not retried sooner.
2. **The loop asks, not the start.** On every turn the loop asks the app whether a check is due, so a TUI that stays open asks again when it is due, and the first turn covers the start. A request on its way is marked and not started again until its answer arrives, so a slow request never piles up threads. The mark is not saved.
3. **Open TUIs do not coordinate.** Each asks at most every two hours, far below GitHub's unauthenticated limit of 60 requests an hour per IP. `tui.json` stays "last write wins", and a TUI that starts adopts the `last_update_check` saved. The state already saved is not migrated: an older check is simply due.
4. Everything else in 0161 stands: what is sent, the setting `update_check`, the variable `NUDO_NO_UPDATE_CHECK`, and that the CLI, `--json` and `nudod` never ask.

## Consequences

- GitHub learns the IP of whoever has the TUI open once every two hours at most, instead of once a day. The setting and the variable turn it off, and the README and the docs say it.
- A new release is noticed within two hours, also by a TUI that was already open.
- A failure is not retried sooner, so a TUI that starts offline notices a release up to two hours after the network comes back.

## Alternatives considered

- **Keep the day and only check at start.** A TUI that stays open would not learn of a release for days.
- **Check when the terminal regains focus, or reread `tui.json` to coordinate TUIs.** More moving parts for a notice; the two-hour timer is enough.
- **A configurable interval.** One more setting for a value nobody has asked to change.
- **Retry sooner after a failure.** It would multiply the requests of a nudo with no network or a rate limit.
