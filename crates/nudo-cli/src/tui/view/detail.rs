//! The open task: its title, its fields, its subtasks, its notes and its comments, scrolled,
//! with the text selected with the mouse and the chosen link shown reversed.

use std::borrow::Cow;

use chrono::NaiveDate;
use nudo_core::config::Density;
use nudo_core::model::{CommentId, StageDef, Task};
use ratatui::buffer::Buffer;
use ratatui::layout::{Margin, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};

use super::detail_comments::{self, ButtonSpot, CommentsProps, LaidComments};
use super::detail_deps::Unloaded;
use super::detail_labels::{self, LabelSpot};
use super::detail_links::{self, links_in};
use super::detail_margin::{Edge, on_screen_lines, reach_the_margin, tab_edges};
use super::detail_paint;
use super::detail_question;
use super::detail_section::{SECTION_LEAD, section_header};
use super::detail_table::{HeaderTable, is_boxed};
use super::hyperlink::{self, Hyperlink};
use super::panel::{PanelProps, PanelScrollbar, bar_against_frame, button_on_frame, panel};
use super::pills::stage_in;
use super::task_row::{check_and_title, title_spans};
use super::text_selection;
use crate::tui::app::frame_map::{DetailButton, Nav, PanelMap, PanelScroll, ScrollPanel};
use crate::tui::app::select::{DetailText, Link, Selection, TextRow};
use crate::tui::app::{CommentAnchor, DetailItem};
use crate::tui::components::with_selection_bar;
use crate::tui::shared::anim::BlinkPhase;
use crate::tui::shared::links::TaskRefs;
use crate::tui::shared::text::{Join, wrap_spans_spaced};
use crate::tui::shared::theme::Theme;
use crate::tui::view::{markdown_cache, markdown_inline};

/// Width of a field's label column in the task detail.
pub(in crate::tui) const LABEL_WIDTH: usize = 9;

/// The open task and what the detail shows of it.
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent display settings, not a state machine"
)]
pub(in crate::tui) struct DetailPane<'a> {
    pub task: &'a Task,
    /// The stages of the task's project, which name and colour its stage and its subtasks'.
    pub stages: &'a [StageDef],
    /// The name of its project.
    pub project: Cow<'a, str>,
    /// Its parent, when it is a subtask of a task that is there.
    pub parent: Option<&'a Task>,
    /// Its subtasks, in the order the detail lists them.
    pub subtasks: Vec<&'a Task>,
    /// How many of all its subtasks are still open, and how many there are, those the completed
    /// filter hides included.
    pub subtask_counts: (usize, usize),
    /// The subtask, the comment or the link the keys act on.
    pub highlighted: Option<DetailItem>,
    /// The option picked for an open question, not sent yet.
    pub picked: Option<(CommentId, usize)>,
    /// The highlight has just moved to a comment or a link: scroll it into sight.
    pub reveal: bool,
    /// The short ids in its notes and comments that name another task, drawn as links.
    pub refs: TaskRefs,
    /// The tasks at the other end of its dependencies that are not loaded.
    pub unloaded: Unloaded,
    /// Text dragged over with the mouse in it.
    pub selection: Option<&'a Selection>,
    /// First visible line, as the state has it.
    pub scroll: usize,
    /// The comment the last frame had at the top of the screen, which the scroll follows.
    pub anchor: Option<CommentAnchor>,
    /// The client's today, which its dates are relative to.
    pub today: NaiveDate,
    pub theme: Theme,
    pub icons: bool,
    /// The look of a blinking task symbol in this frame: the open task's and its subtasks'.
    pub blink: BlinkPhase,
    /// The comfortable one spaces the subtasks like the list's tasks.
    pub density: Density,
    /// The subtasks show their short id.
    pub ids: bool,
    pub panel: PanelProps,
}

/// Where the detail drew the task, and how far it scrolled it.
pub(in crate::tui) struct DetailMap {
    /// The whole panel, its frame included.
    pub area: Rect,
    /// First visible line, capped at the last screenful.
    pub scroll: usize,
    /// The comment at the top of the screen, when it is in the comments, for the next frame
    /// to keep it there.
    pub anchor: Option<CommentAnchor>,
    /// The text as laid out, to select it; `None` when it could not be laid out row for
    /// row.
    pub text: Option<DetailText>,
    /// The subtask or the comment each visible line shows, to click it; `None` when the
    /// text could not be laid out row for row.
    pub items: Option<PanelMap<DetailItem>>,
    /// Where each label's pill is, with its name, to click it off the task.
    pub labels: Vec<(Rect, String)>,
    /// Where the buttons of the comments are, those on screen.
    pub detail_buttons: Vec<(Rect, DetailButton)>,
    pub nav: Option<(Rect, Nav)>,
    /// Its scrollbar, when the text does not fit.
    pub scrollbar: Option<PanelScroll>,
}

/// A line of the detail, with how it follows the one above, for copying a selection.
pub(super) type DetailLine = (Line<'static>, Join);

/// The detail laid out: its lines, the subtask or comment each one shows, if any, and the one
/// a click on it selects (the same, but on the gaps between subtasks), where the labels'
/// pills are, where the buttons of the comments are and where the links the
/// terminal can open are.
struct Laid {
    lines: Vec<DetailLine>,
    items: Vec<Option<DetailItem>>,
    clicks: Vec<Option<DetailItem>>,
    labels: Vec<LabelSpot>,
    /// The title's last line, and what it says without the labels beside it, if any.
    title_text: Option<(usize, Line<'static>)>,
    buttons: Vec<ButtonSpot>,
    hyperlinks: Vec<Hyperlink>,
    /// The lines that are the detail's own boxes and rules, which reach the margin.
    edges: Vec<(usize, Edge)>,
}

/// The rows to select and copy from `lines`, the title's last line as `title_text` says
/// (the line without the labels beside it), if it does.
fn text_rows(lines: &[DetailLine], title_text: Option<&(usize, Line<'static>)>) -> Vec<TextRow> {
    (lines.iter().enumerate())
        .map(|(at, (line, join))| match title_text {
            Some((title, plain)) if *title == at => TextRow::new(plain, *join),
            _ => TextRow::new(line, *join),
        })
        .collect()
}

impl DetailPane<'_> {
    /// Draws the task in `area`. Beside another panel it has a frame; alone, it needs none,
    /// and its text runs up to its scrollbar, or to the right edge while it fits. With a button, it crosses the frame's top edge.
    pub(in crate::tui) fn render(mut self, area: Rect, buf: &mut Buffer) -> DetailMap {
        let PanelProps {
            focused, framed, ..
        } = self.panel;
        let (nav, inner, laid) = if framed {
            let content = panel(area, buf, focused, self.theme);
            let nav = button_on_frame(area, self.panel.nav, self.icons, buf, self.theme);
            let inner = content.inner(Margin::new(1, 0));
            // A blank row keeps the title off the frame's top edge and the buttons on it.
            let inner = Rect {
                y: inner.y.saturating_add(1).min(inner.bottom()),
                height: inner.height.saturating_sub(1),
                ..inner
            };
            (nav, inner, self.lines(inner.width as usize))
        } else {
            let (inner, laid) = self.unframed(area);
            (None, inner, laid)
        };
        let Laid {
            lines,
            items: ids,
            clicks,
            labels,
            title_text,
            buttons,
            hyperlinks,
            edges,
        } = laid;
        let refs = self.link_refs();
        let links = links_in(&lines, &refs, &hyperlinks, self.theme.markdown().task_link);
        let rows = text_rows(&lines, title_text.as_ref());
        let fits = detail_paint::all_fit(&lines, inner.width);
        let total = detail_paint::rows(&lines, fits, inner.width);
        let last = total.saturating_sub(inner.height as usize);
        let height = usize::from(inner.height);
        let in_step = total == rows.len();
        let (chosen, scroll) = self.scroll_to(&links, [&ids, &clicks], last, height, in_step);
        detail_paint::paint(&lines, fits, inner, scroll, buf);
        let buttons = detail_comments::one_add_button(buttons, inner, scroll, buf);
        // A scrollbar on the frame keeps the right margin, a cell between it and the boxes.
        let right = framed && total <= height;
        let edges = on_screen_lines(&lines, edges, in_step, inner.width);
        reach_the_margin(inner, right, scroll, &edges, buf);
        self.paint_highlight(inner, &ids[scroll.min(ids.len())..], in_step, buf);
        // The bar of a highlighted subtask or comment moves into the margin on its left, so
        // a blank column keeps it off the check, as in the list.
        bar_against_frame(inner, buf, self.theme);
        // Every line is laid out to fit already; one the paragraph wraps again (only in a
        // detail too narrow for a field's label) would put the rows out of step with the
        // screen, so then nothing can be selected or clicked.
        let detail_buttons: Vec<_> = buttons
            .into_iter()
            .filter(|_| in_step)
            .filter_map(|button| button.on_screen(inner, scroll))
            .collect();
        let items = in_step.then(|| PanelMap {
            area,
            inner,
            lines: clicks.into_iter().skip(scroll).take(height).collect(),
        });
        let labels = if in_step {
            detail_labels::on_screen(labels, inner, scroll)
        } else {
            Vec::new()
        };
        let text = in_step.then(|| {
            if let Some(selection) = self.selection {
                text_selection::reverse(selection, &rows, scroll, inner, buf);
            }
            hyperlink::apply(buf, inner, scroll, &hyperlinks);
            if let Some(link) = &chosen {
                detail_links::reverse(link, inner, scroll, buf);
            }
            DetailText {
                task: self.task.id,
                inner,
                last,
                rows,
                links,
            }
        });
        let thick = focused || !framed;
        let scrollbar = PanelScrollbar {
            panel: ScrollPanel::Detail,
            total,
            top: scroll,
            thick,
        }
        .render(area, inner, buf, self.theme);
        DetailMap {
            area,
            scroll,
            anchor: detail_comments::anchor_at(&ids, scroll).filter(|_| in_step),
            text,
            items,
            labels,
            detail_buttons,
            nav,
            scrollbar,
        }
    }

    /// The link the highlight is on, if any, and the first line to show: the scroll, kept on
    /// its comment (see [`detail_comments::keep_anchor`]), moved to bring the highlight into sight when it has just moved, and capped at `last`.
    fn scroll_to(
        &mut self,
        links: &[Link],
        [ids, clicks]: [&[Option<DetailItem>]; 2],
        last: usize,
        height: usize,
        in_step: bool,
    ) -> (Option<Link>, usize) {
        if in_step {
            // Comments that came in above what is on screen do not move it.
            self.scroll = detail_comments::keep_anchor(self.scroll, self.anchor, self.reveal, ids);
        }
        let chosen = match self.highlighted {
            Some(DetailItem::Link(at)) => links.get(at).cloned(),
            _ => None,
        };
        let scroll = match (self.highlighted, &chosen) {
            (_, Some(link)) if self.reveal => detail_links::reveal(self.scroll, link, height),
            // A link has no lines among the items: nothing moves.
            (Some(item), None) if self.reveal => self.reveal(ids, clicks, item, height),
            _ => self.scroll,
        }
        .min(last);
        (chosen, scroll)
    }

    /// Paints the highlighted comment's background over `inner`, whose lines show `items`,
    /// when those are in step with the screen.
    fn paint_highlight(
        &self,
        inner: Rect,
        items: &[Option<DetailItem>],
        in_step: bool,
        buf: &mut Buffer,
    ) {
        let highlighted = self.highlighted.filter(|_| in_step);
        detail_comments::paint_highlight(inner, highlighted, items.iter(), self.theme, buf);
    }

    /// The short ids the detail draws as links: the ones written in the notes and the
    /// comments, the parent's, which the `parent` field shows, and those of the tasks at
    /// the other end of a dependency. The last two are only here: the notes and the
    /// comments keep the refs they were drawn with, so a short id of theirs that names no
    /// task stays plain text.
    fn link_refs(&self) -> Cow<'_, TaskRefs> {
        let task = self.task;
        if self.parent.is_none() && task.depends_on.is_empty() && task.blocks.is_empty() {
            return Cow::Borrowed(&self.refs);
        }
        let mut refs = self.refs.clone();
        if let Some(parent) = self.parent {
            refs.insert(&parent.short_id(), parent.id);
        }
        self.add_dependency_refs(&mut refs);
        Cow::Owned(refs)
    }

    /// Where the text of a detail with no frame goes in `area`, laid out: a column in from
    /// the left, and up to the right edge while it fits, or else a column short of the
    /// scrollbar, which takes the last one.
    fn unframed(&self, area: Rect) -> (Rect, Laid) {
        let inner = area.inner(Margin::new(1, 1));
        let wide = Rect {
            width: (inner.width + 1).min(area.width.saturating_sub(1)),
            ..inner
        };
        let laid = self.lines(wide.width as usize);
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
        (inner, self.lines(inner.width as usize))
    }

    /// Every line of the detail, `width` columns wide: the title, its labels and the table of
    /// its fields, the subtasks if it has any, the notes and the comments.
    fn lines(&self, width: usize) -> Laid {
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
        let mut gap_clicks = Vec::new();
        let subtasks_at = lines.len();
        if self.subtask_counts.1 > 0 {
            edges.extend(tab_edges(subtasks_at + SECTION_LEAD, width));
            for (line, id, click) in self.subtask_lines(width) {
                lines.push(line);
                ids.push(id);
                gap_clicks.push(click);
            }
        }
        // The comfortable subtasks end on a line of their own, which stands for the
        // notes' blank line above their header.
        let lead = if self.subtask_counts.1 == 0 || self.density == Density::Compact {
            SECTION_LEAD
        } else {
            SECTION_LEAD - 1
        };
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
        clicks[subtasks_at..subtasks_at + gap_clicks.len()].copy_from_slice(&gap_clicks);
        Laid {
            lines,
            items: ids,
            clicks,
            labels,
            title_text,
            buttons,
            hyperlinks,
            edges,
        }
    }

    /// The title with its check, wrapped under itself.
    fn title_lines(&self, width: usize) -> Vec<DetailLine> {
        let task = self.task;
        // The mark is the list's, with the title's weight on top.
        let def = stage_in(self.stages, task.stage);
        let (mut check, title_style) = check_and_title(task, def, self.theme, self.blink);
        check.style = check.style.bold();
        let title_style = Style::new().bold().patch(title_style);
        let title = markdown_inline::inline(&task.title, self.theme);
        wrap_spans_spaced(title, width.saturating_sub(2).max(1))
            .into_iter()
            .enumerate()
            .map(|(i, (row, space))| {
                let (lead, join) = if i == 0 {
                    (check.clone(), Join::Break)
                } else {
                    (Span::raw("  "), Join::Wrap { space, indent: 2 })
                };
                let mut spans = vec![lead];
                spans.extend(title_spans(row, title_style, task.is_completed()));
                (Line::from(spans), join)
            })
            .collect()
    }

    /// The notes under their header, rendered from Markdown, or a line that says there are
    /// none; with the links in them the terminal can open, the notes going from the
    /// detail's line `first` on. With `lead`, that many blank lines above the header.
    fn notes_lines(
        &self,
        width: usize,
        first: usize,
        lead: usize,
    ) -> (Vec<DetailLine>, Vec<Hyperlink>) {
        let mut lines = Vec::with_capacity(6);
        lines.extend((0..lead).map(|_| (Line::raw(""), Join::Layout)));
        lines.extend(section_header(&fl!("tui-notes"), "", None, width, self.theme).lines);
        let notes = &self.task.notes_md;
        if notes.trim().is_empty() {
            lines.push((
                Line::styled(fl!("tui-notes-empty"), self.theme.dim()),
                Join::Break,
            ));
            return (lines, Vec::new());
        }
        let rendered = markdown_cache::render_rows(notes, width, self.theme, &self.refs);
        let row = first + lines.len();
        let links = (rendered.links.iter())
            .map(|link| link.clone().shifted(row, 0, 0))
            .collect();
        lines.extend(rendered.rows.iter().cloned());
        (lines, links)
    }
}

/// A line of the highlighted subtask or comment: with the selection bar and background,
/// padded to the full width, so the highlight reads as a row like the list's.
pub(super) fn selected_line(line: Line<'static>, width: usize, theme: Theme) -> Line<'static> {
    let pad = width.saturating_sub(line.width());
    let mut text = with_selection_bar(line.into(), theme);
    let mut line = text.lines.remove(0).style(theme.selection());
    line.push_span(Span::raw(" ".repeat(pad)));
    line
}

/// A rule across the detail, under a header.
pub(super) fn rule(width: usize, theme: Theme) -> Line<'static> {
    Line::styled("─".repeat(width), theme.dim())
}

#[cfg(test)]
mod tests {
    use super::super::row_layout::testing::task;
    use super::*;
    use crate::tui::app::select::LinkTo;
    use crate::width::pad_to_width;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn pane<'a>(task: &'a Task, subtasks: Vec<&'a Task>) -> DetailPane<'a> {
        DetailPane {
            task,
            stages: &[],
            project: "nudo".into(),
            parent: None,
            subtask_counts: (
                subtasks.iter().filter(|t| !t.is_completed()).count(),
                subtasks.len(),
            ),
            subtasks,
            highlighted: None,
            picked: None,
            reveal: false,
            refs: TaskRefs::default(),
            unloaded: Vec::new(),
            selection: None,
            anchor: None,
            scroll: 0,
            today: day("2026-10-19"),
            theme: Theme::default(),
            icons: false,
            blink: BlinkPhase::Steady,
            density: Density::Compact,
            ids: false,
            panel: PanelProps {
                focused: true,
                framed: false,
                nav: None,
            },
        }
    }

    /// A task with about 15,000 characters of notes, comments and subtasks, like a real one.
    fn heavy_task() -> (Task, Vec<Task>) {
        let mut parent = task(1, "A task with a long history", Some("2026-10-20"));
        let section = "## A section of the notes\n\nSome **bold** text, `inline code`, a [link](https://example.com/a/b) \
            and a bare URL https://example.com/path/to/something that wraps over the width of the detail, \
            with enough words to take several lines of the screen.\n\n- the first item of a list\n- the second \
            item, a longer one that wraps over more than one line of the detail\n- [ ] a task item\n\n\
            ```rust\nfn main() {\n    println!(\"hello\");\n}\n```\n\n> a quote that goes on for a while\n\n";
        parent.notes_md = section.repeat(15_000 / section.len() + 1);
        let at = parent.created_at;
        parent.comments = (0..6)
            .map(|n| nudo_core::model::Comment {
                id: nudo_core::model::CommentId::from_uuid(uuid::Uuid::from_u128(500 + n)),
                task_id: parent.id,
                body_md: section.repeat(2),
                author: "someone".into(),
                created_at: at,
                ..nudo_core::model::Comment::default()
            })
            .collect();
        let subtasks = (0..8)
            .map(|n| task(10 + n, &format!("Sub-task number {n}"), None))
            .collect();
        (parent, subtasks)
    }

    /// Measures a frame of the detail while scrolling it: `cargo test --release -p nudo-cli
    /// frame_time -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement, not a check"]
    #[expect(
        clippy::print_stderr,
        reason = "a benchmark whose output is its timing"
    )]
    fn frame_time_of_a_heavy_detail() {
        let (parent, subtasks) = heavy_task();
        let area = Rect::new(0, 0, 100, 40);
        for framed in [false, true] {
            let mut times = Vec::new();
            for frame in 0..60 {
                let mut detail = pane(&parent, subtasks.iter().collect());
                detail.scroll = frame * 3;
                detail.panel.framed = framed;
                let mut buf = Buffer::empty(area);
                let start = std::time::Instant::now();
                detail.render(area, &mut buf);
                times.push(start.elapsed());
            }
            times.sort();
            eprintln!(
                "framed={framed}: median {:?}, p90 {:?}, max {:?}",
                times[times.len() / 2],
                times[times.len() * 9 / 10],
                times[times.len() - 1]
            );
        }
    }

    fn screen(buf: &Buffer) -> Vec<String> {
        let Rect { width, height, .. } = buf.area;
        (0..height)
            .map(|y| {
                let row: String = (0..width).map(|x| buf[(x, y)].symbol()).collect();
                row.trim_end().to_string()
            })
            .collect()
    }

    #[test]
    fn the_title_mark_of_the_open_task_is_the_lists_with_the_title_bold() {
        use nudo_core::model::StageId;
        let theme = Theme::default();
        let mark = |stage: Option<StageId>, done: bool, phase: BlinkPhase| {
            let mut open = task(0xab_c100, "parent", None);
            open.stage = stage;
            open.completed_at = done.then_some(open.created_at);
            let defs: Vec<StageDef> = StageDef::MANDATORY
                .iter()
                .chain(&StageDef::TEMPLATE)
                .cloned()
                .collect();
            let mut detail = pane(&open, Vec::new());
            detail.stages = &defs;
            detail.blink = phase;
            let (line, _) = detail.title_lines(30).remove(0);
            (line.spans[0].clone(), line.spans[1].style)
        };
        let wip = Some(StageId::IN_PROGRESS);
        let on = mark(wip, false, BlinkPhase::On);
        let off = mark(wip, false, BlinkPhase::Off);
        let steady = mark(wip, false, BlinkPhase::Steady);
        assert_eq!(on.0.content, "● ");
        assert_eq!(off.0.content, "○ ");
        assert_eq!(steady.0.content, "○ ");
        let styled = theme.stage(Some(&StageDef::TEMPLATE[2])).0.bold();
        for (look, _) in [&on, &off, &steady] {
            assert_eq!(look.style, styled);
        }
        assert!(on.1.add_modifier.contains(ratatui::style::Modifier::BOLD));
        // A stage that does not blink, and no stage at all, stay `○`.
        let refinement = mark(Some(StageId::PREPARING), false, BlinkPhase::On);
        assert_eq!(refinement.0.content, "○ ");
        assert_eq!(
            refinement.0.style,
            theme.stage(Some(&StageDef::TEMPLATE[0])).0.bold()
        );
        assert_eq!(mark(None, false, BlinkPhase::On).0.content, "○ ");
        // Completed: the green `◉`, whatever the stage and the phase.
        let done = mark(wip, true, BlinkPhase::On);
        assert_eq!(done.0.content, "◉ ");
        assert_eq!(done.0.style.fg, Some(theme.success()));
    }

    #[test]
    fn the_comfortable_density_spaces_the_subtasks_like_the_list() {
        let parent = task(0xab_c100, "parent", None);
        let subs = [
            task(0xab_c101, "a", None),
            task(0xab_c102, "b", None),
            task(0xab_c103, "c", None),
        ];
        let area = Rect::new(0, 0, 40, 40);
        let draw = |highlighted: Option<usize>| {
            let mut detail = pane(&parent, subs.iter().collect());
            detail.density = Density::Comfortable;
            detail.highlighted = highlighted.map(|i| DetailItem::Subtask(subs[i].id));
            let mut buf = Buffer::empty(area);
            let map = detail.render(area, &mut buf);
            let rows = screen(&buf);
            let header = rows.iter().position(|r| r.contains("SUBTASKS")).unwrap();
            let lines = rows[header + 2..header + 9].to_vec();
            (lines, map, header)
        };
        let (lines, map, header) = draw(None);
        // It fits, so the text takes the scrollbar's column too.
        let rule = format!("  {}", "╌".repeat(37));
        assert_eq!(lines, ["", "  ○ a", &rule, "  ○ b", &rule, "  ○ c", ""]);
        let items = map.items.unwrap().lines;
        let item = |i: usize| Some(DetailItem::Subtask(subs[i].id));
        // The map starts inside the margin, a row below the screen's top. A gap belongs to
        // the subtask below it, and the line under the last one to nobody.
        assert_eq!(
            items[header + 1..header + 8],
            [item(0), item(0), item(1), item(1), item(2), item(2), None]
        );
        // The highlighted one takes half of the lines around it, as in the list.
        let (lines, map, header) = draw(Some(1));
        // Highlighted, the half line below it is its own and the next gap is the next one's.
        assert_eq!(
            map.items.unwrap().lines[header + 1..header + 8],
            [item(0), item(0), item(1), item(1), item(1), item(2), None]
        );
        // The bar sits in the margin, a blank column off the check, and the half lines
        // fill the column it left.
        let half = |h: &str| format!(" {}", h.repeat(39));
        assert_eq!(lines[2], half("▄"));
        assert_eq!(lines[3], "▐ ○ b");
        assert_eq!(lines[4], half("▀"));
        let (lines, map, header) = draw(Some(2));
        assert_eq!(lines[6], half("▀"), "below the last one too");
        assert_eq!(map.items.unwrap().lines[header + 7], item(2));
    }

    #[test]
    fn highlighting_a_comfortable_subtask_moves_nothing_and_reveals_its_half_lines() {
        let parent = task(0xab_c100, "parent", None);
        let subs: Vec<Task> = (1..=8)
            .map(|n| task(0xab_c100 + n, &format!("s{n}"), None))
            .collect();
        let draw = |area: Rect, highlighted: Option<usize>, scroll: usize| {
            let mut detail = pane(&parent, subs.iter().collect());
            detail.density = Density::Comfortable;
            detail.highlighted = highlighted.map(|i| DetailItem::Subtask(subs[i].id));
            detail.reveal = true;
            detail.scroll = scroll;
            let mut buf = Buffer::empty(area);
            let map = detail.render(area, &mut buf);
            (screen(&buf), map.scroll)
        };
        let tall = Rect::new(0, 0, 40, 60);
        let notes = |highlighted| {
            let (rows, _) = draw(tall, highlighted, 0);
            rows.iter().position(|r| r.contains("NOTES")).unwrap()
        };
        assert_eq!(notes(None), notes(Some(7)), "the last one highlighted");
        assert_eq!(notes(None), notes(Some(0)));
        // Going down a short detail, the half line below the highlight stays in sight.
        let short = Rect::new(0, 0, 30, 14);
        let mut scroll = 0;
        for i in 0..8 {
            let (rows, at) = draw(short, Some(i), scroll);
            scroll = at;
            let at = rows
                .iter()
                .position(|r| r.contains(&format!("s{}", i + 1)))
                .unwrap();
            assert!(rows[at + 1].contains('▀'), "s{}: {rows:#?}", i + 1);
        }
    }

    #[test]
    fn a_comfortable_subtask_as_tall_as_the_detail_shows_whole() {
        let parent = task(0xab_c100, "parent", None);
        let long = "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn oooo \
                    pppp qqqq rrrr ssss tttt";
        let subs = [task(0xab_c101, "a", None), task(0xab_c102, long, None)];
        let draw = |density: Density| {
            let mut detail = pane(&parent, subs.iter().collect());
            detail.density = density;
            detail.highlighted = Some(DetailItem::Subtask(subs[1].id));
            detail.reveal = true;
            let area = Rect::new(0, 0, 20, 9);
            let mut buf = Buffer::empty(area);
            detail.render(area, &mut buf);
            screen(&buf).join("\n")
        };
        for density in [Density::Compact, Density::Comfortable] {
            let rows = draw(density);
            assert!(
                rows.contains("aaaa") && rows.contains("tttt"),
                "{density:?}: {rows}"
            );
        }
    }

    #[test]
    fn the_counter_counts_every_subtask_even_if_the_listed_ones_are_filtered() {
        let parent = task(0xab_c100, "due today", Some("2026-10-19"));
        let open = task(0xab_c101, "the first", None);
        let area = Rect::new(0, 0, 40, 40);
        let mut buf = Buffer::empty(area);
        let mut shown = pane(&parent, vec![&open]);
        shown.subtask_counts = (1, 4);
        shown.render(area, &mut buf);
        let rows = screen(&buf);
        let header = rows.iter().position(|r| r.contains("SUBTASKS")).unwrap();
        assert!(rows[header].starts_with("│ SUBTASKS  1/4"), "{rows:#?}");
        assert_eq!(rows[header + 2], "  ○ the first");

        // With every subtask hidden the header stays.
        let mut buf = Buffer::empty(area);
        let mut none = pane(&parent, vec![]);
        none.subtask_counts = (1, 4);
        none.render(area, &mut buf);
        assert!(
            screen(&buf)
                .iter()
                .any(|r| r.starts_with("│ SUBTASKS  1/4"))
        );
    }

    #[test]
    fn the_counter_is_zero_when_every_subtask_is_done() {
        let parent = task(0xab_c100, "due today", Some("2026-10-19"));
        let mut done = task(0xab_c102, "the second", None);
        done.completed_at = Some("2026-10-18T12:00:00Z".parse().unwrap());
        let area = Rect::new(0, 0, 40, 40);
        let mut buf = Buffer::empty(area);
        pane(&parent, vec![&done]).render(area, &mut buf);
        assert!(
            screen(&buf)
                .iter()
                .any(|r| r.starts_with("│ SUBTASKS  0/1")),
            "{:#?}",
            screen(&buf)
        );
    }

    #[test]
    fn the_detail_lines_up_its_fields_and_counts_the_open_subtasks() {
        let parent = task(0xab_c100, "due today", Some("2026-10-19"));
        let mut done = task(0xab_c102, "the second", None);
        done.completed_at = Some("2026-10-18T12:00:00Z".parse().unwrap());
        let open = task(0xab_c101, "the first", None);
        let area = Rect::new(0, 0, 40, 40);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, vec![&open, &done]).render(area, &mut buf);
        let rows = screen(&buf);
        assert_eq!(rows[1], " ○ due today");
        let cell = |label: &str, value: &str| {
            format!("│ {}│ {value}", pad_to_width(label, LABEL_WIDTH + 1))
        };
        assert!(rows[2].starts_with("╭───────────┬"), "{rows:#?}");
        assert!(rows[3].starts_with(&cell("id", "abc100")), "{rows:#?}");
        assert!(rows[4].starts_with("├───────────┼"), "{rows:#?}");
        assert!(rows[5].starts_with(&cell("project", "nudo")));
        assert!(rows[7].starts_with(&cell("due", "Mon 19 Oct")));
        assert!(rows[11].starts_with("╰───────────┴"), "{rows:#?}");
        let header = rows.iter().position(|r| r.contains("SUBTASKS")).unwrap();
        assert!(rows[header].starts_with("│ SUBTASKS  1/2"), "{rows:#?}");
        assert_eq!(
            rows[header + 2..header + 4],
            ["  ○ the first", "  ◉ the second"]
        );
        assert_eq!(map.area, area);
        assert_eq!(map.scroll, 0);
        // Every line of the text, laid out row for row, can be selected.
        let text = map.text.expect("the text as laid out");
        // It fits: the text runs up to the right edge, over the scrollbar's column.
        assert_eq!(text.inner, Rect::new(1, 1, 39, 38));
        assert_eq!(text.rows.len(), 26, "{rows:#?}");
        assert_eq!(text.last, 0);

        // Too short for it, the text leaves the last column to the scrollbar and a blank one
        // before it.
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 12));
        let map = pane(&parent, vec![&open, &done]).render(buf.area, &mut buf);
        assert_eq!(map.text.expect("the text").inner, Rect::new(1, 1, 37, 10));
        assert!(map.scrollbar.is_some());
    }

    /// The subtask the map gives each screen row of `buf`, by its title's first word.
    fn subtask_rows(map: &DetailMap, buf: &Buffer, subtasks: &[&Task]) -> Vec<(String, String)> {
        let lines = &map.items.as_ref().expect("the items' lines").lines;
        let rows = screen(buf);
        lines
            .iter()
            .enumerate()
            .filter_map(|(i, id)| {
                let sub = subtasks
                    .iter()
                    .find(|t| Some(DetailItem::Subtask(t.id)) == *id)?;
                Some((rows[i + 1].trim().to_string(), sub.title.clone()))
            })
            .collect()
    }

    #[test]
    fn the_map_gives_every_row_of_a_subtask_its_id() {
        let parent = task(0xab_c100, "due today", None);
        let short = task(0xab_c101, "short", None);
        let long = task(
            0xab_c102,
            "a long subtask title that has to wrap over two rows",
            None,
        );
        let subtasks = [&short, &long];
        let area = Rect::new(0, 0, 40, 24);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, subtasks.to_vec()).render(area, &mut buf);
        // It scrolls: a blank column before the scrollbar.
        let inner = Rect::new(1, 1, 37, 22);
        let sub_map = map.items.as_ref().unwrap();
        assert_eq!((sub_map.area, sub_map.inner), (area, inner));
        assert_eq!(sub_map.lines.len(), 22);
        let rows = subtask_rows(&map, &buf, &subtasks);
        assert_eq!(rows.len(), 3, "{:#?}", screen(&buf));
        assert!(rows[0].0.starts_with("○ short"), "{rows:#?}");
        assert!(rows[1].0.starts_with("○ a long"), "{rows:#?}");
        // Every wrapped row of a title is that subtask's.
        assert_eq!(rows[1].1, long.title);
        assert_eq!(rows[2].1, long.title);
        // Not the header, the rule or the notes.
        let first = sub_map.lines.iter().position(Option::is_some).unwrap();
        assert!(screen(&buf)[first + 1].contains("short"));
        assert_eq!(sub_map.lines[first - 1], None);

        // Scrolled, the lines follow what is on screen.
        let mut buf = Buffer::empty(area);
        let mut scrolled = pane(&parent, subtasks.to_vec());
        scrolled.scroll = 3;
        let map = scrolled.render(area, &mut buf);
        assert_eq!(map.scroll, 3);
        let rows = subtask_rows(&map, &buf, &subtasks);
        assert_eq!(rows.len(), 3);
        assert!(rows[0].0.starts_with("○ short"), "{rows:#?}");
        let first_scrolled = map.items.unwrap().lines.iter().position(Option::is_some);
        assert_eq!(first_scrolled, Some(first - 3));
    }

    #[test]
    fn a_subtasks_labels_are_under_its_title_and_map_to_it() {
        let parent = task(0xab_c100, "due today", None);
        let mut sub = task(0xab_c101, "short", None);
        sub.labels = vec![nudo_core::model::Label {
            id: nudo_core::model::LabelId::now_v7(),
            project_id: sub.project_id,
            name: "waiting".into(),
            color: "c5def5".parse().unwrap(),
            description: String::new(),
        }];
        let subtasks = [&sub];
        let area = Rect::new(0, 0, 40, 30);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, subtasks.to_vec()).render(area, &mut buf);
        let rows = subtask_rows(&map, &buf, &subtasks);
        assert_eq!(rows.len(), 2, "{:#?}", screen(&buf));
        assert!(rows[0].0.starts_with("○ short"), "{rows:#?}");
        assert!(rows[1].0.starts_with("waiting"), "{rows:#?}");
        let at = screen(&buf).iter().position(|r| r.contains("waiting"));
        // Lined up with the title (the detail's margin, the selection bar's column and the
        // check), the pill starting a column before its name.
        assert!(screen(&buf)[at.unwrap()].starts_with("     waiting"));
        // A subtask's pill is not one to click off.
        assert_eq!(map.labels, Vec::<(Rect, String)>::new());
    }

    /// A subtask with notes, a comment and a remote.
    fn marked_subtask(title: &str) -> Task {
        use nudo_core::model::{Comment, CommentId, LinkId, LinkKind, LinkState, TaskLink};
        use uuid::Uuid;
        let mut sub = task(0xab_c101, title, None);
        sub.notes_md = "notes".into();
        sub.comments = vec![Comment {
            id: CommentId::from_uuid(Uuid::from_u128(1)),
            task_id: sub.id,
            body_md: "c".into(),
            author: String::new(),
            created_at: sub.created_at,
            ..Comment::default()
        }];
        sub.links = vec![TaskLink {
            id: LinkId::from_uuid(Uuid::from_u128(1)),
            source: "github:github.com/xleon/nudo".into(),
            kind: LinkKind::Issue,
            remote_id: "1".into(),
            url: "https://github.com/xleon/nudo/issues/1".into(),
            title: "Remote".into(),
            state: LinkState::Open,
            name: String::new(),
        }];
        sub
    }

    #[test]
    fn a_subtask_shows_its_marks_after_its_title() {
        let parent = task(0xab_c100, "due today", None);
        let sub = marked_subtask("short");
        let subtasks = [&sub];
        let area = Rect::new(0, 0, 40, 30);
        for (icons, marks) in [
            (false, " ≡ ❝"),
            (true, " \u{eb26} \u{a0}\u{eac7} \u{a0}\u{e725} "),
        ] {
            let mut buf = Buffer::empty(area);
            let mut pane = pane(&parent, subtasks.to_vec());
            pane.icons = icons;
            let map = pane.render(area, &mut buf);
            let rows = subtask_rows(&map, &buf, &subtasks);
            assert_eq!(rows.len(), 1, "{:#?}", screen(&buf));
            assert!(
                rows[0]
                    .0
                    .starts_with(&format!("○ short{}", marks.trim_end())),
                "{rows:#?}"
            );
        }
    }

    #[test]
    fn a_subtasks_marks_follow_the_last_line_of_a_long_title() {
        let parent = task(0xab_c100, "due today", None);
        let sub = marked_subtask("a title long enough to wrap onto a second line of the detail");
        let subtasks = [&sub];
        let area = Rect::new(0, 0, 40, 30);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, subtasks.to_vec()).render(area, &mut buf);
        let rows = subtask_rows(&map, &buf, &subtasks);
        assert!(rows.len() >= 2, "{:#?}", screen(&buf));
        let (last, others) = rows.split_last().unwrap();
        assert!(last.0.contains(" ≡ ❝"), "{rows:#?}");
        assert!(others.iter().all(|r| !r.0.contains('≡')), "{rows:#?}");
    }

    #[test]
    fn a_subtasks_marks_are_bright_when_open_and_dimmed_when_done() {
        let parent = task(0xab_c100, "due today", None);
        let theme = Theme::default();
        let area = Rect::new(0, 0, 40, 30);
        let open = marked_subtask("short");
        let mut done = open.clone();
        done.completed_at = Some(done.created_at);
        for (sub, style) in [
            (&open, Style::new().fg(theme.bright_text())),
            (&done, theme.dim()),
        ] {
            let subtasks = [sub];
            let mut buf = Buffer::empty(area);
            pane(&parent, subtasks.to_vec()).render(area, &mut buf);
            let y = screen(&buf).iter().position(|r| r.contains('≡')).unwrap();
            let x = screen(&buf)[y].chars().position(|c| c == '≡').unwrap();
            let cell = &buf[(u16::try_from(x).unwrap(), u16::try_from(y).unwrap())];
            assert_eq!(cell.fg, style.fg.unwrap());
        }
    }

    #[test]
    fn a_subtask_without_notes_comments_or_remotes_has_no_marks() {
        let parent = task(0xab_c100, "due today", None);
        let sub = task(0xab_c101, "short", None);
        let subtasks = [&sub];
        let area = Rect::new(0, 0, 40, 30);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, subtasks.to_vec()).render(area, &mut buf);
        let rows = subtask_rows(&map, &buf, &subtasks);
        assert!(rows[0].0.starts_with("○ short"), "{rows:#?}");
        assert!(!rows[0].0.contains('≡') && !rows[0].0.contains('❝'));
    }

    #[test]
    fn the_highlighted_subtask_keeps_its_marks() {
        let parent = task(0xab_c100, "due today", None);
        let sub = marked_subtask("short");
        let subtasks = [&sub];
        let area = Rect::new(0, 0, 40, 30);
        let mut buf = Buffer::empty(area);
        let mut pane = pane(&parent, subtasks.to_vec());
        pane.highlighted = Some(DetailItem::Subtask(sub.id));
        let map = pane.render(area, &mut buf);
        let rows = subtask_rows(&map, &buf, &subtasks);
        assert_eq!(rows.len(), 1, "{:#?}", screen(&buf));
        assert!(rows[0].0.contains("short ≡ ❝"), "{rows:#?}");
    }

    #[test]
    fn a_subtask_shows_its_short_id_when_they_are_shown() {
        let parent = task(0xab_c100, "parent", None);
        let sub = task(0xab_c101, "a subtask", None);
        let area = Rect::new(0, 0, 40, 30);
        let mut buf = Buffer::empty(area);
        let mut pane = pane(&parent, vec![&sub]);
        pane.ids = true;
        let map = pane.render(area, &mut buf);
        let rows = screen(&buf);
        assert!(
            rows.iter().any(|r| r.contains("[abc101] a subtask")),
            "{rows:#?}"
        );
        // The subtask is still the one the map gives its lines to.
        let items = map.items.unwrap().lines;
        assert!(
            items.contains(&Some(DetailItem::Subtask(sub.id))),
            "{items:?}"
        );
    }

    #[test]
    fn a_detail_too_narrow_for_its_labels_has_no_subtasks_to_click() {
        let parent = task(0xab_c100, "due today", None);
        let sub = task(0xab_c101, "short", None);
        let area = Rect::new(0, 0, 8, 30);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, vec![&sub]).render(area, &mut buf);
        assert!(map.text.is_none());
        assert!(map.items.is_none());
    }

    /// The detail of `child`, whose parent is `parent`, in an area `width` columns wide.
    fn with_parent(parent: &Task, child: &Task, width: u16) -> (DetailMap, Buffer) {
        let area = Rect::new(0, 0, width, 30);
        let mut buf = Buffer::empty(area);
        let mut pane = pane(child, vec![]);
        pane.parent = Some(parent);
        let map = pane.render(area, &mut buf);
        (map, buf)
    }

    #[test]
    fn the_parent_field_shows_the_parents_short_id_before_its_title() {
        let parent = task(0xab_c100, "parent title", None);
        let child = task(0xab_c101, "a subtask", None);
        // The id shows whether the ids are shown or not.
        for ids in [false, true] {
            let area = Rect::new(0, 0, 40, 30);
            let mut buf = Buffer::empty(area);
            let mut pane = pane(&child, vec![]);
            pane.parent = Some(&parent);
            pane.ids = ids;
            pane.render(area, &mut buf);
            let rows = screen(&buf);
            assert!(
                rows.iter().any(|r| r.contains("[abc100] parent title")),
                "{ids}: {rows:#?}"
            );
        }
    }

    #[test]
    fn the_parents_short_id_is_a_link_to_it() {
        let parent = task(0xab_c100, "parent title", None);
        let child = task(0xab_c101, "a subtask", None);
        let (map, _) = with_parent(&parent, &child, 40);
        let text = map.text.expect("the text as laid out");
        let to: Vec<&LinkTo> = text.links.iter().map(|l| &l.to).collect();
        assert_eq!(
            to,
            [&LinkTo::Task(parent.id)],
            "the parent, and nothing else"
        );
        let piece = text.links[0].first();
        assert_eq!(piece.to - piece.from, 6, "the id alone");
        let row = &text.rows[piece.row];
        let cell = |col: usize| row.symbol_at(col);
        assert_eq!(
            cell(piece.from - 1),
            Some("["),
            "the bracket is not the link"
        );
        assert_eq!(cell(piece.to), Some("]"), "nor the one after it");
        assert_eq!(cell(piece.to + 1), Some(" "), "nor the space after it");
    }

    #[test]
    fn a_parent_field_that_wraps_keeps_its_id_whole_and_a_link() {
        let parent = task(0xab_c100, "a parent title long enough to wrap", None);
        let child = task(0xab_c101, "a subtask", None);
        let (map, buf) = with_parent(&parent, &child, 40);
        let rows = screen(&buf);
        assert!(rows.iter().any(|r| r.contains("[abc100]")), "{rows:#?}");
        assert!(
            !rows.iter().any(|r| r.contains("[ abc100")),
            "no space inside the brackets: {rows:#?}"
        );
        let text = map.text.expect("the text as laid out");
        let to: Vec<&LinkTo> = text.links.iter().map(|l| &l.to).collect();
        assert_eq!(to, [&LinkTo::Task(parent.id)]);
    }

    #[test]
    fn a_parent_that_wraps_continues_under_its_id() {
        let parent = task(0xab_c100, "a parent title long enough to wrap", None);
        let child = task(0xab_c101, "a subtask", None);
        let (_, buf) = with_parent(&parent, &child, 40);
        let rows = screen(&buf);
        let first = rows.iter().position(|r| r.contains("[abc100]")).unwrap();
        let col = rows[first].find('[').unwrap();
        let next: Vec<char> = rows[first + 1].chars().collect();
        let start = rows[first][..col].chars().count();
        assert!(next[start] != ' ', "{rows:#?}");
        assert!(next[start - 1] == ' ', "{rows:#?}");
    }
}
