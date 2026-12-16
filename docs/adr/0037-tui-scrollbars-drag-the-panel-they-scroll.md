# 0037. The TUI's scrollbars drag the panel they scroll

- Status: Accepted; amended by [0174](0174-a-press-on-a-scrollbar-moves-the-focus-to-its-panel.md)
- Date: 2026-11-15

## Context

The sidebar, the list and the open task draw a scrollbar in their last column, but it was only a mark: the wheel and the keys moved it, the mouse did not (#541). Ratatui's `Scrollbar` only draws, and places its thumb with a private function (`part_lengths`), so no widget in ratatui or its ecosystem drags one. ADR 0036 already decided what scrolling with the mouse means: the panel moves, and the selection, the highlight and the focus stay where they are.

## Decision

1. **A scrollbar drags the panel it scrolls**, under ADR 0036: the list scrolls free (`Scroll::list_free`), the open task keeps its highlight, and the focus does not move, not even on the press. Dragging and the wheel share one operation, `App::scroll_to(panel, line)`; the wheel adds lines to it.
2. **The view says where each scrollbar is.** `PanelScrollbar::render` returns a `PanelScroll` (the panel, its track, its lines, the visible ones and the first visible one), which goes into `FrameMap::scrollbars`. A panel whose lines fit has none, so its last column keeps acting on the panel.
3. **The state repeats ratatui's thumb math** in `PanelScroll` (`thumb_len`, `thumb_start`, rounding to the nearest integer as ratatui does) and its inverse (`top_for`, `top_at`), which the mouse needs and which `update` cannot import from the view. A test draws the scrollbar into a `Buffer` and compares the rows ratatui painted with the ones computed; another checks that the inverse puts the thumb back on the row it was dragged to, and that the thumb at the bottom shows the end.
4. **The gesture.** A press on the track holds the scrollbar: on the thumb, by the row pressed, so it does not jump; off it, by its middle row, and the thumb jumps there first. Such a press is no click: it is not remembered for a double click, starts no text selection, and letting go follows no link and copies nothing. Each drag reads where the scrollbar is from the last frame, so it follows a panel that changes size.
5. **What lets go of it**: letting go of the button, a pointer move without the button (the release can be lost outside the window), another press, something opening over the panels, or the panel no longer having a scrollbar. Pointer moves only reach `update` while a scrollbar is held; the rest of the time `msg::read` ignores them, as before, so moving the pointer costs no frames.

## Alternatives

- **A scrollable panel widget from the ecosystem** (`tui-scrollview`, `rat-scrolled`). None draws a scrollbar the mouse can drag together with nudo's way of measuring every row but building only the visible ones; ratatui's RFC on scrollable widgets is still open.
- **Clicking the track to page instead of jumping.** Fewer moves for a precise scroll, but the jump is what most toolkits do and a drag can follow it straight away.
- **Keeping the scrollbar's geometry from the press.** Simpler, but the drag would go out of step when the panel's size changes under it.

## Consequences

- If a future ratatui moves the thumb differently, the test against the `Buffer` fails on the upgrade.
- A key that moves the selection during a drag brings the list back to following it; the next drag frees it again: the last gesture wins.
- A drag down the list near the end of the completed tasks asks for the next page, as the wheel does (ADR 0036, point 5).
