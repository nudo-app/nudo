//! The mouse on the open task, for [`super::mouse`]: its clicks, the text selected by
//! dragging and the links followed by letting go.

use ratatui::crossterm::event::KeyModifiers;
use ratatui::layout::Position;

use super::mouse::Click;
use super::mouse_list;
use crate::tui::app::frame_map::{DetailDrawn, FrameMap};
use crate::tui::app::select::{DetailLines, LinkTo, Point, Selection, TextPanel};
use crate::tui::app::{App, ClickTarget, DetailItem, Focus};
use crate::tui::shared::effect::Effect;

/// A press anywhere but on the highlighted comment, dependency or subtask of the open task
/// takes the highlight off it; one on another comment or subtask then highlights that.
pub(super) fn let_go_of_the_highlight(app: &mut App, map: &FrameMap, at: Position) {
    let open = app.detail().task();
    let under = (open.and_then(|id| map.items_of(id))).and_then(|items| items.line_at(at));
    match app.detail().item() {
        Some(
            item @ (DetailItem::Comment(_)
            | DetailItem::Dependency { .. }
            | DetailItem::CommentButton),
        ) if under != Some(item) => {
            app.highlight_item(None);
        }
        // A press on a task link keeps the subtask until the release: if it follows the
        // link, going back highlights the subtask again; if not, `release` lets go of it.
        Some(item @ DetailItem::Subtask(_))
            if under != Some(item) && !on_task_link(app, map, at) =>
        {
            app.highlight_subtask(None);
        }
        _ => {}
    }
}

/// Whether `at` is on a link to a task in the open task's text.
fn on_task_link(app: &App, map: &FrameMap, at: Position) -> bool {
    (app.detail().task())
        .and_then(|id| map.text_of(id))
        .and_then(|text| Some((text, text_point(app, text, at)?)))
        .is_some_and(|(text, point)| matches!(text.link_at(point), Some(LinkTo::Task(_))))
}

/// Takes the highlight off a subtask of the open task, if one has it.
fn let_go_of_the_subtask(app: &mut App) {
    if matches!(app.detail().item(), Some(DetailItem::Subtask(_))) {
        app.highlight_subtask(None);
    }
}

/// A click on a label's pill in the open task takes that label off it, which `u` puts
/// back. As any click on the open task, it moves the focus there.
pub(super) fn remove_label(app: &mut App, drawn: &DetailDrawn, at: Position) -> Option<Effect> {
    let (_, name) = (drawn.labels.iter()).find(|(area, _)| area.contains(at))?;
    let id = app.detail().task()?;
    app.set_focus(Focus::Detail);
    Some(Effect::set_labels(app, id, Vec::new(), vec![name.clone()]))
}

/// A second click in time on the cell of a subtask's first one opens that subtask, however
/// the panels moved in between: the first may have closed those on the right of its own.
/// Whether the click was that.
pub(super) fn second_click_on_a_subtask(app: &mut App, click: Click) -> bool {
    let Click { at, now, last } = click;
    let Some((_, target @ ClickTarget::Subtask { of, id, cell })) = last else {
        return false;
    };
    if cell != at || !App::is_double_click(target, now, last) {
        return false;
    }
    app.enter_panel(of);
    app.highlight_subtask(Some(id));
    super::detail::open_highlighted_subtask(app);
    true
}

/// A click on the open task at `now`, `last` being the click before it, moves the focus
/// there. On a subtask it highlights it, as `↑`/`↓` do, and a double click opens it, as
/// `→` does; a third click starts over. On a comment it highlights it, and on a button of
/// the comments it does what the button says (`press_button`), without starting a text
/// selection. On its text, a click that opens nothing marks where a drag would start
/// selecting, and a double click selects the word under it.
pub(super) fn press_detail(app: &mut App, drawn: &DetailDrawn, click: Click) -> Option<Effect> {
    let Click { at, now, last } = click;
    let task = app.detail().task()?;
    app.set_focus(Focus::Detail);
    if let Some((_, button)) = drawn.buttons.iter().find(|(area, _)| area.contains(at)) {
        return super::detail::press_button(app, task, *button);
    }
    let item = drawn.items.as_ref().and_then(|s| s.line_at(at));
    if let Some(item @ (DetailItem::Comment(_) | DetailItem::Dependency { .. })) = item {
        app.highlight_clicked(item);
    }
    let subtask = match item {
        Some(DetailItem::Subtask(id)) => Some(id),
        _ => None,
    };
    if let Some(id) = subtask {
        app.choose_item(Some(DetailItem::Subtask(id)));
        // A second click on another line of the same subtask makes a double one too.
        let again = last.filter(|(_, target)| {
            matches!(target, ClickTarget::Subtask { id: clicked, .. } if *clicked == id)
        });
        if again.is_some_and(|(_, target)| App::is_double_click(target, now, again)) {
            super::detail::open_highlighted_subtask(app);
            return None;
        }
        let target = ClickTarget::Subtask {
            of: task,
            id,
            cell: at,
        };
        app.remember_click(target, now);
    }
    let text = drawn.text.as_deref();
    let text = text.filter(|text| text.inner.contains(at))?;
    let point = detail_point(app, text, at)?;
    if subtask.is_some() {
        // The subtask's click stays the one remembered.
        select_from(app, text, (point, point), false);
    } else {
        press_text(app, text, point, click);
    }
    None
}

/// A press at `point` of the open task's text (`at` on screen), at `now` with `last` the
/// click before it, marks where a drag would start selecting. A double click selects the
/// word there instead, as a drag over it would, so that letting go copies it; a third
/// click starts over.
fn press_text(app: &mut App, text: &DetailLines, point: Point, click: Click) {
    let Click { at, now, last } = click;
    let target = ClickTarget::Text {
        task: text.task,
        at: point,
    };
    // Below the last row, `point` stands for it, but the click is on no text.
    let on_text = app
        .detail_scroll_of(text.task)
        .is_some_and(|scroll| scroll + usize::from(at.y - text.inner.y) == point.row);
    let word = (on_text && App::is_double_click(target, now, last))
        .then(|| text.text().word_at(point))
        .flatten();
    match word {
        Some(range) => select_from(app, text, range, true),
        None => {
            select_from(app, text, (point, point), false);
            app.remember_click(target, now);
        }
    }
}

/// Starts a selection of the open task's text from `anchor` to `head` with the button
/// down; `dragged` when it already covers them.
fn select_from(app: &mut App, text: &DetailLines, (anchor, head): (Point, Point), dragged: bool) {
    app.select_text(Selection {
        panel: TextPanel::Detail,
        task: text.task,
        width: text.inner.width,
        anchor,
        head,
        dragged,
        held: true,
    });
}

/// Dragging with the button down after a press on the open task's text selects up to the
/// pointer.
pub(super) fn select_to(app: &mut App, map: &FrameMap, at: Position) {
    let selected = app.text_selection();
    let Some(selection) = selected.filter(|s| s.held && s.panel == TextPanel::Detail) else {
        return;
    };
    let Some(text) = map.text_of(selection.task) else {
        return;
    };
    if let Some(head) = detail_point(app, text, at) {
        app.select_text(Selection {
            head,
            dragged: true,
            ..selection
        });
    }
}

/// Letting go of the button at `at`, with `modifiers` held, ends the selection. Text
/// dragged over is copied, with a notice in the footer, and stays marked while its panel
/// keeps its width, which may change as the row settles; a click alone
/// selects nothing, and follows the link under it, if any. A web, mail or file link only
/// opens with no modifier held: with one, the click is the terminal's, which opens the
/// link itself. A subtask kept highlighted by a press on a task link is let go of unless
/// the release follows that link.
pub(super) fn release(
    app: &mut App,
    map: &FrameMap,
    at: Position,
    modifiers: KeyModifiers,
) -> Option<Effect> {
    let selection = app.text_selection().filter(|s| s.held);
    app.clear_text_selection();
    let selection = selection?;
    if selection.panel == TextPanel::List {
        mouse_list::release_in_list(app, map, selection);
        return None;
    }
    let text = map.text_of(selection.task)?;
    // The press kept the highlighted subtask only because it was on a task link; unless
    // the release follows that link, the subtask lets go now.
    let anchored_on_task = matches!(text.link_at(selection.anchor), Some(LinkTo::Task(_)));
    if !selection.dragged {
        let link = link_under(app, text, at, selection.anchor);
        if anchored_on_task && !matches!(link, Some(LinkTo::Task(_))) {
            let_go_of_the_subtask(app);
        }
        return match link? {
            LinkTo::Task(id) => app.follow_link(id),
            LinkTo::Url(url) => {
                // A file link is no hyperlink of the terminal's, so nothing else opens it.
                if modifiers.is_empty() || url.names_file() {
                    app.open_link(url);
                }
                None
            }
        };
    }
    if anchored_on_task {
        let_go_of_the_subtask(app);
    }
    let (start, end) = selection.range();
    let copied = text.text().copy(start, end);
    if copied.is_empty() {
        return None;
    }
    app.select_text(Selection {
        held: false,
        ..selection
    });
    app.copy_to_clipboard(copied);
    app.set_status(fl!("tui-copied"), false);
    None
}

/// Where the link at `at` in the open task's text leads, if `at` is the cell the button
/// went down on (`anchor`). Off the text, below its last row, there is none.
fn link_under(app: &App, text: &DetailLines, at: Position, anchor: Point) -> Option<LinkTo> {
    let point = text_point(app, text, at).filter(|point| *point == anchor)?;
    text.link_at(point).cloned()
}

/// The cell of the open task's text at `at`, if that is on the text.
fn text_point(app: &App, text: &DetailLines, at: Position) -> Option<Point> {
    if !text.inner.contains(at) {
        return None;
    }
    Some(Point {
        row: app.detail_scroll_of(text.task)? + usize::from(at.y - text.inner.y),
        col: usize::from(at.x - text.inner.x),
    })
}

/// The cell of the detail's text under the pointer. Past the top or the bottom of
/// the detail it scrolls a row that way, and stands for the start or the end of the
/// row that comes into view, so that dragging out of the detail keeps selecting.
fn detail_point(app: &mut App, text: &DetailLines, at: Position) -> Option<Point> {
    let mut scroll = app.detail_scroll_of(text.task)?;
    let inner = text.inner;
    if inner.is_empty() {
        return None;
    }
    let bottom = inner.bottom() - 1;
    let (y, col) = if at.y < inner.y {
        scroll = scroll.saturating_sub(1);
        (inner.y, 0)
    } else if at.y > bottom {
        scroll = (scroll + 1).min(text.last);
        (bottom, usize::MAX)
    } else {
        let x = at.x.clamp(inner.x, inner.right() - 1);
        (at.y, usize::from(x - inner.x))
    };
    app.set_detail_scroll_of(text.task, scroll);
    let row = (scroll + usize::from(y - inner.y)).min(text.lines.len().saturating_sub(1));
    Some(Point { row, col })
}
