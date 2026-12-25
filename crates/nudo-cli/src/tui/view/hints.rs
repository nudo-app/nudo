//! The key hints of the footer: which keys do something now, and how many fit.

use std::borrow::Cow;

use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::{Focus, HintContext, OpenHint, Target};
use crate::tui::shared::keymap::{self, Action};
use crate::tui::shared::text::split_hints;
use crate::tui::shared::theme::Theme;

/// Rows the key hints may take, however many more the footer has.
const HINT_ROWS: usize = 2;

/// Keys and labels of the footer, left to right: a key is offered only if pressing it
/// does something now, and its label says what. The help popup stays the full reference.
pub(in crate::tui) fn footer_hints(context: HintContext) -> Vec<(&'static str, String)> {
    let HintContext {
        focus,
        project_deletable,
        ..
    } = context;
    let actions = match focus {
        // A highlighted comment takes only its own keys.
        Focus::Detail if context.comment => {
            let (edits, deletes) = context.comment_rights;
            [
                (Action::EditTitle, edits),
                (Action::Reply, true),
                (Action::Delete, deletes),
            ]
            .into_iter()
            .filter_map(|(action, may)| may.then_some(action))
            .collect()
        }
        Focus::List => list_actions(context),
        Focus::Detail => detail_actions(context),
        Focus::Sidebar => sidebar_actions(project_deletable),
    };
    // The arrows go through every panel and from one to the next: one hint says so for all.
    let arrows = ("↑↓ ←→", fl!("tui-hint-navigate"));
    let keys = actions
        .into_iter()
        .filter(|a| !(context.factory && focus != Focus::Sidebar && *a == Action::Search))
        .filter_map(|action| {
            let (key, what) = action.hint()?;
            Some((key, hint_label(action, what, context)))
        });
    std::iter::once(arrows).chain(keys).collect()
}

/// The keys of the list, with the way back first.
fn list_actions(context: HintContext) -> Vec<Action> {
    let HintContext {
        target,
        task_open,
        filtered,
        ..
    } = context;
    let on_task = matches!(target, Target::Task { .. });
    let on_section = matches!(target, Target::Section { .. });
    let mut actions = keymap::HINTS.to_vec();
    actions.retain(|a| match a {
        Action::ToggleDone => on_task,
        Action::ToggleOpen => context.open.is_some(),
        Action::Fold => on_section,
        Action::ReorderDown => context.reorderable,
        // The search has its button over the list, and the comments show in the open task.
        Action::Search | Action::Comment => false,
        // The factory view has no place for a new task.
        Action::Add if context.factory => false,
        _ => on_task || !a.on_subtask(),
    });
    if task_open || filtered {
        actions.insert(0, Action::Back);
    }
    actions
}

/// The keys of the detail. Closing it, searching, adding a subtask and moving one are
/// left to the help.
fn detail_actions(context: HintContext) -> Vec<Action> {
    let mut actions = keymap::HINTS.to_vec();
    actions.retain(|a| match a {
        Action::ToggleOpen => context.open.is_some(),
        _ => !matches!(
            a,
            Action::Fold | Action::Search | Action::Add | Action::ReorderDown
        ),
    });
    actions
}

/// The keys of the sidebar.
fn sidebar_actions(project_deletable: bool) -> Vec<Action> {
    let mut actions = keymap::HINTS.to_vec();
    actions.retain(|a| match a {
        Action::Delete | Action::EditTitle => project_deletable,
        // Adding is about tasks, which the list holds.
        Action::Fold | Action::Add => false,
        _ => !a.on_subtask(),
    });
    actions
}

/// The label of `action` in the footer: `what` it does in general, unless where the
/// focus is or what is selected makes it do something more precise.
fn hint_label(action: Action, what: String, context: HintContext) -> String {
    let HintContext {
        focus,
        target,
        task_open,
        open,
        ..
    } = context;
    match (action, target) {
        (Action::ToggleOpen, _) if open == Some(OpenHint::TakeBack) => fl!("tui-hint-take-back"),
        (Action::EditTitle, _) if focus == Focus::Sidebar => fl!("tui-hint-rename"),
        (Action::Search, _) if focus == Focus::Sidebar => fl!("tui-hint-search-projects"),
        (Action::Back, _) if focus == Focus::List && !task_open => fl!("tui-hint-clear"),
        (Action::ToggleDone, Target::Task { completed: true }) => fl!("tui-hint-undone"),
        (Action::Fold, Target::Section { collapsed: true }) => fl!("tui-hint-unfold"),
        _ => what,
    }
}

/// The columns a hint takes, with the two spaces before it.
fn cells(key: &str, what: &str) -> usize {
    key.width() + what.width() + 3
}

/// Key hints that fit the footer, in order on up to two rows, with `? help` always after
/// the last one when `with_help`: the help lists every key, so it is the one hint
/// that must not be dropped. Two spaces go before each hint, the help's too.
pub(super) fn hints<K: Into<Cow<'static, str>> + AsRef<str>>(
    width: u16,
    max_rows: usize,
    all: Vec<(K, String)>,
    with_help: bool,
    theme: Theme,
) -> Vec<Line<'static>> {
    let width = width as usize;
    let (help_key, help_what) = Action::Help.hint().expect("help has a footer hint");
    let help_width = if with_help {
        cells(help_key, &help_what) + 1
    } else {
        0
    };
    let widths: Vec<usize> = (all.iter())
        .map(|(key, what)| cells(key.as_ref(), what))
        .collect();
    let counts = layout_hint_rows(&widths, width, max_rows.clamp(1, HINT_ROWS), help_width);

    let hint = |key: Cow<'static, str>, what: &str| {
        [
            Span::raw("  "),
            Span::styled(key, theme.text().add_modifier(Modifier::BOLD)),
            Span::styled(format!(" {what}"), theme.dim()),
        ]
    };
    let mut all = all.into_iter();
    let last = counts.len() - 1;
    counts
        .into_iter()
        .enumerate()
        .map(|(i, count)| {
            let row: Vec<_> = all.by_ref().take(count).collect();
            let mut spans: Vec<Span<'static>> = row
                .into_iter()
                .flat_map(|(key, what)| hint(key.into(), &what))
                .collect();
            // The help follows the last hint, in the room the rows kept for it.
            if with_help && i == last && help_width <= width {
                spans.extend(hint(help_key.into(), &help_what));
            }
            Line::from(spans)
        })
        .collect()
}

/// Hints the catalog writes as one text, `key what · key what` (see [`split_hints`]), laid
/// out as the others are, without the help: those of the search being typed, which takes
/// every other key.
pub(super) fn text_hints(
    width: u16,
    max_rows: usize,
    text: &str,
    theme: Theme,
) -> Vec<Line<'static>> {
    let all: Vec<(String, String)> = split_hints(text)
        .map(|(key, what)| (key.to_string(), what.to_string()))
        .collect();
    hints(width, max_rows, all, false, theme)
}

/// How many of the hints `widths` columns wide go on each row of a footer `width` columns
/// wide, with at most `max_rows` rows, in order: the hints that do not fit are dropped.
/// The last row there can be keeps `help_width` columns for the help, and the others a
/// blank column, as the help's does. A last row too full for the help leaves it a row of
/// its own, with its last hint if that fits beside it.
fn layout_hint_rows(
    widths: &[usize],
    width: usize,
    max_rows: usize,
    help_width: usize,
) -> Vec<usize> {
    let room = |row: usize| {
        if row + 1 == max_rows {
            width.saturating_sub(help_width)
        } else {
            width.saturating_sub(1)
        }
    };
    let mut rows = fill_hint_rows(widths, max_rows, room);
    let placed: usize = rows.iter().map(|(count, _)| count).sum();
    let (count, used) = rows[rows.len() - 1];
    if help_width <= width && rows.len() < max_rows && used + help_width > width {
        let moves = count > 0 && widths[placed - 1] + help_width <= width;
        let last = rows.len() - 1;
        rows[last].0 -= usize::from(moves);
        rows.push((usize::from(moves), 0));
    }
    rows.into_iter().map(|(count, _)| count).collect()
}

/// The hints `widths` columns wide on up to `max_rows` rows, each of `room(row)` columns,
/// in order until one does not fit: how many each row has and the columns they take.
fn fill_hint_rows(
    widths: &[usize],
    max_rows: usize,
    room: impl Fn(usize) -> usize,
) -> Vec<(usize, usize)> {
    let mut rows = vec![(0, 0)];
    for &len in widths {
        let last = rows.len() - 1;
        if rows[last].1 + len > room(last) {
            if rows.len() == max_rows || len > room(rows.len()) {
                break;
            }
            rows.push((0, 0));
        }
        let row = rows.last_mut().expect("a row");
        *row = (row.0 + 1, row.1 + len);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::layout_hint_rows;

    /// The help as these tests have it: 8 columns, with the space after it.
    const HELP: usize = 8;

    #[test]
    fn hints_that_fit_stay_on_one_row() {
        assert_eq!(layout_hint_rows(&[5, 5], 30, 2, HELP), [2]);
        assert_eq!(layout_hint_rows(&[], 30, 2, HELP), [0]);
    }

    #[test]
    fn hints_overflow_to_a_second_row_and_then_are_dropped() {
        // The first row ends in a blank column: 24 of 25 for hints.
        assert_eq!(layout_hint_rows(&[10, 10, 10], 25, 2, HELP), [2, 1]);
        assert_eq!(layout_hint_rows(&[10, 10, 10, 10, 10], 25, 2, HELP), [2, 1]);
        // A hint wider than the next row ends the hints there.
        assert_eq!(layout_hint_rows(&[10, 18, 1], 25, 2, HELP), [1]);
    }

    #[test]
    fn the_last_row_keeps_room_for_the_help() {
        // 17 of 25 columns are left beside the help.
        assert_eq!(layout_hint_rows(&[10, 10], 25, 1, HELP), [1]);
        assert_eq!(layout_hint_rows(&[10, 7], 25, 1, HELP), [2]);
    }

    #[test]
    fn a_full_row_leaves_the_help_a_row_with_its_last_hint() {
        assert_eq!(layout_hint_rows(&[10, 10], 22, 2, HELP), [1, 1]);
    }

    #[test]
    fn a_last_hint_too_wide_to_go_beside_the_help_stays() {
        assert_eq!(layout_hint_rows(&[5, 16], 22, 2, HELP), [2, 0]);
    }

    #[test]
    fn a_help_wider_than_the_footer_takes_no_room() {
        assert_eq!(layout_hint_rows(&[5], 22, 2, 30), [1]);
        assert_eq!(layout_hint_rows(&[5], 22, 1, 30), [0]);
    }
}
