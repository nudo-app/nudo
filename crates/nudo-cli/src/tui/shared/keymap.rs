//! The keys of the list and the open task, in one table: key handling, the footer
//! hints and the help popup all read it, so they cannot drift apart.

use Action::*;
use KeyCode::{BackTab, Backspace, Char, Down, End, Enter, Esc, Home, Left, Right, Tab, Up};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Declares the actions and the list of them, so that a new action cannot be left out of
/// the second. Every action has one row in [`BINDINGS`], which is checked when the code
/// is compiled.
macro_rules! actions {
    (
        $(
            $(#[doc = $doc:expr])*
            $variant:ident
        ),* $(,)?
    ) => {
        /// What a key does. `u8`, so that the check that every action has a binding,
        /// which compares them `as u8`, cannot see two actions as one.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(u8)]
        pub enum Action {
            $(
                $(#[doc = $doc])*
                $variant,
            )*
        }

        /// Every action, in the order they are declared.
        const ALL: &[Action] = &[$(Action::$variant),*];
    };
}

actions! {
    Quit,
    /// Closes the open task, clears the search or the label filter, or leaves the sidebar.
    Back,
    /// Goes back to where the last link to a task was followed from.
    GoBack,
    /// Chooses the next link to another task in the open task.
    NextLink,
    /// Chooses the previous link to another task in the open task.
    PrevLink,
    /// Follows the chosen link to another task.
    FollowLink,
    MoveDown,
    MoveUp,
    /// Marks the task below, or takes the last one off the range, with `shift+↓`.
    SelectDown,
    /// Marks the task above, or takes the last one off the range, with `shift+↑`.
    SelectUp,
    PageDown,
    PageUp,
    Top,
    Bottom,
    /// Moves the focus to the panel on the left; in an open subtask, goes back to its
    /// parent.
    FocusLeft,
    /// Moves the focus to the panel on the right, opening the selected task; in the
    /// open task, opens the highlighted subtask.
    FocusRight,
    NextView,
    PrevView,
    ViewToday,
    ViewUpcoming,
    ViewAll,
    ViewInbox,
    ViewHome,
    /// Marks the task done or not done.
    ToggleDone,
    /// Hands the task to agents with the `open` stage, or takes it back.
    ToggleOpen,
    /// Folds or unfolds the subtasks of the task, or the section.
    Fold,
    /// Adds a task, or a subtask when the open task has the focus.
    Add,
    EditTitle,
    EditDue,
    DueToday,
    PostponeDue,
    BringForwardDue,
    /// Edits the notes in the TUI, or in the editor when they span several lines.
    EditNotes,
    /// Edits the notes in `$VISUAL`/`$EDITOR`.
    EditNotesExternal,
    /// Adds a comment to the task.
    Comment,
    /// Replies to the highlighted comment.
    Reply,
    /// Asks which project to move the task to.
    Move,
    /// Asks which task the task depends on.
    Depend,
    /// Opens the picker of the task's labels.
    EditLabels,
    /// Opens the picker of the labels to filter the list by.
    FilterLabels,
    Delete,
    /// Moves the task one place down or up among its siblings.
    ReorderDown,
    ReorderUp,
    /// Takes back the last change made in this session.
    Undo,
    CycleDone,
    /// Switches the factory view: the list grouped by stage.
    ToggleFactory,
    /// Opens the popup that chooses the layout of the factory view.
    FactoryLayout,
    Search,
    ToggleSidebar,
    /// Shows the focused panel, the list or the open task, over the whole screen, or back.
    Maximize,
    /// Shows or hides the short id of the tasks.
    ToggleIds,
    /// Opens the project dashboard over the whole screen.
    Dashboard,
    Help,
    /// Shows what changed in the latest version.
    WhatsNew,
    /// Shows the versions of nudo and nudod, and how to update them.
    Versions,
    /// Shows the pending invitations to projects, to accept or decline them.
    Invitations,
}

/// Every action has exactly one row in [`BINDINGS`], and the rows are the only place where
/// an action is bound to a key. The check runs when the code is compiled, so an action
/// without a row is a build error and not a panic in the middle of a session.
///
/// The actions are compared as numbers, because `PartialEq` cannot be called in a `const`.
/// `Action` has to keep being `Copy`: the check copies the action of a row out of the
/// table, which a `const` cannot borrow.
const _: () = {
    let mut action = 0;
    while action < ALL.len() {
        let wanted = ALL[action] as u8;
        let mut rows = 0;
        let mut row = 0;
        while row < BINDINGS.len() {
            if BINDINGS[row].action as u8 == wanted {
                rows += 1;
            }
            row += 1;
        }
        assert!(rows == 1, "every action has exactly one binding");
        action += 1;
    }
};

/// How many lines a page moves: the list, the open task, the popups and the results of a
/// search all move a page at a time. It is signed, because a page up goes the other way.
pub const PAGE: isize = 10;

/// The same page as a count of lines, for the places that only scroll forward.
pub const PAGE_LINES: usize = PAGE.unsigned_abs();

/// Whether a key waits in [`crate::tui::runtime::input_queue::InputQueue`] for the writes before it. Every
/// row of [`BINDINGS`] states it, so a new action cannot leave it out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Writes {
    /// It writes, or reads a value that a write on its way could change: it waits.
    /// Quitting waits for the writes to end, and `m` lists the projects a move may change.
    Maybe,
    /// It moves around or changes what the screen shows: it goes ahead. `J`/`K` are here:
    /// they only move the task on screen, and the write goes later, once they stop; see
    /// [`crate::tui::app::App::reorder_due`].
    No,
}

/// A description resolved when it is shown, so that it follows the language.
type Label = fn() -> String;

pub struct Binding {
    pub keys: &'static [KeyCode],
    pub action: Action,
    /// Keys and description in the help popup; `None` when a previous row covers it.
    pub help: Option<(&'static str, Label)>,
    /// Keys and label in the footer, for the actions that have a hint there.
    pub hint: Option<(&'static str, Label)>,
    /// With a subtask highlighted in the open task, the action targets that subtask.
    /// These are the keys for a task, which do nothing in the sidebar, except delete: there
    /// it acts on the project.
    pub on_subtask: bool,
    /// Whether the key waits for the writes before it.
    pub writes: Writes,
}

const fn bind(keys: &'static [KeyCode], action: Action, writes: Writes) -> Binding {
    Binding {
        keys,
        action,
        help: None,
        hint: None,
        on_subtask: false,
        writes,
    }
}

impl Binding {
    const fn help(self, keys: &'static str, what: Label) -> Self {
        Self {
            help: Some((keys, what)),
            ..self
        }
    }

    const fn hint(self, keys: &'static str, what: Label) -> Self {
        Self {
            hint: Some((keys, what)),
            ..self
        }
    }

    const fn on_subtask(self) -> Self {
        Self {
            on_subtask: true,
            ..self
        }
    }
}

/// Every binding, in help order.
pub const BINDINGS: &[Binding] = &[
    bind(&[Down], MoveDown, Writes::No).help("↑ ↓ ← → | enter", || fl!("tui-help-move")),
    bind(&[Up], MoveUp, Writes::No),
    // Chosen by [`action`] from the arrows with `shift`, not by a key of its own.
    bind(&[], SelectDown, Writes::No).help("⇧↑ ⇧↓", || fl!("tui-help-select-range")),
    bind(&[], SelectUp, Writes::No),
    bind(&[KeyCode::PageDown], PageDown, Writes::No),
    bind(&[KeyCode::PageUp], PageUp, Writes::No),
    bind(&[Left], FocusLeft, Writes::No),
    bind(&[Right], FocusRight, Writes::No),
    bind(&[Home], Top, Writes::No).help("home / end", || fl!("tui-help-top-bottom")),
    bind(&[End], Bottom, Writes::No),
    bind(&[Tab], NextView, Writes::No).help("tab / ⇧tab", || fl!("tui-help-next-view")),
    bind(&[BackTab], PrevView, Writes::No),
    bind(&[Char('1')], ViewToday, Writes::No).help("1 2 3 4", || fl!("tui-help-views")),
    bind(&[Char('2')], ViewUpcoming, Writes::No),
    bind(&[Char('3')], ViewAll, Writes::No),
    bind(&[Char('4')], ViewInbox, Writes::No),
    bind(&[Char('0')], ViewHome, Writes::No).help("0", || fl!("tui-help-home")),
    bind(&[Esc], Back, Writes::No)
        .help("esc", || fl!("tui-help-close"))
        .hint("esc", || fl!("tui-hint-close")),
    bind(&[Char(']')], NextLink, Writes::No).help("] / [", || fl!("tui-help-links")),
    bind(&[Char('[')], PrevLink, Writes::No),
    bind(&[Enter], FollowLink, Writes::No),
    bind(&[Char('\'')], GoBack, Writes::No).help("'", || fl!("tui-help-go-back")),
    bind(&[Char('x')], ToggleDone, Writes::Maybe)
        .help("x", || fl!("tui-help-done"))
        .hint("x", || fl!("tui-hint-done"))
        .on_subtask(),
    bind(&[Char('o')], ToggleOpen, Writes::Maybe)
        .help("o", || fl!("tui-help-open"))
        .hint("o", || fl!("tui-hint-open"))
        .on_subtask(),
    bind(&[Char(' ')], Fold, Writes::No)
        .help("space", || fl!("tui-help-fold"))
        .hint("space", || fl!("tui-hint-fold")),
    bind(&[Char('a')], Add, Writes::Maybe)
        .help("a", || fl!("tui-help-add"))
        .hint("a", || fl!("tui-hint-add")),
    bind(&[Char('e')], EditTitle, Writes::Maybe)
        .help("e", || fl!("tui-help-edit"))
        .hint("e", || fl!("tui-hint-edit"))
        .on_subtask(),
    bind(&[Char('d')], EditDue, Writes::Maybe)
        .help("d", || fl!("tui-help-due"))
        .hint("d", || fl!("tui-hint-due"))
        .on_subtask(),
    bind(&[Char('t')], DueToday, Writes::Maybe)
        .help("t", || fl!("tui-help-due-today"))
        .on_subtask(),
    bind(&[Char('+')], PostponeDue, Writes::Maybe)
        .help("+", || fl!("tui-help-postpone"))
        .on_subtask(),
    bind(&[Char('-')], BringForwardDue, Writes::Maybe)
        .help("-", || fl!("tui-help-bring-forward"))
        .on_subtask(),
    bind(&[Char('n')], EditNotes, Writes::Maybe)
        .help("n", || fl!("tui-help-notes"))
        .hint("n", || fl!("tui-hint-notes"))
        .on_subtask(),
    bind(&[Char('N')], EditNotesExternal, Writes::Maybe)
        .help("N", || fl!("tui-help-notes-editor"))
        .on_subtask(),
    bind(&[Char('C')], Comment, Writes::Maybe)
        .help("C", || fl!("tui-help-comment"))
        .hint("C", || fl!("tui-hint-comment"))
        .on_subtask(),
    bind(&[Char('r')], Reply, Writes::Maybe)
        .help("r", || fl!("tui-help-reply"))
        .hint("r", || fl!("tui-hint-reply")),
    bind(&[Char('m')], Move, Writes::Maybe)
        .help("m", || fl!("tui-help-move-task"))
        .on_subtask(),
    bind(&[Char('D')], Depend, Writes::Maybe)
        .help("D", || fl!("tui-help-depend"))
        .on_subtask(),
    bind(&[Char('L')], EditLabels, Writes::Maybe)
        .help("L", || fl!("tui-help-labels"))
        .on_subtask(),
    bind(&[Char('l')], FilterLabels, Writes::No).help("l", || fl!("tui-help-label-filter")),
    // The key labelled "delete" on a Mac keyboard sends Backspace.
    bind(&[KeyCode::Delete, Backspace], Delete, Writes::Maybe)
        .help("del | bksp", || fl!("tui-help-delete"))
        .hint("del", || fl!("tui-hint-delete"))
        .on_subtask(),
    bind(&[Char('j')], ReorderDown, Writes::No)
        .help("j / k", || fl!("tui-help-reorder"))
        .hint("j k", || fl!("tui-hint-reorder"))
        .on_subtask(),
    bind(&[Char('k')], ReorderUp, Writes::No).on_subtask(),
    bind(&[Char('u')], Undo, Writes::Maybe).help("u", || fl!("tui-help-undo")),
    bind(&[Char('c')], CycleDone, Writes::No).help("c", || fl!("tui-help-cycle-done")),
    bind(&[Char('f')], ToggleFactory, Writes::No).help("f", || fl!("tui-help-factory")),
    bind(&[Char('F')], FactoryLayout, Writes::No).help("F", || fl!("tui-help-factory-layout")),
    bind(&[Char('s'), Char('/')], Search, Writes::No)
        .help("s | /", || fl!("tui-help-search"))
        .hint("s", || fl!("tui-hint-search")),
    bind(&[Char('b')], ToggleSidebar, Writes::No).help("b", || fl!("tui-help-sidebar")),
    bind(&[Char('z')], Maximize, Writes::No).help("z", || fl!("tui-help-maximize")),
    bind(&[Char('i')], ToggleIds, Writes::No).help("i", || fl!("tui-help-ids")),
    bind(&[Char('p')], Dashboard, Writes::No).help("p", || fl!("tui-help-dashboard")),
    bind(&[Char('q')], Quit, Writes::Maybe).help("q", || fl!("tui-help-quit")),
    bind(&[Char('?'), Char('h')], Help, Writes::No)
        .help("? | h", || fl!("tui-help-help"))
        .hint("?", || fl!("tui-hint-help")),
    bind(&[Char('w')], WhatsNew, Writes::No).help("w", || fl!("tui-help-news")),
    bind(&[Char('v')], Versions, Writes::No).help("v", || fl!("tui-help-versions")),
    bind(&[Char('I')], Invitations, Writes::No).help("I", || fl!("tui-help-invitations")),
];

/// The footer hints, left to right; a narrow footer drops them from the right.
pub const HINTS: &[Action] = &[
    Add,
    ToggleDone,
    ToggleOpen,
    Fold,
    EditDue,
    EditTitle,
    EditNotes,
    Comment,
    Delete,
    ReorderDown,
    Search,
];

/// The action bound to a key, if any. Modifiers are ignored, but for `ctrl+p`, which opens
/// the help as in other programs, unlisted, and not the dashboard as `p` does, and for
/// `shift` on the up and down arrows, which mark a range of tasks: where that means
/// nothing, [`Action::plain`] gives the plain arrow back.
pub fn action(key: KeyEvent) -> Option<Action> {
    if key.code == Char('p') && key.modifiers.contains(KeyModifiers::CONTROL) {
        return Some(Help);
    }
    if key.modifiers.contains(KeyModifiers::SHIFT) {
        match key.code {
            Down => return Some(SelectDown),
            Up => return Some(SelectUp),
            _ => {}
        }
    }
    BINDINGS
        .iter()
        .find(|b| b.keys.contains(&key.code))
        .map(|b| b.action)
}

/// A group of the help popup: its title and its actions, in the order they show. In the
/// keys of a row, `|` separates keys that do the same and `/` the keys of opposite actions,
/// in the order the description says them.
pub struct HelpGroup {
    pub title: Label,
    pub actions: &'static [Action],
}

/// The groups of the help popup, in order. Every binding with help is in one of them.
pub const HELP: &[HelpGroup] = &[
    HelpGroup {
        title: || fl!("tui-help-group-navigation"),
        actions: &[MoveDown, SelectDown, Top, NextLink, GoBack],
    },
    HelpGroup {
        title: || fl!("tui-help-group-views"),
        actions: &[
            NextView,
            ViewToday,
            ViewHome,
            ToggleFactory,
            FactoryLayout,
            CycleDone,
            Fold,
            Back,
        ],
    },
    HelpGroup {
        title: || fl!("tui-help-group-tasks"),
        actions: &[
            Add,
            EditTitle,
            ToggleDone,
            ToggleOpen,
            EditDue,
            DueToday,
            PostponeDue,
            BringForwardDue,
            ReorderDown,
            Move,
            Depend,
            Delete,
            ToggleIds,
            Undo,
        ],
    },
    HelpGroup {
        title: || fl!("tui-help-group-notes"),
        actions: &[EditNotes, EditNotesExternal, Comment, Reply],
    },
    HelpGroup {
        title: || fl!("tui-help-group-labels"),
        actions: &[EditLabels, FilterLabels, Search],
    },
    HelpGroup {
        title: || fl!("tui-help-group-screen"),
        actions: &[ToggleSidebar, Maximize, Dashboard],
    },
    HelpGroup {
        title: || fl!("tui-help-group-general"),
        actions: &[Help, WhatsNew, Versions, Invitations, Quit],
    },
];

/// The groups of the help popup, each with its title and its rows of keys and description.
pub fn help_groups() -> impl Iterator<Item = (String, Vec<(&'static str, String)>)> {
    HELP.iter().map(|group| {
        let rows = (group.actions.iter())
            .filter_map(|action| action.binding().help)
            .map(|(keys, what)| (keys, what()))
            .collect();
        ((group.title)(), rows)
    })
}

/// The rows of the help popup, every group's in order.
#[cfg(test)]
pub fn help_rows() -> impl Iterator<Item = (&'static str, String)> {
    help_groups().flat_map(|(_, rows)| rows)
}

impl Action {
    fn binding(self) -> &'static Binding {
        BINDINGS
            .iter()
            .find(|b| b.action == self)
            .expect("every action has a binding")
    }

    /// Whether the action moves the selection, which may bring it close enough to the
    /// end of the list to load more completed tasks.
    pub fn moves(self) -> bool {
        matches!(
            self,
            MoveDown | MoveUp | SelectDown | SelectUp | PageDown | PageUp | Bottom
        )
    }

    /// The action where marking a range means nothing: `shift+↓` and `shift+↑` are the
    /// plain arrows there.
    pub fn plain(self) -> Self {
        match self {
            SelectDown => MoveDown,
            SelectUp => MoveUp,
            other => other,
        }
    }

    /// Whether, with a subtask highlighted in the open task, the action targets it.
    pub fn on_subtask(self) -> bool {
        self.binding().on_subtask
    }

    /// Whether it writes, or reads a value that a write on its way could change, so that
    /// it waits for the writes before it; its row in [`BINDINGS`] says.
    pub fn may_write(self) -> bool {
        self.binding().writes == Writes::Maybe
    }

    /// Keys and label of the action's footer hint.
    pub fn hint(self) -> Option<(&'static str, String)> {
        self.binding().hint.map(|(keys, what)| (keys, what()))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_key_is_bound_once() {
        let mut keys = HashSet::new();
        for binding in BINDINGS {
            for key in binding.keys {
                assert!(keys.insert(*key), "{key:?} is bound twice");
            }
        }
    }

    #[test]
    fn every_footer_hint_has_a_label() {
        for action in HINTS.iter().chain([&Help, &Back]) {
            assert!(action.hint().is_some(), "{action:?}");
        }
    }

    #[test]
    fn the_actions_that_may_write_are_these() {
        let writing: Vec<Action> = ALL.iter().filter(|a| a.may_write()).copied().collect();
        assert_eq!(
            writing,
            [
                Quit,
                ToggleDone,
                ToggleOpen,
                Add,
                EditTitle,
                EditDue,
                DueToday,
                PostponeDue,
                BringForwardDue,
                EditNotes,
                EditNotesExternal,
                Comment,
                Reply,
                Move,
                Depend,
                EditLabels,
                Delete,
                Undo,
            ]
        );
    }

    #[test]
    fn keys_for_a_task_act_on_the_highlighted_subtask() {
        let keys: HashSet<KeyCode> = BINDINGS
            .iter()
            .filter(|b| b.on_subtask)
            .flat_map(|b| b.keys)
            .copied()
            .collect();
        assert_eq!(
            keys,
            HashSet::from([
                Char('x'),
                Char('o'),
                Char('e'),
                Char('d'),
                Char('t'),
                Char('+'),
                Char('-'),
                Char('n'),
                Char('N'),
                Char('C'),
                Char('m'),
                Char('D'),
                Char('L'),
                Char('j'),
                Char('k'),
                KeyCode::Delete,
                Backspace,
            ])
        );
    }
}
