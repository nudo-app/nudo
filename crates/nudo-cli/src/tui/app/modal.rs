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

/// `ctrl+c`, which ends the session whatever is open.
pub fn is_interrupt(key: KeyEvent) -> bool {
    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)
}
