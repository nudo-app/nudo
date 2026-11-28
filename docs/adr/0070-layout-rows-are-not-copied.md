# 0070. Layout rows of the detail are not copied

- Status: Accepted; amends [0061](0061-a-highlighted-comment-is-marked-by-a-thin-bar.md)
- Date: 2026-11-28

## Context

The detail lays out rows that are text (notes, comment bodies, titles) and rows that only draw or space: the title of a section, the padding around a comment's byline, the blank lines between sections. Copying a selection joined every row with a line break (or, for a wrapped row, a space), so what was only drawing ended up in the clipboard: `Comments` with a rule under it, empty lines. [0061](0061-a-highlighted-comment-is-marked-by-a-thin-bar.md) left the `edit delete` buttons in the copied byline as out of scope, and the section titles were copied by the same rule.

The section titles are now drawn in a box (`view/detail_section.rs`) and the comment header gets padding rows; copying box borders would be noise.

## Decision

`Join` has a new variant, `Join::Layout`: a row that contributes nothing to the copied text. It adds no line break when the selection is joined and has no text, so nothing of it is selected, reversed or taken as a word. The rows of a section's box, the blank lines above it and the padding rows of a comment's header use it.

Copying the detail therefore no longer includes the titles of the subtasks, the notes and the comments. A byline keeps `Indented`: its text (author, date, `edit delete`) is copied as before.

It amends 0061 only in that: the header of the comments is not copied, and the layout of a section is not text.

The same holds inside a row. `Join::Table { indent, sep, end, wrap }` is a row of a table whose borders are drawing, as the header of the task: its text starts at `indent` and ends before `end`, the two columns from `sep` (the `│ ` between a label and its value) are drawing, and `wrap` says, as `Join::Wrap` does, whether the row continues the cell above it. Nothing before `indent`, at `sep` or from `end` on is selected, reversed, taken as a word or copied, and the rules of the table are `Join::Layout`. Copying the header gives `depends  [0d2bbd] the whole title`, with no borders and no hanging indent.

## Consequences

- A row that is drawing and not text is marked `Join::Layout` where it is laid out; the copy needs no special case.
- Other views can reuse it (a table header made of drawing characters, for one).
- A selection that starts or ends on a layout row copies what is between its text rows.

## Alternatives considered

- **Copy the box with the title in it.** Borders and capitals in pasted text.
- **Copy only the title row, without borders.** Two kinds of layout row to tell apart for a title nobody needs in the clipboard.
- **A flag on the row instead of a `Join`.** `Join` already says how a row follows the one above for the copy, so it is where this belongs.
