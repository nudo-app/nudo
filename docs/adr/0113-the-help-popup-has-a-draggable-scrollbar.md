# 0113. The help popup has a draggable scrollbar

- Status: Accepted; amends [0037](0037-tui-scrollbars-drag-the-panel-they-scroll.md) and [0086](0086-popups-and-the-search-take-the-mouse.md) §2
- Date: 2026-12-11

## Context

The help popup scrolls while it does not fit, with the keys and the wheel (#1058), but nothing on screen says so beyond its hint, and the mouse cannot drag it. 0037 gave the sidebar, the list and the open task a scrollbar that the mouse drags, tied to a panel behind the popups; 0086 made a press inside a popup do nothing, and any popup lets go of a scrollbar held.

## Decision

1. **The help draws a scrollbar** in the last column of its popup, outside the text (the popup's padding), with the thick thumb. It shows only when the help does not fit. `Help::render` returns a `HelpDrawn` (the scroll it settled, the popup, the text's rectangle and the rows in all), and the view draws the bar with `PanelScrollbar`, as for a panel, into `FrameMap::scrollbars` with a new `ScrollPanel::Help`.
2. **Dragging goes through the same operations as a panel's**: `App::scroll_to(ScrollPanel::Help, line)` calls `Help::scroll_to`, which stays within the end, and `press_track` and `scroll_by_thumb` hold and move it as in 0037 §4.
3. **A press inside the popup can now drag.** With a popup open, `mouse::help_bar` takes first a press on the help's track, a drag while it is held and letting go. Any other event goes on as in 0086: the popup lets go of a scrollbar held, a press outside closes it, a press inside does nothing and the wheel reaches it as `↑`/`↓`. The bar is found with `FrameMap::scrollbar(ScrollPanel::Help)`, never with `scrollbar_at`, which would also find the panels' bars under the popup.

## Consequences

- The help shows that it scrolls and can be dragged, with the same gesture as the other scrollbars.
- The other popups (the pickers) still have no scrollbar.
- The wheel keeps its step of one row per notch (0086).
