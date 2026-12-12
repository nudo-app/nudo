//! How the list scrolls: the first line to show, which keeps the selection (and the items
//! around it, when they fit) in sight.

use super::list::TaskList;
use super::row_layout::ListItem;
use crate::tui::app::Row;

impl TaskList<'_> {
    /// The first line of the list to show: the previous `top` kept, or moved as far as it
    /// takes to keep item `selected` in sight.
    pub(super) fn scroll_top(
        &self,
        items: &[ListItem],
        selected: usize,
        height: usize,
        top: usize,
    ) -> usize {
        let heights: Vec<usize> = items.iter().map(|item| item.height).collect();
        if self.is_free() {
            // Where `list_scroll` stops too, so that going back to the selection is no jump.
            let content_rows: usize = heights.iter().sum();
            top.min((content_rows + 1).saturating_sub(height))
        } else {
            let (blocks, at) = self.blocks(items, selected);
            let top = list_scroll(top, &blocks, at, height);
            // The task itself whole above all, even when the line joined above it doesn't fit.
            let start: usize = heights[..selected.min(heights.len())].iter().sum();
            let end = start + heights.get(selected).copied().unwrap_or(0);
            top.max(end.saturating_sub(height)).min(start)
        }
    }

    /// The heights `list_scroll` keeps in sight whole, and the one of item `selected`: the
    /// items, each line the comfortable density puts above a task joined to it, so that
    /// scrolling shows the next or previous task (or header) and not just the line between.
    fn blocks(&self, items: &[ListItem], selected: usize) -> (Vec<usize>, usize) {
        let mut blocks = Vec::with_capacity(items.len());
        let (mut pending, mut at) = (0, 0);
        for (k, item) in items.iter().enumerate() {
            let next_is_task = items
                .get(k + 1)
                .and_then(|next| next.row)
                .is_some_and(|i| matches!(self.rows[i], Row::Task { .. }));
            let next_is_draft = items.get(k + 1).is_some_and(|next| next.draft);
            if item.row.is_none() && (next_is_task || next_is_draft) {
                pending += item.height;
                continue;
            }
            if k == selected {
                at = blocks.len();
            }
            blocks.push(pending + item.height);
            pending = 0;
        }
        (blocks, at)
    }
}

/// First line of the list to show: the previous one, moved only as far as it takes to
/// show the selected item whole, and the items around it when they fit, without
/// scrolling past one blank row below the last item.
fn list_scroll(previous: usize, heights: &[usize], selected: usize, height: usize) -> usize {
    let start_of = |i: usize| heights[..i.min(heights.len())].iter().sum::<usize>();
    let total = start_of(heights.len()) + 1;
    let mut top = previous;
    if selected < heights.len() {
        let (start, end) = (start_of(selected), start_of(selected + 1));
        let after = (start, start_of(selected + 2).max(end + 1));
        let before = (start_of(selected.saturating_sub(1)), end);
        // Each one wins over the ones before it when they don't all fit: the item
        // itself, and the neighbour on the side it is moving to. With no room for a
        // row on each side of it, only the item.
        let neighbours = match () {
            () if end - start + 2 > height => vec![],
            () if start < previous => vec![after, before],
            () => vec![before, after],
        };
        for (from, to) in neighbours.into_iter().chain([(start, end)]) {
            if to > top + height {
                top = to.saturating_sub(height);
            }
            if from < top {
                top = from;
            }
        }
    }
    top.min(total.saturating_sub(height))
}

#[cfg(test)]
mod tests {
    use super::list_scroll;

    #[test]
    fn the_list_scrolls_by_lines_to_show_the_selection_and_its_neighbours() {
        let heights = [3, 3, 3, 3, 3];
        // From the top, the item after the selection comes into sight whole.
        assert_eq!(list_scroll(0, &heights, 0, 7), 0);
        assert_eq!(list_scroll(0, &heights, 1, 7), 2);
        // Going up, the item before it does.
        assert_eq!(list_scroll(9, &heights, 2, 7), 3);
        // With no room for the neighbours, the selection still shows whole.
        assert_eq!(list_scroll(0, &heights, 2, 4), 5);
        assert_eq!(list_scroll(0, &heights, 2, 5), 6);
        // The end shows the blank row below the last item, and no more.
        assert_eq!(list_scroll(0, &heights, 4, 7), 9);
        assert_eq!(list_scroll(100, &heights, 4, 7), 9);
        // A list that fits starts at the top.
        assert_eq!(list_scroll(5, &heights, 4, 40), 0);
    }
}
