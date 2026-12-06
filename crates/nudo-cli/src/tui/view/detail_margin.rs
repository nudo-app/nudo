//! Moves the boxes of the detail a column out, into the margin left of its text, so that their
//! line lines up with the left edge of the title's check rather than with its centre (a line
//! can only be drawn in the middle of a cell).
//!
//! The detail says which of its lines are its own boxes (the header's table, the tabs of its
//! sections) and rules, as it lays them out; nothing here guesses it from what is drawn, so a
//! quote or a table in the notes, which use the same characters, stay where they are.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Paragraph, Wrap};

use super::detail::DetailLine;
use super::detail_section::has_tab;
use crate::tui::shared::text::to_u16;

/// What a line of the detail that reaches the margin is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Edge {
    /// A line of a box: the header's table or a section's tab.
    Box,
    /// A rule across the detail: the one under a header with no frame, or the one that closes
    /// the comments.
    Rule,
}

/// Moves the left edge of the boxes among the lines of the detail, `edges`, a column out,
/// into the margin left of the text, so that the box's line lines up with the left edge of
/// the title's check rather than with its centre; a line can only be drawn in the middle of
/// a cell. `inner` shows the lines from `scroll` on. With `right`, a frame leaves a margin
/// on that side too, and the right edge moves out the same, so the boxes sit as far from
/// the frame on both sides. The text inside stays where it was laid out. The detail says
/// which lines these are, so that a quote or a table in the notes, drawn with the same
/// characters, stays where it is.
pub(super) fn reach_the_margin(
    inner: Rect,
    right: bool,
    scroll: usize,
    edges: &[(usize, Edge)],
    buf: &mut Buffer,
) {
    if inner.x == 0 || inner.width < 2 {
        return;
    }
    let last = inner.right() - 1;
    for &(line, edge) in edges {
        let Some(row) = line
            .checked_sub(scroll)
            .filter(|r| *r < usize::from(inner.height))
        else {
            continue;
        };
        let y = inner.y + to_u16(row);
        if edge == Edge::Rule {
            // It stays at the left and runs on to the boxes' right edge.
            if right && buf[(last, y)].symbol() == "─" {
                buf[(last + 1, y)] = buf[(last, y)].clone();
            }
            continue;
        }
        let fill = match buf[(inner.x, y)].symbol() {
            "│" => " ",
            "╭" | "├" | "╰" => "─",
            _ => continue,
        };
        widen(buf, (inner.x, y), (inner.x - 1, y), fill);
        match buf[(last, y)].symbol() {
            "│" | "╮" | "┤" | "╯" if right => widen(buf, (last, y), (last + 1, y), fill),
            // A section's rule runs on to the boxes' edge.
            "─" if right => buf[(last + 1, y)] = buf[(last, y)].clone(),
            _ => {}
        }
    }
}

/// `edges`, which name lines of the detail, as the screen lines the first row of each one
/// lands on: the same when the lines are in step with the screen (`in_step`), else once the
/// paragraph wraps `lines` again in `width` columns.
pub(super) fn on_screen_lines(
    lines: &[DetailLine],
    edges: Vec<(usize, Edge)>,
    in_step: bool,
    width: u16,
) -> Vec<(usize, Edge)> {
    if in_step {
        return edges;
    }
    let mut starts = Vec::with_capacity(lines.len());
    let mut rows = 0;
    for (line, _) in lines {
        starts.push(rows);
        let paragraph = Paragraph::new(line.clone()).wrap(Wrap { trim: false });
        rows += paragraph.line_count(width).max(1);
    }
    (edges.into_iter())
        .filter_map(|(line, edge)| Some((*starts.get(line)?, edge)))
        .collect()
}

/// The two lines of the tab of a section whose title starts at detail line `at`, when it has
/// one at this width.
pub(super) fn tab_edges(at: usize, width: usize) -> impl Iterator<Item = (usize, Edge)> {
    let lines = if has_tab(width) { at..at + 2 } else { 0..0 };
    lines.map(|at| (at, Edge::Box))
}

/// Moves the edge of a box at `from` out to `to`, and fills its place with `fill`.
fn widen(buf: &mut Buffer, from: (u16, u16), to: (u16, u16), fill: &str) {
    let edge = buf[from].clone();
    buf[to] = edge.clone();
    buf[from] = edge;
    buf[from].set_symbol(fill);
}

#[cfg(test)]
mod tests {
    use ratatui::style::Style;
    use ratatui::text::Line;

    use super::*;
    use crate::tui::shared::text::Join;

    /// A buffer with `rows` drawn in it, one string per line.
    fn buffer_of(rows: &[&str]) -> Buffer {
        let width = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
        let area = Rect::new(
            0,
            0,
            u16::try_from(width).unwrap(),
            u16::try_from(rows.len()).unwrap(),
        );
        let mut buf = Buffer::empty(area);
        for (y, row) in (0..).zip(rows) {
            buf.set_string(0, y, row, Style::default());
        }
        buf
    }

    fn rows_of(buf: &Buffer) -> Vec<String> {
        (0..buf.area.height)
            .map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect())
            .collect()
    }

    /// A box one column in from the left edge, with a column to spare on the right.
    const BOX: [&str; 4] = [" ╭─┬─╮ ", " │a│b│ ", " ├─┼─┤ ", " ╰─┴─╯ "];

    fn boxes(rows: &[usize]) -> Vec<(usize, Edge)> {
        rows.iter().map(|r| (*r, Edge::Box)).collect()
    }

    #[test]
    fn the_left_edge_of_a_box_moves_into_the_margin_leaving_a_fill() {
        let mut buf = buffer_of(&BOX);
        reach_the_margin(
            Rect::new(1, 0, 5, 4),
            false,
            0,
            &boxes(&[0, 1, 2, 3]),
            &mut buf,
        );
        // A side leaves a blank where it was; a corner or a crossing, a piece of line.
        assert_eq!(rows_of(&buf), ["╭──┬─╮ ", "│ a│b│ ", "├──┼─┤ ", "╰──┴─╯ "]);
    }

    #[test]
    fn the_right_edge_moves_out_only_when_asked() {
        let mut buf = buffer_of(&BOX);
        reach_the_margin(
            Rect::new(1, 0, 5, 4),
            true,
            0,
            &boxes(&[0, 1, 2, 3]),
            &mut buf,
        );
        assert_eq!(rows_of(&buf), ["╭──┬──╮", "│ a│b │", "├──┼──┤", "╰──┴──╯"]);
    }

    #[test]
    fn a_rule_ending_in_a_dash_runs_on_to_the_right_edge_only_when_asked() {
        // A section's header, one column in from the left, with a column to spare.
        let row = " │T ╰───── ";
        let mut buf = buffer_of(&[row]);
        reach_the_margin(Rect::new(1, 0, 9, 1), true, 0, &boxes(&[0]), &mut buf);
        // The side moves out, and the last dash is copied one column on.
        assert_eq!(rows_of(&buf), ["│ T ╰──────"]);
        let mut buf = buffer_of(&[row]);
        reach_the_margin(Rect::new(1, 0, 9, 1), false, 0, &boxes(&[0]), &mut buf);
        assert_eq!(rows_of(&buf), ["│ T ╰───── "]);
    }

    #[test]
    fn a_rule_across_the_detail_keeps_its_left_end_and_reaches_the_right_edge() {
        let row = " ─── + c ─ ";
        let rule = [(0, Edge::Rule)];
        let mut buf = buffer_of(&[row]);
        reach_the_margin(Rect::new(1, 0, 9, 1), true, 0, &rule, &mut buf);
        assert_eq!(rows_of(&buf), [" ─── + c ──"]);
        let mut buf = buffer_of(&[row]);
        reach_the_margin(Rect::new(1, 0, 9, 1), false, 0, &rule, &mut buf);
        assert_eq!(rows_of(&buf), [row]);
    }

    #[test]
    fn only_the_lines_it_is_told_about_move_whatever_they_look_like() {
        // A table, a quote and a Markdown rule of the notes, drawn with the same characters.
        let rows = [
            " ┌─┬─┐   ",
            " │a│b│   ",
            " │ quote ",
            " ─────── ",
            " ├─┼─┤   ",
        ];
        let mut buf = buffer_of(&rows);
        reach_the_margin(Rect::new(1, 0, 5, 5), true, 0, &[], &mut buf);
        assert_eq!(rows_of(&buf), rows);
    }

    #[test]
    fn the_lines_are_those_of_the_detail_shifted_by_the_scroll() {
        // The box is the detail's line 3, and the screen shows from line 1; lines 0 and 7
        // are out of sight.
        let rows = [" │x  ", " │a│ ", " │b│ "];
        let mut buf = buffer_of(&rows);
        reach_the_margin(
            Rect::new(1, 0, 3, 3),
            false,
            1,
            &boxes(&[0, 3, 7]),
            &mut buf,
        );
        assert_eq!(rows_of(&buf), [" │x  ", " │a│ ", "│ b│ "]);
    }

    #[test]
    fn a_row_that_is_not_a_box_stays_as_it_is() {
        let rows = [" text  ", " ○ due ", "       ", " ┬─┴─┼ "];
        let mut buf = buffer_of(&rows);
        reach_the_margin(
            Rect::new(1, 0, 5, 4),
            true,
            0,
            &boxes(&[0, 1, 2, 3]),
            &mut buf,
        );
        assert_eq!(rows_of(&buf), rows);
        // Its right edge alone is not a box either.
        let mut buf = buffer_of(&[" text │ "]);
        reach_the_margin(Rect::new(1, 0, 5, 1), true, 0, &boxes(&[0]), &mut buf);
        assert_eq!(rows_of(&buf), [" text │ "]);
        // With no margin to the left, nothing moves.
        let mut buf = buffer_of(&BOX.map(|r| &r[1..]));
        let before = rows_of(&buf);
        reach_the_margin(
            Rect::new(0, 0, 6, 4),
            true,
            0,
            &boxes(&[0, 1, 2, 3]),
            &mut buf,
        );
        assert_eq!(rows_of(&buf), before);
    }

    #[test]
    fn edges_in_step_with_the_screen_stay_where_they_are() {
        let lines = [(Line::raw("abcdefghij"), Join::Break)];
        let edges = vec![(0, Edge::Box), (3, Edge::Rule)];
        assert_eq!(on_screen_lines(&lines, edges.clone(), true, 4), edges);
    }

    #[test]
    fn edges_move_to_where_the_lines_wrap_to_when_the_detail_is_narrower() {
        // A detail narrower than a field's label: a long word takes three rows at 4 columns,
        // so what follows it starts three rows later. A line of no text still takes a row.
        let lines = [
            (Line::raw("abcdefghij"), Join::Break),
            (Line::raw(""), Join::Layout),
            (Line::raw("x"), Join::Break),
        ];
        let edges = vec![
            (0, Edge::Box),
            (1, Edge::Rule),
            (2, Edge::Box),
            (7, Edge::Box),
        ];
        assert_eq!(
            on_screen_lines(&lines, edges, false, 4),
            [(0, Edge::Box), (3, Edge::Rule), (4, Edge::Box)],
            "the edge of a line there is not is dropped"
        );
    }

    #[test]
    fn a_tab_is_two_lines_of_a_box_when_it_fits() {
        assert_eq!(
            tab_edges(5, 200).collect::<Vec<_>>(),
            [(5, Edge::Box), (6, Edge::Box)]
        );
        assert_eq!(tab_edges(5, 0).count(), 0, "no tab, no edges");
    }
}
