# 0137. A stage's colour can be a tone or a role of the theme

- Status: Accepted, amended by [0146](0146-six-mixed-stage-tones-between-the-ansi-ones.md) and [0166](0166-eighteen-fixed-colour-pairs-in-the-stage-picker.md); amends [0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md) §5 and §7, [0132](0132-the-embedded-themes-include-a-catalog-of-twenty.md) §5 and [0081](0081-the-open-stage-hands-a-task-to-agents.md) §5
- Date: 2026-12-12

## Context

A stage stores two fixed colours, `color` and `color_light` ([0112](0112-a-stage-is-a-free-id-and-two-stages-are-renamed.md) §5), so the stages look the same in every theme, whatever its palette. The catalog of twenty themes ([0132](0132-the-embedded-themes-include-a-catalog-of-twenty.md)) maps accent, danger, warning and success to ANSI colours of each sheet, and the template's stages are exactly those: planning, needs-input, in-progress and ready. A stage that carries a hex cannot follow the theme, and `Rgb` only accepts hex, so a special value in `color` is not possible.

## Decision

1. **A new field, `StageDef.tone`**, optional: `StageTone`, 16 values in kebab-case on the wire. Twelve are the ANSI colours (`red`, `green`, `yellow`, `blue`, `magenta`, `cyan` and their `bright-*`) and four are roles of the theme (`accent`, `success`, `warning`, `danger`). `#[serde(default, skip_serializing_if = "Option::is_none")]`; an unknown value reads as no tone, so a newer server never breaks the reading of a `Project`. API level 18, with no route change: an older client ignores the field.
2. **`color` and `color_light` stay, as the fallback.** For a tone they are its pair in the default theme (`TONE_COLORS`); for a role, the pair of its ANSI equivalent (accent is cyan, danger red, warning yellow, success green: `role_fallback`). The server writes them from the tone in `set_stages`, whatever the client sent. A client that does not know the tone paints those, which is what it did before. A client that sends the stages back without the tone (an older one) drops it and keeps the hex.
3. **One source of hex.** `TONE_COLORS`, 12 pairs, replaces `STAGE_PALETTE`: the six normal tones are the pairs of the old template and the six bright ones are new, all in the xterm cube and legible (APCA 50) on black and white.
4. **The template follows the theme.** `open` is `blue`, `needs-input` `danger`, `planning` `accent`, `ready` `success`, `in-progress` `warning` and `on-review` `magenta`. `open` is blue and not accent because accent is cyan in most themes and would clash with planning. In the default theme planning goes from yellow to cyan, in-progress from blue to yellow and open from cyan to blue. Blinking does not change.
5. **New stages take ANSI tones only**, never a role: `pick_stage_tone` gives the first tone of the twelve that no stage uses (a role counts as its ANSI equivalent), else the one fewest use. A role comes from the template, from `--tone` and from the migration.
6. **The command line.** `nudo stage add` and `nudo stage edit` take `--tone <tone>`, which conflicts with `--color` and `--color-light`; on a stage with a tone, `--color` or `--color-light` clear it. `nudo stage ls` shows the tone id in the dark colour column and `--json` carries `tone`. `--tone` requires level 18, since an older server would drop it.
7. **Migration `V22`** adds `tone TEXT`. A stage of the template that keeps the exact pair it had gets its new tone or role, and its fallback is rewritten. That includes `on-review` with the yellow pair that V18 seeded before the template moved it to magenta: it is the old template, and left yellow it would look like `in-progress`, which is `warning`. Any other stage with one of the six pairs of the template gets that pair's ANSI tone, so it looks the same. A hand-picked colour is untouched and has no tone.
8. **The theme paints tones.** A theme file has a `[tones]` section with 16 keys (`red` to `bright_cyan`, and `accent`, `success`, `warning`, `danger`), each a colour, a `{ dark, light }` pair or the name of a `[palette]` colour. `default` gives the 12 ANSI keys the `TONE_COLORS` pairs and the 4 role keys the role's name (`accent = "accent"`), so a theme that sets its own palette paints those stages with it. An ANSI key a theme leaves out is the default's and a role key is its own palette's. `mono` pins the four roles to the fallback pairs, since its palette is grey but stages keep their colour in mono. The catalog generator writes the sheet's ANSI colours 1-6 and 9-14, as legible as the text and keeping their hue ([0132](0132-the-embedded-themes-include-a-catalog-of-twenty.md) §6). `Theme::stage` paints the tone's colour from `Styles.tones` and, with no tone, the stage's hex; `Styles` is interned with its tones, so switching themes does not grow the interner.
9. **The picker.** The colour picker shows the 12 tones painted with the theme's `[tones]`, and `enter` on a swatch saves that tone. A stage that has a role opens on the swatch of its ANSI equivalent, marked as the closest and not chosen: an `enter` before moving keeps the role. A colour typed in the `#hex` field is a fixed colour and clears the tone.

## Consequences

- A stage follows the theme through its tone: the TUI reads it from the theme's `[tones]`, and the hex fallback is what a client that does not know the tone paints.
- The Dart types gain `StageTone` and `StageDef.tone`; the generator reads `x-nudo-unknown = "null"` as an enum whose unknown values read as no value.
- Stage colours have two representations (the tone and its fallback) that the server keeps in step; a client that edits the hex must clear the tone.
- Existing databases change the colour of their template stages in the default theme: the migration takes planning, in-progress and open to their new pairs.

## Alternatives considered

- **A special value in `color`.** `Rgb` is hex only, and every reader of the colour would have to know it.
- **Roles as picker swatches.** The user chose to show only the 12 tones: a role is a decision of the template, not a colour to pick.
- **Only roles, no ANSI tones.** The stages a user adds would have nothing to be told apart by.
