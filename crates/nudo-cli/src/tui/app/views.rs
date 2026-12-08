//! The views the list can show, and the ways of showing completed tasks in them.

use nudo_core::model::ProjectId;

use super::App;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum View {
    /// Overdue and due today, every project.
    Today,
    /// Due after today, every project, grouped by date.
    Upcoming,
    /// Every project.
    All,
    Project(ProjectId),
}

/// `c` steps through them in declaration order. The detail does not follow it: it lists
/// every subtask of the open task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletedFilter {
    /// Only today's: the list opens with it.
    Today,
    /// Today's and yesterday's, each in their own section.
    Recent,
    /// Also the older ones, in a Completed section loaded a page at a time.
    All,
    Hidden,
}

impl CompletedFilter {
    /// The one the list opens with.
    pub const DEFAULT: Self = Self::Today;
}

impl CompletedFilter {
    pub(in crate::tui) fn next(self) -> Self {
        match self {
            Self::Today => Self::Recent,
            Self::Recent => Self::All,
            Self::All => Self::Hidden,
            Self::Hidden => Self::Today,
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Recent => fl!("tui-done-recent"),
            Self::All => fl!("tui-done-all"),
            Self::Hidden => fl!("tui-done-none"),
            Self::Today => fl!("tui-done-today"),
        }
    }
}

impl App {
    /// Lists no completed task, which takes their filter off the header.
    pub(in crate::tui) fn reset_done(&mut self) {
        if self.list.done() == CompletedFilter::Hidden {
            return;
        }
        let rows = self.list.set_done(CompletedFilter::Hidden, &self.data);
        self.rows_changed(rows);
        self.follow_selection();
        let what = CompletedFilter::Hidden.label();
        self.set_status(fl!("tui-done-shown", what = what), false);
    }
}
