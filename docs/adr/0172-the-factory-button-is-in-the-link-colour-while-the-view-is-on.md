# 0172. The factory button is in the link colour while the view is on

- Status: Accepted; amends 0097 and 0098
- Date: 2026-12-16

## Context

The factory button on the list's top edge is drawn in the warning colour while the factory view is on ([0097](0097-the-list-has-a-factory-view-grouped-by-stage.md) point 1, [0098](0098-the-list-s-buttons-and-the-stage-marks-are-quieter.md) point 2). With the default theme in the logo's colours ([0171](0171-the-default-theme-takes-the-logos-colours-and-background.md)), the yellow next to the lime of the other buttons reads as a warning, not as a view that is on.

## Decision

1. **While the view is on, the button takes the colour of the links of the notes** (`markdown.link_text`, the logo's cyan in the default theme), through `Theme::link_color`, which falls back to the accent when the theme gives the links no colour. Off, it stays in the accent.
2. This amends point 1 of 0097 and point 2 of 0098, which said the warning colour. With icons and without them alike.

## Discarded

- **A palette key of its own for the button.** Every theme would have to set it; the links already have a colour in every theme, distinct from the accent.
