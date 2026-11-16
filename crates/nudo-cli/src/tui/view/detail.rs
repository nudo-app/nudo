//! The open task: its title, its fields, its subtasks, its notes and its comments, scrolled,
//! with the text selected with the mouse and the chosen link shown reversed.

use std::borrow::Cow;

use chrono::{Local, NaiveDate};
use nudo_core::model::Task;
use ratatui::buffer::Buffer;
use ratatui::layout::{Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};

use super::detail_comments::{self, ButtonSpot, CommentsProps, LaidComments};
use super::detail_fields::{date_value, field_lines};
use super::detail_labels::{self, LabelSpot};
use super::detail_links::{self, links_in};
use super::detail_remotes::remote_lines;
use super::hyperlink::{self, Hyperlink};
use super::panel::{PanelProps, PanelScrollbar, button_on_top, panel};
use super::task_row::{check_and_title, title_spans};
use crate::tui::app::DetailItem;
use crate::tui::app::frame_map::{Nav, PanelMap, PanelScroll, ScrollPanel};
use crate::tui::app::select::{DetailText, Selection, TextRow};
use crate::tui::components::with_selection_bar;
use crate::tui::shared::links::TaskRefs;
use crate::tui::shared::text::{Join, to_u16, wrap_spans_spaced};
use crate::tui::shared::theme::Theme;
use crate::tui::view::{markdown, markdown_inline};

/// Width of a field's label column in the task detail.
pub(in crate::tui) const LABEL_WIDTH: usize = 9;

/// The open task and what the detail shows of it.
pub(in crate::tui) struct DetailPane<'a> {
    pub task: &'a Task,
    /// The name of its project.
    pub project: Cow<'a, str>,
    /// Its parent, when it is a subtask of a task that is there.
    pub parent: Option<&'a Task>,
    /// Its subtasks, in the order the detail lists them.
    pub subtasks: Vec<&'a Task>,
    /// The subtask, the comment or the link the keys act on.
    pub highlighted: Option<DetailItem>,
    /// The highlight has just moved to a comment or a link: scroll it into sight.
    pub reveal: bool,
    /// The short ids in its notes and comments that name another task, drawn as links.
    pub refs: TaskRefs,
    /// Text dragged over with the mouse in it.
    pub selection: Option<&'a Selection>,
    /// First visible line, as the state has it.
    pub scroll: usize,
    /// The client's today, which its dates are relative to.
    pub today: NaiveDate,
    pub theme: Theme,
    pub icons: bool,
    pub panel: PanelProps,
}

/// Where the detail drew the task, and how far it scrolled it.
pub(in crate::tui) struct DetailMap {
    /// The whole panel, its frame included.
    pub area: Rect,
    /// First visible line, capped at the last screenful.
    pub scroll: usize,
    /// The text as laid out, to select it; `None` when it could not be laid out row for
    /// row.
    pub text: Option<DetailText>,
    /// The subtask or the comment each visible line shows, to click it; `None` when the
    /// text could not be laid out row for row.
    pub items: Option<PanelMap<DetailItem>>,
    /// Where each label's pill is, with its name, to click it off the task.
    pub labels: Vec<(Rect, String)>,
    /// Where the button that adds a comment is.
    pub comment_button: Option<Rect>,
    pub nav: Option<(Rect, Nav)>,
    /// Its scrollbar, when the text does not fit.
    pub scrollbar: Option<PanelScroll>,
}

/// A line of the detail, with how it follows the one above, for copying a selection.
type DetailLine = (Line<'static>, Join);

/// The detail laid out: its lines, the subtask or comment each one shows, if any, where the
/// labels' pills are, where the button that adds a comment is and where the links the
/// terminal can open are.
struct Laid {
    lines: Vec<DetailLine>,
    items: Vec<Option<DetailItem>>,
    labels: Vec<LabelSpot>,
    button: Option<ButtonSpot>,
    hyperlinks: Vec<Hyperlink>,
}

impl DetailPane<'_> {
    /// Draws the task in `area`. Beside another panel it has a frame; alone, it needs none.
    /// With a button, its first row inside the frame is for it.
    pub(in crate::tui) fn render(self, area: Rect, buf: &mut Buffer) -> DetailMap {
        let PanelProps {
            focused, framed, ..
        } = self.panel;
        let (nav, inner) = if framed {
            let content = panel(area, buf, focused, self.theme);
            let (nav, content) =
                button_on_top(content, self.panel.nav, self.icons, buf, self.theme);
            (nav, content.inner(Margin::new(1, 0)))
        } else {
            (None, area.inner(Margin::new(1, 1)))
        };
        let Laid {
            lines,
            items: ids,
            labels,
            button,
            hyperlinks,
        } = self.lines(inner.width as usize);
        let links = links_in(
            &lines,
            &self.refs,
            &hyperlinks,
            self.theme.markdown().task_link,
        );
        let rows: Vec<TextRow> = lines
            .iter()
            .map(|(line, join)| TextRow::new(line, *join))
            .collect();
        let paragraph = Paragraph::new(lines.into_iter().map(|(line, _)| line).collect::<Vec<_>>())
            .wrap(Wrap { trim: false });
        let total = paragraph.line_count(inner.width);
        let last = total.saturating_sub(inner.height as usize);
        let height = usize::from(inner.height);
        let chosen = match self.highlighted {
            Some(DetailItem::Link(at)) => links.get(at).cloned(),
            _ => None,
        };
        let scroll = match (self.highlighted, &chosen) {
            (Some(item @ (DetailItem::Comment(_) | DetailItem::Subtask(_))), _) if self.reveal => {
                detail_comments::reveal(self.scroll, &ids, item, height)
            }
            (_, Some(link)) if self.reveal => detail_links::reveal(self.scroll, link, height),
            _ => self.scroll,
        }
        .min(last);
        paragraph.scroll((to_u16(scroll), 0)).render(inner, buf);
        // Every line is laid out to fit already; one the paragraph wraps again (only in a
        // detail too narrow for a field's label) would put the rows out of step with the
        // screen, so then nothing can be selected or clicked.
        let in_step = total == rows.len();
        let comment_button = button
            .filter(|_| in_step)
            .and_then(|button| button.on_screen(inner, scroll));
        let items = in_step.then(|| PanelMap {
            area,
            inner,
            lines: ids.into_iter().skip(scroll).take(height).collect(),
        });
        let labels = if in_step {
            detail_labels::on_screen(labels, inner, scroll)
        } else {
            Vec::new()
        };
        let text = in_step.then(|| {
            self.highlight_selection(inner, scroll, &rows, buf);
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
            text,
            items,
            labels,
            comment_button,
            nav,
            scrollbar,
        }
    }

    /// Every line of the detail, `width` columns wide: the title, its labels and a rule, the
    /// fields, the subtasks if it has any, the notes and the comments.
    fn lines(&self, width: usize) -> Laid {
        let mut lines = self.title_lines(width);
        let (label_lines, labels) =
            detail_labels::label_lines(self.task, self.theme, self.icons, width, lines.len());
        lines.extend(label_lines);
        lines.push((rule(width, self.theme), Join::Break));
        lines.extend(self.fields(width));
        let (remotes, mut hyperlinks) = remote_lines(self.task, width, lines.len(), self.theme);
        lines.extend(remotes);
        let mut ids = vec![None; lines.len()];
        if !self.subtasks.is_empty() {
            let (sub_lines, sub_ids): (Vec<_>, Vec<_>) =
                self.subtask_lines(width).into_iter().unzip();
            lines.extend(sub_lines);
            ids.extend(sub_ids);
        }
        let (notes, note_links) = self.notes_lines(width, lines.len());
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
            refs: &self.refs,
        };
        let LaidComments {
            lines: comment_lines,
            button,
            links,
        } = detail_comments::comment_lines(&comments, width, rule(width, self.theme), lines.len());
        let (comment_lines, comment_ids): (Vec<_>, Vec<_>) = comment_lines.into_iter().unzip();
        lines.extend(comment_lines);
        ids.extend(comment_ids);
        let earlier_links = hyperlink::count(&hyperlinks);
        hyperlinks.extend(links.into_iter().map(|l| l.shifted(0, 0, earlier_links)));
        Laid {
            lines,
            items: ids,
            labels,
            button,
            hyperlinks,
        }
    }

    /// The title with its check, wrapped under itself.
    fn title_lines(&self, width: usize) -> Vec<DetailLine> {
        let task = self.task;
        let (check, title_style) = if task.is_completed() {
            (
                Span::styled("✓ ", Style::new().fg(self.theme.success()).bold()),
                Style::new().bold().fg(self.theme.dim_color()),
            )
        } else {
            (Span::styled("○ ", Style::new().bold()), Style::new().bold())
        };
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

    /// The id, the project, the parent, the due date and when it was created and done.
    fn fields(&self, width: usize) -> Vec<DetailLine> {
        let task = self.task;
        let today = self.today;
        let field = |label: String, value: Vec<Span<'static>>| {
            field_lines(&label, value, width, self.theme)
        };
        let mut lines = field(
            fl!("tui-field-id"),
            vec![Span::styled(task.short_id(), self.theme.dim())],
        );
        lines.extend(field(
            fl!("tui-field-project"),
            vec![Span::styled(
                self.project.to_string(),
                Style::new().fg(self.theme.accent()),
            )],
        ));
        if let Some(parent) = self.parent {
            lines.extend(field(
                fl!("tui-field-parent"),
                markdown_inline::inline(&parent.title, self.theme),
            ));
        }
        if let Some(due) = task.due_date {
            let style = match (task.is_completed(), due.cmp(&today)) {
                (true, _) => Style::new(),
                (false, std::cmp::Ordering::Less) => Style::new().fg(self.theme.danger()),
                (false, std::cmp::Ordering::Equal) => Style::new().fg(self.theme.warning()),
                (false, std::cmp::Ordering::Greater) => Style::new(),
            };
            lines.extend(field(
                fl!("tui-field-due"),
                date_value(due, today, style, self.theme),
            ));
        }
        let created = task.created_at.with_timezone(&Local).date_naive();
        lines.extend(field(
            fl!("tui-field-created"),
            date_value(created, today, Style::new(), self.theme),
        ));
        if let Some(done) = task.completed_at {
            let done = done.with_timezone(&Local).date_naive();
            lines.extend(field(
                fl!("tui-field-done"),
                date_value(
                    done,
                    today,
                    Style::new().fg(self.theme.success()),
                    self.theme,
                ),
            ));
        }
        lines
    }

    /// The subtasks under a header that counts the done ones, the highlighted one marked
    /// like a selected row of the list. Each line comes with the subtask it shows, if any:
    /// every row of a wrapped title and of its labels has it.
    fn subtask_lines(&self, width: usize) -> Vec<(DetailLine, Option<DetailItem>)> {
        let done = self.subtasks.iter().filter(|t| t.is_completed()).count();
        let mut lines = vec![
            ((Line::raw(""), Join::Break), None),
            (
                (
                    Line::from(vec![
                        Span::styled(fl!("tui-subtasks"), Style::new().bold()),
                        Span::styled(
                            format!("  {done}/{}", self.subtasks.len()),
                            self.theme.dim(),
                        ),
                    ]),
                    Join::Break,
                ),
                None,
            ),
            ((rule(width, self.theme), Join::Break), None),
        ];
        for sub in &self.subtasks {
            lines.extend(self.subtask_rows(sub, width));
        }
        lines
    }

    /// A subtask's title, wrapped after its check, and its labels' pills under it, every
    /// line with the subtask; all marked when it is the highlighted one.
    fn subtask_rows(&self, sub: &Task, width: usize) -> Vec<(DetailLine, Option<DetailItem>)> {
        let item = Some(DetailItem::Subtask(sub.id));
        let selected = self.highlighted == item;
        let (check, title_style) = check_and_title(sub, self.theme);
        let title = markdown_inline::inline(&sub.title, self.theme);
        let title_rows = wrap_spans_spaced(title, width.saturating_sub(3).max(1))
            .into_iter()
            .enumerate()
            .map(|(i, (row, space))| {
                let (lead, join) = if i == 0 {
                    (check.clone(), Join::Break)
                } else {
                    (Span::raw("  "), Join::Wrap { space, indent: 3 })
                };
                // The first column is left for the selection bar.
                let mut spans = vec![Span::raw(" "), lead];
                let faded = selected || sub.is_completed();
                spans.extend(title_spans(row, title_style, faded));
                (Line::from(spans), join)
            });
        let labels = detail_labels::subtask_label_lines(sub, self.theme, self.icons, width);
        title_rows
            .chain(labels)
            .map(|(line, join)| {
                let line = if selected {
                    selected_line(line, width, self.theme)
                } else {
                    line
                };
                ((line, join), item)
            })
            .collect()
    }

    /// The notes under their header, rendered from Markdown, or a line that says there are
    /// none; with the links in them the terminal can open, the notes going from the
    /// detail's line `first` on.
    fn notes_lines(&self, width: usize, first: usize) -> (Vec<DetailLine>, Vec<Hyperlink>) {
        let mut lines = vec![
            (Line::raw(""), Join::Break),
            (
                Line::styled(fl!("tui-notes"), Style::new().bold()),
                Join::Break,
            ),
            (rule(width, self.theme), Join::Break),
        ];
        let notes = &self.task.notes_md;
        if notes.trim().is_empty() {
            lines.push((
                Line::styled(fl!("tui-notes-empty"), self.theme.dim()),
                Join::Break,
            ));
            return (lines, Vec::new());
        }
        let rendered = markdown::render_rows(notes, width, self.theme, &self.refs);
        let row = first + lines.len();
        let links = (rendered.links.into_iter())
            .map(|link| link.shifted(row, 0, 0))
            .collect();
        lines.extend(rendered.rows);
        (lines, links)
    }

    /// Shows the text selected in the detail reversed, up to the end of each row's text. A
    /// selection made at another width means nothing once the text is laid out again.
    fn highlight_selection(&self, inner: Rect, scroll: usize, rows: &[TextRow], buf: &mut Buffer) {
        let Some(selection) = self.selection.filter(|s| s.width == inner.width) else {
            return;
        };
        for y in 0..inner.height {
            let row = scroll + usize::from(y);
            let (Some(text), Some((from, to))) = (rows.get(row), selection.columns(row)) else {
                continue;
            };
            let end = to.min(text.width().saturating_sub(1));
            if text.width() == 0 || from > end {
                continue;
            }
            for col in from..=end.min(usize::from(inner.width) - 1) {
                let cell = &mut buf[(inner.x + to_u16(col), inner.y + y)];
                cell.set_style(cell.style().add_modifier(Modifier::REVERSED));
            }
        }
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
fn rule(width: usize, theme: Theme) -> Line<'static> {
    Line::styled("─".repeat(width), theme.dim())
}

#[cfg(test)]
mod tests {
    use super::super::row_layout::testing::task;
    use super::*;
    use crate::width::pad_to_width;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn pane<'a>(task: &'a Task, subtasks: Vec<&'a Task>) -> DetailPane<'a> {
        DetailPane {
            task,
            project: "nudo".into(),
            parent: None,
            subtasks,
            highlighted: None,
            reveal: false,
            refs: TaskRefs::default(),
            selection: None,
            scroll: 0,
            today: day("2026-10-19"),
            theme: Theme::default(),
            icons: false,
            panel: PanelProps {
                focused: true,
                framed: false,
                nav: None,
            },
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
    fn the_detail_lines_up_its_fields_and_counts_the_done_subtasks() {
        let parent = task(0xab_c100, "due today", Some("2026-10-19"));
        let mut done = task(0xab_c102, "the second", None);
        done.completed_at = Some("2026-10-18T12:00:00Z".parse().unwrap());
        let open = task(0xab_c101, "the first", None);
        let area = Rect::new(0, 0, 40, 20);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, vec![&open, &done]).render(area, &mut buf);
        let rows = screen(&buf);
        assert_eq!(rows[1], " ○ due today");
        let label = |label: &str| format!(" {}", pad_to_width(label, LABEL_WIDTH));
        assert!(
            rows[3].starts_with(&format!("{}abc100", label("id"))),
            "{rows:#?}"
        );
        assert!(rows[4].starts_with(&format!("{}nudo", label("project"))));
        assert!(rows[5].starts_with(&format!("{}Mon 19 Oct", label("due"))));
        assert_eq!(rows[8], " Subtasks  1/2");
        assert_eq!(rows[10..12], ["  ○ the first", "  ✓ the second"]);
        assert_eq!(map.area, area);
        assert_eq!(map.scroll, 0);
        // Every line of the text, laid out row for row, can be selected.
        let text = map.text.expect("the text as laid out");
        assert_eq!(text.inner, Rect::new(1, 1, 38, 18));
        assert_eq!(text.rows.len(), 18, "{rows:#?}");
        assert_eq!(text.last, 0);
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
        let area = Rect::new(0, 0, 40, 14);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, subtasks.to_vec()).render(area, &mut buf);
        let inner = Rect::new(1, 1, 38, 12);
        let sub_map = map.items.as_ref().unwrap();
        assert_eq!((sub_map.area, sub_map.inner), (area, inner));
        assert_eq!(sub_map.lines.len(), 12);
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
        let area = Rect::new(0, 0, 40, 16);
        let mut buf = Buffer::empty(area);
        let map = pane(&parent, subtasks.to_vec()).render(area, &mut buf);
        let rows = subtask_rows(&map, &buf, &subtasks);
        assert_eq!(rows.len(), 2, "{:#?}", screen(&buf));
        assert!(rows[0].0.starts_with("○ short"), "{rows:#?}");
        assert!(rows[1].0.starts_with("waiting "), "{rows:#?}");
        let at = screen(&buf).iter().position(|r| r.contains("waiting"));
        // Lined up with the title (the detail's margin, the selection bar's column and the
        // check), the pill starting a column before its name.
        assert!(screen(&buf)[at.unwrap()].starts_with("     waiting "));
        // A subtask's pill is not one to click off.
        assert_eq!(map.labels, Vec::<(Rect, String)>::new());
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
}
