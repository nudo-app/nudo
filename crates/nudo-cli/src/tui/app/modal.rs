//! What is open over the panels and takes the keys first: an input in the footer, a
//! question or a popup.

use nudo_core::model::{CommentId, MAX_PROJECT_NAME_CHARS, MAX_TITLE_CHARS, ProjectId, TaskId};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::tui::components::confirm::Confirm;
use crate::tui::components::help::Help;
use crate::tui::components::label_picker::LabelPicker;
use crate::tui::components::picker::Picker;
use crate::tui::components::text_input::{Count, TextInput};
use crate::tui::shared::effect::Effect;

#[derive(Debug, Clone, PartialEq)]
pub enum InputKind {
    Add {
        project: Option<ProjectId>,
        parent: Option<TaskId>,
        due_today: bool,
        /// Where the keys are: in the text or in the row of buttons below it.
        draft: AddDraft,
    },
    Title(TaskId),
    Due(TaskId),
    /// The notes of a task, which span several lines.
    Notes(TaskId),
    /// A new comment on a task, which spans several lines as the notes do.
    Comment(TaskId),
    /// The body of a comment, which spans several lines, filled in with its text.
    EditComment(CommentId),
    /// The name of a project.
    ProjectName(ProjectId),
    Search,
}

/// What the new-task input keeps besides its text: which button of the row below it has
/// the focus.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AddDraft {
    /// The button with the focus; `None` when the keys go to the text.
    pub focus: Option<Chip>,
}

/// A button of the row below the new-task input. What it stands for, not where it is: the
/// row is laid out by the footer, and a button that is not drawn cannot have the focus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chip {
    Today,
    Tomorrow,
    Plus2d,
    /// The next Monday, never today.
    Monday,
}

impl Chip {
    /// The date buttons, in the order of the row.
    pub fn dates() -> Vec<Self> {
        vec![Self::Today, Self::Tomorrow, Self::Plus2d, Self::Monday]
    }

    /// The word it writes after `@`, in the language of the interface; `nudo_core::due`
    /// reads it in every language.
    pub fn word(&self) -> String {
        match self {
            Self::Today => fl!("tui-add-date-today"),
            Self::Tomorrow => fl!("tui-add-date-tomorrow"),
            Self::Plus2d => fl!("tui-add-date-plus2d"),
            Self::Monday => fl!("tui-add-date-monday"),
        }
    }

    /// What the button shows: the date as it is written in the text.
    pub fn label(&self) -> String {
        format!("@{}", self.word())
    }
}

/// An input open in the footer: what it is for, and its text.
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub kind: InputKind,
    pub field: TextInput,
}

impl Input {
    /// A task title (add or title edit) has `MAX_TITLE_CHARS`, a project name
    /// `MAX_PROJECT_NAME_CHARS`; the add input leaves a trailing `@date` out of its count.
    /// Only the notes and a comment span several lines.
    pub(in crate::tui) fn new(kind: InputKind, text: &str) -> Self {
        let field = TextInput::new(text);
        let field = match kind {
            InputKind::Add { .. } => field.limited(MAX_TITLE_CHARS, Count::BeforeAtDate),
            InputKind::Title(_) => field.limited(MAX_TITLE_CHARS, Count::All),
            InputKind::ProjectName(_) => field.limited(MAX_PROJECT_NAME_CHARS, Count::All),
            InputKind::Notes(_) | InputKind::Comment(_) | InputKind::EditComment(_) => {
                field.multiline()
            }
            InputKind::Due(_) | InputKind::Search => field,
        };
        Self { kind, field }
    }

    /// The button of the row below a new-task input that has the focus.
    pub fn chip_focus(&self) -> Option<&Chip> {
        match &self.kind {
            InputKind::Add { draft, .. } => draft.focus.as_ref(),
            _ => None,
        }
    }

    /// Moves the focus to `chip`, or back to the text with `None`. Only a new-task input
    /// has a row.
    pub(in crate::tui) fn focus_chip(&mut self, chip: Option<Chip>) {
        if let InputKind::Add { draft, .. } = &mut self.kind {
            draft.focus = chip;
        }
    }

    /// The prompt and, for some inputs, an explanation that goes in parentheses after it.
    pub fn prompt(&self) -> (String, Option<String>) {
        match self.kind {
            InputKind::Add {
                parent: Some(_), ..
            } => (
                fl!("tui-prompt-add-subtask"),
                Some(fl!("tui-prompt-add-subtask-hint")),
            ),
            InputKind::Add { .. } => (fl!("tui-prompt-add"), Some(fl!("tui-prompt-add-hint"))),
            InputKind::Title(_) => (fl!("tui-prompt-title"), None),
            InputKind::Due(_) => (fl!("tui-prompt-due"), Some(fl!("tui-prompt-due-hint"))),
            InputKind::Notes(_) => (fl!("tui-prompt-notes"), Some(fl!("tui-prompt-notes-hint"))),
            InputKind::Comment(_) => (
                fl!("tui-prompt-comment"),
                Some(fl!("tui-prompt-notes-hint")),
            ),
            InputKind::EditComment(_) => (
                fl!("tui-prompt-edit-comment"),
                Some(fl!("tui-prompt-notes-hint")),
            ),
            InputKind::ProjectName(_) => (fl!("tui-prompt-project-name"), None),
            InputKind::Search => (fl!("tui-prompt-search"), None),
        }
    }

    /// [`Self::prompt`] for a new-task input with its row of buttons on screen: the
    /// explanation tells how to reach the row, or what the keys do in it.
    pub fn prompt_with_row(&self) -> (String, Option<String>) {
        let (name, hint) = self.prompt();
        let hint = match &self.kind {
            InputKind::Add { draft, .. } if draft.focus.is_some() => fl!("tui-prompt-add-row-hint"),
            InputKind::Add {
                parent: Some(_), ..
            } => fl!("tui-prompt-add-subtask-dates-hint"),
            InputKind::Add { .. } => fl!("tui-prompt-add-dates-hint"),
            _ => return (name, hint),
        };
        (name, Some(hint))
    }

    /// Whether Enter only closes the input: an empty add, title, project name or comment
    /// sends nothing.
    fn enter_is_noop(&self) -> bool {
        matches!(
            self.kind,
            InputKind::Add { .. }
                | InputKind::Title(_)
                | InputKind::ProjectName(_)
                | InputKind::Comment(_)
                | InputKind::EditComment(_)
        ) && self.field.text().trim().is_empty()
    }

    /// Whether `key` may write: an Enter that sends something. A search is only read, and
    /// a new line in the notes is typing.
    pub(super) fn may_write(&self, key: KeyEvent) -> bool {
        key.code == KeyCode::Enter
            && self.kind != InputKind::Search
            && !self.field.is_new_line(key)
            && !self.enter_is_noop()
    }
}

/// What is open over the panels and takes the keys first: at most one prompt, question or
/// popup at a time.
#[derive(Debug, Clone, PartialEq)]
pub enum Modal {
    /// Nothing: the keys go to the panels.
    None,
    Input(Input),
    /// A yes/no question, such as one of [`crate::tui::update::delete_question`]'s, and the effect a yes
    /// sends.
    Confirm(Confirm<Effect>),
    /// The keys, scrolled while they do not fit.
    Help(Help),
    /// Choosing a project by typing part of its name.
    Pick(Picker),
    /// Choosing the labels of a task.
    Labels(LabelPicker),
}

impl Modal {
    /// Whether it is the new-task input, the one input that has buttons to click.
    pub fn is_add_input(&self) -> bool {
        matches!(
            self,
            Self::Input(Input {
                kind: InputKind::Add { .. },
                ..
            })
        )
    }
}

/// `ctrl+c`, which ends the session whatever is open.
pub fn is_interrupt(key: KeyEvent) -> bool {
    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)
}
