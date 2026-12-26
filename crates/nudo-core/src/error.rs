use thiserror::Error;

use crate::model::{
    MAX_OPTION_CHARS, MAX_OPTIONS, MAX_STAGES, MAX_TITLE_CHARS, MIN_ID_FRAGMENT_LEN, StageId,
    is_id_char,
};

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// The kind of thing a lookup that found nothing, or too much, was after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entity {
    Task,
    Project,
    Comment,
    Link,
    Device,
    Label,
    /// A path a project has on a machine.
    ProjectPath,
    /// A task's dependency on another task.
    Dependency,
    /// A user of the instance.
    User,
}

impl Entity {
    /// The name the API reports in `entity`; it never changes.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Task => "task",
            Self::Project => "project",
            Self::Comment => "comment",
            Self::Link => "link",
            Self::Device => "device",
            Self::Label => "label",
            Self::ProjectPath => "project_path",
            Self::Dependency => "dependency",
            Self::User => "user",
        }
    }
}

impl std::fmt::Display for Entity {
    /// The English noun, which is what the error texts use.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::ProjectPath => "project path",
            other => other.as_str(),
        })
    }
}

/// `path` as text, or an [`Error::Io`] naming it when it is not valid UTF-8. For the places
/// that hand a path to something that only takes text (SQLite, JSON), where a lossy
/// conversion would name a different file.
pub fn utf8_path(path: &std::path::Path) -> Result<&str> {
    path.to_str().ok_or_else(|| Error::Io {
        path: path.to_path_buf(),
        source: std::io::Error::new(
            std::io::ErrorKind::InvalidFilename,
            "the path is not valid UTF-8",
        ),
    })
}

/// An invalid input that has a stable `reason` (ADR 0063), so that a client words it in
/// its own language. The `Display` text is the English one the API reports in `error`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Rejection {
    #[error("ID '{id}' is too short: it needs at least {MIN_ID_FRAGMENT_LEN} characters")]
    IdTooShort { id: String },
    #[error("invalid ID: '{id}'")]
    InvalidId { id: String },
    #[error("a task needs a title")]
    TitleEmpty,
    #[error(
        "a task title can have at most {MAX_TITLE_CHARS} characters (this one has {chars}); \
         put the details in the notes"
    )]
    TitleTooLong { chars: usize },
    #[error("a subtask must be in the same project as its parent")]
    ParentInOtherProject,
    #[error("only one level of subtasks is supported")]
    SubtaskTooDeep,
    #[error("a task cannot be its own parent")]
    OwnParent,
    #[error("a task cannot go under one of its own subtasks")]
    UnderOwnSubtask,
    #[error("a task with subtasks cannot become a subtask")]
    ParentHasSubtasks,
    #[error("a comment can't be empty")]
    CommentEmpty,
    #[error("a label can't be added and removed at once")]
    LabelAddedAndRemoved,
    #[error("unrecognized date: '{input}'")]
    UnrecognizedDate { input: String },
    #[error("unrecognized time: '{input}'")]
    UnrecognizedTime { input: String },
    #[error("a completed task has no stage, so it cannot be asked a question")]
    QuestionOnCompletedTask,
    #[error("only a question can be withdrawn")]
    NotAQuestion,
    #[error("a reply must be to a comment on the same task")]
    ReplyInOtherTask,
    #[error("a question has at most {MAX_OPTIONS} options (this one has {count})")]
    TooManyOptions { count: usize },
    #[error("an option can't be empty")]
    OptionEmpty,
    #[error("an option can have at most {MAX_OPTION_CHARS} characters (this one has {chars})")]
    OptionTooLong { chars: usize },
    #[error("an option can't be repeated: '{option}'")]
    OptionRepeated { option: String },
    /// `valid` is the stages the project has, joined by commas, so that an old client can
    /// show them without knowing the reason.
    #[error("stage '{stage}' is not a stage of this project; valid stages: {valid}")]
    StageNotInProject { stage: StageId, valid: String },
    #[error("the stage '{stage}' is mandatory: every project has it")]
    MandatoryStage { stage: StageId },
    #[error("invalid stage id: '{id}'")]
    InvalidStageId { id: String },
    #[error("a project has at most {MAX_STAGES} stages")]
    TooManyStages,
}

impl Rejection {
    /// The name the API reports in `reason`; it never changes.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::IdTooShort { .. } => "id_too_short",
            Self::InvalidId { .. } => "invalid_id",
            Self::TitleEmpty => "title_empty",
            Self::TitleTooLong { .. } => "title_too_long",
            Self::ParentInOtherProject => "parent_in_other_project",
            Self::SubtaskTooDeep => "subtask_too_deep",
            Self::OwnParent => "own_parent",
            Self::UnderOwnSubtask => "under_own_subtask",
            Self::ParentHasSubtasks => "parent_has_subtasks",
            Self::CommentEmpty => "comment_empty",
            Self::LabelAddedAndRemoved => "label_added_and_removed",
            Self::UnrecognizedDate { .. } => "unrecognized_date",
            Self::UnrecognizedTime { .. } => "unrecognized_time",
            Self::QuestionOnCompletedTask => "question_on_completed_task",
            Self::NotAQuestion => "not_a_question",
            Self::ReplyInOtherTask => "reply_in_other_task",
            Self::TooManyOptions { .. } => "too_many_options",
            Self::OptionEmpty => "option_empty",
            Self::OptionTooLong { .. } => "option_too_long",
            Self::OptionRepeated { .. } => "option_repeated",
            Self::StageNotInProject { .. } => "stage_not_in_project",
            Self::MandatoryStage { .. } => "mandatory_stage",
            Self::InvalidStageId { .. } => "invalid_stage_id",
            Self::TooManyStages => "too_many_stages",
        }
    }

    /// The values the wording of the reason needs, by name, as the API reports them in `args`.
    pub fn args(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::IdTooShort { id } => {
                vec![("id", id.clone()), ("min", MIN_ID_FRAGMENT_LEN.to_string())]
            }
            Self::InvalidId { id } => vec![("id", id.clone())],
            Self::TitleTooLong { chars } => vec![
                ("max", MAX_TITLE_CHARS.to_string()),
                ("chars", chars.to_string()),
            ],
            Self::UnrecognizedDate { input } | Self::UnrecognizedTime { input } => {
                vec![("input", input.clone())]
            }
            Self::TooManyOptions { count } => vec![
                ("max", MAX_OPTIONS.to_string()),
                ("count", count.to_string()),
            ],
            Self::OptionTooLong { chars } => vec![
                ("max", MAX_OPTION_CHARS.to_string()),
                ("chars", chars.to_string()),
            ],
            Self::OptionRepeated { option } => vec![("option", option.clone())],
            Self::StageNotInProject { stage, valid } => {
                vec![("stage", stage.to_string()), ("valid", valid.clone())]
            }
            Self::MandatoryStage { stage } => vec![("stage", stage.to_string())],
            Self::InvalidStageId { id } => vec![("id", id.clone())],
            Self::TooManyStages => vec![("max", MAX_STAGES.to_string())],
            _ => Vec::new(),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[cfg(feature = "store")]
    #[error("database: {0}")]
    Db(#[from] rusqlite::Error),

    #[cfg(feature = "store")]
    #[error("migrations: {0}")]
    Migration(#[from] refinery::Error),

    /// The database is not at the schema version of this build, and the process that found
    /// it must not migrate it. `database` is `None` when it holds no migration history.
    #[error(
        "the database is at schema version {}, this build expects {expected}",
        .database.map_or_else(|| "none".to_string(), |v| v.to_string())
    )]
    SchemaVersion {
        database: Option<i32>,
        expected: i32,
    },

    /// No `entity` is called `reference`: an ID, an ID fragment, a name or a URL, as it was
    /// looked up.
    #[error("not found: {entity} {reference}")]
    NotFound { entity: Entity, reference: String },

    /// The ID fragment `prefix` matches more than one `entity`.
    #[error("prefix '{prefix}' matches more than one {entity}")]
    Ambiguous { entity: Entity, prefix: String },

    #[error("{0}")]
    Invalid(String),

    /// Invalid input with a stable reason. Its code is `invalid`, like [`Self::Invalid`].
    #[error(transparent)]
    Rejected(Rejection),

    /// A title, notes, a project name, a label name or a comment with a character that
    /// [`crate::text`] refuses there.
    #[error("{} (found {})", .field.rule(), code_point(*.found))]
    ControlCharacter { field: TextField, found: char },

    #[error("'{0}' is not inside a git repo or an initialized project")]
    NoProject(String),

    #[error("'{path}' is inside git repo '{name}' ({ancestor}); a repo cannot contain projects")]
    NestedProject {
        path: String,
        ancestor: String,
        name: String,
    },

    #[error("'{path}' already belongs to project '{name}'")]
    PathTaken { path: String, name: String },

    #[error("a project named '{name}' already has key '{key}' (it has no path on this machine)")]
    ProjectExists { key: String, name: String },

    /// The user who would receive a project already reaches one with its key; projects are
    /// never merged (ADR 0012).
    #[error("the user already has a project with key '{key}'")]
    KeyTaken { key: String },

    /// The user can reach what they asked for, but what they asked is only for another role.
    #[error("{0}")]
    Forbidden(String),

    /// Another label of the project already has the name, ignoring ASCII case; labels are
    /// never merged (ADR 0144).
    #[error("a label named '{name}' already exists in this project")]
    LabelExists { name: String },

    /// Another user, who is not removed, has the name, ignoring case (ADR 2026-12-20, users
    /// join an instance by invitation).
    #[error("a user named '{name}' already exists")]
    UserNameTaken { name: String },

    /// The dependency would close a cycle: `depends_on` already waits for `task`, directly
    /// or through other tasks, deleted ones included (ADR 0059, point 4).
    #[error(
        "task {} cannot depend on task {}: that would be a cycle",
        crate::model::short_id(.task),
        crate::model::short_id(.depends_on)
    )]
    DependencyCycle {
        task: crate::model::TaskId,
        depends_on: crate::model::TaskId,
    },

    /// The task has open questions, so it can lose its stage but not take another one but `needs-input` (ADR 0103, 0114).
    #[error(
        "task {} has open questions ({}); answer or withdraw them first",
        crate::model::short_id(.task),
        .questions.iter().map(crate::model::short_id).collect::<Vec<_>>().join(", ")
    )]
    OpenQuestions {
        task: crate::model::TaskId,
        questions: Vec<crate::model::CommentId>,
    },

    /// The notes of `task` are not the ones the client read (`if_notes_hash`, ADR 0115).
    #[error("the notes of task {} changed since they were read", crate::model::short_id(.task))]
    NotesChanged { task: crate::model::TaskId },

    /// `tasks` live tasks are in a stage that the new list of stages drops, and no `move`
    /// says where they go (ADR 0112).
    #[error("stage '{stage}' has {tasks} task(s): say where they go with a move")]
    StageInUse { stage: StageId, tasks: usize },

    /// The config file cannot be read or parsed.
    #[error("{0}")]
    Config(String),

    /// A database or snapshot file failed verification.
    #[error("{0}")]
    Corrupt(String),

    /// A snapshot's search index doesn't match its tasks. It can be rebuilt from them.
    #[error("{0}")]
    SearchIndex(String),

    /// A file operation failed. There is no `From<std::io::Error>`: every call site names
    /// the file (or folder) it was working on.
    #[error("I/O on {}: {source}", .path.display())]
    Io {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl Error {
    /// A `map_err` adapter that names `path` as the file the failed operation worked on.
    pub fn io(path: impl Into<std::path::PathBuf>) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.into();
        move |source| Self::Io { path, source }
    }

    /// A [`Self::NotFound`] for the `entity` looked up as `reference`.
    pub fn not_found(entity: Entity, reference: impl std::fmt::Display) -> Self {
        Self::NotFound {
            entity,
            reference: reference.to_string(),
        }
    }

    /// An [`Self::Invalid`] for `fragment`, which is not an ID nor a fragment of one. It
    /// says so when the fragment is only too short; an invalid character wins over the
    /// length. Older servers only sent the text, which clients recognise by
    /// [`Self::ID_TOO_SHORT_MARK`] and [`Self::INVALID_ID_PREFIX`].
    pub fn invalid_id(fragment: impl std::fmt::Display) -> Self {
        let id = fragment.to_string();
        if id.chars().all(is_id_char) && id.len() < MIN_ID_FRAGMENT_LEN {
            Self::Rejected(Rejection::IdTooShort { id })
        } else {
            Self::Rejected(Rejection::InvalidId { id })
        }
    }

    /// Where the text of [`Self::invalid_id`] says the fragment is too short.
    pub const ID_TOO_SHORT_MARK: &str = " is too short";

    /// How the text of [`Self::invalid_id`] starts when the fragment has an invalid character.
    pub const INVALID_ID_PREFIX: &str = "invalid ID: ";

    /// An [`Self::Ambiguous`] for the `entity` whose ID fragment is `prefix`.
    pub fn ambiguous(entity: Entity, prefix: impl Into<String>) -> Self {
        Self::Ambiguous {
            entity,
            prefix: prefix.into(),
        }
    }

    /// What a lookup was about, for [`Self::NotFound`] and [`Self::Ambiguous`]: the kind of
    /// thing and the text the caller named it by. It is what the API reports apart from
    /// the message, so that clients word the error in their own language.
    pub fn subject(&self) -> Option<(Entity, &str)> {
        match self {
            Self::NotFound { entity, reference } => Some((*entity, reference)),
            Self::Ambiguous { entity, prefix } => Some((*entity, prefix)),
            _ => None,
        }
    }

    /// The [`Rejection`] behind an `invalid` error that has a stable reason.
    pub fn reason(&self) -> Option<&Rejection> {
        match self {
            Self::Rejected(rejection) => Some(rejection),
            _ => None,
        }
    }

    /// Stable machine-readable code, used in API error responses.
    pub fn code(&self) -> &'static str {
        match self {
            #[cfg(feature = "store")]
            Self::Db(_) | Self::Migration(_) => "internal",
            Self::Config(_)
            | Self::Corrupt(_)
            | Self::SearchIndex(_)
            | Self::Io { .. }
            | Self::SchemaVersion { .. } => "internal",
            Self::NotFound { .. } => "not_found",
            Self::Ambiguous { .. } => "ambiguous",
            Self::Invalid(_) | Self::Rejected(_) => "invalid",
            Self::ControlCharacter { .. } => "control_character",
            Self::NoProject(_) => "no_project",
            Self::NestedProject { .. } => "nested_project",
            Self::PathTaken { .. } => "path_taken",
            Self::ProjectExists { .. } => "project_exists",
            Self::KeyTaken { .. } => "key_taken",
            Self::Forbidden(_) => "forbidden",
            Self::LabelExists { .. } => "label_exists",
            Self::UserNameTaken { .. } => "name_taken",
            Self::DependencyCycle { .. } => "dependency_cycle",
            Self::OpenQuestions { .. } => "open_questions",
            Self::StageInUse { .. } => "stage_in_use",
            Self::NotesChanged { .. } => "notes_changed",
        }
    }
}

/// The text that [`Error::ControlCharacter`] is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextField {
    Title,
    Notes,
    ProjectName,
    Label,
    Comment,
    Author,
    DeviceName,
    StageName,
    UserName,
}

impl TextField {
    pub const ALL: [Self; 9] = [
        Self::Title,
        Self::Notes,
        Self::ProjectName,
        Self::Label,
        Self::Comment,
        Self::Author,
        Self::DeviceName,
        Self::StageName,
        Self::UserName,
    ];

    /// The rule this text breaks, which starts the error's English message. Clients find
    /// the field of a `control_character` error by it.
    pub fn rule(self) -> &'static str {
        match self {
            Self::Title => "a task title can't contain control characters",
            Self::Notes => {
                "task notes can't contain control characters other than line breaks and tabs"
            }
            Self::ProjectName => "a project name can't contain control characters",
            Self::Label => "a label name can't contain control characters",
            Self::Comment => {
                "a comment can't contain control characters other than line breaks and tabs"
            }
            Self::Author => "a comment author can't contain control characters",
            Self::DeviceName => "a device name can't contain control characters",
            Self::StageName => "a stage name can't contain control characters",
            Self::UserName => "a user name can't contain control characters",
        }
    }
}

/// A character as `U+001B`.
fn code_point(c: char) -> String {
    format!("U+{:04X}", u32::from(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn environment_failures_are_internal() {
        assert_eq!(Error::Config("x".into()).code(), "internal");
        assert_eq!(Error::Corrupt("x".into()).code(), "internal");
        assert_eq!(Error::SearchIndex("x".into()).code(), "internal");
        let schema = Error::SchemaVersion {
            database: None,
            expected: 3,
        };
        assert_eq!(schema.code(), "internal");
    }

    #[test]
    fn an_invalid_id_says_when_it_is_only_too_short() {
        for short in ["d9", "zz", "xyz9", "a-"] {
            let text = Error::invalid_id(short).to_string();
            let too_short = text.contains("is too short");
            // An invalid character wins over the length.
            assert_eq!(too_short, short == "d9" || short == "a-", "{short}: {text}");
        }
        assert_eq!(
            Error::invalid_id("d9").to_string(),
            "ID 'd9' is too short: it needs at least 4 characters"
        );
        assert_eq!(Error::invalid_id("xyz9").code(), "invalid");
        assert_eq!(Error::invalid_id("xyz9").to_string(), "invalid ID: 'xyz9'");
        assert_eq!(Error::invalid_id("d9").code(), "invalid");
    }

    #[test]
    fn every_rejection_keeps_its_text_and_reason() {
        let id = || "ab".to_string();
        let cases = [
            (
                Rejection::IdTooShort { id: id() },
                "id_too_short",
                "ID 'ab' is too short: it needs at least 4 characters",
                vec![("id", "ab"), ("min", "4")],
            ),
            (
                Rejection::InvalidId { id: id() },
                "invalid_id",
                "invalid ID: 'ab'",
                vec![("id", "ab")],
            ),
            (
                Rejection::TitleEmpty,
                "title_empty",
                "a task needs a title",
                vec![],
            ),
            (
                Rejection::TitleTooLong { chars: 231 },
                "title_too_long",
                "a task title can have at most 230 characters (this one has 231); \
                 put the details in the notes",
                vec![("max", "230"), ("chars", "231")],
            ),
            (
                Rejection::ParentInOtherProject,
                "parent_in_other_project",
                "a subtask must be in the same project as its parent",
                vec![],
            ),
            (
                Rejection::SubtaskTooDeep,
                "subtask_too_deep",
                "only one level of subtasks is supported",
                vec![],
            ),
            (
                Rejection::OwnParent,
                "own_parent",
                "a task cannot be its own parent",
                vec![],
            ),
            (
                Rejection::UnderOwnSubtask,
                "under_own_subtask",
                "a task cannot go under one of its own subtasks",
                vec![],
            ),
            (
                Rejection::ParentHasSubtasks,
                "parent_has_subtasks",
                "a task with subtasks cannot become a subtask",
                vec![],
            ),
            (
                Rejection::CommentEmpty,
                "comment_empty",
                "a comment can't be empty",
                vec![],
            ),
            (
                Rejection::LabelAddedAndRemoved,
                "label_added_and_removed",
                "a label can't be added and removed at once",
                vec![],
            ),
            (
                Rejection::UnrecognizedDate { input: "x".into() },
                "unrecognized_date",
                "unrecognized date: 'x'",
                vec![("input", "x")],
            ),
            (
                Rejection::UnrecognizedTime { input: "x".into() },
                "unrecognized_time",
                "unrecognized time: 'x'",
                vec![("input", "x")],
            ),
        ];
        check_rejections(cases);
        assert_eq!(Error::Invalid("x".into()).reason(), None);
    }

    /// What each rejection says, in its reason, its text and its arguments.
    fn check_rejections(
        cases: impl IntoIterator<
            Item = (
                Rejection,
                &'static str,
                &'static str,
                Vec<(&'static str, &'static str)>,
            ),
        >,
    ) {
        for (rejection, reason, text, args) in cases {
            assert_eq!(rejection.reason(), reason);
            assert_eq!(rejection.to_string(), text);
            let args: Vec<(&str, String)> =
                args.into_iter().map(|(k, v)| (k, v.to_string())).collect();
            assert_eq!(rejection.args(), args, "{reason}");
            let error = Error::Rejected(rejection.clone());
            assert_eq!(error.code(), "invalid");
            assert_eq!(error.to_string(), text);
            assert_eq!(error.reason(), Some(&rejection));
        }
    }

    #[test]
    fn every_question_rejection_keeps_its_text_and_reason() {
        let cases = [
            (
                Rejection::QuestionOnCompletedTask,
                "question_on_completed_task",
                "a completed task has no stage, so it cannot be asked a question",
                vec![],
            ),
            (
                Rejection::NotAQuestion,
                "not_a_question",
                "only a question can be withdrawn",
                vec![],
            ),
            (
                Rejection::ReplyInOtherTask,
                "reply_in_other_task",
                "a reply must be to a comment on the same task",
                vec![],
            ),
            (
                Rejection::TooManyOptions { count: 10 },
                "too_many_options",
                "a question has at most 9 options (this one has 10)",
                vec![("max", "9"), ("count", "10")],
            ),
            (
                Rejection::OptionEmpty,
                "option_empty",
                "an option can't be empty",
                vec![],
            ),
            (
                Rejection::OptionTooLong { chars: 101 },
                "option_too_long",
                "an option can have at most 100 characters (this one has 101)",
                vec![("max", "100"), ("chars", "101")],
            ),
            (
                Rejection::OptionRepeated { option: "a".into() },
                "option_repeated",
                "an option can't be repeated: 'a'",
                vec![("option", "a")],
            ),
        ];
        check_rejections(cases);
    }

    #[test]
    fn every_stage_rejection_keeps_its_text_and_reason() {
        let cases = [
            (
                Rejection::StageNotInProject {
                    stage: StageId::READY,
                    valid: "open, needs-input".into(),
                },
                "stage_not_in_project",
                "stage 'ready' is not a stage of this project; valid stages: open, needs-input",
                vec![("stage", "ready"), ("valid", "open, needs-input")],
            ),
            (
                Rejection::MandatoryStage {
                    stage: StageId::OPEN,
                },
                "mandatory_stage",
                "the stage 'open' is mandatory: every project has it",
                vec![("stage", "open")],
            ),
            (
                Rejection::InvalidStageId {
                    id: "unknown".into(),
                },
                "invalid_stage_id",
                "invalid stage id: 'unknown'",
                vec![("id", "unknown")],
            ),
            (
                Rejection::TooManyStages,
                "too_many_stages",
                "a project has at most 32 stages",
                vec![("max", "32")],
            ),
        ];
        check_rejections(cases);
    }

    #[test]
    fn a_stage_in_use_is_a_conflict_with_its_own_code() {
        let err = Error::StageInUse {
            stage: StageId::READY,
            tasks: 2,
        };
        assert_eq!(err.code(), "stage_in_use");
        assert_eq!(
            err.to_string(),
            "stage 'ready' has 2 task(s): say where they go with a move"
        );
    }

    #[test]
    fn changed_notes_are_a_conflict_with_their_own_code() {
        let task = crate::model::TaskId::now_v7();
        let err = Error::NotesChanged { task };
        assert_eq!(err.code(), "notes_changed");
        assert_eq!(
            err.to_string(),
            format!(
                "the notes of task {} changed since they were read",
                crate::model::short_id(&task)
            )
        );
    }

    #[test]
    fn not_found_keeps_its_english_text() {
        let err = Error::not_found(Entity::Task, "1a2b");
        assert_eq!(err.to_string(), "not found: task 1a2b");
        assert_eq!(err.code(), "not_found");
        assert_eq!(err.subject(), Some((Entity::Task, "1a2b")));
    }

    #[test]
    fn an_ambiguous_comment_prefix_names_comments() {
        let err = Error::ambiguous(Entity::Comment, "ab");
        assert_eq!(err.to_string(), "prefix 'ab' matches more than one comment");
        assert_eq!(err.code(), "ambiguous");
        assert_eq!(err.subject(), Some((Entity::Comment, "ab")));
    }

    #[test]
    fn other_errors_have_no_subject() {
        assert_eq!(Error::Invalid("x".into()).subject(), None);
    }

    #[test]
    fn entities_have_stable_wire_names() {
        let names = [
            (Entity::Task, "task"),
            (Entity::Project, "project"),
            (Entity::Comment, "comment"),
            (Entity::Link, "link"),
            (Entity::Device, "device"),
            (Entity::Label, "label"),
            (Entity::ProjectPath, "project_path"),
            (Entity::Dependency, "dependency"),
            (Entity::User, "user"),
        ];
        for (entity, name) in names {
            assert_eq!(entity.as_str(), name);
        }
        assert_eq!(Entity::ProjectPath.to_string(), "project path");
    }

    #[test]
    fn a_dependency_cycle_names_both_tasks() {
        let id = |n| crate::model::TaskId::from_uuid(uuid::Uuid::from_u128(n));
        let err = Error::DependencyCycle {
            task: id(0xab_c123),
            depends_on: id(0xde_f456),
        };
        assert_eq!(err.code(), "dependency_cycle");
        assert_eq!(
            err.to_string(),
            "task abc123 cannot depend on task def456: that would be a cycle"
        );
    }

    #[test]
    fn control_characters_have_their_own_code_and_name_the_field_and_the_character() {
        let err = |field, found| Error::ControlCharacter { field, found };
        assert_eq!(err(TextField::Title, '\u{1b}').code(), "control_character");
        assert_eq!(
            err(TextField::Title, '\u{1b}').to_string(),
            "a task title can't contain control characters (found U+001B)"
        );
        assert_eq!(
            err(TextField::Notes, '\u{7}').to_string(),
            "task notes can't contain control characters other than line breaks and tabs \
             (found U+0007)"
        );
        assert_eq!(
            err(TextField::ProjectName, '\u{202e}').to_string(),
            "a project name can't contain control characters (found U+202E)"
        );
        assert_eq!(
            err(TextField::Label, '\n').to_string(),
            "a label name can't contain control characters (found U+000A)"
        );
        assert_eq!(
            err(TextField::Comment, '\u{1b}').to_string(),
            "a comment can't contain control characters other than line breaks and tabs \
             (found U+001B)"
        );
    }

    #[cfg(unix)]
    #[test]
    fn utf8_path_names_the_path() {
        use std::os::unix::ffi::OsStrExt;

        let ok = std::path::Path::new("/tmp/nudo");
        assert_eq!(utf8_path(ok).unwrap(), "/tmp/nudo");

        let bad = std::path::Path::new(std::ffi::OsStr::from_bytes(b"/tmp/\xff"));
        let Error::Io { path, source } = utf8_path(bad).unwrap_err() else {
            panic!("not an I/O error");
        };
        assert_eq!(path, bad);
        assert_eq!(source.kind(), std::io::ErrorKind::InvalidFilename);
    }
}
