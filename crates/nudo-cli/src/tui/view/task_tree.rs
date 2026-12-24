//! The tree of a parent and its subtasks in the list: where each row sits in it, and the
//! lines that join them in the columns of indent before the check.

use ratatui::style::Style;
use ratatui::text::Span;

use crate::tui::app::Row;

/// Columns from one level of the tree to the next.
const STEP: usize = 3;
/// The column of the line of the first level, under the check of a top-level task.
const FIRST: usize = 2;

/// Where a task row sits in the tree, for the connectors in the columns of indent that are
/// already there. Level `n` is the line under the check of a task at depth `n`, which joins
/// its subtasks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::tui) struct Branch {
    /// The depth of the row: below the first level, it has an elbow.
    depth: u8,
    /// The levels whose line goes on below the first line of the row, one bit each.
    rails: u8,
}

/// The bits of the levels under `level`.
fn below(level: u8) -> u8 {
    (1 << level) - 1
}

impl Branch {
    /// Not in a tree: a task with no subtasks shown, or a subtask apart from its parent.
    pub(in crate::tui) const NONE: Self = Self { depth: 0, rails: 0 };

    /// A task with its subtasks right below, and a subtask with and without another after.
    #[cfg(test)]
    pub(super) const TRUNK: Self = Self { depth: 0, rails: 1 };
    #[cfg(test)]
    pub(super) const FORK: Self = Self { depth: 1, rails: 1 };
    #[cfg(test)]
    pub(super) const LAST: Self = Self { depth: 1, rails: 0 };

    /// The branch of every row, and of the draft of a new task, which `draft` puts before
    /// the row at its slot, at its depth. A subtask is only deeper than 0 below its parent,
    /// so the depths say it all.
    pub(in crate::tui) fn all(rows: &[Row], draft: Option<(usize, u8)>) -> (Vec<Self>, Self) {
        let mut branches = vec![Self::NONE; rows.len()];
        let mut drafted = Self::NONE;
        // From the last row up: the levels with a subtask still to come below.
        let mut ahead = 0;
        let branch = |depth: u8, ahead: &mut u8| {
            let rails = *ahead & below(depth + 1);
            *ahead &= below(depth);
            if depth > 0 {
                *ahead |= 1 << (depth - 1);
            }
            Self { depth, rails }
        };
        for i in (0..=rows.len()).rev() {
            match rows.get(i) {
                Some(Row::Task { depth, .. }) => branches[i] = branch(*depth, &mut ahead),
                Some(Row::Section { .. }) => ahead = 0,
                None => {}
            }
            if let Some((_, depth)) = draft.filter(|(slot, _)| *slot == i) {
                drafted = branch(depth, &mut ahead);
            }
        }
        (branches, drafted)
    }

    /// The levels whose line goes through the blank line above the row.
    pub(super) fn gap(self) -> u8 {
        match self.depth.checked_sub(1) {
            Some(parent) => (self.rails & below(parent)) | (1 << parent),
            None => 0,
        }
    }

    /// The branch of the blank line above the row, which has only the lines of
    /// [`Self::gap`].
    pub(super) fn through_gap(self) -> Self {
        Self {
            rails: self.gap(),
            ..self
        }
    }

    /// What goes before the check on the first line of the row, from the second column: the
    /// lines that pass by and the elbow. `None` for a row with no elbow.
    pub(super) fn lead(self, dim: Style) -> Option<Vec<Span<'static>>> {
        let parent = self.depth.checked_sub(1)?;
        let column = FIRST + STEP * usize::from(parent);
        let mut spans = lines(1, column, self.rails & below(parent), dim);
        let fork = self.rails & (1 << parent) != 0;
        spans.push(Span::styled(if fork { "├──" } else { "╰──" }, dim));
        Some(spans)
    }
}

/// The columns from `from` to `to`, with the line of each level of `rails` in them.
fn lines(from: usize, to: usize, rails: u8, dim: Style) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let mut at = from;
    for level in 0..u8::BITS {
        let column = FIRST + STEP * level as usize;
        if rails & (1 << level) != 0 && column >= at && column < to {
            spans.push(Span::raw(" ".repeat(column - at)));
            spans.push(Span::styled("│", dim));
            at = column + 1;
        }
    }
    spans.push(Span::raw(" ".repeat(to.saturating_sub(at))));
    spans
}

/// The columns of the lines of `rails`, up to `width`.
pub(super) fn columns(rails: u8, width: usize) -> impl Iterator<Item = usize> {
    (0..u8::BITS)
        .filter(move |level| rails & (1 << level) != 0)
        .map(|level| FIRST + STEP * level as usize)
        .filter(move |column| column + 1 < width)
}

/// The columns from `from` to `to` of a row that continues a task's, with the lines of its
/// `branch` that go on.
pub(super) fn lines_from(from: usize, to: usize, branch: Branch, dim: Style) -> Vec<Span<'static>> {
    lines(from, to, branch.rails, dim)
}

/// The start of a row that continues a task's: `column` columns, with the lines of its
/// `branch` that go on.
pub(super) fn gutter(column: usize, branch: Branch, dim: Style) -> Vec<Span<'static>> {
    lines_from(0, column, branch, dim)
}

/// Takes the first column off `spans`, a blank one: the detail has its checks a column to
/// the left of the list's, and so its tree.
pub(super) fn outdent(spans: &mut [Span<'static>]) {
    if let Some(first) = spans.first_mut() {
        let rest = first.content.get(1..).unwrap_or_default().to_string();
        first.content = rest.into();
    }
}
