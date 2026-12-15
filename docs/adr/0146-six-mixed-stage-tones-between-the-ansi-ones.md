# 0146. Six mixed stage tones between the ANSI ones

- Status: Accepted; amends [0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md) §1, §3, §5, §8 and §9; §5 amended by [0166](0166-eighteen-fixed-colour-pairs-in-the-stage-picker.md)
- Date: 2026-12-12

## Context

The stage colour picker offers the 12 ANSI tones ([0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md) §9), and roles of the theme were ruled out as swatches. In six catalogue themes (`nord`, `onedark`, `onedark-light`, `rose-pine`, `rose-pine-moon` and `rose-pine-dawn`) the bright tones equal the normal ones, so only six distinct colours remain to choose from.

## Decision

1. **Six new tones**, `orange`, `lime`, `teal`, `azure`, `violet` and `pink`: one word, identical on the wire, on the command line and in the theme file. `StageTone` has 22 values. They sit between two normal ANSI tones: orange is red and yellow, lime yellow and green, teal green and cyan, azure cyan and blue, violet blue and magenta, pink magenta and red (`StageTone::mixed_from`).
2. **One order**, `StageTone::PICKABLE`, 18 tones: the six normal ones, the six mixed ones and the six bright ones. It is the order of the swatches (three rows of six), of `TONE_COLORS` (now 18 pairs) and of the hand-out of `pick_stage_tone`. The bright ones go last because they repeat the normal ones in some themes. The template and the stages already in a project do not change.
3. **Fallback pairs**, in the xterm cube and legible (APCA 50) on black and white: orange `ffaf5f`/`af5f00`, lime `87d75f`/`5f8700`, teal `5fd7af`/`00875f`, azure `5fd7ff`/`005faf`, violet `d787ff`/`5f5faf`, pink `ff87af`/`af005f` (dark/light). They are the default theme's mix rounded to the cube; for dark violet the rounded mix is not legible enough, so it is lightened.
4. **A theme follows by mixing.** A theme file may set the six keys in `[tones]`. When it does not, the colour is the mix, 50/50 per channel in sRGB, of its two normal neighbours on each background. The rule, in order: the key if the theme sets it; the fixed pair if a neighbour has no known RGB (`reset`); the fixed pair if both neighbours are exactly the core's pairs (which covers `default` and `mono`, so their colour matches the wire hex); otherwise the mix. `default.toml` does not set the six keys: the catalogue themes extend it and would inherit its colours instead of the mix.
5. **The picker** shows the 18 swatches in three rows and saves the tone as before. The label mode keeps its own grid.
6. **API level 20** (`API_VERSION_MIXED_TONES`; level 19 is the label edit). An older server reads the tone as none and keeps the client's hex pair, so the TUI sends it as always and does not branch. Only the CLI requires the level, for `--tone` with a mixed tone.

## Consequences

- Every catalogue theme gives at least 12 distinct tones among the 18.
- An older client reads a mixed tone as none and paints the fallback hex.
- The Dart `StageTone` gains the six values.

## Alternatives considered

- **Roles as swatches**: already ruled out in 0137.
- **Fixed colours for the new tones in every theme**: they would ignore the theme, which is what a tone is for.
- **Writing the mixes in `default.toml`**: the catalogue themes would inherit them.
