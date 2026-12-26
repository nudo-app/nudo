//! How the factory view draws its stages: as sections of one list, or as columns of a board
//! (a kanban), which by default depends on the width.

use serde::{Deserialize, Serialize};

use super::layout::board_fit;

/// The columns that have to fit for [`FactoryLayout::Auto`] to draw the board.
const AUTO_COLUMNS: usize = 3;

/// The layout of the factory view the user chose.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FactoryLayout {
    List,
    Kanban,
    /// The board when three columns or more fit, else the list. Also what a layout this
    /// build does not know reads as, so that it does not lose the rest of `tui.json`.
    /// Last: serde only takes `other` on the last variant.
    #[default]
    #[serde(other)]
    Auto,
}

impl FactoryLayout {
    /// Every layout, in the order the popup lists them.
    pub const ALL: [Self; 3] = [Self::Auto, Self::List, Self::Kanban];

    /// Its name in the popup, on the button of the list and in the footer.
    pub fn label(self) -> String {
        match self {
            Self::Auto => fl!("tui-factory-layout-auto"),
            Self::List => fl!("tui-factory-layout-list"),
            Self::Kanban => fl!("tui-factory-layout-kanban"),
        }
    }

    /// Whether the factory view is a board when its panel has `room` columns for it. It
    /// depends on the width only, not on how many stages there are, so that a task that
    /// changes stage never changes the layout.
    pub fn board(self, room: u16) -> bool {
        match self {
            Self::Auto => board_fit(room) >= AUTO_COLUMNS,
            Self::List => false,
            Self::Kanban => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_is_a_board_when_three_columns_fit() {
        for (room, auto) in [(85, false), (86, true)] {
            assert_eq!(FactoryLayout::Auto.board(room), auto, "{room}");
            assert!(!FactoryLayout::List.board(room), "{room}");
            assert!(FactoryLayout::Kanban.board(room), "{room}");
        }
        assert!(FactoryLayout::Kanban.board(0));
    }
}
