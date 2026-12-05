//! Layout thresholds that both the state and the view read. Panels share the width only
//! when each one gets at least its minimum; otherwise the focused one takes it all.

/// The sidebar's column.
pub const SIDEBAR_WIDTH: u16 = 32;
/// The fewest columns the list gets beside another panel.
pub(in crate::tui) const LIST_MIN_WIDTH: u16 = 50;
/// The fewest columns the detail gets beside the list.
pub(in crate::tui) const DETAIL_MIN_WIDTH: u16 = 45;

/// Below this width the sidebar is hidden.
pub(in crate::tui) const SIDEBAR_MIN_WIDTH: u16 = SIDEBAR_WIDTH + LIST_MIN_WIDTH;
/// Below this width, besides the sidebar, the detail does not fit beside the list.
pub(in crate::tui) const DETAIL_SIDE_MIN_WIDTH: u16 = LIST_MIN_WIDTH + DETAIL_MIN_WIDTH;
