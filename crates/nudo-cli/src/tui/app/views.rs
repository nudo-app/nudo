//! The views the list can show, and the ways of showing completed tasks in them.

use nudo_core::model::ProjectId;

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

/// `c` steps through them in declaration order. The detail applies the same date rule to
/// the completed subtasks of the open task, without the view part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletedFilter {
    /// Today's (at the end of the Today section) and yesterday's (in their own section).
    Recent,
    /// Also the older ones, in a Completed section loaded a page at a time.
    All,
    Hidden,
    /// Only today's.
    Today,
}

impl CompletedFilter {
    pub(in crate::tui) fn next(self) -> Self {
        match self {
            Self::Recent => Self::All,
            Self::All => Self::Hidden,
            Self::Hidden => Self::Today,
            Self::Today => Self::Recent,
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
