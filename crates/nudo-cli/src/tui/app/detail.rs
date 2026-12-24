//! The detail panel: the open task, how far it is scrolled and which of its subtasks or
//! comments is highlighted.

use nudo_core::model::{Comment, CommentId, Task, TaskId};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{App, focus::Focus};
use crate::tui::shared::links::TaskRefs;

/// What the highlight in the open task is on: a subtask, which the keys for a task act on
/// instead of the open task, a comment or a dependency, which `del` deletes, or a link to
/// another task, which `enter` follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailItem {
    Subtask(TaskId),
    Comment(CommentId),
    /// A dependency of the open task, or a task that depends on it: `task` depends on
    /// `depends_on`.
    Dependency {
        task: TaskId,
        depends_on: TaskId,
    },
    /// A link by its place among those the last frame drew in the open task, top to
    /// bottom; the keys for a task act on the open task while it is chosen.
    Link(usize),
    /// The button that adds a comment, in the header of the comments: `enter` opens the
    /// input of a new one.
    CommentButton,
}

/// A comment the last frame had at the top of the comments in sight, to keep it where it is
/// when what is above it changes (a comment deleted or edited from another client, the notes
/// growing or shrinking).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentAnchor {
    pub comment: CommentId,
    /// The detail line the comment started at.
    pub line: usize,
    /// The first visible line of that frame: the anchor holds only while the scroll is still
    /// that one, that is, while nothing but the text above has moved.
    pub scroll: usize,
}

/// An open task. It outlives the focus: moving to the list leaves it on screen.
pub(super) struct OpenTask {
    task: TaskId,
    /// First visible line, capped by drawing at the last screenful.
    scroll: usize,
    /// The highlighted subtask or comment.
    item: Option<DetailItem>,
    /// The highlight has just moved to a comment or a link: the next frame brings it into
    /// sight.
    reveal: bool,
    /// Opened without the list selecting it, because the list does not show it
    /// ([`App::open_unlisted`]).
    alone: bool,
    /// Where the comment at the top of the screen was in the last frame, when the screen is
    /// in the comments.
    anchor: Option<CommentAnchor>,
    /// The option picked for an open question, counted from 0, which its send button writes.
    picked: Option<(CommentId, usize)>,
}

impl OpenTask {
    /// Whether it is this task.
    pub(super) fn is(&self, task: TaskId) -> bool {
        self.task == task
    }

    /// A task opened from its top.
    fn new(task: TaskId) -> Self {
        Self {
            task,
            scroll: 0,
            item: None,
            reveal: false,
            alone: false,
            anchor: None,
            picked: None,
        }
    }
}

#[derive(Default)]
pub struct Detail {
    /// The way down to the open task, which is the last one: each task it was reached from
    /// by going down, as it was left, for `←` to go back to it.
    panels: Vec<OpenTask>,
    /// The short ids and the paths that name something in the open task's text, found once
    /// for the data, the open task and the paths looked for as they are, not in every frame
    /// ([`App::task_refs`] walks the whole text). `None` after any of them changes, until
    /// [`App::resolve_local_paths`] finds them again.
    refs: Option<(TaskId, TaskRefs)>,
}

impl Detail {
    /// The open task, if any; it may be gone from the data.
    pub fn task(&self) -> Option<TaskId> {
        self.current().map(|open| open.task)
    }

    /// The open task, as it is on screen.
    fn current(&self) -> Option<&OpenTask> {
        self.panels.last()
    }

    fn current_mut(&mut self) -> Option<&mut OpenTask> {
        self.panels.last_mut()
    }

    /// First visible line of the open task.
    pub(super) fn scroll(&self) -> Option<usize> {
        self.current().map(|open| open.scroll)
    }

    /// The highlighted subtask, if any; it may no longer be a subtask of the open task.
    pub fn subtask(&self) -> Option<TaskId> {
        match self.item()? {
            DetailItem::Subtask(id) => Some(id),
            _ => None,
        }
    }

    /// The highlighted comment, if any; it may be gone from the open task.
    pub fn comment(&self) -> Option<CommentId> {
        match self.item()? {
            DetailItem::Comment(id) => Some(id),
            _ => None,
        }
    }

    /// The highlighted dependency, as the task that depends and the one it depends on.
    pub fn dependency(&self) -> Option<(TaskId, TaskId)> {
        match self.item()? {
            DetailItem::Dependency { task, depends_on } => Some((task, depends_on)),
            _ => None,
        }
    }

    /// The highlighted subtask, comment or dependency, if any.
    pub fn item(&self) -> Option<DetailItem> {
        self.current()?.item
    }

    /// The chosen link to another task, by its place among those the last frame drew.
    pub fn link(&self) -> Option<usize> {
        match self.item()? {
            DetailItem::Link(at) => Some(at),
            _ => None,
        }
    }

    /// Whether the next frame brings the highlighted subtask, comment or link into sight.
    pub fn reveal(&self) -> bool {
        self.current().is_some_and(|open| open.reveal)
    }

    /// What the open task's text links to, when it was found since anything changed.
    pub(super) fn refs(&self, task: TaskId) -> Option<&TaskRefs> {
        self.refs
            .as_ref()
            .filter(|(id, _)| *id == task)
            .map(|(_, refs)| refs)
    }

    /// Whether the refs of the open task are known.
    pub(super) fn has_refs(&self) -> bool {
        self.refs.is_some()
    }

    /// Keeps the refs found for `task`.
    pub(super) fn set_refs(&mut self, task: TaskId, refs: TaskRefs) {
        self.refs = Some((task, refs));
    }

    /// Forgets the refs: the data, the open task or the paths found changed.
    pub(super) fn forget_refs(&mut self) {
        self.refs = None;
    }

    /// Opens a task from its top, with nothing highlighted and no way back to another;
    /// `None` closes it.
    pub(super) fn open(&mut self, task: Option<TaskId>) {
        self.forget_refs();
        self.panels = task.map(OpenTask::new).into_iter().collect();
    }

    /// Opens a task from its top below the open one.
    pub(super) fn push(&mut self, task: TaskId) {
        self.forget_refs();
        self.panels.retain(|open| open.task != task);
        self.panels.push(OpenTask::new(task));
    }

    /// Takes the way down to the open task out, leaving nothing open, so that moving the
    /// selection of the list cannot reopen the detail over it.
    pub(super) fn take_path(&mut self) -> Vec<OpenTask> {
        self.forget_refs();
        std::mem::take(&mut self.panels)
    }

    /// Puts back what [`Self::take_path`] took.
    pub(super) fn put_path(&mut self, path: Vec<OpenTask>) {
        self.forget_refs();
        self.panels = path;
    }

    /// The tasks of the way down to the open one, the open one last.
    pub(super) fn path(&self) -> impl DoubleEndedIterator<Item = TaskId> {
        self.panels.iter().map(|open| open.task)
    }

    /// Forgets how the open task was reached.
    pub(super) fn forget_origins(&mut self) {
        let open = self.panels.pop();
        self.panels = open.into_iter().collect();
    }

    /// The option picked for an open question of the open task, not sent yet.
    pub fn picked(&self) -> Option<(CommentId, usize)> {
        self.current()?.picked
    }

    /// Picks `option` of `question`, or takes the pick off when it was already the one.
    pub(super) fn pick(&mut self, question: CommentId, option: usize) {
        if let Some(open) = self.current_mut() {
            let again = open.picked == Some((question, option));
            open.picked = (!again).then_some((question, option));
        }
    }

    /// Forgets the picked option.
    pub(super) fn unpick(&mut self) {
        if let Some(open) = self.current_mut() {
            open.picked = None;
        }
    }

    /// The comment the last frame had at the top of the screen, if it was in the comments.
    pub(in crate::tui) fn anchor(&self) -> Option<CommentAnchor> {
        self.current()?.anchor
    }

    /// First visible line of the detail of `task`.
    pub(super) fn scroll_of(&self, task: TaskId) -> Option<usize> {
        self.panel(task).map(|open| open.scroll)
    }

    /// Scrolls the detail of `task` to `line`, as [`Self::set_scroll`] does the open one.
    pub(super) fn set_scroll_of(&mut self, task: TaskId, line: usize) {
        if let Some(open) = self.panel_mut(task) {
            open.scroll = line;
            open.reveal = false;
        }
    }

    /// Keeps what the frame just drawn settled for the detail of `task`.
    pub(super) fn settle(&mut self, task: TaskId, scroll: usize, anchor: Option<CommentAnchor>) {
        self.set_scroll_of(task, scroll);
        if let Some(open) = self.panel_mut(task) {
            open.anchor = anchor;
        }
    }

    fn panel(&self, task: TaskId) -> Option<&OpenTask> {
        self.panels.iter().find(|open| open.task == task)
    }

    fn panel_mut(&mut self, task: TaskId) -> Option<&mut OpenTask> {
        self.panels.iter_mut().find(|open| open.task == task)
    }

    /// The open task is in the list now: no longer alone.
    pub(super) fn listed(&mut self) {
        if let Some(open) = self.current_mut() {
            open.alone = false;
        }
    }

    /// Takes the open task as opened alone: the list has no row for it any more.
    pub(super) fn unlisted(&mut self) {
        if let Some(open) = self.current_mut() {
            open.alone = true;
        }
    }

    /// Whether the open task was opened without the list selecting it.
    pub(super) fn alone(&self) -> bool {
        self.current().is_some_and(|open| open.alone)
    }

    /// Scrolls the open task to `line`; the next frame caps it at the last screenful. A
    /// scroll, the one each frame settles included, ends a pending reveal.
    pub(super) fn set_scroll(&mut self, line: usize) {
        if let Some(open) = self.current_mut() {
            open.scroll = line;
            open.reveal = false;
        }
    }

    /// Highlights a subtask, a comment or a link of the open task, or nothing. The next
    /// frame brings what it highlights into sight, which the wheel may have scrolled away.
    pub(super) fn highlight(&mut self, item: Option<DetailItem>) {
        if let Some(open) = self.current_mut() {
            open.item = item;
            open.reveal = item.is_some();
        }
    }

    /// Highlights a comment or a link the reader clicked, which is already in sight: the
    /// scroll stays where it is, so a comment taller than the panel is not placed from its
    /// header.
    pub(super) fn highlight_in_sight(&mut self, item: DetailItem) {
        if let Some(open) = self.current_mut() {
            open.item = Some(item);
            open.reveal = false;
        }
    }
}

impl App {
    /// Highlights a subtask of the open task, or nothing.
    pub(in crate::tui) fn highlight_subtask(&mut self, id: Option<TaskId>) {
        self.detail.highlight(id.map(DetailItem::Subtask));
    }

    /// Highlights an item of the open task, or nothing.
    pub(in crate::tui) fn highlight_item(&mut self, item: Option<DetailItem>) {
        self.detail.highlight(item);
    }

    /// Highlights an item of the open task that a click reached, without scrolling to it.
    pub(in crate::tui) fn highlight_clicked(&mut self, item: DetailItem) {
        self.list.clear_marked();
        self.detail.highlight_in_sight(item);
    }

    /// Picks `option` of the open question `question`, or takes the pick off when it was
    /// already the one; nothing is written until it is sent.
    pub(in crate::tui) fn pick_answer(&mut self, question: CommentId, option: usize) {
        self.detail.pick(question, option);
    }

    /// Forgets the picked option, once it is sent.
    pub(in crate::tui) fn unpick_answer(&mut self) {
        self.detail.unpick();
    }

    /// Forgets the picked option once its question is no longer open, answered or withdrawn
    /// elsewhere, so that it does not come back if the question opens again.
    pub(super) fn drop_stale_pick(&mut self) {
        let Some((question, _)) = self.detail.picked() else {
            return;
        };
        let open =
            (self.open_task()).is_some_and(|t| t.open_questions().iter().any(|c| c.id == question));
        if !open {
            self.detail.unpick();
        }
    }

    /// Whether `key` is the `enter` that sends the option picked for the highlighted
    /// question, which writes, so it waits like any other key that does.
    pub(in crate::tui) fn enter_sends_answer(&self, key: KeyEvent) -> bool {
        let held = KeyModifiers::CONTROL | KeyModifiers::ALT;
        let highlighted = self.detail_comment().map(|c| c.id);
        key.code == KeyCode::Enter
            && !key.modifiers.intersects(held)
            && self.focus == Focus::Detail
            && (self.detail.picked()).is_some_and(|(question, _)| highlighted == Some(question))
    }

    /// A comment of the open task.
    pub fn comment(&self, id: CommentId) -> Option<&Comment> {
        self.open_task()?.comments.iter().find(|c| c.id == id)
    }

    /// The highlighted comment, if it is still one of the open task's.
    pub fn detail_comment(&self) -> Option<&Comment> {
        self.comment(self.detail.comment()?)
    }

    /// Takes the highlight off a subtask or a comment that a reload took away.
    pub(super) fn drop_gone_highlight(&mut self) {
        let gone = match self.detail.item() {
            Some(DetailItem::Subtask(id)) => self.is_gone(id) || self.detail_subtask().is_none(),
            Some(DetailItem::Comment(_)) => self.detail_comment().is_none(),
            Some(DetailItem::Dependency { task, depends_on }) => {
                !self.open_task().is_some_and(|open| {
                    let (own, other) = if open.id == task {
                        (&open.depends_on, depends_on)
                    } else {
                        (&open.blocks, task)
                    };
                    own.iter().any(|d| d.id == other)
                })
            }
            // Its place is checked against the links each frame draws. The button stays
            // highlighted even when a narrow detail has no room to draw it (it is not a
            // stop of `↑`/`↓` then, but `enter` still opens the input).
            Some(DetailItem::Link(_) | DetailItem::CommentButton) | None => false,
        };
        if gone {
            self.detail.highlight(None);
        }
    }

    /// The loaded open tasks that `task` can be made to depend on: not itself and not one
    /// it depends on already. The server refuses the ones that would close a cycle.
    pub fn dependency_candidates(&self, task: &Task) -> Vec<&Task> {
        let mut found: Vec<&Task> = self.data.tasks().iter().collect();
        found.retain(|t| {
            !t.is_completed() && t.id != task.id && task.depends_on.iter().all(|d| d.id != t.id)
        });
        found
    }

    /// Highlights `comment`, just added to `task`, if that is still the open task: the next
    /// frame brings it into sight, coming in from below, at the end of the comments.
    pub fn highlight_new_comment(&mut self, task: TaskId, comment: CommentId) {
        if self.detail.task() == Some(task) {
            self.detail.highlight(Some(DetailItem::Comment(comment)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_a_task_starts_from_its_top_with_no_subtask() {
        let mut detail = Detail::default();
        let (task, subtask) = (TaskId::now_v7(), TaskId::now_v7());
        detail.set_scroll(3);
        detail.highlight(Some(DetailItem::Subtask(subtask)));
        assert_eq!(
            (detail.task(), detail.scroll(), detail.subtask()),
            (None, None, None)
        );

        detail.open(Some(task));
        detail.set_scroll(3);
        detail.highlight(Some(DetailItem::Subtask(subtask)));
        assert_eq!(detail.task(), Some(task));
        assert_eq!(
            (detail.scroll(), detail.subtask()),
            (Some(3), Some(subtask))
        );
        detail.open(Some(task));
        assert_eq!((detail.scroll(), detail.subtask()), (Some(0), None));
        detail.open(None);
        assert_eq!(detail.task(), None);
    }

    #[test]
    fn a_highlighted_comment_is_revealed_until_the_next_scroll() {
        let mut detail = Detail::default();
        let comment = CommentId::now_v7();
        detail.open(Some(TaskId::now_v7()));
        detail.highlight(Some(DetailItem::Comment(comment)));
        assert_eq!((detail.comment(), detail.subtask()), (Some(comment), None));
        assert!(detail.reveal());
        detail.set_scroll(4);
        assert!(!detail.reveal());
        assert_eq!(detail.item(), Some(DetailItem::Comment(comment)));
        detail.highlight(None);
        assert!(!detail.reveal());
        assert_eq!(detail.comment(), None);
    }

    #[test]
    fn a_clicked_comment_is_highlighted_without_a_reveal() {
        let mut detail = Detail::default();
        let comment = CommentId::now_v7();
        detail.open(Some(TaskId::now_v7()));
        detail.set_scroll(7);
        detail.highlight_in_sight(DetailItem::Comment(comment));
        assert_eq!(detail.item(), Some(DetailItem::Comment(comment)));
        assert!(!detail.reveal());
        assert_eq!(detail.scroll(), Some(7));
    }

    #[test]
    fn a_highlighted_subtask_is_revealed_until_the_next_scroll() {
        let mut detail = Detail::default();
        let subtask = TaskId::now_v7();
        detail.open(Some(TaskId::now_v7()));
        detail.highlight(Some(DetailItem::Subtask(subtask)));
        assert!(detail.reveal());
        detail.set_scroll(2);
        assert!(!detail.reveal());
        assert_eq!(detail.subtask(), Some(subtask));
    }

    #[test]
    fn a_chosen_link_is_revealed_and_is_no_subtask_or_comment() {
        let mut detail = Detail::default();
        detail.open(Some(TaskId::now_v7()));
        assert_eq!(detail.link(), None);
        detail.highlight(Some(DetailItem::Link(2)));
        assert_eq!(detail.link(), Some(2));
        assert!(detail.reveal());
        assert_eq!((detail.subtask(), detail.comment()), (None, None));
        detail.highlight(Some(DetailItem::Comment(CommentId::now_v7())));
        assert_eq!(detail.link(), None);
    }
}
