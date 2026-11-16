//! The task's links to issues and pull requests of a forge, at the end of the detail's
//! fields (ADR 0038, point 12): one entry per link, its title or its address beside the
//! label, wrapped under itself, with the state the remote last reported.

use nudo_core::model::{LinkState, Task, TaskLink};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::detail::LABEL_WIDTH;
use super::hyperlink::{Hyperlink, Marks};
use crate::tui::shared::text::{Join, wrap_spans_spaced};
use crate::tui::shared::theme::Theme;
use crate::width::pad_to_width;

/// A line of the detail, with how it follows the one above, for copying a selection.
type DetailLine = (Line<'static>, Join);

/// The lines of `task`'s links, `width` columns wide, and where the terminal can open them,
/// the first line being the detail's row `first_row`. Nothing when it has none.
pub(super) fn remote_lines(
    task: &Task,
    width: usize,
    first_row: usize,
    theme: Theme,
) -> (Vec<DetailLine>, Vec<Hyperlink>) {
    let mut lines: Vec<DetailLine> = Vec::new();
    let mut marks = Marks::default();
    let style = if disagrees(task) {
        Style::new().fg(theme.warning())
    } else {
        theme.dim()
    };
    let room = width.saturating_sub(LABEL_WIDTH).max(1);
    for link in &task.links {
        let text = shown_text(link);
        let mut spans = vec![Span::styled(text.clone(), style)];
        let url_ok = marks.mark(
            &mut spans,
            0,
            &link.url,
            Style::new().add_modifier(Modifier::UNDERLINED),
        );
        let mut source = text;
        if let Some(state) = state_text(link.state) {
            source.push_str(&state);
            spans.push(Span::styled(state, style));
        }
        let rows = wrap_spans_spaced(spans, room);
        let first = first_row + lines.len();
        if url_ok {
            marks.place(&source, &rows, first, &vec![LABEL_WIDTH; rows.len()]);
        }
        for (i, (row, space)) in rows.into_iter().enumerate() {
            let (lead, join) = match (lines.is_empty(), i) {
                (true, 0) => (
                    pad_to_width(&fl!("tui-field-remote"), LABEL_WIDTH),
                    Join::Break,
                ),
                (false, 0) => (" ".repeat(LABEL_WIDTH), Join::Break),
                _ => (
                    " ".repeat(LABEL_WIDTH),
                    Join::Wrap {
                        space,
                        indent: LABEL_WIDTH,
                    },
                ),
            };
            let mut line = vec![Span::styled(lead, theme.dim())];
            line.extend(row);
            lines.push((Line::from(line), join));
        }
    }
    (lines, marks.links)
}

/// The remote's title, or the address when it has none, as plain text on one line.
fn shown_text(link: &TaskLink) -> String {
    let title = link.title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() {
        link.url.clone()
    } else {
        title
    }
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

/// Whether the links say something the task's own state does not: it is done and some link
/// is still open, or it is open, every link's state is known and none is open, and one is
/// closed or merged.
fn disagrees(task: &Task) -> bool {
    let states = || task.links.iter().map(|l| l.state);
    if task.is_completed() {
        return states().any(|s| s == LinkState::Open);
    }
    !task.links.is_empty()
        && states().all(|s| s != LinkState::Unknown && s != LinkState::Open)
        && states().any(|s| matches!(s, LinkState::Closed | LinkState::Merged))
}

#[cfg(test)]
mod tests {
    use super::super::row_layout::testing::task;
    use super::*;
    use crate::tui::tests::fixture::remote_link;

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
    fn an_empty_title_shows_the_address_and_unknown_shows_no_state() {
        let t = with(vec![remote_link(URL, "", LinkState::Unknown)], false);
        let (lines, links) = remote_lines(&t, 60, 5, Theme::default());
        assert_eq!(text(&lines[0]), format!("remote   {URL}"));
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].row, 5);
        assert_eq!(links[0].cols, LABEL_WIDTH..LABEL_WIDTH + URL.len());
    }

    #[test]
    fn the_label_is_on_the_first_link_only_and_known_states_follow_the_title() {
        let t = with(
            vec![
                remote_link(URL, "Fix it", LinkState::Open),
                remote_link(&format!("{URL}0"), "Another", LinkState::Merged),
            ],
            false,
        );
        let (lines, links) = remote_lines(&t, 60, 2, Theme::default());
        assert_eq!(text(&lines[0]), "remote   Fix it · open");
        assert_eq!(text(&lines[1]), "         Another · merged");
        // The state is not part of the link.
        assert_eq!(links[0].cols, LABEL_WIDTH..LABEL_WIDTH + 6);
        assert_eq!((links[1].row, links[1].id), (3, 1));
    }

    #[test]
    fn a_long_title_wraps_with_one_piece_of_the_link_per_row() {
        let t = with(
            vec![remote_link(
                URL,
                "a title long enough to wrap onto more rows",
                LinkState::Closed,
            )],
            false,
        );
        let (lines, links) = remote_lines(&t, 29, 0, Theme::default());
        assert!(lines.len() >= 3, "{lines:?}");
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
            lines[0].0.spans[1].style.fg == Some(Theme::default().warning())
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
        assert_eq!(text(&lines[0]), "remote   T · open");
        assert_eq!(links, Vec::<Hyperlink>::new());
    }
}
