//! The code blocks of the notes (ADR 0056): the tokens of a block that names a language, by
//! category, and the rows they are drawn in. A block with no language, or one that is not
//! known, is all one category, drawn in the code colour.
//!
//! Tokenizing is independent of the theme and of the width, so it is cached by the block:
//! reloading the theme or resizing the panel does not tokenize again.

use std::cell::RefCell;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::rc::Rc;
use std::sync::OnceLock;

use ratatui::style::Style;
use ratatui::text::Span;
use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxSet};
use unicode_segmentation::UnicodeSegmentation;

use crate::theme::Syntax;
use crate::tui::shared::text::grapheme_width;
use crate::tui::shared::theme::Theme;

/// What a token is, for the colour it is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Category {
    /// The code colour: what no category names.
    Plain,
    Comment,
    Keyword,
    Function,
    Variable,
    String,
    Number,
    Type,
    Operator,
    Punctuation,
}

/// The scopes of the grammars that name a category, by prefix. The first entry that
/// matches a scope names it, so the longer prefixes come before the shorter ones they
/// would otherwise hide.
const SCOPES: &[(&str, Category)] = &[
    ("comment", Category::Comment),
    ("punctuation.definition.comment", Category::Comment),
    ("punctuation.definition.string", Category::String),
    ("punctuation", Category::Punctuation),
    ("string", Category::String),
    ("constant.numeric", Category::Number),
    ("constant.language", Category::Keyword),
    ("keyword.operator", Category::Operator),
    ("keyword", Category::Keyword),
    // `fn`, `struct`, `class`... are keywords; `i32` and, for want of a better scope, the
    // `let` and `const` of some grammars are `storage.type.<language>`.
    ("storage.type.function", Category::Keyword),
    ("storage.type.class", Category::Keyword),
    ("storage.type.struct", Category::Keyword),
    ("storage.type.enum", Category::Keyword),
    ("storage.type.impl", Category::Keyword),
    ("storage.type.trait", Category::Keyword),
    ("storage.type.module", Category::Keyword),
    ("storage.type", Category::Type),
    ("storage", Category::Keyword),
    ("entity.name.function", Category::Function),
    ("entity.name.tag", Category::Keyword),
    ("entity.name", Category::Type),
    ("support.function", Category::Function),
    ("support.type", Category::Type),
    ("variable.function", Category::Function),
    ("variable", Category::Variable),
];

/// The scopes of [`SCOPES`], parsed once.
fn table() -> &'static [(Scope, Category)] {
    static TABLE: OnceLock<Vec<(Scope, Category)>> = OnceLock::new();
    TABLE.get_or_init(|| {
        SCOPES
            .iter()
            .filter_map(|&(name, category)| Some((Scope::new(name).ok()?, category)))
            .collect()
    })
}

/// The category of a token inside `stack`: that of its innermost scope that names one.
fn category(stack: &ScopeStack) -> Category {
    stack
        .as_slice()
        .iter()
        .rev()
        .find_map(|scope| {
            table()
                .iter()
                .find(|(prefix, _)| prefix.is_prefix_of(*scope))
                .map(|&(_, category)| category)
        })
        .unwrap_or(Category::Plain)
}

/// The grammars of syntect's default set, loaded when the first block that names a
/// language is drawn.
fn syntaxes() -> &'static SyntaxSet {
    static SET: OnceLock<SyntaxSet> = OnceLock::new();
    SET.get_or_init(SyntaxSet::load_defaults_newlines)
}

/// A token: its category and its text.
type Token = (Category, String);

/// The tokens of each line of a block.
type Tokens = Vec<Vec<Token>>;

/// Blocks kept: more than one frame draws, so a long task fits whole and a frame that walks
/// its blocks in order does not evict the next one it needs.
const CACHE_LEN: usize = 256;

/// A tokenized block and when it was last used.
struct Entry {
    hash: u64,
    language: String,
    code: String,
    tokens: Rc<Tokens>,
    used: u64,
}

/// Tokenized blocks by `(language, code)`, the least recently used first out. The whole code
/// is compared after the hash: a hash alone could draw a block with the categories of another.
#[derive(Default)]
struct Cache {
    entries: Vec<Entry>,
    clock: u64,
    hasher: RandomState,
}

impl Cache {
    fn hash(&self, language: &str, code: &str) -> u64 {
        self.hasher.hash_one((language, code))
    }

    /// The cached tokens of a block, now the most recently used, without copying its text.
    fn get(&mut self, hash: u64, language: &str, code: &str) -> Option<Rc<Tokens>> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.hash == hash && e.language == language && e.code == code)?;
        self.clock += 1;
        entry.used = self.clock;
        Some(Rc::clone(&entry.tokens))
    }

    /// Keeps a block, dropping the least recently used one when the cache is full.
    fn insert(&mut self, hash: u64, language: &str, code: &str, tokens: Rc<Tokens>) {
        if self.entries.len() >= CACHE_LEN
            && let Some(oldest) = self
                .entries
                .iter()
                .enumerate()
                .min_by_key(|(_, e)| e.used)
                .map(|(i, _)| i)
        {
            self.entries.swap_remove(oldest);
        }
        self.clock += 1;
        self.entries.push(Entry {
            hash,
            language: language.to_string(),
            code: code.to_string(),
            tokens,
            used: self.clock,
        });
    }
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

/// The tokens of `code` in the language named by the first word of `info`, from the cache
/// when the block was seen before.
fn tokens(info: &str, code: &str) -> Rc<Tokens> {
    let language = info
        .split(|c: char| c.is_whitespace() || c == ',' || c == '{')
        .next()
        .unwrap_or_default();
    let hash = CACHE.with(|cache| cache.borrow().hash(language, code));
    if let Some(hit) = CACHE.with(|cache| cache.borrow_mut().get(hash, language, code)) {
        return hit;
    }
    let block = Rc::new(tokenize(language, code));
    CACHE.with(|cache| {
        cache
            .borrow_mut()
            .insert(hash, language, code, Rc::clone(&block));
    });
    block
}

/// The lines of `code`, tabs as four spaces, each one as a single plain token.
fn plain(lines: &[String]) -> Tokens {
    lines
        .iter()
        .map(|line| vec![(Category::Plain, line.clone())])
        .collect()
}

fn tokenize(language: &str, code: &str) -> Tokens {
    let lines: Vec<String> = code
        .trim_end_matches('\n')
        .split('\n')
        .map(|line| line.replace('\t', "    "))
        .collect();
    if language.is_empty() {
        return plain(&lines);
    }
    let set = syntaxes();
    let Some(syntax) = set.find_syntax_by_token(language) else {
        return plain(&lines);
    };
    let mut state = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut out = Vec::with_capacity(lines.len());
    for line in &lines {
        let text = format!("{line}\n");
        let Ok(ops) = state.parse_line(&text, set) else {
            // A line the grammar cannot read: that line is plain.
            out.push(vec![(Category::Plain, line.clone())]);
            continue;
        };
        let mut row: Vec<Token> = Vec::new();
        let mut from = 0;
        for (at, op) in ops {
            push(&mut row, &text, from, at, category(&stack));
            from = at;
            if stack.apply(&op).is_err() {
                stack = ScopeStack::new();
            }
        }
        push(&mut row, &text, from, text.len(), category(&stack));
        out.push(row);
    }
    out
}

/// Adds `text[from..to]`, without the line break, to `row`; next to a token of the same
/// category it joins it.
fn push(row: &mut Vec<Token>, text: &str, from: usize, to: usize, category: Category) {
    let Some(piece) = text.get(from..to) else {
        return;
    };
    let piece = piece.trim_end_matches('\n');
    if piece.is_empty() {
        return;
    }
    match row.last_mut() {
        Some((last, content)) if *last == category => content.push_str(piece),
        _ => row.push((category, piece.to_string())),
    }
}

/// Cuts `row` into rows of at most `width` columns, each piece keeping its category.
fn split_tokens(row: &[Token], width: usize) -> Vec<Vec<Token>> {
    let mut rows: Vec<Vec<Token>> = vec![Vec::new()];
    let mut used = 0;
    for (category, text) in row {
        for g in text.graphemes(true) {
            let w = grapheme_width(g);
            if used + w > width && used > 0 {
                rows.push(Vec::new());
                used = 0;
            }
            used += w;
            let Some(current) = rows.last_mut() else {
                continue;
            };
            match current.last_mut() {
                Some((last, content)) if last == category => content.push_str(g),
                _ => current.push((*category, g.to_string())),
            }
        }
    }
    rows
}

/// The style of each category: the code colour, and the theme's own for the rest.
fn style(syntax: Syntax, code: Style, category: Category) -> Style {
    match category {
        Category::Plain => code,
        Category::Comment => syntax.comment,
        Category::Keyword => syntax.keyword,
        Category::Function => syntax.function,
        Category::Variable => syntax.variable,
        Category::String => syntax.string,
        Category::Number => syntax.number,
        Category::Type => syntax.r#type,
        Category::Operator => syntax.operator,
        Category::Punctuation => syntax.punctuation,
    }
}

/// A row of a block: whether it continues the line above it, and its spans, the two
/// columns of indent first.
pub(super) struct CodeRow {
    pub continued: bool,
    pub spans: Vec<Span<'static>>,
}

/// The rows of a block of code indented two columns, each at most `width` columns of code,
/// in the styles of `theme`. `info` is the info string of the fence.
pub(super) fn rows(info: &str, code: &str, width: usize, theme: Theme) -> Vec<CodeRow> {
    let (code_style, syntax) = (theme.code_style(), theme.syntax());
    let mut out = Vec::new();
    for line in tokens(info, code).iter() {
        for (i, row) in split_tokens(line, width).into_iter().enumerate() {
            let mut spans = vec![Span::styled("  ", code_style)];
            spans.extend(
                row.into_iter().map(|(category, text)| {
                    Span::styled(text, style(syntax, code_style, category))
                }),
            );
            out.push(CodeRow {
                continued: i > 0,
                spans,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack(scopes: &str) -> ScopeStack {
        scopes.parse().unwrap()
    }

    #[test]
    fn scopes_name_their_categories_innermost_first() {
        for (scopes, expected) in [
            ("source.rust comment.line.double-slash", Category::Comment),
            ("source.rust keyword.control.rust", Category::Keyword),
            ("source.rust storage.modifier.rust", Category::Keyword),
            ("source.rust storage.type.rust", Category::Type),
            ("source.rust storage.type.function.rust", Category::Keyword),
            ("source.rust entity.name.function.rust", Category::Function),
            ("source.rust support.function.builtin", Category::Function),
            ("source.rust variable.function.rust", Category::Function),
            ("source.rust variable.other.rust", Category::Variable),
            ("source.rust string.quoted.double.rust", Category::String),
            (
                "source.rust string.quoted.double punctuation.definition.string.begin",
                Category::String,
            ),
            ("source.rust constant.numeric.integer", Category::Number),
            ("source.rust entity.name.type.rust", Category::Type),
            ("source.rust support.type.property-name", Category::Type),
            (
                "source.rust keyword.operator.arithmetic",
                Category::Operator,
            ),
            (
                "source.rust punctuation.separator.rust",
                Category::Punctuation,
            ),
            ("source.rust meta.block.rust", Category::Plain),
            ("source.rust", Category::Plain),
        ] {
            assert_eq!(category(&stack(scopes)), expected, "{scopes}");
        }
    }

    #[test]
    fn the_default_set_has_the_languages_it_has() {
        let set = syntaxes();
        for token in ["rust", "json", "sh", "bash", "yml", "yaml", "py", "js"] {
            assert!(set.find_syntax_by_token(token).is_some(), "{token}");
        }
        // Out of the default set (ADR 0056): they are drawn in the code colour.
        for token in ["toml", "ts", "typescript"] {
            assert!(set.find_syntax_by_token(token).is_none(), "{token}");
        }
    }

    fn categories(info: &str, code: &str) -> Vec<Vec<(Category, String)>> {
        tokens(info, code).iter().cloned().collect()
    }

    #[test]
    fn a_rust_block_has_its_keywords_and_strings() {
        let lines = categories("rust", "match s { _ => \"hi\" } // note");
        let line = &lines[0];
        assert!(
            line.contains(&(Category::Keyword, "match".to_string())),
            "{line:?}"
        );
        assert!(
            line.iter()
                .any(|(c, t)| *c == Category::String && t.contains("hi"))
        );
        assert!(
            line.iter()
                .any(|(c, t)| *c == Category::Comment && t.contains("note"))
        );
        // The tokens are the line, whole.
        let text: String = line.iter().map(|(_, t)| t.as_str()).collect();
        assert_eq!(text, "match s { _ => \"hi\" } // note");
    }

    #[test]
    fn a_json_block_has_its_strings_and_numbers() {
        let lines = categories("json", "{\"a\": 1,\n \"b\": \"x\"}");
        assert_eq!(lines.len(), 2);
        assert!(lines[0].iter().any(|(c, _)| *c == Category::Number));
        assert!(lines[1].iter().any(|(c, _)| *c == Category::String));
    }

    #[test]
    fn the_first_word_of_the_fence_names_the_language() {
        assert_eq!(
            categories("rust,no_run", "fn x() {}"),
            categories("rust", "fn x() {}")
        );
        assert_eq!(categories("sh", "echo hi"), categories("bash", "echo hi"));
    }

    #[test]
    fn an_unknown_or_missing_language_is_plain_with_tabs_as_spaces() {
        for info in ["", "nonesuch", "toml"] {
            assert_eq!(
                categories(info, "a\tb\nc\n"),
                [
                    vec![(Category::Plain, "a    b".to_string())],
                    vec![(Category::Plain, "c".to_string())]
                ],
                "{info:?}"
            );
        }
    }

    #[test]
    fn a_multiline_construct_goes_on_across_lines() {
        let lines = categories("rust", "/* a\nb */ fn");
        assert!(
            lines[1]
                .iter()
                .any(|(c, t)| *c == Category::Comment && t.contains('b'))
        );
    }

    #[test]
    fn a_block_seen_before_comes_from_the_cache() {
        let first = tokens("rust", "let a = 1;");
        assert!(Rc::ptr_eq(&first, &tokens("rust", "let a = 1;")));
    }

    #[test]
    fn the_same_code_in_another_language_is_another_block() {
        let first = tokens("rust", "let a = 1;");
        assert!(!Rc::ptr_eq(&first, &tokens("json", "let a = 1;")));
    }

    #[test]
    fn the_cache_never_holds_more_than_its_length() {
        for i in 0..CACHE_LEN * 2 {
            tokens("rust", &format!("let a = {i};"));
        }
        assert_eq!(CACHE.with(|cache| cache.borrow().entries.len()), CACHE_LEN);
    }

    #[test]
    fn a_block_used_again_outlives_older_ones() {
        let first = tokens("rust", "let first = 0;");
        for i in 1..CACHE_LEN {
            tokens("rust", &format!("let a = {i};"));
        }
        tokens("rust", "let first = 0;");
        tokens("rust", "let new = 0;");
        assert!(Rc::ptr_eq(&first, &tokens("rust", "let first = 0;")));
    }

    #[test]
    fn the_least_recently_used_block_is_the_one_evicted() {
        tokens("rust", "let first = 0;");
        let second = tokens("rust", "let second = 0;");
        for i in 2..CACHE_LEN {
            tokens("rust", &format!("let a = {i};"));
        }
        tokens("rust", "let first = 0;");
        tokens("rust", "let new = 0;");
        assert!(!Rc::ptr_eq(&second, &tokens("rust", "let second = 0;")));
    }

    #[test]
    fn the_rows_do_not_depend_on_the_theme_for_their_tokens() {
        let (dark, light) = (Theme::new(true, false), Theme::new(false, false));
        let (a, b) = (
            rows("rust", "let a = 1;", 40, dark),
            rows("rust", "let a = 1;", 40, light),
        );
        let text = |rows: &[CodeRow]| -> Vec<String> {
            rows.iter()
                .map(|r| r.spans.iter().map(|s| s.content.as_ref()).collect())
                .collect()
        };
        assert_eq!(text(&a), text(&b));
        assert_eq!(text(&a), ["  let a = 1;"]);
    }

    #[test]
    fn a_long_line_is_cut_keeping_the_categories() {
        let row = vec![
            (Category::Keyword, "let".to_string()),
            (Category::Plain, " abcdefgh".to_string()),
        ];
        let rows = split_tokens(&row, 5);
        assert_eq!(
            rows,
            [
                vec![
                    (Category::Keyword, "let".to_string()),
                    (Category::Plain, " a".to_string())
                ],
                vec![(Category::Plain, "bcdef".to_string())],
                vec![(Category::Plain, "gh".to_string())],
            ]
        );
        assert_eq!(split_tokens(&[], 5), [Vec::<Token>::new()]);
    }
}
