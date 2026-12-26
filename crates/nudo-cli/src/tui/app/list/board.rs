//! The factory view's rows as the columns of a board, one per section, and the moves of the
//! selection among them. The rows are the list's: nothing is rebuilt to draw a board.

use std::ops::Range;

use super::{ListView, Row};

/// The rows of each column of the board, left to right: its section header, then its tasks.
pub(in crate::tui) fn board_columns(rows: &[Row]) -> Vec<Range<usize>> {
    let mut starts: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter_map(|(i, row)| matches!(row, Row::Section { .. }).then_some(i))
        .collect();
    starts.push(rows.len());
    starts.windows(2).map(|pair| pair[0]..pair[1]).collect()
}

impl ListView {
    /// Moves the selection by `delta` rows, without leaving its column.
    pub(in crate::tui::app) fn move_in_column(&mut self, delta: isize) {
        let column = board_columns(&self.rows)
            .into_iter()
            .find(|column| column.contains(&self.selected));
        self.move_selection(delta);
        if let Some(column) = column {
            self.selected = self.selected.clamp(column.start, column.end - 1);
        }
    }

    /// Selects the row at the same height in the column to the `right` or the left, or its
    /// last one if it is shorter. `false` when there is no column on that side.
    pub(in crate::tui::app) fn move_to_column(&mut self, right: bool) -> bool {
        let columns = board_columns(&self.rows);
        let Some(at) = columns.iter().position(|c| c.contains(&self.selected)) else {
            return false;
        };
        let next = if right {
            columns.get(at + 1)
        } else {
            at.checked_sub(1).and_then(|at| columns.get(at))
        };
        let Some(next) = next else {
            return false;
        };
        let offset = self.selected - columns[at].start;
        self.select_row(next.start + offset.min(next.len() - 1));
        true
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use nudo_core::model::{StageId, TaskId};

    use super::*;
    use crate::tui::app::{SectionKey, Subtasks, View};

    fn header(rank: u16) -> Row {
        Row::Section {
            key: SectionKey::Stage(rank, StageId::OPEN),
            title: String::new(),
            count: 0,
            more: 0,
            collapsed: false,
        }
    }

    fn task() -> Row {
        Row::Task {
            id: TaskId::now_v7(),
            depth: 0,
            subtasks: Subtasks::None,
        }
    }

    /// Columns of 3, 1, 2 and 1 rows: the second and the last ones are folded or empty.
    fn list() -> ListView {
        let mut list = ListView::new(View::Today, NaiveDate::default());
        list.rows = vec![
            header(0),
            task(),
            task(),
            header(1),
            header(2),
            task(),
            header(3),
        ];
        list
    }

    #[test]
    fn each_column_runs_from_a_header_to_the_next_one() {
        assert_eq!(board_columns(&list().rows), [0..3, 3..4, 4..6, 6..7]);
        assert_eq!(board_columns(&[]), Vec::<Range<usize>>::new());
    }

    #[test]
    fn the_selection_stops_at_both_ends_of_its_column() {
        let mut list = list();
        list.select_row(1);
        for (delta, selected) in [(1, 2), (5, 2), (-1, 1), (-5, 0), (isize::MAX / 2, 2)] {
            list.move_in_column(delta);
            assert_eq!(list.selected(), selected, "{delta}");
        }
    }

    #[test]
    fn the_neighbour_column_keeps_the_height_as_far_as_it_reaches() {
        let mut list = list();
        list.select_row(2);
        assert!(
            !list.move_to_column(false),
            "there is none before the first"
        );
        for (right, selected) in [(true, 3), (true, 4), (true, 6), (false, 4), (false, 3)] {
            assert!(list.move_to_column(right));
            assert_eq!(list.selected(), selected);
        }
        list.select_row(5);
        assert!(list.move_to_column(false));
        assert_eq!(list.selected(), 3, "the folded one has only its header");
        list.select_row(6);
        assert!(!list.move_to_column(true), "there is none after the last");
    }
}
