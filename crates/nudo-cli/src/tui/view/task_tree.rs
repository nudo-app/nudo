//! The tree of a parent and its subtasks in the list: where each row sits in it, and the
//! lines that join them in the columns of indent before the check.

use ratatui::style::Style;
use ratatui::text::Span;

use crate::tui::app::{Row, Subtasks};

/// Where a task row sits in the tree of a parent and its subtasks, for the connectors in
/// the three columns of indent that are already there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tui) enum Branch {
    /// Not in a tree: a task with no subtasks shown, or a subtask apart from its parent.
    None,
    /// A parent with its subtasks shown right below: the line goes down from its mark.
    Trunk,
    /// A subtask with another one after it: `├──`.
    Fork,
    /// The last subtask of its parent: `╰──`.
    Last,
}

impl Branch {
    /// The branch of row `i` of `rows`. A subtask is only at `depth` 1 right below its
    /// parent, so that is all it takes to be in the tree.
    pub(in crate::tui) fn of(rows: &[Row], i: usize) -> Self {
        let depth_at = |i: usize| match rows.get(i) {
            Some(Row::Task { depth, .. }) => Some(*depth),
            _ => None,
        };
        match rows.get(i) {
            Some(Row::Task {
                depth: 0,
                subtasks: Subtasks::Shown,
                ..
            }) if depth_at(i + 1) == Some(1) => Self::Trunk,
            Some(Row::Task { depth: 1, .. }) if depth_at(i + 1) == Some(1) => Self::Fork,
            Some(Row::Task { depth: 1, .. }) => Self::Last,
            _ => Self::None,
        }
    }

    /// Whether the line continues down through the rows of the task below its first one.
    pub(super) fn continues(self) -> bool {
        matches!(self, Self::Trunk | Self::Fork)
    }

    /// The elbow before the check of a subtask.
    pub(super) fn elbow(self) -> Option<&'static str> {
        match self {
            Self::Fork => Some("├──"),
            Self::Last => Some("╰──"),
            _ => None,
        }
    }
}

/// The start of a row that continues a task's: `column` columns, with the line of its
/// `branch` in the third, under the check of its parent, when it goes on.
pub(super) fn gutter(column: usize, branch: Branch, dim: Style) -> Vec<Span<'static>> {
    if branch.continues() && column > 2 {
        vec![
            Span::raw("  "),
            Span::styled("│", dim),
            Span::raw(" ".repeat(column - 3)),
        ]
    } else {
        vec![Span::raw(" ".repeat(column))]
    }
}
