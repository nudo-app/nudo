//! A project's name, its repo tag and its path, as the header and the dashboard show them.

use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::tui::shared::text::truncate;
use crate::tui::shared::theme::Theme;
use crate::tui::view::icons;

/// Columns below which a project's path says too little to be worth showing.
const MIN_PATH_WIDTH: usize = 8;

/// The name in bold, and after it the tag of a project that is a repo.
pub(in crate::tui) fn name_and_tag(
    name: &str,
    is_repo: bool,
    icons: bool,
    theme: Theme,
) -> Vec<Span<'static>> {
    let mut spans = vec![Span::styled(format!(" {name}"), Style::new().bold())];
    if is_repo {
        let tag = if icons {
            icons::GIT.to_string()
        } else {
            format!("[{}]", fl!("tui-project-git"))
        };
        spans.push(Span::styled(format!(" {tag}"), theme.dim()));
    }
    spans
}

/// Puts `path` at `at` in `left`, cut to `room` columns, unless that is too few for it to
/// say anything.
pub(in crate::tui) fn insert_path(
    left: &mut Line<'static>,
    at: usize,
    path: &str,
    room: usize,
    dim: Style,
) {
    if room >= MIN_PATH_WIDTH {
        let path = truncate(path, room);
        left.spans
            .insert(at, Span::styled(format!(" ({path})"), dim));
    }
}
