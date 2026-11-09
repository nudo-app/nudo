//! Reading Rust source as rustfmt lays it out, without parsing it.

/// The lines of `src` that count as code, with their 1-based numbers: not blank, not a
/// comment (`//`, `///`, `//!`) and not inside a `#[cfg(test)]` module, inline or not. An
/// inline module ends at the `}` with the indentation of its `mod` line, as rustfmt lays
/// it out. Block comments are not recognised.
pub(crate) fn code_lines(src: &str) -> Vec<(usize, &str)> {
    let lines: Vec<&str> = src.lines().collect();
    let mut code = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        let test_mod = lines.get(i + 1).filter(|next| {
            trimmed == "#[cfg(test)]" && strip_visibility(next.trim()).starts_with("mod ")
        });
        if let Some(&mod_line) = test_mod {
            i = end_of_module(&lines, i + 1, mod_line);
            continue;
        }
        i += 1;
        if !trimmed.is_empty() && !trimmed.starts_with("//") {
            code.push((i, line));
        }
    }
    code
}

/// The index of the line after the module declared at `lines[at]`.
fn end_of_module(lines: &[&str], at: usize, mod_line: &str) -> usize {
    if !mod_line.trim_end().ends_with('{') {
        return at + 1;
    }
    let indent = &mod_line[..mod_line.len() - mod_line.trim_start().len()];
    let close = format!("{indent}}}");
    let body = lines[at + 1..]
        .iter()
        .position(|line| line.trim_end() == close);
    body.map_or(lines.len(), |offset| at + 1 + offset + 1)
}

/// `rest` without a leading `pub`, `pub(crate)`, `pub(super)` or `pub(in …)`.
pub(crate) fn strip_visibility(rest: &str) -> &str {
    if let Some(after) = rest.strip_prefix("pub(") {
        return after.split_once(") ").map_or(rest, |(_, item)| item);
    }
    rest.strip_prefix("pub ").unwrap_or(rest)
}

pub(crate) fn is_identifier_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The identifiers and keywords in `text`, in order.
pub(crate) fn identifiers(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !is_identifier_char(c))
        .filter(|token| !token.is_empty())
}

#[test]
fn code_lines_skip_blanks_comments_and_test_modules() {
    let src = "\
//! Module docs.

/// Item docs.
fn a() {}
    // An indented comment.
#[cfg(test)]
fn only_in_tests() {}

#[cfg(test)]
mod t;

mod inner {
    fn b() {}

    #[cfg(test)]
    mod tests {
        fn c() {
            let x = 1;
        }
    }
}
#[cfg(test)]
pub(crate) mod empty {}
#[cfg(test)]
mod tests {
    fn d() {}
}
fn e() {}
";
    let lines: Vec<usize> = code_lines(src).iter().map(|&(n, _)| n).collect();
    // `fn a`, `#[cfg(test)]` and `fn only_in_tests`, `mod inner {`, `fn b`, `}`, `fn e`.
    assert_eq!(lines, [4, 6, 7, 12, 13, 21, 28]);
}

#[test]
fn an_unclosed_test_module_runs_to_the_end() {
    assert!(code_lines("#[cfg(test)]\nmod tests {\n    fn a() {}\n").is_empty());
}

#[test]
fn visibility_and_identifiers() {
    assert_eq!(strip_visibility("pub(in crate::a) struct A;"), "struct A;");
    assert_eq!(strip_visibility("pub struct A;"), "struct A;");
    assert_eq!(strip_visibility("pub(crate)struct"), "pub(crate)struct");
    assert_eq!(strip_visibility("struct A;"), "struct A;");
    let ids: Vec<&str> = identifiers("use super::{app, ui_1};").collect();
    assert_eq!(ids, ["use", "super", "app", "ui_1"]);
}
