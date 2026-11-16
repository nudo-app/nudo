# 0045. Every colour of the TUI comes from a theme

- Status: Accepted
- Date: 2026-11-16

## Context

The TUI named its colours where it drew: `ACCENT`, `DIM` and `TEXT` in `tui/shared/theme.rs`, the fractions of its surfaces there too, and 34 more `Color::<variant>` in 12 view and component files. Nobody could change them without editing code. Configurable themes (a theme file, several themes, the user's own) come in three parts: this decision and the move of every colour to an embedded theme with no visible change (#580), then choosing a theme and user themes (#581), then a second theme and `nudo theme list|check` (#582). This ADR fixes the format and the keys for all three; only the first is implemented with it.

## Decision

1. **Scope.** Every colour and style of the TUI, the markdown of notes and comments included, comes from a theme. Not the colour of each label (ADR 0029), which is data: `Theme::label_pill` builds it from the label's RGB value.
2. **Loaded at startup.** There is no hot reload.
3. **The format is TOML**, parsed with `serde` and `deny_unknown_fields` on every table, so a typo is an error that names the key. A colour is an ANSI name (`cyan`, `darkgray`, ...; it stays that ANSI colour, not an index), an index `0..=255`, `"#rrggbb"` or `"reset"`, the terminal's own. A style is `{ fg, bg, bold, italic, underlined }`, and its colours may also name a `[palette]` entry (`fg = "accent"`). A hex colour on a terminal without 24-bit colour becomes the nearest of the 256-colour palette (`nearest_256`).
4. **Light and dark.** Any value is `x`, or `{ dark = x, light = y }`, with both modes mandatory in the pair; the error says `expected a colour or { dark, light }`. The pair is resolved for the detected mode, after merging. The fractions of `[surfaces]` have no variant, because the direction of a surface is set by `Theme::surface`.
5. **The keys are closed**, and the embedded `default.toml` gives today's value for each:
   - `[palette]`: `accent`, `text`, `dim`, `danger`, `warning`, `success`, `on_alert` and `glow` (five indices of the 256-colour palette, brightest first). `warning` is what draws attention: due today, saving, the search, the version notice.
   - `[surfaces.<name>]` for `selection`, `highlight`, `code`, `pill`, `pill_faint` and `pill_done`: `amount` is how far the surface moves from the terminal's background toward white or black. Without a surface (no known background, or no 24-bit colour) the colour is, in this order: `fallback` with 24-bit colour, if it exists; `fallback_256`; `fallback` mapped with `nearest_256`. `fallback_fg` is the text of a pill then. A pill with a surface takes its text from the palette (`text`, or `dim` for `pill_done`).
   - `[markdown]`: `heading`, `url`, `task_link`, `link_text`, `link_url`, `rule`, `quote`, `list_marker`, `html`, `checklist_done`, `table_border` and `table_header`.
6. **Outside the theme:** each label's colours, the italic and bold of emphasis, and the fixed bolds outside markdown (logo, section headers, the detail's title and check, the selection's).
7. **Choosing a theme and `extends`.** `tui.theme` (`NUDO_TUI_THEME` over the file over `default`) names the theme. A theme may name another with `extends`, a chain with cycle detection (the error shows it, `a → b → a`), merged per key: the child's value, a pair included, replaces the parent's whole; the fields of a surface are keys too, so a child may change only a surface's `amount`. The merge, not each file, must be complete, and each mode must resolve. A name is looked up among user themes (`<folder of the config file>/themes/<name>.toml`, so `$NUDO_CONFIG=/x/y.toml` means `/x/themes/`) and then among embedded ones; a user theme named like an embedded one replaces it, and its `extends` of the same name points to the embedded one. An embedded theme only extends embedded ones. Names are `[A-Za-z0-9_-]+`, for the setting and for `extends`; without a config path only embedded themes exist. A theme that does not exist, does not parse, is incomplete or loops stops the TUI before it touches the terminal with `path: reason` and how to get past it (`nudo config unset tui.theme`, or unsetting `NUDO_TUI_THEME`, by where the name came from); there is no silent fallback. The text is in the catalogs, except what the TOML parser and the key names say. The loader takes a name or a file (with the themes folder for the `extends` parents), so that `nudo theme check <file>` reuses it.
8. **Where it lives.** The format, the parser, the resolution and `nearest_256` are in the top-level module `crate::theme`, not under `tui/`, so that `commands/` can read it too and the file reading is not under the TUI's ban on `std::fs`. `tui/shared/theme.rs` keeps deciding which colour a terminal gets (`Theme`, `Copy`). `Theme` holds `styles: &'static Styles`; the default theme is parsed once per mode into a `OnceLock`, and the theme chosen at startup is installed in another pair of `OnceLock`s (`theme::install`), which `Theme::detect` reads; tests build a `Theme` with their own `&'static Styles` through `with_styles`. The views ask `Theme` (`accent()`, `dim()`, `danger()`, `markdown()`, ...), never a colour.
9. **A fitness test** (`tests/architecture/theme_colours.rs`) fails on a `Color::<variant>` in production code outside `crate::theme`; `tui/shared/theme.rs` alone may build `Color::Rgb` and `Color::Indexed`, for the surfaces it mixes and the label pills.

## Consequences

- A golden test requires the embedded theme to give today's values for each key and each mode, since the snapshot tests do not see colours.
- `is_task_link` compares a span with the theme's `markdown.task_link` style, so a theme that changes it does not break the detection of task links. A theme whose `task_link` has neither a `fg` nor an effect is rejected, since it would match every span.
- The ADR sets the format of all three parts; the second and third only add to the loader and the commands.

## Alternatives considered

- **Constants in code, with a second set for another theme.** Every change is a code change, and it needs a build.
- **Hot reload.** More machinery for a file nobody edits while the TUI is open.
- **A reference to the default theme leaked with `Box::leak`.** A `OnceLock` per mode does the same without leaking.
