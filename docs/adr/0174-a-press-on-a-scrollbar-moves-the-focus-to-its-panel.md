# 0174. A press on a scrollbar moves the focus to its panel

- Status: Accepted; amends [0037](0037-tui-scrollbars-drag-the-panel-they-scroll.md)
- Date: 2026-12-16

## Context

Under ADR 0037 a press on a scrollbar scrolled its panel and left the focus where it was, as the wheel does (ADR 0036). In use, grabbing the list's scrollbar with the focus on the sidebar scrolled the list, and the keys that followed still moved the sidebar. A press on a scrollbar is a deliberate act on that panel, like a click on it, which already moves the focus there; the wheel is not: the pointer only happens to be over a panel.

## Decision

1. **A press on the track of a scrollbar moves the focus to its panel**: the sidebar, the list or the open task. The help popup's scrollbar (ADR 0113) has no focus to move.
2. **Everything else in ADR 0037 stays**: the selection and the highlight do not move, the list scrolls free, and the press is no click.
3. **The wheel still moves no focus** (ADR 0036).

## Alternatives

- **The wheel moving the focus too.** Scrolling over a panel the pointer is merely passing over would take the focus away from the one being worked in.

## Consequences

- The focused panel's thick scrollbar follows the grab: the bar being dragged is the thick one.
