//! How a frame shares its width between the panels: what a press of the mouse keeps.

use nudo_core::model::TaskId;

/// Where the sidebar goes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SidebarAt {
    /// Too narrow for its column, it takes the whole width.
    Alone,
    Column,
    #[default]
    Hidden,
}

/// Where the open task goes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DetailAt {
    Beside,
    /// Without room for both, it takes the whole width while it has the focus.
    Alone,
    /// None is open, or it leaves the room to the list.
    #[default]
    Hidden,
}

/// Which panels a frame draws, and how wide the columns of its row are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Columns {
    /// The width of the screen they were laid out for.
    pub width: u16,
    pub sidebar: SidebarAt,
    /// Whether the sidebar is there only because it has the keys.
    pub peeked: bool,
    /// There is room for the detail beside the list.
    pub room_beside: bool,
    pub detail: DetailAt,
    /// The factory view, when on, is a board at this width.
    pub board: bool,
    /// The task of the first column of the row of the list and the details beside it, when
    /// the list has left it.
    pub first: Option<TaskId>,
    /// How wide each column of a task is in that row. The list, when there, has the rest.
    pub details: Vec<u16>,
}

impl Columns {
    /// Whether the list is on screen.
    pub const fn list(&self) -> bool {
        !matches!(self.sidebar, SidebarAt::Alone)
            && !matches!(self.detail, DetailAt::Alone)
            && self.first.is_none()
    }
}
