//! The runtime side of the TUI: the event loop, the messages it carries, the worker thread
//! and the effects it runs against the server, the main-thread side of writes, the live
//! stream, `--follow`, the system's opener for links and `tui.json`.

pub(in crate::tui) mod delete_question;
pub(in crate::tui) mod effect;
pub(in crate::tui) mod event_loop;
pub(in crate::tui) mod follow;
pub(in crate::tui) mod live;
pub(in crate::tui) mod msg;
pub(in crate::tui) mod opener;
pub(in crate::tui) mod state;
pub(in crate::tui) mod worker;
pub(in crate::tui) mod write;
