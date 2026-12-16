# 0086. Popups and the search input take the mouse

- Status: Accepted; amends [0042](0042-the-new-task-input-captures-the-mouse-for-its-date-buttons.md) and [0084](0084-the-dashboard-is-a-screen-below-the-modals.md); refines [0036](0036-tui-wheel-scrolls-and-click-selects.md); amended by [0125](0125-the-sidebar-searches-its-projects-and-g-goes.md), [0130](0130-every-footer-input-takes-the-mouse.md) and [0176](0176-a-popup-s-selection-comes-from-the-popup-and-the-surfaces-are-stronger-in-dark-mode.md)
- Date: 2026-12-08

## Context

The TUI left mouse reporting off while an input or a popup was open (0042), so the terminal let text be selected and turned the wheel into arrow keys. Two changes need the mouse there. The search is now typed in the header, where it was, instead of an input in the footer that blocked the panels until `enter`. And the popups (the help, the project and task pickers, the label pickers) now darken what is behind them, which should be one click away from closing, and the label pickers check a label on a click.

## Decision

1. **`wants_mouse` is also true** while a popup is open (`Modal::is_popup`: `Help`, `Pick`, `Labels`, `AddLabels`) and while the search input is open, once the session is ready. The other inputs keep the terminal's own selection.
2. **A popup takes every click and the wheel.** A press outside it does what `esc` does; a press inside it does nothing, but on a row of a label picker, which it checks or unchecks as `space` does (on the row that creates a label, it creates it, checked) (`FrameMap::popup`, `FrameMap::popup_rows`). The wheel reaches it as `↑` and `↓`. Nothing behind it gets the mouse, the dashboard included (0084).
3. **The search input leaves the panels to the mouse.** A press closes the input, keeping what is searched for, and then acts as it would with the input closed; the wheel scrolls the panel under the pointer and leaves the input open.
4. **What is behind a popup is darkened** (`Theme::darkened`), so that where the keys go is plain: each color goes a fixed share of the way to the terminal's background, or, when the terminal did not tell it, to the background the theme's popup surface is drawn for (its `fallback`, taken back by its `amount`).
5. **A new surface, `popup`**, is the background of the popups and of the footer's band (`Theme::popup`): `amount = 0.06`; without a surface, `fallback` `#2c2d33` in dark and `#ebebeb` in light, or `fallback_256` 236 and 255 (`mono` sets grays). It is added to the list of surfaces in [0045](0045-the-tui-colours-come-from-an-embedded-theme.md), point 5.

## Consequences

- With a popup or the search input open, selecting text needs the terminal's own modifier, as in the panels.
- A popup added later gets the darkening, the click outside and the wheel by being one more variant of `Modal::is_popup`.
- `[surfaces.popup]` is optional: a theme that does not set it, standalone ones written before it included, takes the default theme's, so no theme stops loading.

## Alternatives considered

- **Keep the mouse off and close the popup only with `esc`.** It leaves the darkened screen with no pointer action, and a click on a label would do nothing.
- **A click outside a popup that goes on to act behind it.** One click would both close the popup and change something the user could not see clearly; `esc` does not act behind it either.
