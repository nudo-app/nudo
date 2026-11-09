//! The detail panel: the open task, how far it is scrolled and which of its subtasks is
//! highlighted; the text selected in it with the mouse; and the text copied from it, until
//! the event loop puts it on the terminal's clipboard.

use nudo_core::model::TaskId;

use crate::tui::app::select::Selection;

/// The open task. It outlives the focus: moving to the list leaves it on screen.
struct OpenTask {
    task: TaskId,
    /// First visible line, capped by drawing at the last screenful.
    scroll: usize,
    /// The highlighted subtask, which keys act on instead of the task.
    subtask: Option<TaskId>,
}

#[derive(Default)]
pub struct Detail {
    open: Option<OpenTask>,
    /// Text selected with the mouse in the detail.
    selection: Option<Selection>,
    /// Text to put on the terminal's clipboard, once the event loop gets to it.
    clipboard: Option<String>,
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
        self.open.as_ref()?.subtask
    }

    /// Opens a task from its top, with no subtask highlighted; `None` closes it.
    pub(super) fn open(&mut self, task: Option<TaskId>) {
        self.open = task.map(|task| OpenTask {
            task,
            scroll: 0,
            subtask: None,
        });
    }

    /// Scrolls the open task to `line`; the next frame caps it at the last screenful.
    pub(super) fn set_scroll(&mut self, line: usize) {
        if let Some(open) = &mut self.open {
            open.scroll = line;
        }
    }

    /// Highlights a subtask of the open task, or none.
    pub(super) fn highlight(&mut self, subtask: Option<TaskId>) {
        if let Some(open) = &mut self.open {
            open.subtask = subtask;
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
            .filter(|s| s.task == task && s.dragged)
    }

    /// Leaves `text` for the event loop to put on the clipboard.
    pub(super) fn copy(&mut self, text: String) {
        self.clipboard = Some(text);
    }

    /// Text waiting to be put on the clipboard.
    pub(super) fn take_clipboard(&mut self) -> Option<String> {
        self.clipboard.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::app::select::Point;

    #[test]
    fn opening_a_task_starts_from_its_top_with_no_subtask() {
        let mut detail = Detail::default();
        let (task, subtask) = (TaskId::now_v7(), TaskId::now_v7());
        detail.set_scroll(3);
        detail.highlight(Some(subtask));
        assert_eq!(
            (detail.task(), detail.scroll(), detail.subtask()),
            (None, None, None)
        );

        detail.open(Some(task));
        detail.set_scroll(3);
        detail.highlight(Some(subtask));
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
    fn only_a_dragged_selection_of_the_task_shown_counts() {
        let mut detail = Detail::default();
        let task = TaskId::now_v7();
        let point = Point { row: 0, col: 0 };
        let pressed = Selection {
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
    }

    #[test]
    fn copied_text_waits_for_the_clipboard_once() {
        let mut detail = Detail::default();
        detail.copy("milk".into());
        assert_eq!(detail.take_clipboard().as_deref(), Some("milk"));
        assert_eq!(detail.take_clipboard(), None);
    }
}
