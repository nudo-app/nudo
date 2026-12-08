# 0092. The TUI changes its language while it is open

- Status: Accepted; amends [0047](0047-the-tui-reloads-its-theme-and-density-while-open.md) and [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md)
- Date: 2026-12-08

## Context

[0047](0047-the-tui-reloads-its-theme-and-density-while-open.md) point 1 and [0087](0087-the-tui-writes-config-toml-from-the-dashboard.md) point 3 leave `lang` out of what reloads: it needed a restart, and 0087 said the language would join the reload with its own row. `i18n::init` can select a catalog again at any time, and almost all text is translated as each frame is drawn (`fl!`). The only text stored already translated is the title of each list section.

## Decision

1. **`lang` is a row of the settings tab.** Its values are "Automatic" (the key is removed with `config_file::unset`, so the locale decides) and the eight catalogs of `i18n/`. `Effect::SaveSetting` with an empty value is how "Automatic" is saved. A row fixed by `NUDO_LANG`, or a missing config path, only says so, as the other rows do.
2. **The names are autonyms, not translated.** `i18n::LANGUAGES` lists each tag with its name in its own language (`Deutsch`, `日本語`, ...), whatever the language in use, so that a reader who cannot read the current one still finds theirs. It is the one exception to the `fl!` rule, noted in the code, and a test checks it against the catalogs that are embedded.
3. **It reloads live.** `Settings` carries `lang`, as the file or `NUDO_LANG` has it. When it differs from what the app last used, the event loop selects the language again with `i18n::init` and the list rebuilds its rows, which re-titles the sections. The text of a message already in the footer is not translated again.

## Consequences

- `server`, `token`, `autostart` and `backup.dir` keep their own rules ([0087](0087-the-tui-writes-config-toml-from-the-dashboard.md), [0090](0090-the-settings-tab-checks-a-server-url-before-saving-it.md), [0091](0091-the-settings-tab-edits-the-backups-folder-of-a-local-nudod.md)); only `lang` joins the reload here.
- The language loader is process-wide, so the test of the live change runs in a child process without `NUDO_LANG`, which would win over the setting.

## Alternatives considered

- **Translate the autonyms.** A language picker that is only readable in the current language defeats its purpose.
- **Keep the sections' titles as keys and translate them when drawn.** A larger change to `Row::Section` for one list; rebuilding the rows is enough.
