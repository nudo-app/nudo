# 0171. The default theme takes the logo's colours and background

- Status: Accepted; amends 0132; amended by [0173](0173-darkgray-is-drawn-from-the-known-background.md)
- Date: 2026-12-16

## Context

The logo is a lime and cyan knot on `#152026`. The default theme had a cyan accent and no `[background]` (ADR 0132, point 2), so with `tui.background = "theme"` ([0133](0133-the-tui-can-be-drawn-on-the-themes-background.md)) it still drew on the terminal's background, and nothing in the TUI looked like the logo. `[background]` is merged by `extends` like any key, and `mono` and most user themes extend `default`: giving `default` a background would also hand it to them.

## Decision

1. **The default theme takes the logo's colours.** The accent is the lime (`#bbdd3a` on a dark terminal, `#5f7a00` on a light one), and the links of the notes are the cyan (`#02d7ce`, `#00807a` on a light terminal). The `cyan` tone of the stages stays as it was: it is one of the fixed pairs of the stage picker ([0166](0166-eighteen-fixed-colour-pairs-in-the-stage-picker.md)). The glow goes from white to lime and ends on the 256-colour index nearest the accent (149 dark, 64 light), where it settles.
2. **It has the logo's `[background]`**: `color = "#152026"`, `text = "#e6edf0"`. This amends point 2 of ADR 0132, where `default` had none; `mono` still has none.
3. **The `[background]` of the embedded `default` is not inherited.** A theme that extends it (`mono`, a user theme that only changes the accent) stays on the terminal's background unless it sets its own. A user theme named `default`, which replaces it, keeps it. The rule is only for `default`: the other themes' backgrounds are merged by `extends` as before, so a user theme on top of a catalog theme keeps its background.

4. **The catalog keeps the cyan glow.** Its themes took the default's `glow` (ADR 0132, point 5) and all have a cyan accent (ANSI 6); the generator now writes the cyan ramps the default had (`[231, 195, 159, 123, 87]` dark, `[17, 19, 21, 27, 33]` light), so the catalog does not change.

## Discarded

- **A background for `mono` too.** It is meant to keep the terminal's look; a grey background would change that.
- **No inheritance of `[background]` at all.** A user theme that tweaks a catalog theme would lose the background it was made for.
