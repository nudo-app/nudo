//! The leaves of the TUI: read by more than one of the state, the update handlers, the
//! components and the view, and importing nothing from the TUI but each other.

pub(in crate::tui) mod anim;
pub(in crate::tui) mod at_date;
pub(in crate::tui) mod comment_rights;
pub(in crate::tui) mod dates;
pub(in crate::tui) mod effect;
pub(in crate::tui) mod factory_layout;
pub(in crate::tui) mod keymap;
pub(in crate::tui) mod layout;
pub(in crate::tui) mod links;
pub(in crate::tui) mod live;
pub(in crate::tui) mod markdown_inline;
pub(in crate::tui) mod msg;
pub(in crate::tui) mod news;
pub(in crate::tui) mod pill;
pub(in crate::tui) mod resume;
pub(in crate::tui) mod settings;
pub(in crate::tui) mod text;
pub(in crate::tui) mod theme;
pub(in crate::tui) mod undo;
pub(in crate::tui) mod update;
pub(in crate::tui) mod versions;
