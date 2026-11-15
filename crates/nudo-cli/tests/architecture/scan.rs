//! Reading Rust source as rustfmt lays it out, without parsing it.

/// The lines of `src` that count as code, with their 1-based numbers: not blank, not a
/// comment (`//`, `///`, `//!`) and not inside a `#[cfg(test)]` module, inline or not. An
/// inline module ends at the `}` with the indentation of its `mod` line, as rustfmt lays
/// it out. Block comments are not recognised.
///
/// The end of an inline module is read from the layout, so a line inside it that is a `}`
/// at the module's indentation ends it there, and the rest of it counts as code. rustfmt
/// never lays an item out that way; the one real trigger is a line of a multi-line string
/// literal in a test module, which at worst counts a few test lines against a budget, the
/// safe side of the error.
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

/// The code of `src` (see [`code_lines`]) with each `use` statement joined into one line,
/// as (line number, code), trimmed.
pub(crate) fn statements(src: &str) -> Vec<(usize, String)> {
    let mut code = code_lines(src).into_iter();
    let mut found = Vec::new();
    while let Some((number, line)) = code.next() {
        let line = line.trim();
        if strip_visibility(line).starts_with("use ") {
            found.push((number, use_statement(line, &mut code)));
        } else {
            found.push((number, line.to_string()));
        }
    }
    found
}

/// The `use` statement that starts at `first`, joined into one line with the lines after it.
fn use_statement<'a>(first: &str, rest: &mut impl Iterator<Item = (usize, &'a str)>) -> String {
    let mut statement = first.to_string();
    while !statement.ends_with(';') {
        let Some((_, line)) = rest.next() else { break };
        statement.push(' ');
        statement.push_str(line.trim());
    }
    statement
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

/// Whether `line` has a path `<module>::…` whose first segment is exactly `module`: `view::x`
/// but not `preview::x`.
pub(crate) fn has_path_through(line: &str, module: &str) -> bool {
    names(line, &format!("{module}::"))
}

/// Whether `line` names `needle`: as a whole identifier if `needle` is one word (`Local`,
/// but not `LocalSet`), else as text that does not start inside a longer identifier
/// (`due::`, but not `overdue::`).
pub(crate) fn names(line: &str, needle: &str) -> bool {
    if needle.chars().all(is_identifier_char) {
        return identifiers(line).any(|id| id == needle);
    }
    line.match_indices(needle).any(|(at, _)| {
        !line[..at]
            .chars()
            .next_back()
            .is_some_and(is_identifier_char)
    })
}

/// Where `files` (path, source) name one of `needles` in their code (see [`code_lines`]),
/// as (path, line number, code), leaving out the files under a `tests/` folder.
pub(crate) fn named(files: &[(String, String)], needles: &[&str]) -> Vec<(String, usize, String)> {
    files
        .iter()
        .filter(|(path, _)| !path.split('/').any(|segment| segment == "tests"))
        .flat_map(|(path, src)| {
            code_lines(src)
                .into_iter()
                .filter(|(_, line)| needles.iter().any(|needle| names(line, needle)))
                .map(move |(number, line)| (path.clone(), number, line.trim().to_string()))
        })
        .collect()
}

/// Whether an allowlist entry of (file, text) covers `code` in `file`, marking every entry
/// that does, so that the caller can report the entries that matched nothing.
pub(crate) fn allow(
    allowlist: &[(&str, &str)],
    matched: &mut [bool],
    file: &str,
    code: &str,
) -> bool {
    let mut allowed = false;
    for (&(listed, needle), matched) in allowlist.iter().zip(matched) {
        if listed == file && code.contains(needle) {
            *matched = true;
            allowed = true;
        }
    }
    allowed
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
    assert_eq!(code_lines("#[cfg(test)]\nmod tests {\n    fn a() {}\n"), []);
}

#[test]
fn a_brace_at_the_module_indentation_ends_a_test_module_early() {
    // The known limit of `code_lines`: the `}` that closes the string's text, flush left
    // like the module's `mod` line, ends the module, so the lines after it count.
    let src = "\
#[cfg(test)]
mod tests {
    const SRC: &str = \"
fn a() {
}
\";
    fn b() {}
}
";
    let lines: Vec<usize> = code_lines(src).iter().map(|&(n, _)| n).collect();
    assert_eq!(lines, [6, 7, 8]);
}

#[test]
fn names_match_whole_identifiers_and_paths() {
    assert!(names("let now = chrono::Local::now();", "Local"));
    assert!(!names("let set = LocalSet::new();", "Local"));
    assert!(names("nudo_core::due::parse(s)", "due::"));
    assert!(!names("overdue::x", "due::"));
    assert!(names("Command::new(\"git\")", "Command::new("));
    assert!(has_path_through("view::draw(f)", "view"));
    assert!(!has_path_through("preview::draw(f)", "view"));

    let files = [
        ("a/src/x.rs".to_string(), "use ureq;\n// ureq\n".to_string()),
        ("a/src/tests/y.rs".to_string(), "use ureq;\n".to_string()),
    ];
    let found = named(&files, &["ureq"]);
    assert_eq!(
        found,
        [("a/src/x.rs".to_string(), 1, "use ureq;".to_string())]
    );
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

#[test]
fn statements_join_each_use() {
    let src = "use super::{\n    app,\n    view,\n};\n// use x;\nfn f() {}\nuse super::{\n    cut,";
    let found = statements(src);
    assert_eq!(
        found,
        [
            (1, "use super::{ app, view, };".to_string()),
            (6, "fn f() {}".to_string()),
            // A `use` cut short by the end of the file is still read.
            (7, "use super::{ cut,".to_string()),
        ]
    );
}
