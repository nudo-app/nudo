# 0042. The new-task input captures the mouse for its date buttons

- Status: Accepted, amended by [0043](0043-the-new-task-input-offers-the-project-labels-as-toggles.md) [0086](0086-popups-and-the-search-take-the-mouse.md) [0130](0130-every-footer-input-takes-the-mouse.md) and [0138](0138-the-new-task-is-typed-in-a-draft-row-of-the-list.md); refines the mouse rules of [0036](0036-tui-wheel-scrolls-and-click-selects.md)
- Date: 2026-11-16

## Context

The TUI leaves mouse reporting off while an input or a popup is open: the terminal then lets text be selected and turns the wheel into arrow keys. Issue #571 adds a row of date buttons below the new-task input (`@today`, `@tomorrow`, `@+2d` and the next Monday, in the language of the interface) that write the date at the end of the title. They are meant to be reached by keyboard (`tab`, the arrows, `space`) and by click, and a click needs the terminal to report it.

## Decision

1. **`wants_mouse` is also true** while the input open is the new-task one (`InputKind::Add`, a subtask's included) and the session is ready. The other inputs and the popups stay without capture.
2. **Only a left click on a button acts.** The frame map keeps where the footer drew them (`FrameMap::add_chips`, one `(Rect, Chip)` per button); a click does what `space` does on that button and leaves the focus where it was. A click anywhere else, a drag, a scrollbar and the wheel are ignored: they select nothing behind the input and do not close it. [0037](0037-tui-scrollbars-drag-the-panel-they-scroll.md) does not apply while the input is open.
3. **`mouse_may_write` stays `false`:** a click on a button only changes the text, not the data.
4. **The row is drawn only where it fits.** It takes the footer rows the status line and the text leave (the footer's cap is not raised); if they do not all fit, no row is drawn, `tab` does nothing and the explanation does not offer it.
5. **The fourth button is the next Monday** and writes the word of the interface language (`@lunes`, `@monday`), which `nudo_core::due::parse_due` already reads as the next Monday, never today. No new alias and no change to `nudo-core`.

## Consequences

- While the new-task input is open, selecting text needs the terminal's own modifier, and the wheel no longer arrives as arrow keys.
- Later buttons in the row (such as the labels of a new task) are more `Chip` variants and more entries in `add_chips`.

## Alternatives considered

- **Keyboard only.** It leaves the buttons out of reach of a mouse, and costs nothing in selection, but the user asked for both.
- **Capture the mouse for every input.** It would break selecting and wheel scrolling in the title, notes and comment inputs for no gain.
