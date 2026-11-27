# 0056. Code blocks are highlighted by the language of their fence

- Status: Accepted; amends [0045](0045-the-tui-colours-come-from-an-embedded-theme.md) and [0055](0055-the-code-of-the-notes-has-a-colour-of-its-own.md); amended by [0058](0058-the-highlight-cache-is-least-recently-used.md)
- Date: 2026-11-19

## Context

[0055](0055-the-code-of-the-notes-has-a-colour-of-its-own.md) drew the code of the notes in one colour, `[markdown] code`, and left the colour per kind of token for another decision: a highlighter needs the language of the block and a table of colours of its own (#660).

Three things shape the decision. The notes and the comments are rendered on every draw, so tokenizing a block cannot happen on every draw. The theme names its colours as ANSI names and indices of the 256-colour palette ([0045](0045-the-tui-colours-come-from-an-embedded-theme.md)), so a theme of another format brings colours the TUI cannot fit. And the build has no C toolchain to spare: the image of `nudod` is built with kaniko ([0053](0053-publish-the-image-to-ghcr-with-kaniko.md)).

## Decision

1. **A fenced block that names a language is tokenized with `syntect`, and each token is drawn in the colour of its category.** The language is the first word of the info string of the fence (`rust`, `rust,no_run`), looked up with `find_syntax_by_token` (so `sh`, `bash`, `yml` and the extensions work). A block with no language, a block whose language is not known and an indented block are drawn as before, all in `markdown.code`. Inline code is never highlighted, and the short ids of tasks in a block are not underlined (0055).
2. **The dependency is `syntect = { version = "5.3", default-features = false, features = ["default-syntaxes", "regex-fancy"] }`.** No `onig` (it compiles C), none of its themes (`default-themes`), and none of `html`, `plist-load` or `yaml-load`. `default-fancy` is not the minimum and must not be used to simplify this line: it brings the themes and the loaders back. `parsing` already carries `bincode` and `flate2`. The licence is MIT, which `deny.toml` allows. It adds a second `fancy-regex` (0.16 next to the 0.11 that was there), which `cargo deny` reports as a warning only, and `bincode` 1.x, which the advisory database flags as unmaintained (RUSTSEC-2025-0141, no vulnerability): the advisory is ignored in `deny.toml` with a date and this reason, to be revisited when `syntect` drops it.
3. **The colours come from nudo's theme, not from a `syntect` theme.** The grammars are used for their scopes only: a `ParseState` and a `ScopeStack` per block, and a table of scope prefixes to nine categories, in `tui/view/markdown_code.rs`. The category of a token is the one named by its innermost scope that the table knows. For one scope, the longest prefix of the table that matches it wins (`keyword.operator` is an operator, not a keyword; `entity.name.function` is a function, not a type). The table:

   | Category | Scopes |
   |---|---|
   | comment | `comment`, `punctuation.definition.comment` |
   | string | `string`, `punctuation.definition.string` |
   | number | `constant.numeric` |
   | keyword | `constant.language`, `keyword`, `storage`, `storage.type.{function,class,struct,enum,impl,trait,module}`, `entity.name.tag` |
   | operator | `keyword.operator` |
   | type | `storage.type`, `entity.name`, `support.type` |
   | function | `entity.name.function`, `support.function`, `variable.function` |
   | variable | `variable` |
   | punctuation | `punctuation` |

   A scope that none names leaves the token in `markdown.code`. The grammars of the default set do not tell `let` or `const` (`storage.type.rust`, `storage.type.js`) from `i32` (the same scope), so they are drawn as types; that is the price of not keeping a table per language.
4. **A theme file has a `[syntax]` table with nine optional keys:** `comment`, `keyword`, `function`, `variable`, `string`, `number`, `type`, `operator` and `punctuation`, each a style like those of `[markdown]` (a colour, `bold`, `italic`, `underlined`, or a `{ dark, light }` pair). The table is closed (`deny_unknown_fields`), like the others. A key the theme leaves out is drawn as `markdown.code`, so a theme written before this one loads and looks as it did. `Styles::syntax` and `Theme::syntax()` carry them like `markdown`. The default theme sets seven and leaves `variable` and `punctuation` in the code colour; `mono` sets `keyword`, `function`, `string`, `number`, `type` and `operator` in grays, weight and slant, and leaves `comment`, `variable` and `punctuation` to `markdown.code`.
5. **The tokens are cached by block, apart from the theme and the width.** The cache is per thread, keeps 64 blocks (the oldest out first) and is keyed by the language and the whole code, not by a hash of it: a collision would draw a block with the categories of another. It holds categories and text, never styles, so reloading the theme ([0047](0047-the-tui-reloads-its-theme-and-density-while-open.md)) and resizing the panel do not tokenize again. The styles are resolved on every draw and long lines are cut by width afterwards, each piece keeping its category. The set of grammars is loaded when the first block with a language is drawn, not at start.
6. **The languages are those of the default set of `syntect`.** TOML and TypeScript are not in it (a test records what `find_syntax_by_token` finds for `toml`, `ts` and `typescript`): their blocks are drawn in the code colour. There is no alias that passes one language for another (`toml` for `ini`). A grammar set of our own (`two-face`, or a dump) is a later change.
7. **The cost has a threshold, measured in `cargo build --release`** (the profile has no `strip` and no LTO): up to 3 MB more in the binary and under 150 ms for the first load, taken as the stall of the first block with a language and not as `load_defaults_newlines()` alone. If either is passed, the change stops and goes back to grooming with the alternative of a dump with fewer languages.

## Measurements

Release build, `nudo` on macOS (arm64), main at `f7efd04` against this change:

- **Binary:** 8,559,056 bytes before, 11,217,872 after: +2,658,816 bytes (+2.66 MB, +2.54 MiB). Under the 3 MB threshold.
- **First load:** the first call that draws a `rust` block (loading the set, compiling the regexes the block needs, tokenizing and building its rows) took 13.8 to 21.6 ms over five runs of a release test, the first one cold. The same block from the cache takes about 3 µs, and the first block of a second language (`json`) 0.8 ms. Under the 150 ms threshold.

## Consequences

- Code blocks in `rust`, `json`, `sh`, `yaml`, `python`, `js` and the other languages of the default set show several colours; the rest look as before.
- The binary grows by 2.7 MB, and the first block with a language costs a visible but short pause once per run.
- A theme that sets none of the nine keys has the code in one colour, as in 0055. `skills/nudo/default-theme.toml` carries the new table with the default theme.
- `cargo deny` reports `fancy-regex` twice, and the advisory for `bincode` is ignored until `syntect` stops using it.
- The Markdown renderer's code path moved to `markdown_code.rs`, because `markdown.rs` is at the budget of the view.

## Alternatives considered

- **`tree-sitter-highlight`.** Each grammar compiles C, which needs a toolchain in CI and in the kaniko image (0053) and a crate per language.
- **`syntect` with its own themes.** Its colours are RGBA, and the theme of nudo names ANSI colours and indices of the 256 palette, so every theme would have two sources of colour. It also goes against 0045.
- **`default-fancy`.** It works, but it brings the themes and the loaders this decision does not use.
- **`onig` as the regex engine.** It compiles C.
- **Highlighting titles and inline code.** A title is one line of inline Markdown with no language, and the code of a line is not a block with a fence; neither has anything to tokenize by.
- **Detecting the language of a block with no fence word.** It guesses, and a wrong guess draws prose in colours.
- **A hash as the key of the cache.** A collision would draw a block with the categories of another.
