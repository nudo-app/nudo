# 0028. Control characters are refused in stored text and escaped on output

- Status: Accepted, amended by [0032](0032-tui-links-as-osc-8-hyperlinks.md)
- Date: 2026-11-09

## Context

The store only trimmed and length-checked task titles, never checked notes, and checked project names only on rename. The CLI printed all of them as they were. The audit of 2026-11-09 (finding P2.10, #401) showed a title with `ESC]0;…BEL`, `ESC[2J` and `ESC[31m` changing the window title, clearing the screen and painting fake text on `nudo ls` and `nudo search`. Agents copy text from untrusted sources (issues, web pages) into tasks, so this text cannot be trusted.

The TUI was checked too: ratatui 0.30 (ratatui-core 0.1) drops every grapheme that contains a `Cc` character when it renders a span or a string, and the TUI has no other way to the terminal but one line printed while the notes are open in the editor. Bidi controls (`Cf`) do get through.

## Decision

The single writer refuses the text, and every client escapes what is already stored.

1. **What is refused** (`nudo_core::text`):
   - Task titles and project names are one-line labels. They refuse every `Cc` character (`char::is_control`: U+0000–U+001F, U+007F–U+009F, so C0, `DEL` and C1, including `\n`, `\t` and `\r`) and the bidi embedding, override and isolate controls U+202A–U+202E and U+2066–U+2069. An override makes the text on screen differ from the stored text next to an ID, which is spoofing.
   - Notes refuse `Cc` except `\n` and `\t`, which they already held. Bidi controls stay allowed there: notes are free text where right-to-left writers may use isolates, and these controls cannot move the cursor or start a terminal sequence.
   - LRM, RLM and ALM (U+200E, U+200F, U+061C) stay allowed everywhere. They are marks, not overrides.
2. **CR in notes is normalized, not refused.** The store rewrites `\r\n` and a lone `\r` as `\n` before checking, like the TUI's paste. Issue bodies copied from GitHub or Forgejo come with CRLF and must keep working, and a raw `\r` would let text overwrite its own line.
3. **One error code, `control_character`, HTTP 400**, from `nudo_core::Error::ControlCharacter { field, found }`. The English message names the field and the code point, such as `a task title can't contain control characters (found U+001B)`. The CLI translates it by field. Renaming a project to such a name used to answer `invalid`; it answers `control_character` now.
4. **Project names are checked wherever one is written**: rename, creation by resolve and by init, and a move whose name follows the new directory. Resolving an existing project never writes its name, so old names do not break resolve. A directory whose name has control characters cannot become a project; renaming the directory fixes it. Keys and paths are not checked; they are only escaped when printed.
5. **Only changed text is checked.** A task patch checks its title and notes only when they differ from what is stored, so rows from before the rule can still be edited, and a patch of the due date or the project never checks text.
6. **Clients escape on output, as `\u{1b}`**, like Rust's `escape_unicode`. The form has no ambiguity for C1 and bidi controls, which have no caret form. The CLI escapes each field before styling it, not the rendered text, because its own colors are SGR sequences. Error and hint lines are escaped too, keeping their line breaks. Backslashes are not escaped; that ambiguity is harmless on screen. `--json` prints the stored text: JSON escapes control characters itself.
7. **The TUI does not escape titles and notes**: ratatui already drops `Cc`, and TestBackend tests pin it. Project names are escaped through `i18n::project_name`, the display helper that the CLI and the TUI share. The line printed while the notes are open in the editor escapes the title.
8. **No migration.** Rows that already hold control characters stay; escaping on output covers them.

## Consequences

- Titles with inner line breaks or tabs, and notes with other control characters, are now refused. An agent that pipes multi-line text into a title gets `control_character`; the skill tells it to strip control characters and retry.
- Old titles with bidi controls still reach the terminal from the TUI, which does not escape them. They are not escape sequences, and new text cannot contain them.
- Project names with control characters show escaped in the TUI too, on purpose, and renaming such a project in the TUI starts from the escaped text.
- The CLI finds the field of a `control_character` error by the English rule that starts the message (`TextField::rule`), which it shares with the server through `nudo-core`. A server with another wording gets its own text shown instead of the translation.
- The TUI does not strip control characters on paste; the server's error is clear enough.

## Alternatives considered

- **Escaping on output only.** Every client, including the planned Flutter apps, would have to get it right forever, and the stored text would stay hostile for any future reader.
- **Stripping control characters in the store instead of refusing them.** It changes what the user sent without saying so; an error tells the agent what to fix.
- **Refusing bidi controls in notes too.** It would break legitimate right-to-left text for no terminal-safety gain.
- **The caret form (`^[`).** C1 and bidi controls have none, and `^[` reads like text.
- **A sanitizer in the TUI's view.** ratatui already drops `Cc`; a test that pins it is cheaper than code that duplicates it.
