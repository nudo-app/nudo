//! What is open over the panels and takes the keys first: an input in the footer, a
//! question or a popup.

use nudo_core::model::{
    CommentId, LabelId, MAX_LABEL_CHARS, MAX_PROJECT_NAME_CHARS, MAX_STAGE_ID_LEN,
    MAX_STAGE_NAME_CHARS, MAX_TITLE_CHARS, ProjectId, Rgb, StageId, TaskId,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::sidebar_search::SidebarSearch;
use super::{App, Focus};
use crate::tui::components::color_picker::ColorPicker;
use crate::tui::components::confirm::{self, Confirm};
use crate::tui::components::help::Help;
use crate::tui::components::invitations::Invitations;
use crate::tui::components::label_picker::LabelPicker;
use crate::tui::components::news::News;
use crate::tui::components::picker::Picker;
use crate::tui::components::text_input::{Count, TextInput};
use crate::tui::components::versions::Versions;
use crate::tui::shared::effect::Effect;
use crate::tui::shared::keymap::{self, Action};
use crate::tui::shared::settings::Setting;

/// Which panel draws the draft of a new task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddPlace {
    /// The list: a new top-level task, or a sibling of the selected subtask.
    List,
    /// The detail of the task in it, which is `open`: a new subtask of it, or a sibling of
    /// the highlighted subtask under it.
    Detail(TaskId),
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputKind {
    Add {
        project: Option<ProjectId>,
        parent: Option<TaskId>,
        due_today: bool,
        /// The panel that draws the draft.
        place: AddPlace,
        /// Where the keys are: in the text or in the row of buttons below it.
        draft: AddDraft,
    },
    Title(TaskId),
    /// A task edited in its own row of the list, as the draft of a new task.
    Edit {
        id: TaskId,
        /// The task's project on open, for the labels the row offers.
        project: ProjectId,
        draft: AddDraft,
    },
    Due(TaskId),
    /// The notes of a task, which span several lines.
    Notes(TaskId),
    /// A new comment on a task, which spans several lines as the notes do.
    Comment(TaskId),
    /// A reply to a comment, which spans several lines too.
    Reply(CommentId),
    /// The body of a comment, which spans several lines, filled in with its text.
    EditComment(CommentId),
    /// The name of a project.
    ProjectName(ProjectId),
    /// The name of a stage of a project, which may be left empty to remove it.
    StageName(ProjectId, StageId),
    /// The name of a label of the Labels tab.
    LabelName(LabelId),
    /// The id of a new stage of a project, to put after the stage it holds.
    NewStage(ProjectId, StageId),
    /// The server URL of the settings tab.
    ServerUrl,
    /// The backups directory of the settings tab.
    BackupDir,
    /// The comment author of the settings tab.
    Author,
    /// A whole number of the backup settings (how many to keep, for how many days, the delay).
    BackupNumber(Setting),
    Search,
}

/// The state of a draft row, to add a task or edit one. Besides its text it keeps which button of the rows below it has
/// the focus, and the labels it offers and those chosen.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AddDraft {
    /// The button with the focus; `None` when the keys go to the text.
    pub focus: Option<Chip>,
    /// The labels of the project the task goes to, with their colors, the most used first;
    /// `None` until the server has answered. The order is fixed when the answer arrives.
    pub labels: Option<Vec<(String, Rgb)>>,
    /// The names of the labels checked, in the order they were checked.
    pub chosen: Vec<String>,
    /// The labels checked when the labels popup last closed: the row shows them even when
    /// they are not among the most used, and they are fixed there, so that toggling in the
    /// row never moves a button.
    pub pinned: Vec<String>,
}

impl AddDraft {
    /// Checks the label `name`, or unchecks it if it was.
    pub(in crate::tui) fn toggle(&mut self, name: &str) {
        match self.chosen.iter().position(|n| n == name) {
            Some(at) => {
                self.chosen.remove(at);
            }
            None => self.chosen.push(name.to_string()),
        }
    }

    /// Takes in the labels the popup closed with checked: those still checked keep their
    /// place, the new ones follow, and they are the ones the row shows from now on.
    pub(in crate::tui) fn set_chosen(&mut self, checked: &[String]) {
        self.chosen.retain(|n| checked.contains(n));
        for name in checked {
            if !self.chosen.contains(name) {
                self.chosen.push(name.clone());
            }
        }
        self.pinned.clone_from(&self.chosen);
    }

    /// Whether the label `name` is checked.
    pub fn is_chosen(&self, name: &str) -> bool {
        self.chosen.iter().any(|n| n == name)
    }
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
    /// A toggle for the label of this name.
    Label(String),
    /// Opens the labels popup, to reach the labels the row has no room for and to create
    /// new ones.
    More,
}

impl Chip {
    /// The date buttons, in the order of the row.
    pub fn dates() -> Vec<Self> {
        vec![Self::Today, Self::Tomorrow, Self::Plus2d, Self::Monday]
    }

    /// The word a date button writes after `@`, in the language of the interface;
    /// `nudo_core::due` reads it in every language. A label's toggle writes none.
    pub fn word(&self) -> Option<String> {
        match self {
            Self::Today => Some(fl!("tui-add-date-today")),
            Self::Tomorrow => Some(fl!("tui-add-date-tomorrow")),
            Self::Plus2d => Some(fl!("tui-add-date-plus2d")),
            Self::Monday => Some(fl!("tui-add-date-monday")),
            Self::Label(_) | Self::More => None,
        }
    }

    /// What the button shows: a date as it is written in the text, or the label's name.
    pub fn label(&self) -> String {
        match self {
            Self::Label(name) => name.clone(),
            Self::More => fl!("tui-add-more", count = 0),
            date => format!("@{}", date.word().unwrap_or_default()),
        }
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
            InputKind::Add { .. } | InputKind::Edit { .. } => {
                field.limited(MAX_TITLE_CHARS, Count::BeforeAtDate)
            }
            InputKind::Title(_) => field.limited(MAX_TITLE_CHARS, Count::All),
            InputKind::ProjectName(_) => field.limited(MAX_PROJECT_NAME_CHARS, Count::All),
            InputKind::StageName(..) => field.limited(MAX_STAGE_NAME_CHARS, Count::All),
            InputKind::NewStage(..) => field.limited(MAX_STAGE_ID_LEN, Count::All),
            InputKind::LabelName(_) => field.limited(MAX_LABEL_CHARS, Count::All),
            InputKind::Notes(_)
            | InputKind::Comment(_)
            | InputKind::Reply(_)
            | InputKind::EditComment(_) => field.multiline(),
            InputKind::Due(_)
            | InputKind::ServerUrl
            | InputKind::BackupDir
            | InputKind::Author
            | InputKind::BackupNumber(_)
            | InputKind::Search => field,
        };
        Self { kind, field }
    }

    /// Whether it is the draft of a new task, which is typed in the list or, for a subtask,
    /// in the detail, and not in the footer.
    pub fn is_draft(&self) -> bool {
        matches!(self.kind, InputKind::Add { .. } | InputKind::Edit { .. })
    }

    /// The button of the row below a new-task input that has the focus.
    pub fn chip_focus(&self) -> Option<&Chip> {
        match &self.kind {
            InputKind::Add { draft, .. } | InputKind::Edit { draft, .. } => draft.focus.as_ref(),
            _ => None,
        }
    }

    /// The new-task input's draft: the buttons' state, if it is one.
    pub fn draft(&self) -> Option<&AddDraft> {
        match &self.kind {
            InputKind::Add { draft, .. } | InputKind::Edit { draft, .. } => Some(draft),
            _ => None,
        }
    }

    /// Mutable [`Self::draft`].
    pub(in crate::tui) fn draft_mut(&mut self) -> Option<&mut AddDraft> {
        match &mut self.kind {
            InputKind::Add { draft, .. } | InputKind::Edit { draft, .. } => Some(draft),
            _ => None,
        }
    }

    /// Moves the focus to `chip`, or back to the text with `None`. Only a new-task input
    /// has a row.
    pub(in crate::tui) fn focus_chip(&mut self, chip: Option<Chip>) {
        if let Some(draft) = self.draft_mut() {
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
                Some(fl!("tui-prompt-add-hint")),
            ),
            InputKind::Add { .. } => (fl!("tui-prompt-add"), Some(fl!("tui-prompt-add-hint"))),
            InputKind::Title(_) => (fl!("tui-prompt-title"), None),
            InputKind::Edit { .. } => (fl!("tui-prompt-title"), Some(fl!("tui-prompt-edit-hint"))),
            InputKind::Due(_) => (fl!("tui-prompt-due"), Some(fl!("tui-prompt-due-hint"))),
            InputKind::Notes(_) => (fl!("tui-prompt-notes"), Some(fl!("tui-prompt-notes-hint"))),
            InputKind::Comment(_) => (
                fl!("tui-prompt-comment"),
                Some(fl!("tui-prompt-notes-hint")),
            ),
            InputKind::Reply(_) => (fl!("tui-prompt-reply"), Some(fl!("tui-prompt-notes-hint"))),
            InputKind::EditComment(_) => (
                fl!("tui-prompt-edit-comment"),
                Some(fl!("tui-prompt-notes-hint")),
            ),
            InputKind::ProjectName(_) => (fl!("tui-prompt-project-name"), None),
            InputKind::StageName(..) => (
                fl!("tui-prompt-stage-name"),
                Some(fl!("tui-prompt-stage-name-hint")),
            ),
            InputKind::LabelName(_) => (fl!("tui-prompt-label-name"), None),
            InputKind::NewStage(..) => (
                fl!("tui-prompt-new-stage"),
                Some(fl!("tui-prompt-new-stage-hint")),
            ),
            InputKind::ServerUrl => (
                fl!("tui-prompt-server-url"),
                Some(fl!("tui-prompt-server-url-hint")),
            ),
            InputKind::BackupDir => (
                fl!("tui-prompt-backup-dir"),
                Some(fl!("tui-prompt-backup-dir-hint")),
            ),
            InputKind::Author => (
                fl!("tui-prompt-author"),
                Some(fl!("tui-prompt-author-hint")),
            ),
            InputKind::BackupNumber(setting) => (
                match setting {
                    Setting::BackupKeep => fl!("tui-prompt-backup-keep"),
                    Setting::BackupDays => fl!("tui-prompt-backup-days"),
                    _ => fl!("tui-prompt-backup-delay"),
                },
                Some(fl!("tui-prompt-backup-number-hint")),
            ),
            // Typed in the header, where `/` stands for the prompt.
            InputKind::Search => (String::new(), None),
        }
    }

    /// [`Self::prompt`] for a new-task input with its rows of buttons on screen: the
    /// explanation tells how to reach them, or what the keys do in them. `labels` when
    /// toggles of labels are among them.
    pub fn prompt_with_row(&self, labels: bool) -> (String, Option<String>) {
        let (name, hint) = self.prompt();
        let hint = match &self.kind {
            InputKind::Add { draft, .. } if draft.focus.is_some() => fl!("tui-prompt-add-row-hint"),
            InputKind::Add { .. } if labels => fl!("tui-prompt-add-labels-hint"),
            InputKind::Add { .. } => fl!("tui-prompt-add-dates-hint"),
            InputKind::Edit { draft, .. } if draft.focus.is_some() => {
                fl!("tui-prompt-edit-row-hint")
            }
            InputKind::Edit { .. } if labels => fl!("tui-prompt-edit-labels-hint"),
            InputKind::Edit { .. } => fl!("tui-prompt-edit-dates-hint"),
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
                | InputKind::Edit { .. }
                | InputKind::Title(_)
                | InputKind::ProjectName(_)
                | InputKind::NewStage(..)
                | InputKind::LabelName(_)
                | InputKind::ServerUrl
                | InputKind::Comment(_)
                | InputKind::Reply(_)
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

/// What the colour popup chooses the colour of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorTarget {
    /// A stage of a project, from the Factory tab.
    Stage(ProjectId, StageId),
    /// A label, from the Labels tab.
    Label(LabelId),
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
    /// The question of `o` on a task of a project with no factory; a yes opens the Factory tab
    /// of that project. It writes nothing, so it is not an [`Effect`].
    SetUpFactory(Confirm<ProjectId>),
    /// The keys, scrolled while they do not fit.
    Help(Help),
    /// What changed in the versions installed since the last run.
    News(News),
    /// The versions of nudo and nudod, and how to update them.
    Versions(Versions),
    /// The pending invitations to projects, to accept or decline them.
    Invitations(Invitations),
    /// Choosing a project by typing part of its name.
    Pick(Picker),
    /// Choosing the labels of a task.
    Labels(LabelPicker),
    /// Choosing the labels of the task of a new-task input, which waits underneath with its
    /// text. It is a field of its own because `components/` does not know `App`'s types.
    AddLabels {
        input: Input,
        picker: LabelPicker,
    },
    /// Choosing the colour of a stage or of a label.
    Color {
        target: ColorTarget,
        picker: ColorPicker,
    },
    /// Searching the projects at the top of the sidebar.
    SidebarSearch(SidebarSearch),
}

impl Modal {
    /// Whether it is a popup over the panels: the help, the release notes, the versions, the
    /// invitations or a picker.
    pub fn is_popup(&self) -> bool {
        matches!(
            self,
            Self::Help(_)
                | Self::News(_)
                | Self::Versions(_)
                | Self::Invitations(_)
                | Self::Pick(_)
                | Self::Labels(_)
                | Self::AddLabels { .. }
                | Self::Color { .. }
        )
    }

    /// Whether the popup darkens what is behind it: not the one that previews a choice there.
    pub fn dims_behind(&self) -> bool {
        self.is_popup() && !matches!(self, Self::Pick(picker) if picker.previews())
    }

    /// Whether it is a search typed where it shows, in the header or at the top of the
    /// sidebar, with the panels left to the mouse.
    pub fn typed_in_place(&self) -> bool {
        matches!(
            self,
            Self::SidebarSearch(_)
                | Self::Input(Input {
                    kind: InputKind::Search,
                    ..
                })
        )
    }

    /// The keys of the footer while [`Self::typed_in_place`].
    pub fn typed_hint(&self) -> String {
        match self {
            Self::SidebarSearch(_) => fl!("tui-sidebar-search-hint"),
            _ => fl!("tui-search-hint"),
        }
    }

    /// Whether it is an input typed in the footer: any but the search, which is typed in
    /// the header. A click on its text moves its cursor.
    pub fn is_footer_input(&self) -> bool {
        matches!(self, Self::Input(input) if input.kind != InputKind::Search)
    }

    /// Whether what is behind it darkens: a question or an input in the footer, which hold
    /// every key as a popup does. The draft of a new task is typed in the list, or in the
    /// detail for a subtask, which it leaves as they are.
    pub fn dims_main(&self) -> bool {
        match self {
            Self::Confirm(_) | Self::SetUpFactory(_) => true,
            Self::Input(input) if input.is_draft() => false,
            _ => self.is_footer_input(),
        }
    }

    /// Whether what is around the draft of a new task dims, though not the draft itself, by
    /// a lighter share than a popup's: true only for the draft being typed.
    pub fn dims_around_draft(&self) -> bool {
        matches!(self, Self::Input(input) if input.is_draft())
    }

    /// Whether it is the new-task input, the one input that has buttons to click.
    #[cfg(test)]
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

impl App {
    /// Whether the key must wait for the writes before it, see
    /// [`crate::tui::runtime::input_queue::InputQueue`]. Only the keys that end an input or a
    /// popup can write there, and a search is only read. A key that does nothing never
    /// waits.
    pub fn key_may_write(&self, key: KeyEvent) -> bool {
        match &self.modal {
            Modal::None if self.dashboard.is_open() => self.dashboard.tab().key_may_write(key),
            Modal::None => {
                self.key_action(key).is_some_and(Action::may_write) || self.enter_sends_answer(key)
            }
            Modal::Help(_) | Modal::News(_) | Modal::Versions(_) | Modal::SidebarSearch(_) => false,
            Modal::Invitations(_) => Invitations::may_write(key),
            Modal::Input(input) => input.may_write(key),
            Modal::Pick(_) => key.code == KeyCode::Enter,
            Modal::Labels(picker) | Modal::AddLabels { picker, .. } => picker.may_write(key),
            Modal::Color { picker, .. } => picker.may_write(key),
            Modal::Confirm(_) => confirm::is_yes(key),
            Modal::SetUpFactory(_) => false,
        }
    }

    /// The action of `key` with nothing open over the panels. With the open task in focus,
    /// as when it takes the whole screen, `l` is about that task: it chooses its labels, as
    /// `L` does, on the highlighted subtask if there is one, and waits for the writes
    /// before it as `L` does.
    pub fn key_action(&self, key: KeyEvent) -> Option<Action> {
        match keymap::action(key)? {
            Action::FilterLabels if self.focus() == Focus::Detail && self.detail_open() => {
                Some(Action::EditLabels)
            }
            action => Some(action),
        }
    }

    /// Whether the key ends the session as things are now: `q` does not while the
    /// dashboard is open, where it closes it.
    pub fn key_quits(&self, key: KeyEvent) -> bool {
        is_interrupt(key)
            || (self.modal == Modal::None
                && !self.dashboard.is_open()
                && keymap::action(key) == Some(Action::Quit))
    }
}
