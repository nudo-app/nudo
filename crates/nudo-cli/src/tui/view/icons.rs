//! Nerd Font icons, shown with the `tui.icons` setting. Each one is followed by a written
//! space wherever it is drawn: terminals such as Ghostty and kitty draw these glyphs at two
//! cells only when a space follows, and shrink them to one cell next to anything else.

/// Branch (`nf-dev-git_branch`), for a project that is a git repo and for a task with
/// remotes (links to issues or PRs) in the list.
pub const GIT: &str = "\u{e725}";
/// Clock (`nf-fa-clock_o`).
pub const TODAY: &str = "\u{f017}";
/// Calendar (`nf-fa-calendar`).
pub const UPCOMING: &str = "\u{f073}";
/// Double angle right (`nf-fa-angle_double_right`), the button that shows the sidebar.
pub const UNFOLD: &str = "\u{f101}";
/// Double angle left (`nf-fa-angle_double_left`), the button that hides the sidebar.
pub const FOLD: &str = "\u{f100}";
/// Outward arrows (`nf-fa-expand`), the button that puts the list or the open task over the whole
/// screen.
pub const EXPAND: &str = "\u{f065}";
/// Inward arrows (`nf-fa-compress`), the button that puts it back in its place.
pub const COMPRESS: &str = "\u{f066}";
/// List (`nf-fa-list`).
pub const ALL: &str = "\u{f03a}";
/// Inbox tray (`nf-fa-inbox`).
pub const INBOX: &str = "\u{f01c}";
/// Tag (`nf-fa-tag`), the button that filters the list by labels.
pub const TAG: &str = "\u{f02b}";
/// Laptop (`nf-fa-laptop`), connected to a server on this machine.
pub const LOCAL: &str = "\u{f109}";
/// Server (`nf-fa-server`), connected to a remote server.
pub const REMOTE: &str = "\u{f233}";
/// Rotating arrows (`nf-fa-refresh`), connecting.
pub const CONNECTING: &str = "\u{f021}";
/// Broken link (`nf-fa-chain_broken`), offline.
pub const OFFLINE: &str = "\u{f127}";
/// Sticky note (`nf-fa-sticky_note_o`), a task with notes; the space before sets it off the
/// title and the one after lets the terminal draw it big.
pub const NOTES: &str = " \u{f24a} ";
/// Speech bubble (`nf-fa-comment_o`), a task with comments; spaces as in [`NOTES`].
pub const COMMENTS: &str = " \u{f0e5} ";
/// [`NOTES`] then [`COMMENTS`], a task with both.
/// The extra space between them keeps the first, drawn over the space after it, off the second.
pub const NOTES_AND_COMMENTS: &str = " \u{f24a}  \u{f0e5} ";
/// Bolt (`nf-fa-bolt`), before a task's stage, which is set automatically.
pub const AUTO: &str = "\u{f0e7}";
/// Warning sign (`nf-fa-warning`), overdue.
pub const OVERDUE: &str = "\u{f071}";
