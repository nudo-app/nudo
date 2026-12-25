//! The runtime side of the TUI: the event loop, the messages it carries, the worker thread
//! and the effects it runs against the server, the main-thread side of writes, the live
//! stream, `--follow`, the settings that reload, the system's opener for links and `tui.json`.

pub(in crate::tui) mod backup_dir;
pub(in crate::tui) mod comments;
pub(in crate::tui) mod dependencies;
pub(in crate::tui) mod editor;
pub(in crate::tui) mod effect;
pub(in crate::tui) mod event_loop;
pub(in crate::tui) mod exe_watch;
pub(in crate::tui) mod follow;
pub(in crate::tui) mod input_queue;
pub(in crate::tui) mod invitations;
pub(in crate::tui) mod label_choices;
pub(in crate::tui) mod label_edits;
pub(in crate::tui) mod late_reply;
pub(in crate::tui) mod live;
pub(in crate::tui) mod load;
pub(in crate::tui) mod many;
pub(in crate::tui) mod msg;
pub(in crate::tui) mod notes;
pub(in crate::tui) mod opener;
pub(in crate::tui) mod relaunch;
pub(in crate::tui) mod resume;
pub(in crate::tui) mod server_keys;
pub(in crate::tui) mod server_url;
pub(in crate::tui) mod settings;
pub(in crate::tui) mod state;
pub(in crate::tui) mod stats;
pub(in crate::tui) mod terminal_colours;
pub(in crate::tui) mod terminal_ground;
pub(in crate::tui) mod update_check;
pub(in crate::tui) mod upgrade;
pub(in crate::tui) mod worker;
pub(in crate::tui) mod write;
