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
/// Double angle left (`nf-fa-angle_double_left`), the button that brings back what is to the
/// left (the sidebar, or the list over a lone detail), the one that hides the sidebar and the
/// one that closes the dashboard.
pub const ANGLES_LEFT: &str = "\u{f100}";
/// Double angle right (`nf-fa-angle_double_right`), the one that keeps a sidebar on screen
/// only while it has the keys.
pub const ANGLES_RIGHT: &str = "\u{f101}";
/// Outward arrows (`nf-fa-expand`), the button that puts the list or the open task over the whole
/// screen.
pub const EXPAND: &str = "\u{f065}";
/// Inward arrows (`nf-fa-compress`), the button that puts it back in its place.
pub const COMPRESS: &str = "\u{f066}";
/// List (`nf-fa-list`).
pub const ALL: &str = "\u{f03a}";
/// Inbox tray (`nf-fa-inbox`).
pub const INBOX: &str = "\u{f01c}";
/// Gear (`nf-fa-cog`), the button that opens the project dashboard.
pub const GEAR: &str = "\u{f013}";
/// Tag (`nf-fa-tag`), the button that filters the list by labels.
pub const TAG: &str = "\u{f02b}";
/// Checked box (`nf-fa-check_square_o`), the button that changes which completed tasks the
/// list shows.
pub const DONE_FILTER: &str = "\u{f046}";
/// Magnifying glass (`nf-fa-search`), the button that searches the list.
pub const SEARCH: &str = "\u{f002}";
/// Factory (`nf-fa-industry`), the button that switches the factory view.
pub const FACTORY: &str = "\u{f275}";
/// The layout of the factory view.
pub const COLUMNS: &str = "\u{f0db}";
/// Laptop (`nf-fa-laptop`), a server on this machine.
pub const LOCAL: &str = "\u{f109}";
/// Arrow in a circle pointing up (`nf-fa-arrow_circle_up`), before the notice of a newer version.
pub const UPDATE: &str = "\u{f0aa}";
/// Pending invitations to projects.
pub const INVITATION: &str = "\u{f0e0}";
/// Rotating arrows (`nf-fa-refresh`), before the notice of a version already installed, which
/// only needs nudo to start again.
pub const RELAUNCH: &str = "\u{f021}";
/// Server (`nf-fa-server`), before the warning that the server speaks another API level.
pub const SERVER: &str = "\u{f233}";
/// Rotating arrows (`nf-fa-refresh`), connecting.
pub const CONNECTING: &str = "\u{f021}";
/// Cloud (`nf-oct-cloud`), the server while it is not offline.
pub const CLOUD: &str = "\u{f4ac}";
/// Cloud offline (`nf-oct-cloud_offline`), offline.
pub const OFFLINE: &str = "\u{f4ad}";
/// Note (`nf-cod-note`), a task with notes.
pub const NOTES: &str = "\u{eb26}";
/// Comment discussion (`nf-cod-comment_discussion`), a task with comments.
pub const COMMENTS: &str = "\u{eac7}";
/// Question mark in an outlined circle (`nf-fa-question_circle_o`), a task with open questions.
pub const QUESTION: &str = "\u{f29c}";
/// Between two icons of a task row: a space after the glyph, so the terminal draws it
/// large, then a non-breaking space to set it off the next.
pub const MARK_GAP: &str = " \u{a0}";
/// Bolt (`nf-fa-bolt`), before a task's stage, which is set automatically.
pub const AUTO: &str = "\u{f0e7}";
/// Pencil (`nf-fa-pencil`), the button that edits a comment.
pub const EDIT: &str = "\u{f040}";
/// Trash can (`nf-fa-trash_o`), the button that deletes a comment.
pub const DELETE: &str = "\u{f014}";
/// Curved arrow (`nf-fa-reply`), the button that replies to a comment.
pub const REPLY: &str = "\u{f112}";
/// Two people (`nf-fa-users`), before the name of a project that is shared.
pub const SHARED: &str = "\u{f0c0}";
/// Warning sign (`nf-fa-warning`), overdue.
pub const OVERDUE: &str = "\u{f071}";
