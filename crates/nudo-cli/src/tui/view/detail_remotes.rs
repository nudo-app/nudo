//! The task's links to issues and pull requests of a forge, at the end of the detail's
//! fields (ADR 0038, point 12, amended by ADR 0046): one entry per link, its short
//! reference (`issues/588`) beside the label, in the link colour, bulleted when there are
//! several, with the state the remote last reported. A link the user named (ADR 0104) shows
//! its name in place of the reference.

use nudo_core::model::{LinkKind, LinkState, Task, TaskLink};
use nudo_core::remote::item_reference;
use ratatui::style::Style;
use ratatui::text::Span;

use super::detail_table::{Entry, FieldCell, Value};
use super::hyperlink::{Hyperlink, Marks, OpenLinks};
use crate::tui::shared::text::wrap_spans_spaced;
use crate::tui::shared::theme::Theme;

/// The links as the cell of the "remote" field, `room` columns wide, with what is needed to
/// place the links the terminal can open once the cell is drawn. Nothing when it has none.
pub(super) fn remote_cell(
    task: &Task,
    room: usize,
    theme: Theme,
) -> Option<(FieldCell, PendingLinks)> {
    if task.links.is_empty() {
        return None;
    }
    let state_style = if disagrees(task) {
        Style::new().fg(theme.warning())
    } else {
        theme.dim()
    };
    let link_style = theme.markdown().url;
    let bullet = task.links.len() > 1;
    let (mut entries, mut placed) = (Vec::new(), Vec::new());
    for link in &task.links {
        let text = reference(link);
        let mut spans = Vec::new();
        let mut source = String::new();
        if bullet {
            spans.push(Span::styled("• ", theme.markdown().list_marker));
            source.push_str("• ");
        }
        spans.push(Span::styled(text.clone(), link_style));
        let mut marks = Marks::default();
        let url_ok = marks.mark(&mut spans, usize::from(bullet), &link.url, Style::new());
        source.push_str(&text);
        if let Some(state) = state_text(link.state) {
            source.push_str(&state);
            spans.push(Span::styled(state, state_style));
        }
        let rows = wrap_spans_spaced(spans, room);
        placed.push(url_ok.then(|| (source, rows.clone(), marks.take_open())));
        entries.push(Entry {
            value: Value::Rows(rows),
            item: None,
            selected: false,
            button: None,
        });
    }
    let cell = FieldCell {
        label: fl!("tui-field-remote"),
        label_style: None,
        entries,
    };
    Some((cell, PendingLinks { placed }))
}

/// A link the terminal can open: the source text of its entry, the rows it wrapped into and
/// the link in them.
type Placed = (String, Vec<(Vec<Span<'static>>, bool)>, OpenLinks);

/// The links of [`remote_cell`] that the terminal can open, waiting to be placed.
pub(super) struct PendingLinks {
    /// Each entry's source text, rows and the link in them, if the terminal can open it.
    placed: Vec<Option<Placed>>,
}

impl PendingLinks {
    /// Where the links are, once the entries start at the detail's lines `first + starts[i]`
    /// and their values at column `col`.
    pub(super) fn place(self, starts: &[usize], first: usize, col: usize) -> Vec<Hyperlink> {
        let mut marks = Marks::default();
        for (entry, start) in self.placed.into_iter().zip(starts) {
            if let Some((source, rows, open)) = entry {
                marks.restore_open(open, 0);
                marks.place(&source, &rows, first + start, &vec![col; rows.len()]);
            }
        }
        marks.links
    }
}

/// What the entry shows for the link: the name the user gave it (ADR 0104), else the short
/// reference of its item, or its address when the URL names no item.
fn reference(link: &TaskLink) -> String {
    if !link.name.is_empty() {
        return link.name.clone();
    }
    item_reference(link).unwrap_or_else(|| link.url.clone())
}

/// ` · <state>` for a state the remote reported; nothing while it is unknown.
fn state_text(state: LinkState) -> Option<String> {
    let name = match state {
        LinkState::Open => fl!("tui-link-state-open"),
        LinkState::Closed => fl!("tui-link-state-closed"),
        LinkState::Merged => fl!("tui-link-state-merged"),
        LinkState::Deleted => fl!("tui-link-state-deleted"),
        LinkState::Unknown => return None,
    };
    Some(format!(" · {name}"))
}

/// Whether the links of forge items say something the task's own state does not: it is done
/// and some link is still open, or it is open, every link's state is known and none is open,
/// and one is closed or merged.
fn disagrees(task: &Task) -> bool {
    // A web link has no remote state to disagree with (ADR 0094, point 9).
    let links = || task.links.iter().filter(|l| l.kind != LinkKind::Link);
    let states = || links().map(|l| l.state);
    if task.is_completed() {
        return states().any(|s| s == LinkState::Open);
    }
    links().next().is_some()
        && states().all(|s| s != LinkState::Unknown && s != LinkState::Open)
        && states().any(|s| matches!(s, LinkState::Closed | LinkState::Merged))
}

#[cfg(test)]
mod tests {
    use super::super::detail::LABEL_WIDTH;
    use super::super::detail_table::draw;
    use super::super::row_layout::testing::task;
    use super::*;
    use crate::tui::shared::text::Join;
    use crate::tui::tests::fixture::remote_link;
    use ratatui::style::Modifier;
    use ratatui::text::Line;

    type DetailLine = (Line<'static>, Join);

    /// The links drawn without a frame, `width` columns wide, and where the terminal can
    /// open them, the first line being the detail's row `first_row`.
    fn remote_lines(
        task: &Task,
        width: usize,
        first_row: usize,
        theme: Theme,
    ) -> (Vec<DetailLine>, Vec<Hyperlink>) {
        let room = width.saturating_sub(LABEL_WIDTH).max(1);
        let Some((cell, pending)) = remote_cell(task, room, theme) else {
            return (Vec::new(), Vec::new());
        };
        let table = draw(&[cell], width, false, theme);
        let links = pending.place(&table.starts[0], first_row, LABEL_WIDTH);
        (table.lines, links)
    }
    fn with(task_links: Vec<TaskLink>, done: bool) -> Task {
        let mut t = task(0xab_c100, "t", None);
        t.links = task_links;
        if done {
            t.completed_at = Some("2026-10-18T12:00:00Z".parse().unwrap());
        }
        t
    }

    fn text(line: &DetailLine) -> String {
        line.0.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    const URL: &str = "https://github.com/xleon/nudo/issues/1";

    #[test]
    fn a_task_without_links_has_no_lines() {
        let (lines, links) = remote_lines(&with(vec![], false), 40, 5, Theme::default());
        assert!(lines.is_empty() && links.is_empty());
    }

    #[test]
    fn the_short_reference_is_shown_not_the_title_and_unknown_shows_no_state() {
        let t = with(vec![remote_link(URL, "A title", LinkState::Unknown)], false);
        let (lines, links) = remote_lines(&t, 60, 5, Theme::default());
        assert_eq!(text(&lines[0]), "remote   issues/1");
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].row, 5);
        assert_eq!(links[0].cols, LABEL_WIDTH..LABEL_WIDTH + "issues/1".len());
    }

    #[test]
    fn several_links_are_bulleted_and_the_state_is_not_part_of_the_link() {
        let t = with(
            vec![
                remote_link(URL, "Fix it", LinkState::Open),
                remote_link(&format!("{URL}0"), "Another", LinkState::Merged),
            ],
            false,
        );
        let (lines, links) = remote_lines(&t, 60, 2, Theme::default());
        assert_eq!(text(&lines[0]), "remote   • issues/1 · open");
        assert_eq!(text(&lines[1]), "         • issues/10 · merged");
        assert_eq!(
            links[0].cols,
            LABEL_WIDTH + 2..LABEL_WIDTH + 2 + "issues/1".len()
        );
        assert_eq!(
            links[1].cols,
            LABEL_WIDTH + 2..LABEL_WIDTH + 2 + "issues/10".len()
        );
        assert_eq!((links[1].row, links[1].id), (3, 1));
    }

    #[test]
    fn the_reference_is_underlined_and_the_bullet_is_a_list_marker() {
        let t = with(
            vec![
                remote_link(URL, "x", LinkState::Open),
                remote_link(&format!("{URL}0"), "y", LinkState::Open),
            ],
            false,
        );
        let (lines, _) = remote_lines(&t, 60, 0, Theme::default());
        let spans = &lines[0].0.spans;
        let md = Theme::default().markdown();
        let at = |c: &str| spans.iter().find(|s| s.content == c).unwrap();
        assert_eq!(at("•").style, md.list_marker);
        assert!(
            at("issues/1")
                .style
                .add_modifier
                .contains(Modifier::UNDERLINED)
        );
    }

    #[test]
    fn a_bulleted_reference_wraps_with_its_link_pieces_after_the_bullet() {
        let t = with(
            vec![
                remote_link(URL, "x", LinkState::Unknown),
                remote_link(&format!("{URL}0"), "y", LinkState::Unknown),
            ],
            false,
        );
        let (lines, links) = remote_lines(&t, 13, 0, Theme::default());
        assert!(lines.len() > 2, "{lines:?}");
        assert!(links.iter().all(|l| l.cols.start >= LABEL_WIDTH));
        assert!(links.iter().any(|l| l.id == 1));
    }

    #[test]
    fn one_link_has_no_bullet() {
        let t = with(vec![remote_link(URL, "x", LinkState::Open)], false);
        let (lines, _) = remote_lines(&t, 60, 0, Theme::default());
        assert_eq!(text(&lines[0]), "remote   issues/1 · open");
    }

    /// A web link, as `nudo remote add` makes it from `url`.
    fn web_link(url: &str) -> TaskLink {
        let mut link = remote_link(url, "", LinkState::Unknown);
        link.source = "web:acme.atlassian.net".into();
        link.kind = LinkKind::Link;
        link
    }

    #[test]
    fn a_named_link_shows_its_name_as_a_hyperlink_to_the_url() {
        let mut link = web_link("https://tool.example.com/inbox?repo=app&detailId=8536647b-ad35");
        link.name = "8536647b".into();
        let t = with(vec![link], false);
        let (lines, links) = remote_lines(&t, 60, 0, Theme::default());
        assert_eq!(text(&lines[0]), "remote   8536647b");
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].cols, LABEL_WIDTH..LABEL_WIDTH + 8);
    }

    #[test]
    fn a_web_link_shows_the_last_segment_of_its_path() {
        let t = with(
            vec![web_link("https://acme.atlassian.net/browse/CB-6015")],
            false,
        );
        let (lines, links) = remote_lines(&t, 60, 0, Theme::default());
        assert_eq!(text(&lines[0]), "remote   CB-6015");
        assert_eq!(links.len(), 1);
    }

    #[test]
    fn a_web_link_does_not_silence_the_disagreement_of_the_forge_links() {
        let closed = remote_link(URL, "x", LinkState::Closed);
        let web = web_link("https://acme.atlassian.net/browse/CB-6015");
        assert!(disagrees(&with(vec![closed.clone(), web.clone()], false)));
        assert!(!disagrees(&with(vec![web.clone()], false)));
        assert!(!disagrees(&with(vec![web], true)));
        assert!(disagrees(&with(
            vec![remote_link(URL, "x", LinkState::Open)],
            true
        )));
    }

    #[test]
    fn an_address_that_names_no_item_is_shown_whole() {
        let t = with(
            vec![remote_link("https://example.com/x", "T", LinkState::Open)],
            false,
        );
        let (lines, links) = remote_lines(&t, 60, 0, Theme::default());
        assert_eq!(text(&lines[0]), "remote   https://example.com/x · open");
        assert_eq!(links.len(), 1);
    }

    #[test]
    fn a_reference_in_a_tiny_width_wraps_with_one_piece_of_the_link_per_row() {
        let t = with(vec![remote_link(URL, "x", LinkState::Unknown)], false);
        let (lines, links) = remote_lines(&t, 12, 0, Theme::default());
        assert!(lines.len() >= 2, "{lines:?}");
        assert_eq!(links.len(), lines.len(), "{links:?}");
        assert!(
            links
                .iter()
                .all(|l| l.id == 0 && l.cols.start == LABEL_WIDTH)
        );
        assert_eq!(
            links.iter().map(|l| l.row).collect::<Vec<_>>(),
            (0..links.len()).collect::<Vec<_>>()
        );
        assert!(matches!(
            lines[1].1,
            Join::Wrap {
                indent: LABEL_WIDTH,
                ..
            }
        ));
    }

    #[test]
    fn only_a_disagreement_is_yellow() {
        let yellow = |t: &Task| {
            let (lines, _) = remote_lines(t, 40, 0, Theme::default());
            let spans = &lines[0].0.spans;
            // The reference is always the link colour; only the state can be yellow.
            let at = |content: &str| spans.iter().find(|s| s.content.starts_with(content));
            assert_eq!(
                at("issues/").unwrap().style.fg,
                Theme::default().markdown().url.fg
            );
            spans.last().unwrap().style.fg == Some(Theme::default().warning())
        };
        let l = |s| remote_link(URL, "x", s);
        assert!(!yellow(&with(vec![l(LinkState::Open)], false)));
        assert!(!yellow(&with(vec![l(LinkState::Unknown)], false)));
        assert!(!yellow(&with(
            vec![l(LinkState::Closed), l(LinkState::Unknown)],
            false
        )));
        assert!(yellow(&with(vec![l(LinkState::Closed)], false)));
        assert!(yellow(&with(
            vec![l(LinkState::Merged), l(LinkState::Deleted)],
            false
        )));
        assert!(!yellow(&with(vec![l(LinkState::Deleted)], false)));
        assert!(!yellow(&with(
            vec![l(LinkState::Closed), l(LinkState::Open)],
            false
        )));
        assert!(yellow(&with(vec![l(LinkState::Open)], true)));
        assert!(!yellow(&with(vec![l(LinkState::Merged)], true)));
    }

    #[test]
    fn an_address_that_cannot_be_opened_is_shown_without_a_link() {
        let t = with(
            vec![remote_link("ftp://example.com/x", "T", LinkState::Open)],
            false,
        );
        let (lines, links) = remote_lines(&t, 40, 0, Theme::default());
        assert_eq!(text(&lines[0]), "remote   ftp://example.com/x · open");
        assert_eq!(links, Vec::<Hyperlink>::new());
    }
}
