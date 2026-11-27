//! Keys in the open task: the arrows go through its dependencies, its subtasks and its
//! comments and scroll it, `f`/`F` choose a link to another task and `enter` follows it,
//! `del` deletes the highlighted comment or dependency, `e` edits the comment, and the other
//! keys for a task act on the highlighted subtask, or else on the open task.

use nudo_core::model::{CommentId, Task, TaskId};

use super::Selected;
use crate::tui::app::frame_map::DetailButton;
use crate::tui::app::{App, DetailItem, Focus, Input, InputKind, Modal};
use crate::tui::shared::effect::{Effect, InEditor};
use crate::tui::shared::keymap::{Action, PAGE_LINES};
use crate::tui::update::delete_question;

/// A key in the open task: the arrows go through its dependencies, its subtasks and its
/// comments, then scroll it.
pub(super) fn key(app: &mut App, action: Action, open: Task) -> Option<Effect> {
    let line = app.detail_scroll()?;
    if let_go_of_the_link(app, action) {
        return None;
    }
    match action {
        Action::NextLink | Action::PrevLink => app.step_link(action == Action::NextLink),
        Action::FollowLink if app.detail().item() == Some(DetailItem::CommentButton) => {
            open_comment_input(app, open.id);
        }
        Action::FollowLink => return app.follow_chosen_link(),
        Action::MoveDown => down(app, line, &Items::of(app, &open)),
        Action::MoveUp => up(app, line, &Items::of(app, &open)),
        Action::PageDown => app.set_detail_scroll(line.saturating_add(PAGE_LINES)),
        Action::PageUp => app.set_detail_scroll(line.saturating_sub(PAGE_LINES)),
        Action::Top => {
            app.set_detail_scroll(0);
            app.highlight_subtask(None);
        }
        Action::Bottom => app.set_detail_scroll(usize::MAX / 2),
        Action::FocusLeft => match app.back_to_parent() {
            Some(parent) => {
                app.select_task(parent);
                app.open_detail();
                app.highlight_subtask(Some(open.id));
            }
            None => app.set_focus(Focus::List),
        },
        Action::FocusRight => open_highlighted_subtask(app),
        _ => return task_key(app, action, open),
    }
    None
}

/// Lets go of the chosen link before `esc` closes the open task, or before the arrows
/// do what they do. Whether `esc` is done with.
fn let_go_of_the_link(app: &mut App, action: Action) -> bool {
    if app.detail().link().is_none() {
        return false;
    }
    match action {
        Action::Back => {
            app.highlight_subtask(None);
            true
        }
        Action::MoveDown | Action::MoveUp => {
            app.highlight_subtask(None);
            false
        }
        _ => false,
    }
}

/// What the arrows go through in the open task, and what of it the last frame showed.
struct Items {
    /// The dependencies and then the subtasks, which come before the comments.
    leading: Vec<DetailItem>,
    comments: Vec<CommentId>,
    /// What the last frame drew a line of, top to bottom.
    on_screen: Vec<DetailItem>,
    /// What the top line of the last frame showed.
    top: Option<DetailItem>,
    /// What is highlighted now.
    cursor: Option<DetailItem>,
}

impl Items {
    fn of(app: &App, open: &Task) -> Self {
        let lines = app
            .frame_map()
            .detail_items
            .as_ref()
            .map_or(&[][..], |map| &map.lines);
        let depends_on = (open.depends_on.iter()).map(|d| (open.id, d.id));
        let blocks = (open.blocks.iter()).map(|b| (b.id, open.id));
        let dependencies = depends_on
            .chain(blocks)
            .map(|(task, depends_on)| DetailItem::Dependency { task, depends_on });
        let subtasks = app.shown_subtasks(open.id);
        Self {
            leading: dependencies
                .chain(subtasks.iter().map(|t| DetailItem::Subtask(t.id)))
                .collect(),
            comments: open.comments.iter().map(|c| c.id).collect(),
            on_screen: lines.iter().flatten().copied().collect(),
            top: lines.first().copied().flatten(),
            cursor: app.detail().item(),
        }
    }

    fn shows(&self, item: DetailItem) -> bool {
        self.on_screen.contains(&item)
    }

    /// The comment `step` places from `comment`, if the task has it.
    fn comment_from(&self, comment: CommentId, step: isize) -> Option<CommentId> {
        let at = self.comments.iter().position(|c| *c == comment)?;
        self.comments.get(at.checked_add_signed(step)?).copied()
    }

    /// The first comment on screen, if the task has one there.
    fn first_comment_on_screen(&self) -> Option<CommentId> {
        self.on_screen.iter().find_map(|item| match item {
            DetailItem::Comment(id) if self.comments.contains(id) => Some(*id),
            _ => None,
        })
    }
}

/// `↓`: the next dependency or subtask; past the last one, the first comment, if it is on
/// screen; from a comment, the next one, if it is on screen. Otherwise it scrolls a line,
/// so that long notes or a long comment are read before the highlight moves past them.
fn down(app: &mut App, line: usize, items: &Items) {
    let leading_at = items
        .cursor
        .and_then(|cursor| items.leading.iter().position(|i| *i == cursor));
    let next = match (items.cursor, leading_at) {
        (Some(DetailItem::Comment(id)), _) => items.comment_from(id, 1).map(DetailItem::Comment),
        (Some(DetailItem::CommentButton), _) => first_comment(items),
        (_, Some(i)) if i + 1 < items.leading.len() => Some(items.leading[i + 1]),
        (_, Some(_)) if items.shows(DetailItem::CommentButton) => Some(DetailItem::CommentButton),
        (_, Some(_)) => first_comment(items),
        (_, None) => first_from_the_top(items),
    };
    match next {
        Some(DetailItem::Comment(id)) if !items.shows(DetailItem::Comment(id)) => {
            app.set_detail_scroll(line.saturating_add(1));
        }
        Some(item) => app.highlight_item(Some(item)),
        None => app.set_detail_scroll(line.saturating_add(1)),
    }
}

/// The task's first comment.
fn first_comment(items: &Items) -> Option<DetailItem> {
    items.comments.first().copied().map(DetailItem::Comment)
}

/// What `↓` highlights with nothing highlighted: the first dependency or subtask, unless
/// the task is scrolled down to its comments and shows none of them; then the first
/// comment on screen.
fn first_from_the_top(items: &Items) -> Option<DetailItem> {
    let comment = items.first_comment_on_screen();
    let leading_shown = items.leading.iter().any(|i| items.shows(*i));
    match items.leading.first() {
        Some(first) if leading_shown || comment.is_none() => Some(*first),
        _ => comment.map(DetailItem::Comment),
    }
}

/// `↑`: from a comment, the comment before it, or else the button that adds a comment if
/// it is on screen, or else the last dependency or subtask if it is, or else nothing; it
/// scrolls first while the comment's top may be above the screen. From the button, the
/// last dependency or subtask. From a dependency, a subtask or nothing, it scrolls up to
/// the top, then goes back through them.
fn up(app: &mut App, line: usize, items: &Items) {
    match items.cursor {
        Some(DetailItem::Comment(id)) => up_from_comment(app, line, items, id),
        Some(DetailItem::CommentButton) => up_from_button(app, line, items),
        cursor => {
            let at = cursor.and_then(|c| items.leading.iter().position(|i| *i == c));
            match at {
                _ if line > 0 => app.set_detail_scroll(line - 1),
                Some(0) => app.highlight_item(None),
                Some(i) => app.highlight_item(Some(items.leading[i - 1])),
                None => {}
            }
        }
    }
}

/// `↑` from the comment `id`.
fn up_from_comment(app: &mut App, line: usize, items: &Items, id: CommentId) {
    if items.top == Some(DetailItem::Comment(id)) && line > 0 {
        app.set_detail_scroll(line - 1);
    } else if let Some(previous) = items.comment_from(id, -1) {
        app.highlight_comment(Some(previous));
    } else if items.shows(DetailItem::CommentButton) {
        app.highlight_item(Some(DetailItem::CommentButton));
    } else {
        let last = items.leading.last().copied();
        app.highlight_item(last.filter(|i| items.shows(*i)));
    }
}

/// `↑` from the button that adds a comment: the last dependency or subtask if it is on
/// screen, or else a line up, or else nothing.
fn up_from_button(app: &mut App, line: usize, items: &Items) {
    match items.leading.last().copied() {
        Some(last) if items.shows(last) => app.highlight_item(Some(last)),
        _ if line > 0 => app.set_detail_scroll(line - 1),
        _ => app.highlight_item(None),
    }
}

/// What `del` does with a dependency highlighted: it asks before removing it. It gives the
/// action back when it did nothing: for any other key, or with no dependency highlighted.
fn dependency_key(app: &mut App, action: Action, open: &Task) -> Result<(), Action> {
    let (Some((task, depends_on)), Action::Delete) = (app.detail().dependency(), action) else {
        return Err(action);
    };
    // The open task is one end of the dependency; the question names the other.
    let waits = open.id == task;
    let other = if waits { depends_on } else { task };
    let title = (open.depends_on.iter().chain(&open.blocks))
        .find(|r| r.id == other)
        .map_or_else(String::new, |r| r.title.clone());
    app.ask(delete_question::dependency(task, depends_on, title, waits));
    Ok(())
}

/// What a key does with a comment highlighted: `e` opens its body for editing, in the
/// editor if it spans lines as the notes do, and `del` asks before deleting it. It gives the
/// action back when it did nothing: for any other key, or with no comment highlighted.
fn comment_key(app: &mut App, action: Action) -> Result<Option<Effect>, Action> {
    let Some(id) = app.detail_comment().map(|c| c.id) else {
        return Err(action);
    };
    match action {
        Action::EditTitle => Ok(edit_comment(app, id)),
        Action::Delete => {
            ask_delete_comment(app, id);
            Ok(None)
        }
        _ => Err(action),
    }
}

/// Opens the body of the comment `id` for editing: in the editor if it spans lines, as the
/// notes do, else in the input.
fn edit_comment(app: &mut App, id: CommentId) -> Option<Effect> {
    let comment = app.comment(id)?;
    if comment.body_md.contains(['\n', '\r']) {
        return Some(Effect::EditInEditor(InEditor::Comment(id)));
    }
    let input = Input::new(InputKind::EditComment(id), &comment.body_md);
    app.open(Modal::Input(input));
    None
}

/// Asks before deleting the comment `id`.
fn ask_delete_comment(app: &mut App, id: CommentId) {
    if let Some(comment) = app.comment(id) {
        app.ask(delete_question::comment(comment));
    }
}

/// Opens the input of a new comment on `task`.
pub(super) fn open_comment_input(app: &mut App, task: TaskId) {
    app.open(Modal::Input(Input::new(InputKind::Comment(task), "")));
}

/// A click on a button among the comments: it does what the key does, with the comment of
/// the button highlighted.
pub(super) fn press_button(app: &mut App, task: TaskId, button: DetailButton) -> Option<Effect> {
    match button {
        DetailButton::Add => {
            open_comment_input(app, task);
            None
        }
        DetailButton::Edit(id) => {
            app.highlight_comment(Some(id));
            edit_comment(app, id)
        }
        DetailButton::Delete(id) => {
            app.highlight_comment(Some(id));
            ask_delete_comment(app, id);
            None
        }
    }
}

/// A key for a task in the open task, which acts as in the list: on the highlighted
/// subtask if there is one and the key acts on subtasks, or else on the open task. With a
/// comment highlighted, `e` edits it and `del` asks before deleting it instead.
fn task_key(app: &mut App, action: Action, open: Task) -> Option<Effect> {
    if dependency_key(app, action, &open).is_ok() {
        return None;
    }
    if let Ok(effect) = comment_key(app, action) {
        return effect;
    }
    let target = match app.detail_subtask() {
        Some(sub) if action.on_subtask() => sub.clone(),
        _ => open,
    };
    super::list::key(app, action, Selected::task(target))
}

/// Opens the highlighted subtask, as `→` and a double click on it do: it is selected in
/// the list and opened, or the footer says the view does not list it.
pub(super) fn open_highlighted_subtask(app: &mut App) {
    let Some(id) = app.detail_subtask().map(|t| t.id) else {
        return;
    };
    // Taken before selecting, which can rebuild the rows and reopen the detail.
    let parent = app.detail().task();
    app.select_task(id);
    if app.selected_task().is_none_or(|t| t.id != id) {
        app.set_status(fl!("tui-error-subtask-not-in-view"), true);
    } else {
        app.open_detail();
        app.set_opened_from(parent);
    }
}
