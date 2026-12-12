# 0076. Automatic marks are text, and the project leads the title

- Status: Accepted; amends [0074](0074-automatic-pills-are-square-and-a-task-shows-its-stage-as-one.md); amended by [0098](0098-the-list-s-buttons-and-the-stage-marks-are-quieter.md) and [0142](0142-waiting-is-dimmed-and-never-a-stage-colour.md)
- Date: 2026-12-05

## Context

[0074](0074-automatic-pills-are-square-and-a-task-shows-its-stage-as-one.md) draws everything the app adds to a row (stage, due date, `waiting`, project) as a square pill. A row with a stage, a date, `waiting`, the project and a couple of labels becomes a line of boxes, and the boxes of the app outweigh the user's labels and the title itself. The project, last among the pills below the title, is where the eye goes last, while in a view of every project it is the first thing that tells rows apart.

## Decision

1. **A third kind of pill, `Text`**: the app's own marks are bare text in their colour, with no box and no padding (`Pill::text`). `Pill::width` is the text's width for them and [`pill::width`](../../crates/nudo-cli/src/tui/shared/pill.rs) for the others; the layout and the drawing both read it.
2. **The stage, the due date and `waiting` are `Text`**, each led by a mark that says what it is: the stage by a bolt (Nerd Font, with icons) or `⚙`, the date by `⏰` or `◷`, `waiting` by `⏸`. The date is red when overdue, yellow for today and `Theme::soft_text` otherwise; the stage takes its colour, `waiting` the warning colour.
3. **The mark may differ in width with `tui.icons`** (`⏰` takes two columns, `◷` one): unlike 0074 point 2, the layout of a row can move when the setting changes. Both widths are measured, so nothing overlaps.
4. **In the views of every project the project leads the title**, as `project ›` in the dim colour, before the id, instead of a pill below. Its columns join the indent of the first title line (`TitleColumns::first`); a drag selects the id and the title and leaves it out. A name wider than half the room of the first line is cut.
5. `Auto` stays for the box the app still draws: the project a new task goes to, in the footer.

## Consequences

- Rows are lighter; labels are the only boxes left in the list, so the user's own words stand out.
- A new automatic mark is `Pill::text`, with a mark of its own.
- The width of a row can change with `tui.icons`, by the column of a mark.

## Alternatives considered

- **Keep the boxes, lighter colours.** Still a line of boxes, and the quiet surfaces lose contrast on some backgrounds.
- **The project after the title, as text.** It lands at a different column on every row, so it does not line up to be scanned.
