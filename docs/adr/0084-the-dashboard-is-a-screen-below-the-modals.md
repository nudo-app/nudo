# 0084. The dashboard is a screen below the modals

- Status: Accepted, amended by 0085 (the dashboard takes clicks on its « and its tabs) and 0086 (popups take the mouse); departs from the "add a popup or mode" golden path (UC2) of ARCHITECTURE.md
- Date: 2026-12-06

## Context

The project dashboard (`p`) covers the whole screen and has tabs. Some of its tabs will open inputs, confirmations and pickers over it. `Modal` holds one open thing at a time, and an input or a question is drawn in the footer: with the dashboard as a `Modal` variant, what a tab opens would have to nest in it, as `AddLabels` nests a picker over an input. UC2 asks for a `Modal` variant for a new mode, and UC1 forbids new fields in a central struct.

## Decision

1. **The dashboard is not a `Modal` variant.** It is a slice of `App` (`app/dashboard.rs`: `Dashboard`, `DashboardTab`) with its own getter and operations, one field in `App`.
2. **A key goes first to the modal, then to the dashboard, then to the panels.** A tab opens its inputs and confirmations as `Modal`s on top of it; closing them leaves the dashboard as it was.
3. **It covers the header and the panels** and leaves the footer to the modals. The mouse does not reach it or the panels behind.
4. **`q` closes it instead of quitting**; `ctrl+c` still quits.
5. **The project is fixed when it opens**, and it closes if the project is deleted. The last tab is kept for the session.

## Consequences

- `key_may_write` and `key_quits` take the dashboard into account, and moved to `app/modal.rs` to make room in `app.rs`.
- The title of the header and the dashboard share `view/project_title.rs`.
- UC2 gets a note: a screen that holds modals of its own is a layer of `App`, not a `Modal`.

## Alternatives considered

- **A `Modal::Dashboard` variant:** rejected, it forces nested modals for each tab's inputs.
