# 0105. Terminal.app draws block glyphs as backgrounds

- Status: Accepted; §1 amended by [0111](0111-the-selection-bar-is-a-whole-cell-in-every-terminal.md) for `▌ ▐ ▗ ▝`
- Date: 2026-12-10

## Context

Apple's Terminal.app draws the glyphs that should join from one row to the next with a gap between rows. The scrollbar thumb, the selection bars `▌ ▐`, the half rows `▄ ▀ ▗ ▝` of the footer band and of the selection in comfortable density, and the dashboard bars come out as broken stripes. The thumb is broken whatever the font. With a Nerd Font, the box-drawing lines (`│`, the frames, the subtask tree) join; with the default SF Mono they do not.

[0102](0102-terminal-app-keeps-the-plain-underline.md) already tells Terminal.app apart (`knows_underline_styles`, `TERM_PROGRAM=Apple_Terminal`), and `Tty::draw` already passes the finished frame through `dot_underlines` on its way to the terminal, a pass the tests never run.

Two prototypes were built and tried in Terminal.app: (a) the block glyphs only, #1037, and (b) a flat mode that also drops every vertical border and turns the corners into rules, #1036.

## Decision

1. **In Terminal.app, the block glyphs become cells with a background**, in a pass over the finished frame (`view::terminal_app::flatten`) that runs where `dot_underlines` runs in every other terminal (`to_terminal`):
   - the scrollbar thumb (`█` or `│` in the thumb rows that the `FrameMap` gives), `▌ ▐` and the full dashboard bars `▅ ▆ ▇ █` become a space with their color as background; a glyph in the terminal's own foreground, which has no color to set as a background, becomes a reversed space;
   - the half rows `▄ ▀ ▗ ▝` and the short bars `▁ ▂ ▃` lose their glyph and keep the cell's background, so the half row joins its neighbour.
2. **Box-drawing lines are left as they are.** The `│` of a frame stays a line, also on the column where a scrollbar lies.
3. **Activation is automatic**, with the detector of 0102 read once at startup; there is no setting. Every other terminal gets the frame as before.

## Consequences

- In Terminal.app the thumb, the selection bars and the bars of the dashboard are continuous, and the footer band and the comfortable selection start at the row's edge instead of half a row before it.
- With SF Mono the frames, the tree and the tables still show gaps between rows: the fix for those is a Nerd Font in the profile.
- The dashboard bars lose their fractional heights in Terminal.app.
- Terminal.app seen through ssh or tmux is not detected, as in 0102.

## Alternatives considered

- Prototype (b), a flat mode without vertical borders, so that SF Mono also looks right. Set aside after trying it: dropping every `│` also takes the trunk of the subtask tree, the logo and the dashboard tabs, and the tees of the detail table (`┬ ┼ ┴`) are left hanging between rows.
- A setting or a theme key to turn it on. Set aside: with only the detector, Ghostty and the other terminals cannot change by accident.
