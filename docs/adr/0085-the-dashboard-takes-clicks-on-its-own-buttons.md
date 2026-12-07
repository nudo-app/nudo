# 0085. The dashboard takes clicks on its own buttons

- Status: Accepted; amends 0084
- Date: 2026-12-07

## Context

ADR 0084 kept the mouse away from the dashboard and the panels behind it. The dashboard now has a way in and out by mouse (a gear before the project's name in the header opens it, a « in the same place inside closes it) and its tabs are where a click is expected to switch.

## Decision

1. **With the dashboard open and no modal over it, a left press on its « closes it, and one on a tab, or on the `‹` or `›` beside the tabs that fit, shows that tab.** `FrameMap` holds where they were drawn (`dashboard_close`, `dashboard_tabs`), and `update/mouse.rs` (`mouse::dashboard`) acts on them.
2. **Any other mouse event is still ignored** while the dashboard is open: the panels behind it get nothing, and a modal over it takes the mouse away from it as from the panels.
3. **The header's gear is a `HeaderButton`**, shown only in a project's view, while the list is on screen.

## Consequences

- `update::on_mouse` lets two kinds of screen take clicks while the panels do not: the new-task input (ADR 0042) and the dashboard.
- The dashboard's widget gives where its buttons are (`Dashboard::close_button`, `Dashboard::tab_buttons`), laid out by the same code that draws them.

## Alternatives considered

- **Keys only, as in 0084:** rejected; the header's gear needs a matching way back, and tabs look clickable.
