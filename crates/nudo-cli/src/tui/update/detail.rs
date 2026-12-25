//! Keys in the open task: the arrows go through its dependencies, its subtasks and its
//! comments and scroll it, `]`/`[` choose a link to another task and `enter` follows it,
//! `del` deletes the highlighted comment or dependency, `e` edits the comment, and the other
//! keys for a task act on the highlighted subtask, or else on the open task.

use nudo_core::model::{CommentId, Task, TaskId};

use super::Selected;
use crate::tui::app::drafts::DraftKey;
use crate::tui::app::frame_map::DetailButton;
use crate::tui::app::{App, DetailItem, Focus, InputKind, Modal};
use crate::tui::shared::effect::{Effect, InEditor};
use crate::tui::shared::keymap::{Action, PAGE_LINES};
use crate::tui::update::delete_question;

/// A key in the open task: the arrows go through its dependencies, its subtasks and its
/// comments, then scroll it.
pub(super) fn key(app: &mut App, action: Action, open: Task) -> Option<Effect> {
    let line = app.detail_scroll()?;
    // As in the list, a range of subtasks lives while the keys that grow it, `m`, `del`, `l`
    // and `o` follow one another; any other action ends it, and `esc` only that.
    let ranging = matches!(
        action,
        Action::SelectDown
            | Action::SelectUp
            | Action::Move
            | Action::Delete
            | Action::EditLabels
            | Action::ToggleOpen
    );
    if !ranging && app.clear_marked() && action == Action::Back {
        return None;
    }
    // With no subtask highlighted there is nothing to mark from: they are the arrows.
    if matches!(action, Action::SelectDown | Action::SelectUp) && app.detail_subtask().is_none() {
        return key(app, action.plain(), open);
    }
    if let_go_of_the_link(app, action) {
        return None;
    }
    if action == Action::Delete && !app.marked().is_empty() {
        return Some(super::marked::delete(app));
    }
    match action {
        Action::NextLink | Action::PrevLink => app.step_link(action == Action::NextLink),
        Action::FollowLink if app.detail().item() == Some(DetailItem::CommentButton) => {
            open_comment_input(app, open.id);
        }
        Action::FollowLink if app.detail().link().is_none() && app.detail_subtask().is_some() => {
            open_highlighted_subtask(app);
        }
        Action::FollowLink => return app.follow_chosen_link(),
        Action::SelectDown | Action::SelectUp => {
            app.extend_marked_subtasks(action == Action::SelectDown);
        }
        Action::MoveDown => {
            let step = down(line, &Items::of(app, &open));
            apply(app, step);
        }
        Action::MoveUp => {
            let step = up(line, &Items::of(app, &open));
            apply(app, step);
        }
        Action::PageDown => app.set_detail_scroll(line.saturating_add(PAGE_LINES)),
        Action::PageUp => app.set_detail_scroll(line.saturating_sub(PAGE_LINES)),
        Action::Top => {
            app.set_detail_scroll(0);
            app.highlight_subtask(None);
        }
        Action::Bottom => app.set_detail_scroll(usize::MAX / 2),
        Action::FocusLeft => back(app),
        Action::FocusRight => right(app),
        _ => return task_key(app, action, open),
    }
    None
}

/// ←, and the « over a task alone: back from the open task to the one it was reached from
/// by going down (see [`App::ascend`]), or else to the list. Over the whole screen, either
/// stays over the whole screen.
pub(super) fn back(app: &mut App) {
    if app.ascend() {
        return;
    }
    // From the first one, or with no way back, the open task stays alone beside the list.
    app.close_other_panels();
    if app.detail_maximized() {
        app.maximize(Focus::List);
    } else {
        app.set_focus(Focus::List);
    }
}

/// `→`: opens the highlighted subtask, or with nothing highlighted goes to the panel on
/// the right.
fn right(app: &mut App) {
    if app.detail().item().is_none() {
        app.focus_next_panel();
    } else {
        open_highlighted_subtask(app);
    }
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
    /// What the last frame drew a line of, top to bottom. A subtask counts for the
    /// gap lines it owns around it as well as its own.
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
            .items_of(open.id)
            .map_or(&[][..], |map| &map.lines);
        let depends_on = (open.depends_on.iter()).map(|d| (open.id, d.id));
        let blocks = (open.blocks.iter()).map(|b| (b.id, open.id));
        let dependencies = depends_on
            .chain(blocks)
            .map(|(task, depends_on)| DetailItem::Dependency { task, depends_on });
        let subtasks = app.detail_tree(open.id).rows;
        Self {
            leading: dependencies
                .chain(subtasks.iter().map(|row| DetailItem::Subtask(row.task.id)))
                .collect(),
            // In threads, as the detail shows them.
            comments: open.threaded_comments().iter().map(|c| c.id).collect(),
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

/// What an arrow does in the open task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Move {
    /// Highlights the item, or nothing.
    Highlight(Option<DetailItem>),
    /// Scrolls the detail to this line.
    ScrollTo(usize),
    /// Does nothing: a stale highlight stays where it is.
    Stay,
}

/// Does what an arrow decided.
fn apply(app: &mut App, step: Move) {
    match step {
        Move::Highlight(item) => app.choose_item(item),
        Move::ScrollTo(line) => app.set_detail_scroll(line),
        Move::Stay => {}
    }
}

/// `↓`: the next dependency or subtask; past the last one, the first comment, if it is on
/// screen; from a comment, the next one, if it is on screen. Otherwise it scrolls a line,
/// so that long notes or a long comment are read before the highlight moves past them.
fn down(line: usize, items: &Items) -> Move {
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
            Move::ScrollTo(line.saturating_add(1))
        }
        Some(item) => Move::Highlight(Some(item)),
        None => Move::ScrollTo(line.saturating_add(1)),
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
fn up(line: usize, items: &Items) -> Move {
    match items.cursor {
        Some(DetailItem::Comment(id)) => up_from_comment(line, items, id),
        Some(DetailItem::CommentButton) => up_from_button(line, items),
        cursor => {
            let at = cursor.and_then(|c| items.leading.iter().position(|i| *i == c));
            match at {
                _ if line > 0 => Move::ScrollTo(line - 1),
                Some(0) => Move::Highlight(None),
                Some(i) => Move::Highlight(Some(items.leading[i - 1])),
                None => Move::Stay,
            }
        }
    }
}

/// `↑` from the comment `id`.
fn up_from_comment(line: usize, items: &Items, id: CommentId) -> Move {
    if items.top == Some(DetailItem::Comment(id)) && line > 0 {
        Move::ScrollTo(line - 1)
    } else if let Some(previous) = items.comment_from(id, -1) {
        Move::Highlight(Some(DetailItem::Comment(previous)))
    } else if items.shows(DetailItem::CommentButton) {
        Move::Highlight(Some(DetailItem::CommentButton))
    } else {
        let last = items.leading.last().copied();
        Move::Highlight(last.filter(|i| items.shows(*i)))
    }
}

/// `↑` from the button that adds a comment: the last dependency or subtask if it is on
/// screen, or else a line up, or else nothing.
fn up_from_button(line: usize, items: &Items) -> Move {
    match items.leading.last().copied() {
        Some(last) if items.shows(last) => Move::Highlight(Some(last)),
        _ if line > 0 => Move::ScrollTo(line - 1),
        _ => Move::Highlight(None),
    }
}

/// What `del` does with a dependency highlighted: it asks before removing it. It gives the
/// action back when it did nothing: for any other key, or with no dependency highlighted.
fn dependency_key(app: &mut App, action: Action, open: &Task) -> Result<(), Action> {
    let (Some((task, depends_on)), Action::Delete) = (app.detail().dependency(), action) else {
        return Err(action);
    };
    ask_delete_dependency(app, open, task, depends_on);
    Ok(())
}

/// Asks before removing the dependency of `task` on `depends_on`, one end of which is `open`.
fn ask_delete_dependency(app: &mut App, open: &Task, task: TaskId, depends_on: TaskId) {
    // The open task is one end of the dependency; the question names the other.
    let waits = open.id == task;
    let other = if waits { depends_on } else { task };
    let title = (open.depends_on.iter().chain(&open.blocks))
        .find(|r| r.id == other)
        .map_or_else(String::new, |r| r.title.clone());
    app.ask(delete_question::dependency(task, depends_on, title, waits));
}

/// What a key does with a comment highlighted: `r` opens a reply to it, `e` opens its body for editing, in the
/// editor if it spans lines as the notes do, and `del` asks before deleting it. It gives the
/// action back when it did nothing: for any other key, or with no comment highlighted.
fn comment_key(app: &mut App, action: Action) -> Result<Option<Effect>, Action> {
    let Some(comment) = app.detail_comment() else {
        return Err(action);
    };
    let id = comment.id;
    let (edits, deletes) = app.may_change(comment);
    match action {
        // Taken, or it would act on the task.
        Action::EditTitle if !edits => Ok(None),
        Action::Delete if !deletes => Ok(None),
        Action::EditTitle => Ok(edit_comment(app, id)),
        Action::Delete => {
            ask_delete_comment(app, id);
            Ok(None)
        }
        Action::Reply => {
            open_reply_input(app, id);
            Ok(None)
        }
        _ => Err(action),
    }
}

/// Opens the body of the comment `id` for editing: in the editor if it spans lines, as the
/// notes do, else in the input.
fn edit_comment(app: &mut App, id: CommentId) -> Option<Effect> {
    let comment = app.comment(id)?;
    if comment.body_md.contains(['\n', '\r']) && !app.has_draft(DraftKey::EditComment(id)) {
        return Some(Effect::EditInEditor(InEditor::Comment(id)));
    }
    let body = comment.body_md.clone();
    let input = app.input_with_draft(InputKind::EditComment(id), &body);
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
    let input = app.input_with_draft(InputKind::Comment(task), "");
    app.open(Modal::Input(input));
}

/// Opens the input of a reply to the comment `comment`.
fn open_reply_input(app: &mut App, comment: CommentId) {
    let input = app.input_with_draft(InputKind::Reply(comment), "");
    app.open(Modal::Input(input));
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
            app.highlight_clicked(DetailItem::Comment(id));
            edit_comment(app, id)
        }
        DetailButton::Delete(id) => {
            app.highlight_clicked(DetailItem::Comment(id));
            ask_delete_comment(app, id);
            None
        }
        DetailButton::Reply(id) => {
            app.highlight_clicked(DetailItem::Comment(id));
            open_reply_input(app, id);
            None
        }
        DetailButton::Answer { question, option } => {
            app.highlight_clicked(DetailItem::Comment(question));
            app.pick_answer(question, usize::from(option));
            None
        }
        DetailButton::SendAnswer(question) => {
            app.highlight_clicked(DetailItem::Comment(question));
            super::answer::send(app, question)
        }
        DetailButton::DeleteDependency {
            task: waits,
            depends_on,
        } => {
            app.highlight_clicked(DetailItem::Dependency {
                task: waits,
                depends_on,
            });
            if let Some(open) = app.task(task).cloned() {
                ask_delete_dependency(app, &open, waits, depends_on);
            }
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

/// Opens the highlighted subtask, as `→` and a double click on it do: to the right of
/// the open task, or, already open there, by moving the keys to it.
pub(super) fn open_highlighted_subtask(app: &mut App) {
    if let Some(id) = app.detail_subtask().map(|t| t.id) {
        if app.next_panel() == Some(id) {
            app.focus_panel(id);
        } else {
            app.descend(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sub(n: u128) -> DetailItem {
        DetailItem::Subtask(TaskId::from_uuid(uuid::Uuid::from_u128(n)))
    }

    fn cid(n: u128) -> CommentId {
        CommentId::from_uuid(uuid::Uuid::from_u128(n))
    }

    fn comment(n: u128) -> DetailItem {
        DetailItem::Comment(cid(n))
    }

    /// Items with subtasks 1 and 2 and comments 10 and 11.
    fn items(on_screen: &[DetailItem], cursor: Option<DetailItem>) -> Items {
        Items {
            leading: vec![sub(1), sub(2)],
            comments: vec![cid(10), cid(11)],
            on_screen: on_screen.to_vec(),
            top: on_screen.first().copied(),
            cursor,
        }
    }

    const BUTTON: DetailItem = DetailItem::CommentButton;

    #[test]
    fn down_from_the_last_subtask_goes_to_the_button_if_shown() {
        let shown = items(&[sub(1), sub(2), BUTTON], Some(sub(2)));
        assert_eq!(down(0, &shown), Move::Highlight(Some(BUTTON)));
    }

    #[test]
    fn down_from_the_last_subtask_skips_a_hidden_button() {
        let hidden = items(&[sub(1), sub(2), comment(10)], Some(sub(2)));
        assert_eq!(down(0, &hidden), Move::Highlight(Some(comment(10))));
    }

    #[test]
    fn down_to_a_comment_off_screen_scrolls() {
        let off = items(&[sub(1), sub(2)], Some(sub(2)));
        assert_eq!(down(3, &off), Move::ScrollTo(4));
        let from_button = items(&[BUTTON], Some(BUTTON));
        assert_eq!(down(0, &from_button), Move::ScrollTo(1));
    }

    #[test]
    fn down_from_the_last_comment_or_in_an_empty_task_scrolls() {
        let last = items(&[comment(10), comment(11)], Some(comment(11)));
        assert_eq!(down(5, &last), Move::ScrollTo(6));
        let empty = Items {
            leading: vec![],
            comments: vec![],
            on_screen: vec![],
            top: None,
            cursor: None,
        };
        assert_eq!(down(0, &empty), Move::ScrollTo(1));
    }

    #[test]
    fn down_between_comments_highlights_the_next_if_shown() {
        let shown = items(&[comment(10), comment(11)], Some(comment(10)));
        assert_eq!(down(2, &shown), Move::Highlight(Some(comment(11))));
    }

    #[test]
    fn down_from_nothing_starts_at_the_top_or_at_the_comments() {
        let top = items(&[sub(1), sub(2)], None);
        assert_eq!(down(0, &top), Move::Highlight(Some(sub(1))));
        let scrolled = items(&[comment(11)], None);
        assert_eq!(down(9, &scrolled), Move::Highlight(Some(comment(11))));
        let scrolled_to_none = items(&[BUTTON], None);
        assert_eq!(down(9, &scrolled_to_none), Move::Highlight(Some(sub(1))));
    }

    #[test]
    fn up_from_a_comment_at_the_top_scrolls_first() {
        let top = items(&[comment(11)], Some(comment(11)));
        assert_eq!(up(4, &top), Move::ScrollTo(3));
        let at_zero = items(&[comment(11)], Some(comment(11)));
        assert_eq!(up(0, &at_zero), Move::Highlight(Some(comment(10))));
    }

    #[test]
    fn up_from_the_first_comment_goes_to_the_button_or_the_last_subtask() {
        let button = items(&[sub(2), BUTTON, comment(10)], Some(comment(10)));
        assert_eq!(up(0, &button), Move::Highlight(Some(BUTTON)));
        let visible = items(&[sub(1), sub(2), comment(10)], Some(comment(10)));
        assert_eq!(up(0, &visible), Move::Highlight(Some(sub(2))));
        let hidden = items(&[sub(1), comment(10)], Some(comment(10)));
        assert_eq!(up(0, &hidden), Move::Highlight(None));
    }

    #[test]
    fn up_from_the_button_goes_to_the_last_subtask_or_scrolls() {
        let shown = items(&[sub(2), BUTTON], Some(BUTTON));
        assert_eq!(up(0, &shown), Move::Highlight(Some(sub(2))));
        let hidden = items(&[BUTTON], Some(BUTTON));
        assert_eq!(up(3, &hidden), Move::ScrollTo(2));
        assert_eq!(up(0, &hidden), Move::Highlight(None));
    }

    #[test]
    fn up_from_a_subtask_scrolls_then_walks_back() {
        let at = items(&[sub(1), sub(2)], Some(sub(2)));
        assert_eq!(up(2, &at), Move::ScrollTo(1));
        assert_eq!(up(0, &at), Move::Highlight(Some(sub(1))));
        let first = items(&[sub(1), sub(2)], Some(sub(1)));
        assert_eq!(up(0, &first), Move::Highlight(None));
    }

    #[test]
    fn up_with_a_stale_cursor_stays() {
        let stale = items(&[sub(1), sub(2)], Some(sub(99)));
        assert_eq!(up(0, &stale), Move::Stay);
        assert_eq!(up(2, &stale), Move::ScrollTo(1));
    }
}
