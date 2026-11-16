//! Every colour of the TUI comes from the theme (ADR 0045): `crate::theme` and its embedded
//! `default.toml` are the only place that names a colour. Production code elsewhere asks the
//! theme for it, so a theme file can change every one. A label's own colour is data, not
//! theme: it is built from its RGB value in `tui/shared/theme.rs`, which, with the surfaces
//! it mixes from the terminal's background, is the one file besides the theme that may
//! construct an `Rgb` or an `Indexed` colour. It names no colour of its own choosing.

use crate::scan::code_lines;
use crate::{assert_no_violations, rust_files};

const SRC: &str = "crates/nudo-cli/src";

/// The theme itself, which names every colour.
const THEME_DIR: &str = "crates/nudo-cli/src/theme/";

/// The file that may build computed colours (`Color::Rgb`, `Color::Indexed`).
const COMPUTED: &str = "crates/nudo-cli/src/tui/shared/theme.rs";

/// Where `files` (path, source) name a `Color::<variant>` in production code outside the
/// theme, as (path, line number, code).
fn colour_violations(files: &[(String, String)]) -> Vec<String> {
    let mut violations = Vec::new();
    for (path, src) in files {
        let skipped = path.starts_with(THEME_DIR)
            || path.split('/').any(|segment| segment == "tests")
            || path == "crates/nudo-cli/src/tui/tests.rs";
        if skipped {
            continue;
        }
        for (number, line) in code_lines(src) {
            for variant in variants(line) {
                let computed = path == COMPUTED && matches!(variant, "Rgb" | "Indexed");
                if !computed {
                    violations.push(format!(
                        "{path}:{number} names `Color::{variant}`: colours come from the \
                         theme (`crate::theme`, ADR 0045): `{}`",
                        line.trim()
                    ));
                }
            }
        }
    }
    violations
}

/// The variants named after `Color::` in `line`: `Color::Red` gives `Red`.
fn variants(line: &str) -> Vec<&str> {
    line.match_indices("Color::")
        .filter(|(at, _)| {
            // `Color::` that ends a longer name (`TextColor::`) is another type.
            !line[..*at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
        })
        .map(|(at, _)| {
            let rest = &line[at + "Color::".len()..];
            let end = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            &rest[..end]
        })
        .collect()
}

#[test]
fn no_colour_is_hard_coded_outside_the_theme() {
    let files = rust_files(SRC);
    assert!(
        !files.is_empty(),
        "no .rs file under {SRC}: update the test"
    );
    assert_no_violations(
        "hard-coded colours outside the theme",
        &colour_violations(&files),
    );
}

#[test]
fn the_colour_scan_catches_named_and_computed_colours() {
    let src = "\
use ratatui::style::Color;
fn f() -> Style {
    let a = Style::new().fg(Color::Red);
    let b = ratatui::style::Color::Reset;
    let c = Color::Rgb(1, 2, 3);
    let d = TextColor::Red;
    // Color::Blue in a comment.
}
#[cfg(test)]
mod tests {
    fn t() -> Color { Color::Green }
}
";
    let file = |path: &str| vec![(path.to_string(), src.to_string())];
    let other = colour_violations(&file("crates/nudo-cli/src/tui/view/x.rs"));
    assert_eq!(other.len(), 3, "{other:#?}");
    assert!(other[0].contains("Color::Red"));
    assert!(other[1].contains("Color::Reset"));
    assert!(other[2].contains("Color::Rgb"));
    let computed = colour_violations(&file(COMPUTED));
    assert_eq!(computed.len(), 2, "{computed:#?}");
    assert_eq!(
        colour_violations(&file("crates/nudo-cli/src/theme/mod.rs")),
        Vec::<String>::new()
    );
    assert_eq!(
        colour_violations(&file("crates/nudo-cli/src/tui/tests/a.rs")),
        Vec::<String>::new()
    );
}
