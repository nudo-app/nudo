//! The detail panel: the open task, how far it is scrolled and which of its subtasks or
//! comments is highlighted; the text selected in it with the mouse; and the text copied
//! from it, until the event loop puts it on the terminal's clipboard.

use nudo_core::model::{Comment, CommentId, Task, TaskId};

use super::{App, focus::Focus, list::RowsChanged, views::CompletedFilter};
use crate::tui::app::select::{Selection, TextPanel};
use crate::tui::shared::links::OpenUrl;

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

/// The open task. It outlives the focus: moving to the list leaves it on screen.
struct OpenTask {
    task: TaskId,
    /// First visible line, capped by drawing at the last screenful.
    scroll: usize,
    /// The highlighted subtask or comment.
    item: Option<DetailItem>,
    /// The highlight has just moved to a comment or a link: the next frame brings it into
    /// sight.
    reveal: bool,
    /// The task this one was opened from, by going down to it from its detail.
    from_parent: Option<TaskId>,
}

#[derive(Default)]
pub struct Detail {
    open: Option<OpenTask>,
    /// Text selected with the mouse in the detail.
    selection: Option<Selection>,
    /// Text to put on the terminal's clipboard, once the event loop gets to it.
    clipboard: Option<String>,
    /// A web or mail address for the system to open, once the event loop gets to it.
    to_open: Option<OpenUrl>,
}

impl Detail {
    /// The open task, if any; it may be gone from the data.
    pub fn task(&self) -> Option<TaskId> {
        self.open.as_ref().map(|open| open.task)
    }

    /// First visible line of the open task.
    pub(super) fn scroll(&self) -> Option<usize> {
        self.open.as_ref().map(|open| open.scroll)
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
        self.open.as_ref()?.item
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
        self.open.as_ref().is_some_and(|open| open.reveal)
    }

    /// Opens a task from its top, with nothing highlighted; `None` closes it.
    pub(super) fn open(&mut self, task: Option<TaskId>) {
        self.open = task.map(|task| OpenTask {
            task,
            scroll: 0,
            item: None,
            reveal: false,
            from_parent: None,
        });
    }

    /// Records the task the open one was reached from by going down to it.
    pub(super) fn set_from_parent(&mut self, parent: Option<TaskId>) {
        if let Some(open) = &mut self.open {
            open.from_parent = parent;
        }
    }

    /// The task the open one was reached from by going down to it, if any.
    fn opened_from(&self) -> Option<TaskId> {
        self.open.as_ref()?.from_parent
    }

    /// Scrolls the open task to `line`; the next frame caps it at the last screenful. A
    /// scroll, the one each frame settles included, ends a pending reveal.
    pub(super) fn set_scroll(&mut self, line: usize) {
        if let Some(open) = &mut self.open {
            open.scroll = line;
            open.reveal = false;
        }
    }

    /// Highlights a subtask, a comment or a link of the open task, or nothing. The next
    /// frame brings what it highlights into sight, which the wheel may have scrolled away.
    pub(super) fn highlight(&mut self, item: Option<DetailItem>) {
        if let Some(open) = &mut self.open {
            open.item = item;
            open.reveal = item.is_some();
        }
    }

    /// The text selected with the mouse, while the button is down or since it came up.
    pub fn selection(&self) -> Option<Selection> {
        self.selection
    }

    pub(super) fn set_selection(&mut self, selection: Option<Selection>) {
        self.selection = selection;
    }

    /// The text dragged over in the detail, while it shows `task`. It means nothing at
    /// another width than its own, which only drawing knows.
    pub(super) fn selection_of(&self, task: TaskId) -> Option<&Selection> {
        self.selection
            .as_ref()
            .filter(|s| s.panel == TextPanel::Detail && s.task == task && s.dragged)
    }

    /// The text dragged over in a task of the list, if that is the selection.
    pub fn list_selection(&self) -> Option<&Selection> {
        self.selection
            .as_ref()
            .filter(|s| s.panel == TextPanel::List && s.dragged)
    }

    /// Leaves `text` for the event loop to put on the clipboard.
    pub(super) fn copy(&mut self, text: String) {
        self.clipboard = Some(text);
    }

    /// Text waiting to be put on the clipboard.
    pub(super) fn take_clipboard(&mut self) -> Option<String> {
        self.clipboard.take()
    }

    /// Leaves `url` for the event loop to open with the system's opener.
    pub(super) fn open_url(&mut self, url: OpenUrl) {
        self.to_open = Some(url);
    }

    /// The address waiting to be opened.
    pub(super) fn take_to_open(&mut self) -> Option<OpenUrl> {
        self.to_open.take()
    }
}

impl App {
    /// Records that the open task was reached by going down from `parent`'s detail.
    pub(in crate::tui) fn set_opened_from(&mut self, parent: Option<TaskId>) {
        self.detail.set_from_parent(parent);
    }

    /// Moves the keys to the open task from the mouse or from `f`/`F`. Arriving from
    /// another panel is an entry from the list, so the origin is forgotten; a click while
    /// the keys are already there keeps it.
    pub(in crate::tui) fn enter_open_detail(&mut self) {
        if self.focus != Focus::Detail {
            self.set_opened_from(None);
        }
        self.focus = Focus::Detail;
    }

    /// Where ← goes from the open subtask: its parent, only if it was reached by going
    /// down from that parent's detail, the parent is still its parent and the view shows
    /// it. Otherwise ← goes to the list.
    pub fn back_to_parent(&self) -> Option<TaskId> {
        let parent = self.parent_in_view()?;
        (self.detail.opened_from() == Some(parent)).then_some(parent)
    }

    /// Highlights a subtask of the open task, or nothing.
    pub(in crate::tui) fn highlight_subtask(&mut self, id: Option<TaskId>) {
        self.detail.highlight(id.map(DetailItem::Subtask));
    }

    /// Highlights an item of the open task, or nothing.
    pub(in crate::tui) fn highlight_item(&mut self, item: Option<DetailItem>) {
        self.detail.highlight(item);
    }

    /// Highlights a comment of the open task, or nothing.
    pub(in crate::tui) fn highlight_comment(&mut self, id: Option<CommentId>) {
        self.detail.highlight(id.map(DetailItem::Comment));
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
            Some(DetailItem::Subtask(id)) => {
                self.is_gone(id)
                    || self
                        .detail
                        .task()
                        .is_some_and(|open| self.shown_subtasks(open).iter().all(|t| t.id != id))
            }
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

    /// Whether the detail lists a subtask under `done`: open ones always, completed ones by
    /// the list's date rule, without its view part.
    pub(super) fn subtask_shown(&self, sub: &Task, done: CompletedFilter) -> bool {
        !sub.is_completed() || self.list.done_section(sub, done).is_some()
    }

    /// The subtasks of a task that the detail lists, under the list's completed filter.
    pub fn shown_subtasks(&self, id: TaskId) -> Vec<&Task> {
        self.shown_subtasks_under(id, self.list.done())
    }

    fn shown_subtasks_under(&self, id: TaskId, done: CompletedFilter) -> Vec<&Task> {
        let mut subs = self.subtasks(id);
        subs.retain(|t| self.subtask_shown(t, done));
        subs
    }

    /// Moves to the next way of showing completed tasks that changes the list or the
    /// subtasks the detail lists of `open`, which is how `c` works with a task open. In
    /// Upcoming, with every completed subtask old, that only toggles between all and none.
    pub(super) fn cycle_done_for(
        &mut self,
        open: TaskId,
    ) -> Option<(CompletedFilter, RowsChanged)> {
        let seen = |app: &Self, done| {
            let ids: Vec<TaskId> = app
                .shown_subtasks_under(open, done)
                .iter()
                .map(|t| t.id)
                .collect();
            (app.list.done_shown(done, &app.data), ids)
        };
        let current = self.list.done();
        let before = seen(self, current);
        let mut next = current.next();
        while next != current {
            if seen(self, next) != before {
                return Some((next, self.list.set_done(next, &self.data)));
            }
            next = next.next();
        }
        None
    }

    /// The open task's end comes in sight once the next frame caps the scroll, if `task`
    /// is still the open one: where a comment just added to it is.
    pub fn scroll_to_end_of(&mut self, task: TaskId) {
        if self.detail.task() == Some(task) {
            self.detail.set_scroll(usize::MAX / 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::app::select::Point;
    use crate::tui::tests::fixture::open_url;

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

    #[test]
    fn only_a_dragged_selection_of_the_task_shown_counts() {
        let mut detail = Detail::default();
        let task = TaskId::now_v7();
        let point = Point { row: 0, col: 0 };
        let pressed = Selection {
            panel: TextPanel::Detail,
            task,
            width: 40,
            anchor: point,
            head: point,
            dragged: false,
            held: true,
        };
        detail.set_selection(Some(pressed));
        assert_eq!(detail.selection_of(task), None, "not dragged yet");
        let dragged = Selection {
            dragged: true,
            ..pressed
        };
        detail.set_selection(Some(dragged));
        assert_eq!(detail.selection_of(task), Some(&dragged));
        assert_eq!(detail.selection_of(TaskId::now_v7()), None);
        assert_eq!(detail.selection(), Some(dragged));
        assert_eq!(detail.list_selection(), None, "not the list's");
        let listed = Selection {
            panel: TextPanel::List,
            ..dragged
        };
        detail.set_selection(Some(listed));
        assert_eq!(detail.selection_of(task), None, "not the detail's");
        assert_eq!(detail.list_selection(), Some(&listed));
    }

    #[test]
    fn copied_text_waits_for_the_clipboard_once() {
        let mut detail = Detail::default();
        detail.copy("milk".into());
        assert_eq!(detail.take_clipboard().as_deref(), Some("milk"));
        assert_eq!(detail.take_clipboard(), None);
    }

    #[test]
    fn an_address_waits_to_be_opened_once() {
        let mut detail = Detail::default();
        detail.open_url(open_url("https://example.com"));
        assert_eq!(detail.take_to_open(), Some(open_url("https://example.com")));
        assert_eq!(detail.take_to_open(), None);
    }
}
