//! The keys of the list and the open task, in one table: key handling, the footer
//! hints and the help popup all read it, so they cannot drift apart.

use Action::*;
use KeyCode::{BackTab, Backspace, Char, Down, End, Esc, Home, Left, Right, Tab, Up};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Quit,
    /// Closes the open task, clears the search or leaves the sidebar.
    Back,
    MoveDown,
    MoveUp,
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
    /// Marks the task done or not done, or folds the section.
    ToggleDone,
    /// Adds a task, or a subtask when the open task has the focus.
    Add,
    EditTitle,
    EditDue,
    DueToday,
    PostponeDue,
    /// Edits the notes in the TUI, or in the editor when they span several lines.
    EditNotes,
    /// Edits the notes in `$VISUAL`/`$EDITOR`.
    EditNotesExternal,
    /// Asks which project to move the task to.
    Move,
    Goto,
    Delete,
    /// Moves the task one place down or up among its siblings.
    ReorderDown,
    ReorderUp,
    /// Takes back the last change made in this session.
    Undo,
    CycleDone,
    Search,
    Reload,
    ToggleSidebar,
    Help,
}

impl Action {
    /// Whether it writes, or reads a value that a write on its way could change. These
    /// wait for the writes before them; see [`super::worker::InputQueue`]. `J`/`K` only move the
    /// task on screen: the write goes later, once they stop; see [`super::app::App::reorder_due`].
    pub fn may_write(self) -> bool {
        match self {
            Quit | ToggleDone | Add | Goto | EditTitle | EditDue | DueToday | PostponeDue
            | EditNotes | EditNotesExternal | Move | Delete | Undo => true,
            ReorderDown | ReorderUp | Back | MoveDown | MoveUp | PageDown | PageUp | Top
            | Bottom | FocusLeft | FocusRight | NextView | PrevView | ViewToday | ViewUpcoming
            | ViewAll | ViewInbox | ViewHome | CycleDone | Search | Reload | ToggleSidebar
            | Help => false,
        }
    }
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
}

const fn bind(keys: &'static [KeyCode], action: Action) -> Binding {
    Binding {
        keys,
        action,
        help: None,
        hint: None,
        on_subtask: false,
    }
}

impl Binding {
    const fn help(self, keys: &'static str, what: Label) -> Self {
        Binding {
            help: Some((keys, what)),
            ..self
        }
    }

    const fn hint(self, keys: &'static str, what: Label) -> Self {
        Binding {
            hint: Some((keys, what)),
            ..self
        }
    }

    const fn on_subtask(self) -> Self {
        Binding {
            on_subtask: true,
            ..self
        }
    }
}

/// Every binding, in help order.
pub const BINDINGS: &[Binding] = &[
    bind(&[Down, Char('j')], MoveDown).help("↑ ↓ j k", || fl!("tui-help-move")),
    bind(&[Up, Char('k')], MoveUp),
    bind(&[KeyCode::PageDown], PageDown),
    bind(&[KeyCode::PageUp], PageUp),
    bind(&[Left], FocusLeft)
        .help("← →", || fl!("tui-help-focus"))
        .hint("←", || fl!("tui-hint-tasks")),
    bind(&[Right], FocusRight).hint("→", || fl!("tui-hint-open")),
    bind(&[Home], Top).help("home end", || fl!("tui-help-top-bottom")),
    bind(&[End], Bottom),
    bind(&[Tab], NextView)
        .help("tab ⇧tab", || fl!("tui-help-next-view"))
        .hint("tab", || fl!("tui-hint-view")),
    bind(&[BackTab], PrevView),
    bind(&[Char('1')], ViewToday).help("1 2 3 4", || fl!("tui-help-views")),
    bind(&[Char('2')], ViewUpcoming),
    bind(&[Char('3')], ViewAll),
    bind(&[Char('4')], ViewInbox),
    bind(&[Char('0')], ViewHome).help("0", || fl!("tui-help-home")),
    bind(&[Esc], Back)
        .help("esc", || fl!("tui-help-close"))
        .hint("esc", || fl!("tui-hint-close")),
    bind(&[Char(' ')], ToggleDone)
        .help("space", || fl!("tui-help-done"))
        .hint("space", || fl!("tui-hint-done"))
        .on_subtask(),
    bind(&[Char('a')], Add)
        .help("a", || fl!("tui-help-add"))
        .hint("a", || fl!("tui-hint-add")),
    bind(&[Char('e')], EditTitle)
        .help("e", || fl!("tui-help-edit"))
        .hint("e", || fl!("tui-hint-edit"))
        .on_subtask(),
    bind(&[Char('d')], EditDue)
        .help("d", || fl!("tui-help-due"))
        .hint("d", || fl!("tui-hint-due"))
        .on_subtask(),
    bind(&[Char('t')], DueToday)
        .help("t", || fl!("tui-help-due-today"))
        .on_subtask(),
    bind(&[Char('+')], PostponeDue)
        .help("+", || fl!("tui-help-postpone"))
        .on_subtask(),
    bind(&[Char('n')], EditNotes)
        .help("n", || fl!("tui-help-notes"))
        .hint("n", || fl!("tui-hint-notes"))
        .on_subtask(),
    bind(&[Char('N')], EditNotesExternal)
        .help("N", || fl!("tui-help-notes-editor"))
        .on_subtask(),
    bind(&[Char('m')], Move)
        .help("m", || fl!("tui-help-move-project"))
        .on_subtask(),
    bind(&[Char('g')], Goto).help("g", || fl!("tui-help-goto")),
    // The key labelled "delete" on a Mac keyboard sends Backspace.
    bind(&[KeyCode::Delete, Backspace], Delete)
        .help("del bksp", || fl!("tui-help-delete"))
        .hint("del", || fl!("tui-hint-delete"))
        .on_subtask(),
    bind(&[Char('J')], ReorderDown)
        .help("J K", || fl!("tui-help-reorder"))
        .on_subtask(),
    bind(&[Char('K')], ReorderUp).on_subtask(),
    bind(&[Char('u')], Undo).help("u", || fl!("tui-help-undo")),
    bind(&[Char('c')], CycleDone)
        .help("c", || fl!("tui-help-cycle-done"))
        .hint("c", || fl!("tui-hint-completed")),
    bind(&[Char('s'), Char('/')], Search)
        .help("s /", || fl!("tui-help-search"))
        .hint("s", || fl!("tui-hint-search")),
    bind(&[Char('r')], Reload).help("r", || fl!("tui-help-reload")),
    bind(&[Char('b')], ToggleSidebar).help("b", || fl!("tui-help-sidebar")),
    bind(&[Char('q')], Quit)
        .help("q", || fl!("tui-help-quit"))
        .hint("q", || fl!("tui-hint-quit")),
    bind(&[Char('?')], Help).hint("?", || fl!("tui-hint-help")),
];

/// The footer hints, left to right; a narrow footer drops them from the right.
pub const HINTS: &[Action] = &[
    Add, ToggleDone, EditDue, EditTitle, EditNotes, Delete, FocusRight, NextView, Search,
    CycleDone, Quit,
];

/// The action bound to a key, if any. Modifiers are ignored.
pub fn action(key: KeyEvent) -> Option<Action> {
    BINDINGS
        .iter()
        .find(|b| b.keys.contains(&key.code))
        .map(|b| b.action)
}

/// The rows of the help popup.
pub fn help_rows() -> impl Iterator<Item = (&'static str, String)> {
    BINDINGS
        .iter()
        .filter_map(|b| b.help.map(|(keys, what)| (keys, what())))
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
        matches!(self, MoveDown | MoveUp | PageDown | PageUp | Bottom)
    }

    /// Whether, with a subtask highlighted in the open task, the action targets it.
    pub fn on_subtask(self) -> bool {
        self.binding().on_subtask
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

    /// Every action. The match fails to compile when a variant is added and not
    /// listed here.
    fn all() -> Vec<Action> {
        let all = vec![
            Quit,
            Back,
            MoveDown,
            MoveUp,
            PageDown,
            PageUp,
            Top,
            Bottom,
            FocusLeft,
            FocusRight,
            NextView,
            PrevView,
            ViewToday,
            ViewUpcoming,
            ViewAll,
            ViewInbox,
            ViewHome,
            ToggleDone,
            Add,
            EditTitle,
            EditDue,
            DueToday,
            PostponeDue,
            EditNotes,
            EditNotesExternal,
            Move,
            Goto,
            Delete,
            ReorderDown,
            ReorderUp,
            Undo,
            CycleDone,
            Search,
            Reload,
            ToggleSidebar,
            Help,
        ];
        for action in &all {
            match action {
                Quit | Back | MoveDown | MoveUp | PageDown | PageUp | Top | Bottom | FocusLeft
                | FocusRight | NextView | PrevView | ViewToday | ViewUpcoming | ViewAll
                | ViewInbox | ViewHome | ToggleDone | Add | EditTitle | EditDue | DueToday
                | PostponeDue | EditNotes | EditNotesExternal | Move | Goto | Delete
                | ReorderDown | ReorderUp | Undo | CycleDone | Search | Reload | ToggleSidebar
                | Help => {}
            }
        }
        all
    }

    #[test]
    fn every_key_has_one_action_and_every_action_one_binding() {
        let mut keys = HashSet::new();
        for binding in BINDINGS {
            for key in binding.keys {
                assert!(keys.insert(*key), "{key:?} is bound twice");
            }
        }
        for action in all() {
            let bindings = BINDINGS.iter().filter(|b| b.action == action).count();
            assert_eq!(bindings, 1, "{action:?}");
        }
    }

    #[test]
    fn every_footer_hint_has_a_label() {
        for action in HINTS.iter().chain([&Help, &Back, &FocusLeft]) {
            assert!(action.hint().is_some(), "{action:?}");
        }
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
                Char(' '),
                Char('e'),
                Char('d'),
                Char('t'),
                Char('+'),
                Char('n'),
                Char('N'),
                Char('m'),
                Char('J'),
                Char('K'),
                KeyCode::Delete,
                Backspace,
            ])
        );
    }
}
