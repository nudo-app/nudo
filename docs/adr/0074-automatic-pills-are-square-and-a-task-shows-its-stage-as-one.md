# 0074. Automatic pills are square, and a task shows its stage as one

- Status: Accepted; amends [0072](0072-a-task-has-a-stage.md); amended by [0076](0076-automatic-marks-are-text-and-the-project-leads-the-title.md); amended by [0106](0106-blink-and-the-stage-pill-are-not-settings.md)
- Date: 2026-12-03

## Context

The TUI draws a pill (`tui/shared/pill.rs`) for the user's labels and for what the app adds to a row: the due date, the `waiting` mark of a dependency, the project in the views of every project and the project a new task goes to in the footer. With icons on (a Nerd Font) all of them have round caps, so a `bug` label and a `today` date look alike, and the user cannot tell at a glance what they wrote from what the app says.

[0072](0072-a-task-has-a-stage.md) gives a task a stage and leaves out how a client shows it beyond its colour and blink. The stage is the app's too, not a label.

## Decision

1. **A pill has a kind**: `Label` (comes from a user label) or `Auto` (the app makes it). `tui::view::pills::Pill` is a struct `{ text, bg, fg, kind }`, no longer a tuple, and `Pill::spans(icons)` builds it. The pills of a row (`Pill`, the due, `waiting` and label ones) live in `tui/view/pills.rs`, which also frees `row_layout.rs` from its line cap.
2. **Only a `Label` pill has round caps**, and only with icons on. An `Auto` pill is always a box with one space of padding on each side. The shape never changes the width ([`pill::width`](../../crates/nudo-cli/src/tui/shared/pill.rs)), so the layout does not move with the `tui.icons` setting.
3. **Automatic pills** are the due date, `waiting`, the project in the views of every project, the target project in the footer when adding a task, and, from a later change, the stage.
4. **A task shows its stage as an automatic pill** next to its other pills, in the stage's colour and with its translated name. Without icons, the stage and a label look the same in shape: the colour and the text tell them apart.
5. The colours do not change here, nor does the text colour (see the contrast of pills in its own record).

## Consequences

- With icons on, a row mixes round pills (labels) and square ones (the rest). Without icons, nothing changes.
- A new kind of pill the app adds is `Pill::auto`; a new one that carries user text is `Pill::label`.
- The stage pill is built in a later change; this record covers its shape so that it needs no new decision.

## Alternatives considered

- **Round everything, mark the kind by colour.** Colours already carry the label's own and the theme's meaning.
- **A different cap for automatic pills** (a slanted one): it needs more glyphs from the font, and the padding box needs none.
