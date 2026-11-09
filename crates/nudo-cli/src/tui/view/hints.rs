//! The key hints of the footer: which keys do something now, and how many fit.

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::tui::app::{Focus, HintContext, Target};
use crate::tui::shared::keymap::{self, Action};
use crate::tui::shared::theme::{ACCENT, DIM};

/// Rows the key hints may take, however many more the footer has.
const HINT_ROWS: usize = 2;

/// Keys and labels of the footer, left to right: a key is offered only if pressing it
/// does something now, and its label says what. The help popup stays the full reference.
pub(in crate::tui) fn footer_hints(context: HintContext) -> Vec<(&'static str, String)> {
    let HintContext {
        focus,
        target,
        filtered,
        task_open,
        project_deletable,
        to_parent,
    } = context;
    let mut actions = keymap::HINTS.to_vec();
    // First, so a narrow footer still says how to get back to the list.
    match focus {
        Focus::List => {
            let on_task = matches!(target, Target::Task { .. });
            let on_section = matches!(target, Target::Section { .. });
            actions.retain(|a| match a {
                Action::ToggleDone => on_task || on_section,
                Action::FocusRight => on_task || task_open,
                _ => on_task || !a.on_subtask(),
            });
            if task_open || filtered {
                actions.insert(0, Action::Back);
            }
        }
        Focus::Detail => {
            actions.retain(|a| *a != Action::FocusRight);
            actions.splice(0..0, [Action::Back, Action::FocusLeft]);
        }
        Focus::Sidebar => {
            actions.retain(|a| match a {
                Action::Delete | Action::EditTitle => project_deletable,
                Action::FocusRight => false,
                _ => !a.on_subtask(),
            });
            actions.insert(0, Action::FocusRight);
        }
    }
    let label = |action: Action, what| match (action, target) {
        (Action::FocusRight, _) if focus == Focus::Sidebar => fl!("tui-hint-tasks"),
        (Action::EditTitle, _) if focus == Focus::Sidebar => fl!("tui-hint-rename"),
        (Action::FocusLeft, _) if to_parent => fl!("tui-hint-parent"),
        (Action::Back, _) if focus == Focus::List && !task_open => fl!("tui-hint-clear"),
        (Action::ToggleDone, Target::Task { completed: true }) => fl!("tui-hint-undone"),
        (Action::ToggleDone, Target::Section { collapsed: false }) => fl!("tui-hint-fold"),
        (Action::ToggleDone, Target::Section { collapsed: true }) => fl!("tui-hint-unfold"),
        _ => what,
    };
    actions
        .into_iter()
        .filter_map(|action| {
            let (key, what) = action.hint()?;
            Some((key, label(action, what)))
        })
        .collect()
}

/// Key hints that fit the footer, in order on up to two rows, with `? help` always on the
/// right of the last one: the help lists every key, so it is the one hint that must not be
/// dropped. A space goes before each hint, and one more after the help.
pub(super) fn hints(width: u16, max_rows: usize, context: HintContext) -> Vec<Line<'static>> {
    let width = width as usize;
    let cells = |key: &str, what: &str| key.width() + what.width() + 2;
    let used = |row: &[(&str, String)]| row.iter().map(|(k, w)| cells(k, w)).sum::<usize>();
    let (help_key, help_what) = Action::Help.hint().expect("help has a footer hint");
    let help_width = cells(help_key, &help_what) + 1;
    let max_rows = max_rows.clamp(1, HINT_ROWS);
    // Only the last row there can be keeps room for the help; the others end in a blank
    // column, as the help's does.
    let room = |row: usize| {
        if row + 1 == max_rows {
            width.saturating_sub(help_width)
        } else {
            width.saturating_sub(1)
        }
    };

    let mut rows: Vec<Vec<(&'static str, String)>> = vec![Vec::new()];
    for (key, what) in footer_hints(context) {
        let len = cells(key, &what);
        let last = rows.len() - 1;
        if used(&rows[last]) + len > room(last) {
            if rows.len() == max_rows || len > room(rows.len()) {
                break;
            }
            rows.push(Vec::new());
        }
        rows.last_mut().expect("a row").push((key, what));
    }
    // A row too full for the help leaves it one of its own, with its last hint if that
    // fits beside it.
    let last = rows.len() - 1;
    if help_width <= width && rows.len() < max_rows && used(&rows[last]) + help_width > width {
        let mut next = Vec::new();
        if let Some((key, what)) = rows[last].pop() {
            if cells(key, &what) + help_width <= width {
                next.push((key, what));
            } else {
                rows[last].push((key, what));
            }
        }
        rows.push(next);
    }

    let hint = |key: &'static str, what: &str| {
        [
            Span::styled(format!(" {key}"), Style::new().fg(ACCENT)),
            Span::styled(format!(" {what}"), DIM),
        ]
    };
    let count = rows.len();
    rows.into_iter()
        .enumerate()
        .map(|(i, row)| {
            let taken = used(&row);
            let mut spans: Vec<Span<'static>> = row
                .into_iter()
                .flat_map(|(key, what)| hint(key, &what))
                .collect();
            if i + 1 == count && help_width <= width {
                spans.push(Span::raw(" ".repeat(width - help_width - taken)));
                spans.extend(hint(help_key, &help_what));
                spans.push(Span::raw(" "));
            }
            Line::from(spans)
        })
        .collect()
}
