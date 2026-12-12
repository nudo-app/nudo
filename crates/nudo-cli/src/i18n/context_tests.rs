//! What the English catalog tells translators: where each message appears, what its
//! variables are and, for text with a fixed width, how many cells it may take.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use fluent_syntax::ast::{Entry, Expression, InlineExpression, Message, Pattern, PatternElement};
use unicode_width::UnicodeWidthStr;

use super::{Localizations, select};
use i18n_embed::LanguageLoader;
use i18n_embed::fluent::{FluentLanguageLoader, fluent_language_loader};
use unic_langid::LanguageIdentifier;

/// The variables whose sample value is a number, so that a plural picks its form.
const NUMBERS: [&str; 2] = ["count", "total"];

/// The messages that are over their `# Fits:` width today, as `(language, id)`: the
/// translations that the language pieces of the translation review shorten. A message
/// that fits again must leave this list, so a later change that breaks it fails the test.
const OVER_THEIR_WIDTH: &[(&str, &str)] = &[
    ("de", "tui-dashboard-tab-settings"),
    ("de", "tui-stats-card-active-days"),
    ("de", "tui-stats-card-month"),
    ("de", "tui-stats-card-week"),
    ("en", "tui-stats-card-active-days"),
    ("es", "tui-dashboard-tab-stats"),
    ("es", "tui-stats-card-active-days"),
    ("es", "tui-stats-card-week"),
    ("fr", "tui-dashboard-tab-stats"),
    ("fr", "tui-stats-card-active-days"),
    ("fr", "tui-stats-card-today"),
    ("fr", "tui-stats-card-week"),
    ("ja", "tui-dashboard-tab-factory"),
    ("pt-BR", "tui-dashboard-tab-stats"),
    ("pt-BR", "tui-stats-card-active-days"),
    ("pt-BR", "tui-stats-card-week"),
    ("ru", "tui-dashboard-hint-rename"),
    ("ru", "tui-stats-card-active-days"),
    ("ru", "tui-stats-card-month"),
    ("ru", "tui-stats-card-week"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n")
}

/// The catalog in `text`, which must parse.
fn parse(text: &str) -> fluent_syntax::ast::Resource<&str> {
    fluent_syntax::parser::parse(text).unwrap_or_else(|(_, errors)| panic!("{errors:?}"))
}

/// The `$variables` the value of `message` uses.
fn variables(message: &Message<&str>) -> BTreeSet<String> {
    let mut vars = BTreeSet::new();
    if let Some(value) = &message.value {
        collect_pattern(value, &mut vars);
    }
    vars
}

fn collect_pattern(pattern: &Pattern<&str>, vars: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            collect_expression(expression, vars);
        }
    }
}

fn collect_expression(expression: &Expression<&str>, vars: &mut BTreeSet<String>) {
    match expression {
        Expression::Inline(InlineExpression::VariableReference { id }) => {
            vars.insert(id.name.to_string());
        }
        Expression::Inline(InlineExpression::Placeable { expression }) => {
            collect_expression(expression, vars);
        }
        Expression::Select { selector, variants } => {
            collect_expression(&Expression::Inline(selector.clone()), vars);
            for variant in variants {
                collect_pattern(&variant.value, vars);
            }
        }
        Expression::Inline(_) => {}
    }
}

/// Every message of the English catalog with its comment lines.
fn english(text: &str) -> Vec<(String, Vec<String>, BTreeSet<String>)> {
    parse(text)
        .body
        .iter()
        .filter_map(|entry| match entry {
            Entry::Message(m) => Some((
                m.id.name.to_string(),
                m.comment
                    .as_ref()
                    .map(|c| c.content.iter().map(ToString::to_string).collect())
                    .unwrap_or_default(),
                variables(m),
            )),
            _ => None,
        })
        .collect()
}

/// The width in cells that a comment gives with a line `Fits: N cells.`.
fn fits(comment: &[String]) -> Option<usize> {
    comment.iter().find_map(|line| {
        line.strip_prefix("Fits: ")?
            .strip_suffix(" cells.")?
            .parse()
            .ok()
    })
}

/// Every message of English says where it appears, and names each variable it uses.
#[test]
fn every_english_message_says_where_it_appears() {
    let text = std::fs::read_to_string(root().join("en/nudo.ftl")).unwrap();
    let mut problems = Vec::new();
    for (id, comment, vars) in english(&text) {
        if comment.is_empty() {
            problems.push(format!("{id}: no comment before it"));
            continue;
        }
        let said = comment.join("\n");
        for var in vars {
            if !said.contains(&format!("${var}")) {
                problems.push(format!("{id}: its comment does not say what ${var} is"));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A loader that speaks `lang`, with the English catalog behind it.
fn speaking(lang: &str) -> FluentLanguageLoader {
    let loader = fluent_language_loader!();
    loader.load_fallback_language(&Localizations).unwrap();
    let wanted: LanguageIdentifier = lang.parse().unwrap();
    select(&loader, &Localizations, &[wanted]).unwrap();
    loader.set_use_isolating(false);
    assert_eq!(loader.current_language().to_string(), lang);
    loader
}

/// The message `id` in `loader`'s language, with a sample value for each variable: a number
/// where a plural needs one, a word otherwise.
fn sample(loader: &FluentLanguageLoader, id: &str, vars: &BTreeSet<String>) -> String {
    if vars.iter().all(|v| NUMBERS.contains(&v.as_str())) {
        let args: HashMap<&str, i32> = vars.iter().map(|v| (v.as_str(), 2)).collect();
        loader.get_args(id, args)
    } else {
        let args: HashMap<&str, &str> = vars.iter().map(|v| (v.as_str(), "sample")).collect();
        loader.get_args(id, args)
    }
}

/// Every language, English included, writes each message that has a `# Fits: N cells.` line in
/// no more than N cells. The messages that are over today are listed in
/// [`OVER_THEIR_WIDTH`], and one that fits again must leave it.
#[test]
fn every_language_fits_the_cells_its_english_comment_gives() {
    let text = std::fs::read_to_string(root().join("en/nudo.ftl")).unwrap();
    let limits: BTreeMap<String, (usize, BTreeSet<String>)> = english(&text)
        .into_iter()
        .filter_map(|(id, comment, vars)| Some((id, (fits(&comment)?, vars))))
        .collect();
    assert!(!limits.is_empty(), "no message has a Fits line");
    let mut langs: Vec<String> = std::fs::read_dir(root())
        .unwrap()
        .map(|dir| dir.unwrap())
        .filter(|dir| dir.path().is_dir())
        .map(|dir| dir.file_name().to_string_lossy().into_owned())
        .collect();
    langs.sort();
    assert!(langs.len() > 1, "no language besides English was found");
    let mut problems = Vec::new();
    for lang in &langs {
        let loader = speaking(lang);
        for (id, (limit, vars)) in &limits {
            let value = sample(&loader, id, vars);
            let width = value.lines().map(UnicodeWidthStr::width).max().unwrap_or(0);
            let listed = OVER_THEIR_WIDTH.contains(&(lang.as_str(), id.as_str()));
            match (width > *limit, listed) {
                (true, false) => problems.push(format!(
                    "{lang}: {id} is {width} cells, over its {limit}: {value:?}"
                )),
                (false, true) => problems.push(format!(
                    "{lang}: {id} fits its {limit} cells now ({width}): take it off OVER_THEIR_WIDTH"
                )),
                _ => {}
            }
        }
    }
    for (lang, id) in OVER_THEIR_WIDTH {
        if !langs.iter().any(|l| l == lang) || !limits.contains_key(*id) {
            problems.push(format!(
                "{lang}: {id} is in OVER_THEIR_WIDTH but is not checked"
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
