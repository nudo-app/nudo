# 0132. The embedded themes include a catalog of twenty, generated from their sources

- Status: Accepted; amends [0045](0045-the-tui-colours-come-from-an-embedded-theme.md); §6 amended in place on 2026-12-12 (a short colour keeps its hue); amended by [0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md), [0165](0165-the-catalogs-selection-comes-from-the-background-and-code-is-readable-on-it.md) and [0171](0171-the-default-theme-takes-the-logos-colours-and-background.md)
- Date: 2026-12-12

## Context

[0045](0045-the-tui-colours-come-from-an-embedded-theme.md) embeds two themes, `default` and `mono`; anyone who wants another writes it by hand. The well-known families (Catppuccin, Dracula, Gruvbox, Nord, Rosé Pine, Solarized, Tokyo Night, Kanagawa, One Dark) already publish their colours as terminal sheets. Copying them by hand would drift from their sources and lose track of their licences, and the repository will be public.

## Decision

1. **Twenty embedded themes**, one per variant, each marked dark or light: `dracula`, `catppuccin-{latte,frappe,macchiato,mocha}`, `nord`, `gruvbox-{dark,light}`, `tokyonight-{night,storm,day}`, `solarized-{dark,light}`, `rose-pine{,-moon,-dawn}`, `kanagawa-{wave,lotus}` and `onedark{,-light}`. They are embedded like `default` and `mono`, so a user theme of the same name replaces one and `nudo theme list` shows them.
2. **A `[background]` section**, optional, with `color` and `text` as `"#rrggbb"`: the background the theme was drawn on and the colour of its text. The catalog's themes have it; `default` and `mono` do not. It is read and merged by `extends` like any key, and nothing paints it yet. `palette.text` stays `"reset"`.
3. **Sheets and manifest.** `theme/catalog/src/<name>` holds each sheet in Ghostty format: a literal copy of the source's file when it is one, a transcription (`nord`, `gruvbox-*`, `solarized-*`) when it is not. `theme/catalog/manifest.toml` records for each theme its `name`, `mode`, `repo`, `file`, `commit` (pinned, so the sheet can be fetched again), `spdx`, `holder` and whether it is `transcribed`. The sheets are fetched once by hand; nothing at build or test time uses the network.
4. **A generator, checked in CI.** A `#[cfg(test)]` test in `theme/catalog.rs` writes, from the manifest and the sheets, `theme/catalog/<name>.toml`, `theme/catalog/table.rs` (the files for `include_str!`, which `embedded()` chains after `default` and `mono`) and `THEMES-LICENSES.md`. `UPDATE_THEMES=1` rewrites them; without it the test compares them with what is committed. It is a unit test because `nudo-cli` is a binary and its integration tests cannot reach `nearest_256` or `mix`, which the generator uses; `mix` moved to `theme/` for it.
5. **The mapping.** Every theme `extends = "default"` and sets `[background]`, `accent` = ANSI 6, `danger` = 1, `warning` = 3, `success` = 2, `dim` = 8, the five `glow` indices of the default for its mode, the syntax colours (keyword 4, string 2, number 3, type 5, operator 9), `markdown.code` = 13 and the links = 12. Each surface's `fallback` is the background moved by the default theme's amount for the mode (the selection too: [0165](0165-the-catalogs-selection-comes-from-the-background-and-code-is-readable-on-it.md)), and its `fallback_256` is `nearest_256` of it. A theme fixes the same colours in both modes, since it is drawn for one. (A theme also names the four roles for stages: [0137](0137-a-stages-colour-can-be-a-tone-or-a-role-of-the-theme.md).)
6. **Legibility.** A text colour whose APCA contrast on the background is under 45 (30 for `dim`), or under that of the theme's own text if that is lower (Solarized's is 39.5), is replaced by the least mix of the colour itself with white (on a dark background) or black (on a light one) that reaches it, so it keeps its hue; `dim`, which is allowed to be grey, is replaced by the least mix of the text and the background, from half and half up. `markdown.code` must also reach 30 on the selection ([0165](0165-the-catalogs-selection-comes-from-the-background-and-code-is-readable-on-it.md)). The test holds every theme to it, and also that the four roles and the sheet's blue and magenta stay distinct in every theme. Solarized's `color8` is its background and Nord's is close to it, which is why the check exists. (The first version mixed every short colour with the text and the background, which made it grey and the same for every role: four themes ended with identical roles and twelve with a grey one.)
7. **Licences.** Every source is MIT except Tokyo Night, which is Apache-2.0. Each generated theme starts with a header naming its source, commit, holder and licence, and that it was modified; `THEMES-LICENSES.md` carries the notice of each (the Apache one says the colours were mapped and mixed). A source without a licence is not used: `morhetz/gruvbox` has none, so Gruvbox comes from `gruvbox-community/gruvbox`.

## Consequences

- Adding a theme is a manifest entry and a sheet, then `UPDATE_THEMES=1`.
- The binary grows by about 2 KiB per theme, and `nudo theme list` shows 22 themes.
- A theme of a source that changes is not updated by itself: the pinned commit is bumped on purpose.
- Everforest is out (its repository defines no ANSI colours); Kanagawa Lotus and Tokyo Night Day took its place.

## Alternatives considered

- **Hand-written themes.** They drift from their sources and carry no licence trail.
- **One file per family with `{ dark, light }` pairs.** The family would follow the terminal's mode, but the sheets of a family are not complementary (Catppuccin has four variants, Solarized's are bases swapped), so it is left for a later decision.
- **Downloading themes at run time.** A network use in a local tool for something that rarely changes.
- **The generator as an integration test.** It could not call `nearest_256` and `mix`.
