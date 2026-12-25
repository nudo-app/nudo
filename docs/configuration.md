# Configuration

Point `nudo` at your server, either with environment variables or in `~/.config/nudo/config.toml` (or `$XDG_CONFIG_HOME/nudo/config.toml`, or the file in `$NUDO_CONFIG`):

```toml
server = "http://my-server.tailnet.ts.net:7878"   # env: NUDO_SERVER (default http://127.0.0.1:7878)
token = "<at least 32 characters>"                  # env: NUDO_TOKEN (the default token: used by a server with none of its own)
autostart = true                                  # env: NUDO_AUTOSTART (local servers only)
update_check = true                               # env: NUDO_UPDATE_CHECK (the TUI asks GitHub for a newer version, every two hours at most, while the TUI is open)
lang = "es"                                       # env: NUDO_LANG (default: from the locale)
author = "Diego"                                  # env: NUDO_AUTHOR (name of your comments; default: the system user's full name)

[[remote]]                                        # the remote servers kept, each with its own token; `server` picks the active one
url = "http://my-server.tailnet.ts.net:7878"
token = "<at least 32 characters>"                # the token for this server; without it, `token` above is used

[tui]
icons = true                                      # env: NUDO_TUI_ICONS (false if the icons show as boxes)
theme = "default"                                 # env: NUDO_TUI_THEME (an embedded theme or a file in the themes folder, see below)
density = "compact"                               # env: NUDO_TUI_DENSITY (compact, or comfortable for more room in the list)

[backup]                                          # read by nudod
enabled = true                                    # env: NUDO_BACKUP_ENABLED
dir = "~/Dropbox/nudo"                            # env: NUDO_BACKUP_DIR (default: backups/ next to the database)
keep = 10                                         # env: NUDO_BACKUP_KEEP
days = 30                                         # env: NUDO_BACKUP_DAYS
delay = 300                                       # env: NUDO_BACKUP_DELAY (seconds after the last change)
```

### Where files live

The same precedence applies on every system: `NUDO_CONFIG` (config file only), then `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_STATE_HOME` if set and not empty, then the platform's folders:

| | Linux and macOS | Windows |
|---|---|---|
| Config file | `~/.config/nudo/config.toml` | `%APPDATA%\nudo\config.toml` |
| Themes | `~/.config/nudo/themes/` | `%APPDATA%\nudo\themes\` |
| Database | `~/.local/share/nudo/nudo.db` | `%LOCALAPPDATA%\nudo\nudo.db` |
| Backups (unless `backup.dir` says otherwise) | `~/.local/share/nudo/backups/` | `%LOCALAPPDATA%\nudo\backups\` |
| The skill for agents | `~/.local/share/nudo/skill/nudo/` | `%LOCALAPPDATA%\nudo\skill\nudo\` |
| Server log | `~/.local/state/nudo/nudod.log` | `%LOCALAPPDATA%\nudo\nudod.log` |
| TUI state | `~/.local/state/nudo/tui.json` | `%LOCALAPPDATA%\nudo\tui.json` |
| Installer receipts | `~/.config/nudo/nudo-receipt.json`, `~/.config/nudod/nudod-receipt.json` | `%LOCALAPPDATA%\nudo\nudo-receipt.json`, `%LOCALAPPDATA%\nudod\nudod-receipt.json` |

The database, the backups and the server log can be read only by the user who runs the server (on macOS and Linux). The permissions of the group and the others are taken from the ones found there: `nudod` does it with the database and the backups, and `nudo` with the log when it starts the server.

`nudo` saves the config file readable only by you, because it can hold the server's token. A file you write by hand keeps the permissions you gave it until `nudo` next saves it, so run `chmod 600 ~/.config/nudo/config.toml` if you put a token in it.

On Windows `HOME` is never read, so PowerShell and Git Bash use the same files; if `%APPDATA%` or `%LOCALAPPDATA%` is missing, `<home>\AppData\Roaming` and `<home>\AppData\Local` are used. In a path setting, `~` (or `~/`, `~\`) means the home directory. The config file's `0600` mode is Unix only: under `%APPDATA%` the profile's access rules already limit it to you.

You can edit the file by hand or with `nudo config` (`nudo config set <key> <value>`, `get`, `unset`; plain `nudo config` shows the file). For `server`, `token`, `autostart`, `update_check`, `lang`, `author`, `tui.icons`, `tui.key_hints`, `tui.top_margin`, `tui.theme`, `tui.background` and `tui.density`, `get` prints the value in use and says when it comes from the environment or a default: `nudo config get server` tells you which server you are talking to. For `backup.*` keys it prints the file value or nudod's default, which nudod's own flags or environment may still override. Comments in the file are kept. Changing a `backup.*` key restarts a running local server so it takes effect.

`tui.icons` is on by default (but see Terminal.app below): the TUI shows [Nerd Font](https://www.nerdfonts.com) icons for git projects (instead of `[git]`), the fixed views, the server's location and state, tasks with notes, comments or remotes, the Overdue, Today and Upcoming sections, and round caps on the label pills. A task's due date shows as text with no box, after an alarm clock (⏰, or `◷` with icons off): red when overdue, yellow for today, and a soft grey otherwise. Ghostty, WezTerm and kitty include those symbols whatever font you use, but the ones Ghostty includes take one cell and look small: for full-size icons there, set a Nerd Font that is not a Mono variant (such as Hack Nerd Font) as the terminal font; other terminals (Terminal.app, iTerm2, Alacritty, VS Code…) need a Nerd Font set as the terminal font. A terminal app cannot ask whether the font has a glyph, so if you see empty boxes or question marks instead of icons, turn them off. The one exception is Terminal.app: when nothing sets `tui.icons`, nudo reads the font of its default and startup profiles from its preferences and leaves the icons off if either is not a Nerd Font (by its PostScript name, such as `HackNFM-Regular`); a patched font with an odd name is fixed with `nudo config set tui.icons true`. Inside tmux or over ssh this is not detected. The Settings tab's Icons row goes through Automatic, on and off: Automatic deletes `tui.icons` and shows what was detected, like `Automatic (off)`.

```sh
nudo config set tui.icons false   # or NUDO_TUI_ICONS=false
```

The symbol of a task in a stage that its project marks as blinking (`nudo stage edit <id> --blink`; `planning`, `in-progress` and `on-review` do after `nudo stage init`) alternates `○` and `●` in the stage colour, every half second and all in sync. The name of a stage comes from its project (`nudo stage`). Its colour is the theme's when the stage has a tone (the stages of the template, `nudo stage add --tone <tone>` and `nudo stage init`): the theme's `[tones]` entry, where the roles `accent`, `success`, `warning` and `danger` follow the theme's palette. A stage that has only a hex colour keeps it in every theme. A theme's `[stages]` table is accepted and ignored, and the `mono` theme keeps the stage colours.

A task in a stage shows its name (the project's, if it gave one) after a bolt (with `tui.icons`) or `ϟ`, as text in the stage colour with no box, first among its pills (before the date, `waiting` and the labels), in the list and under the subtasks of the detail. It never blinks, and a completed task has none.

`update_check` is on by default: the TUI (never the CLI, `--json` or nudod) asks GitHub for the latest release of nudo, at most once every two hours while the TUI is open, and says in the header when it is newer than the one running, with the command that updates it, `nudo upgrade`, which uses how nudo was installed (`brew upgrade nudo`, `cargo install nudo --locked`, or the installer). It sends a `GET` to `api.github.com` with the agent `nudo/<version>` and nothing else, and the TUI installs nothing by itself: `nudo upgrade` does, when you run it or confirm `u` in the versions dialog (see [CLI](cli.md)), and asks GitHub for the latest release itself, whatever `update_check` says. A build of unknown origin (a development build, an archive downloaded by hand) never asks. Set `update_check` to false, or `NUDO_UPDATE_CHECK=false`, or `NUDO_NO_UPDATE_CHECK=1`, to turn it off. When it was last asked and the latest version found are kept in the TUI's state file, `tui.json`.

`tui.key_hints` is on by default: the footer shows the keys that do something now, with `? help` always last. Set `tui.key_hints` to false (or `NUDO_TUI_KEY_HINTS=false`) to hide the key bar of the main view (list, detail and sidebar) and give its row to the list; `?` still opens the help. The dashboard's keys, the search help, the popups' keys, and messages, errors, inputs and confirmations still show.

`tui.top_margin` leaves the screen's first row empty, painted with the theme's background when the TUI is drawn on it. When nothing sets it, it is on in [Warp](https://www.warp.dev) (`TERM_PROGRAM=WarpTerminal`), which puts no padding of its own above a full-screen program, so the header would touch its tab bar, and off elsewhere. Inside tmux it is not detected; zellij, screen and other programs started from a Warp shell that keep its `TERM_PROGRAM` get the margin too, where `false` takes it off. Set it to true to have the margin in any terminal, or to false (or `NUDO_TUI_TOP_MARGIN=false`) if you already use Warp's own padding. The Settings tab's Top margin row goes through Automatic, on and off, like Icons, and the change shows in the open TUI.

In Today, Upcoming and All, a top-level task's project goes before its title, as `project ›` in the dim colour; a name wider than half the row is cut.

`tui.density` sets how much room the TUI's list leaves between rows: `compact` (the default) puts them one under the other, and `comfortable` leaves a blank line between rows, which carries a faint dashed rule between two tasks at the same level (not under a parent nor under its last subtask), whose colour is the theme's `surfaces.separator`. In `comfortable`, a task's pills (stage, date and labels) also go after the marks of the last line of its title, when they all fit there; otherwise they stay below it, under the short id (or under the title, with the ids hidden), as in `compact`. The task detail is spaced the same way: its title takes its labels after it (all of them or none), and its subtasks put their labels on their line in the same way.

The TUI's colours come from a theme. Each colour may differ for a dark and a light terminal: the TUI asks the terminal which one it is at start, again when it gets the focus back and every two seconds without input, so a switch between light and dark shows within moments. `tui.theme` (or `NUDO_TUI_THEME`) names it; `default`, `mono` (no colour but grays) and twenty from well-known families (`dracula`, `catppuccin-mocha`, `nord`, `gruvbox-dark`, `tokyonight-night`, `solarized-light`, `rose-pine`, `kanagawa-wave`, `onedark` and their other variants; their licences are in [`THEMES-LICENSES.md`](../THEMES-LICENSES.md)) are the embedded ones, and `nudo theme list` shows them with the ones in your themes folder. To make your own, create `<name>.toml` in the `themes` folder next to the config file (`~/.config/nudo/themes/`, or `themes/` beside the file in `$NUDO_CONFIG`) and set `tui.theme = "<name>"`. A theme names the keys it changes and takes the rest from the theme in its `extends`, which may itself extend another:

```toml
# ~/.config/nudo/themes/mine.toml
extends = "default"

[palette]
accent = "#ff8800"                          # a name, a 0-255 index, "#rrggbb" or "reset"
dim = { dark = "darkgray", light = 244 }    # a value may differ with the terminal's background

[markdown]
heading = { fg = "accent", bold = true }    # a style: fg, bg, bold, italic, underlined

[syntax]                                    # the tokens of a fenced code block that names its language
keyword = { fg = "blue", bold = true }

[tones]                                     # the colours of the stages with a tone: red ... bright_cyan and the mixed orange, lime, teal, azure, violet and pink (which a theme that leaves them out gets by mixing the normal tones next to them), or a role
blue = { dark = "#5fafff", light = "#005fd7" }
danger = "danger"                           # a role names the palette colour it follows
```

`tui.background` (or `NUDO_TUI_BACKGROUND`) is `terminal` (the default) or `theme`. With `terminal` the TUI is drawn on the terminal's own background, which keeps its transparency, blur or image. With `theme` it is drawn on the `[background]` of the theme (`color`, and `text` for the text on it), in the light or dark styles that colour calls for, whatever the terminal's mode is; the catalog's themes and `default` have one (the logo's, `#152026`), `mono` does not. Where the terminal tells its background, `darkgray` is not the terminal's own but that background halfway toward white (or black on a light one), so secondary text reads whatever its palette; on the theme's background, the ANSI colour names take the theme's `[tones]` as well. A theme that extends `default` does not inherit its background: it stays on the terminal's unless it sets its own. It needs a terminal with 24-bit colour (`COLORTERM=truecolor`) and a theme with a `[background]`: without them the terminal's is used and the Settings row says why. A `[background]` is optional in your own themes too:

```toml
[background]
color = "#1e1e2e"
text = "#cdd6f4"
```

A theme named like an embedded one replaces it, and its `extends` of that same name points to the embedded one. Names are letters, digits, `-` and `_`. The keys are those of [`default.toml`](../crates/nudo-cli/src/theme/default.toml), which says what each is for; a typo, a missing theme or a loop of `extends` stops the TUI with the file and the reason, and how to get past it (`nudo config unset tui.theme`). `nudo theme check <file>` loads a theme file the way the TUI does (`extends` parents are found in the themes folder) and says whether it is valid, with `--json` too, without starting the TUI. `nudo theme show [name]` tells a theme's background (the one in use if no name is given), for programs that want to match it, with `--json` too. In the dashboard's Settings tab, `enter` on the Theme row opens a list you can filter by typing (`◐` marks a dark theme and `◑` a light one) that shows each theme as you move through it; `enter` saves the one selected and `esc` goes back to the one in use. Changes to `tui.theme`, `tui.density`, `tui.top_margin` and the files in the themes folder apply to the open TUI within a second; if the new one is invalid, the previous one stays and the footer says why. The other keys apply on restart. Colours given as `"#rrggbb"` become the nearest of the 256 colours on a terminal without 24-bit colour.

The language of `nudo`'s text is the first of these that is set: `NUDO_LANG`, `lang` in the config file, `LC_ALL`, `LC_MESSAGES`, `LANG`, then English. Locale values are normalized (`es_ES.UTF-8` is `es`, `pt_BR` is `pt-BR`, `zh_CN` is `zh-Hans`, `ja_JP.UTF-8` is `ja`), and `C` or `POSIX` mean English. A language `nudo` has no translation for falls back to English, as does any message missing from a language. `--json` output and `--help` are always in English.

Supported languages:

| Language | Code | Inbox shown as |
| --- | --- | --- |
| English (the fallback) | `en` | Inbox |
| Spanish | `es` | Bandeja de entrada |
| Simplified Chinese | `zh-Hans` | 收件箱 |
| Brazilian Portuguese | `pt-BR` | Caixa de entrada |
| German | `de` | Eingang |
| French | `fr` | Boîte de réception |
| Russian | `ru` | Входящие |
| Japanese | `ja` | 受信箱 |

The Chinese, Portuguese, German, French, Russian and Japanese translations are machine translations that no native speaker has reviewed yet. Corrections are welcome: the text of each language is in `crates/nudo-cli/i18n/<code>/nudo.ftl`, so open an issue or a pull request. The inbox's stored name stays `Inbox` in every language, and `nudo` accepts either name.
