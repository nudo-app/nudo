# 0166. Eighteen fixed colour pairs in the stage picker

- Status: Accepted; amends [0146](0146-six-mixed-stage-tones-between-the-ansi-ones.md) §5 and [0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md) §9
- Date: 2026-12-15

## Context

The stage colour picker offers 18 swatches in three rows, while the label picker offers 36 in a 6×6 grid. A stage colour is drawn as text on the terminal's background, so it has to read on both a dark and a light one; a label colour is a pill background with computed text.

## Decision

1. **A 6×6 grid.** The 18 tones stay on top and 18 fixed pairs follow, in `EXTRA_STAGE_COLORS` (`nudo_core::color`): six pastels with their deep counterparts, six vivid ones, and six neutrals and earth tones. The pairs are written like those of `TONE_COLORS`: the colour for a dark background first, the one for a light background second.
2. **Readable on both.** Each dark colour has an APCA contrast of at least 50 on black and each light one on white, the criterion of `TONE_COLORS`. Every channel is a value of the xterm colour cube or of its grey ramp, so a terminal without truecolor shows them exactly, and no value repeats another of the 36 pairs. A test checks all of it.
3. **They follow no theme.** A swatch of the new rows saves `color` and `color_light` with no tone (`Chosen::Pair`), like a hex typed in the field would, but writing both colours. No model, API or theme changes: a server and a client of any level read it. `pick_stage_tone` does not count them, as it does not count a custom colour.
4. **The picker.** A stage whose colour matches one of the new pairs (either of its two colours) opens on that swatch; a stage with a tone or a role opens as before.

## Consequences

- A stage colour of the new rows does not change with the theme.
- A stage that has a custom colour equal to one of those values opens on the swatch, and saving writes both colours.

## Alternatives considered

- **A single hex per swatch** (the label colours): none of the 24 label colours reads on both backgrounds under the criterion above (`fef2c0` gives 0 on white, `2d2d2d` 0 on black), so a stage would be unreadable on one of them.
- **New `StageTone` values**: 18 more `[tones]` keys in every theme, an API level and Dart changes, and [0146](0146-six-mixed-stage-tones-between-the-ansi-ones.md) already rejected fixed colours per theme. Mixing neighbours would not give greys or earth tones.
