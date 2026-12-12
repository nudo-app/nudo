# 0134. The Theme row opens a searchable list that previews each theme

- Status: Accepted; amends [0047](0047-the-tui-reloads-its-theme-and-density-while-open.md) and [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md)
- Date: 2026-12-12

## Context

The Theme row of the Settings tab ([0087](0087-the-tui-writes-config-toml-from-the-dashboard.md)) steps through the themes with the arrows and saves each one, which was fine for two themes. With the catalog of twenty-two ([0132](0132-the-embedded-themes-include-a-catalog-of-twenty.md)) it takes many presses to reach one, and each press writes the file. The tab also shows a sample of the theme under the row, and the theme can be drawn on its own background ([0133](0133-the-tui-can-be-drawn-on-the-themes-background.md)), so a theme can be judged before it is chosen.

## Decision

1. **Enter opens a list.** `enter` on the Theme row opens the picker of destinations (`Picker`, with `Destination::Theme(place)` and `Purpose::Theme`) over the themes that load, on the one in use, and typing filters it like any picker. `←`, `→` and `space` still step through the values and save each. A row fixed by the environment or without a config file does not open it.
2. **Marks.** Each name has `◐` for a theme drawn on a dark background of its own, `◑` for a light one, and a blank for a theme with none (`default`, `mono`), which follows the terminal. The legend is the note under the list; the texts are in the eight catalogs.
3. **The selection previews.** Moving the selection, or typing, draws the whole TUI with the theme under it, and a selection that matches nothing goes back to the config's. The picker does not report what it selected, so the update compares `selected()` before and after the key. `Snapshot.themes` holds each theme's `Loaded` beside its name, loaded once by the watcher ([0047](0047-the-tui-reloads-its-theme-and-density-while-open.md)), and `Chrome` keeps the one being previewed. The event loop makes the theme with `Theme::for_terminal` from the preview when there is one, so a reload or a new answer of the terminal while the list is open keeps it; the interning of styles ([0133](0133-the-tui-can-be-drawn-on-the-themes-background.md)) makes each move free.
4. **`esc` and `enter`.** `esc` clears the preview and the theme in the config is drawn again. `enter` on another theme saves `tui.theme` like the arrows do and leaves the preview in place until the reload of the file brings the same theme, so the screen does not go back for a moment; on the one in use it only closes.
5. **The popup lets the theme show.** A popup that previews (`Modal::dims_behind` is false) does not darken what is behind it, or the colours would be judged through the dimming, and it is centred above the sample of the theme, which stays in sight (and lit), as far as the screen has room: under eight rows above the sample it covers the screen as the others do.

## Consequences

- Choosing among many themes takes a few keys and no write until `enter`.
- The snapshot grows by the resolved styles of each theme (about 700 bytes each), kept apart from the rest of `BgMsg::Settings` by the box that already holds the theme.
- A theme that is saved and then fails to be written leaves its preview until the next reload of the settings.
- Themes outside the themes folder and editing a theme stay out of the list.

## Alternatives considered

- **Previewing only the sample under the row.** It shows a few components; the whole TUI shows the theme where it is used.
- **Keeping the arrows as the only way.** Twenty-two themes in a ring are too many to step through, and each step wrote the file.
- **Darkening behind the list as the other popups do.** It would colour every preview with the dimming.
