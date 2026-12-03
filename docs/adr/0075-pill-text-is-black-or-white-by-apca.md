# 0075. Pill text is black or white by APCA

- Status: Accepted; amends [0029](0029-per-project-labels-with-rgb-colors.md)
- Date: 2026-12-03

## Context

Point 4 of [0029](0029-per-project-labels-with-rgb-colors.md) picks the text of a label pill, black or white, by WCAG 2 contrast. The pills the app makes did not follow it: the text of `today`, `waiting` and overdue dates was the ANSI `black` (`on_alert`), the quiet ones took the terminal's own foreground (`reset`) or an ANSI `black`/`white` fallback, and a terminal turns those into greys of its own choosing. Seen in use, `Sun` was light grey on grey, and `groomed` (`#d93f0b`) got dark text that WCAG 2 allows by a hair (4.67 against 4.50) and the eye does not.

## Decision

1. **APCA instead of WCAG 2.** `nudo_core::color::text_color` returns black or white, whichever has the larger |Lc| of APCA 0.0.98G (black on a tie). The WCAG functions go: `apca_contrast` replaces them. The CLI's label colours (`output.rs`) change with it, with no change to its code. `#d93f0b`, `#0e8a16` and `#1d76db` now take white text; `#fbca04`, `#e99695` and the light colours of the palette keep black.
2. **Every pill the theme draws follows it**, apart from the done pill and the comment byline. `Theme::pill_text(bg)` gives the text over any `Color`: the RGB of `Rgb` and of `Indexed(16..=255)` (the inverse of `nearest_256`), and the standard xterm table, as an estimate, for the 16 named colours and indices 0-15. `Reset` counts as black on a light terminal and white on a dark one.
3. **Never the ANSI `black` and `white`.** The text is `Rgb(0, 0, 0)` or `Rgb(255, 255, 255)` with 24-bit colour, else indices 16 and 231 of the 256-colour palette, which terminals do not remap.
4. **The date pills (overdue, today, the quiet ones), the `waiting` pill and the label without a colour use it**, over the background they end up with, with or without a surface.
5. **`on_alert` and `fallback_fg` of the pills leave the theme.** `on_alert` is removed from the embedded themes and from the skill's copy; the format still accepts the key in `[palette]` and ignores it, so a theme that sets it keeps loading (a style that names `on_alert` as a colour no longer does). `[surfaces.pill]` and `[surfaces.pill_faint]` no longer need `fallback_fg`. `pill_done` and `comment_header` keep theirs: the pills of a completed task stay faint and colourless.

## Consequences

- Text on `today`, `waiting`, dates and quiet pills reads on every terminal and every background, whichever the theme.
- A theme that tinted the text of the date pills through `on_alert` loses that: the contrast decides.
- The estimate of the 16 named colours can be wrong on a terminal with its own palette; a theme that wants certainty uses indices of the cube or hex colours.

## Alternatives considered

- **Keep WCAG 2.** It picks black on `#d93f0b`, which APCA rates well below white (|Lc| 34 against 75).
- **Keep `on_alert` as an override.** One text colour cannot contrast with both `danger` and `warning` in every theme, and a theme author has no way to know the pill's background in a terminal that tells none.
