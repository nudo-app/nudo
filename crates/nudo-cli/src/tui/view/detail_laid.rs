//! The detail laid out as lines: what each line shows, and where the clicks, the pills, the
//! buttons, the links and the edges are (`Laid`).

use ratatui::layout::{Margin, Rect};
use ratatui::text::Line;

use super::add_row::DraftLayout;
use super::detail::{DetailLine, DetailPane};
use super::detail_comments::{self, ButtonSpot, CommentsProps, LaidComments};
use super::detail_labels::{self, LabelSpot};
use super::detail_margin::{Edge, tab_edges};
use super::detail_paint;
use super::detail_question;
use super::detail_section::{SECTION_LEAD, section_header};
use super::detail_table::{HeaderTable, is_boxed};
use super::hyperlink::{self, Hyperlink};
use crate::tui::app::DetailItem;
use crate::tui::shared::text::Join;

/// The detail laid out: its lines, the subtask or comment each one shows, if any, and the one
/// a click on it selects (the same, but on the gaps between subtasks), where the labels'
/// pills are, where the buttons of the comments are and where the links the
/// terminal can open are.
pub(super) struct Laid {
    pub lines: Vec<DetailLine>,
    pub items: Vec<Option<DetailItem>>,
    pub clicks: Vec<Option<DetailItem>>,
    pub labels: Vec<LabelSpot>,
    /// The title's last line, and what it says without the labels beside it, if any.
    pub title_text: Option<(usize, Line<'static>)>,
    pub buttons: Vec<ButtonSpot>,
    pub hyperlinks: Vec<Hyperlink>,
    /// The lines that are the detail's own boxes and rules, which reach the margin.
    pub edges: Vec<(usize, Edge)>,
    /// The draft of a new subtask: its first line and how it was laid out.
    pub draft: Option<(usize, DraftLayout)>,
    /// Spike: the first line of the row of pasted images, if the task has any.
    pub attachments: Option<usize>,
}

impl DetailPane<'_> {
    /// Where the text of a detail with no frame goes in `area`, laid out: a column in from
    /// the left, and up to the right edge while it fits, or else a column short of the
    /// scrollbar, which takes the last one.
    pub(super) fn unframed(&self, area: Rect) -> (Rect, Laid) {
        let inner = area.inner(Margin::new(1, 1));
        let wide = Rect {
            width: (inner.width + 1).min(area.width.saturating_sub(1)),
            ..inner
        };
        let laid = self.lines(wide.width as usize, wide.height as usize);
        let fits = detail_paint::all_fit(&laid.lines, wide.width);
        let total = detail_paint::rows(&laid.lines, fits, wide.width);
        if total <= usize::from(wide.height) {
            return (wide, laid);
        }
        // A blank column between the text and the scrollbar, as the frame's margin leaves.
        let inner = Rect {
            width: inner.width.saturating_sub(1),
            ..inner
        };
        (
            inner,
            self.lines(inner.width as usize, inner.height as usize),
        )
    }

    /// Every line of the detail, `width` columns wide: the title, its labels and the table of
    /// its fields, the subtasks if it has any, the notes and the comments.
    pub(super) fn lines(&self, width: usize, height: usize) -> Laid {
        let (mut lines, labels, title_text) = detail_labels::title_with_labels(
            self.title_lines(width),
            self.task,
            self.theme,
            self.icons,
            self.density,
            width,
        );
        lines.extend(detail_question::notice(self.task, self.theme).map(|l| (l, Join::Break)));
        let mut ids = vec![None; lines.len()];
        let HeaderTable {
            lines: header,
            items: header_ids,
            links: mut hyperlinks,
            buttons: mut header_buttons,
        } = self.header_table(width, lines.len());
        let mut edges = Vec::new();
        let header_at = lines.len();
        if is_boxed(width) {
            edges.extend((header_at..header_at + header.len()).map(|at| (at, Edge::Box)));
        } else {
            // The rule under the title of a header with no frame.
            edges.push((header_at, Edge::Rule));
        }
        lines.extend(header);
        ids.extend(header_ids);
        ids.resize(lines.len(), None);
        let attachments = self.attachment_lines(&mut lines, &mut edges, width);
        ids.resize(lines.len(), None);
        let subtasks_at = lines.len();
        let subtasks = self.subtask_section(subtasks_at, width, height);
        edges.extend(subtasks.edges);
        lines.extend(subtasks.lines);
        ids.extend(subtasks.items);
        let lead = subtasks.lead;
        edges.extend(tab_edges(lines.len() + lead, width));
        let (notes, note_links) = self.notes_lines(width, lines.len(), lead);
        let remote_links = hyperlink::count(&hyperlinks);
        hyperlinks.extend(
            note_links
                .into_iter()
                .map(|l| l.shifted(0, 0, remote_links)),
        );
        lines.extend(notes);
        ids.resize(lines.len(), None);
        let comments = CommentsProps {
            task: self.task,
            today: self.today,
            theme: self.theme,
            highlighted: self.highlighted,
            picked: self.picked,
            refs: &self.refs,
            icons: self.icons,
        };
        let LaidComments {
            lines: comment_lines,
            buttons: comment_buttons,
            links,
            closing,
        } = detail_comments::comment_lines(&comments, width, lines.len());
        edges.extend(tab_edges(lines.len() + SECTION_LEAD, width));
        edges.extend(closing.map(|at| (at, Edge::Rule)));
        let (comment_lines, comment_ids): (Vec<_>, Vec<_>) = comment_lines.into_iter().unzip();
        lines.extend(comment_lines);
        ids.extend(comment_ids);
        let earlier_links = hyperlink::count(&hyperlinks);
        hyperlinks.extend(links.into_iter().map(|l| l.shifted(0, 0, earlier_links)));
        header_buttons.extend(comment_buttons);
        let buttons = header_buttons;
        let mut clicks = ids.clone();
        clicks[subtasks_at..subtasks_at + subtasks.clicks.len()].copy_from_slice(&subtasks.clicks);
        Laid {
            lines,
            items: ids,
            clicks,
            labels,
            title_text,
            buttons,
            hyperlinks,
            edges,
            draft: subtasks.draft,
            attachments,
        }
    }

    /// Spike: the attachments section under the table, with blank rows the thumbnails are
    /// drawn over; the first of those rows.
    fn attachment_lines(
        &self,
        lines: &mut Vec<DetailLine>,
        edges: &mut Vec<(usize, Edge)>,
        width: usize,
    ) -> Option<usize> {
        let count = crate::tui::spike_attachments::count(self.task.id);
        if count == 0 {
            return None;
        }
        lines.extend((0..SECTION_LEAD).map(|_| (Line::raw(""), Join::Layout)));
        edges.extend(tab_edges(lines.len(), width));
        let header = section_header(&fl!("tui-attachments"), &count.to_string(), None, width, self.theme);
        lines.extend(header.lines);
        let at = lines.len();
        let rows = crate::tui::spike_attachments::THUMB_HEIGHT;
        lines.extend((0..rows).map(|_| (Line::raw(""), Join::Layout)));
        Some(at)
    }
}
