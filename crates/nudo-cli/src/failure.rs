use nudo_core::model::Task;
use serde_json::{Value, json};

use crate::error::Error;

/// An error to report to the user, with an optional hint on how to fix it.
pub(crate) struct Failure {
    pub(crate) code: String,
    /// The server's own text: what `--json` reports.
    pub(crate) message: String,
    /// The text for a person, when the catalog has one for this error.
    shown: Option<Box<str>>,
    pub(crate) hint: Option<String>,
    /// Tasks a command on several IDs had already changed when it failed.
    pub(crate) applied: Option<Value>,
}

impl Failure {
    pub(crate) fn new(code: &str, message: impl Into<String>) -> Self {
        Failure {
            code: code.into(),
            message: message.into(),
            shown: None,
            hint: None,
            applied: None,
        }
    }

    /// The text to print without `--json`.
    pub(crate) fn text(&self) -> &str {
        self.shown.as_deref().unwrap_or(&self.message)
    }

    pub(crate) fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Adds `hint` if the failure has this `code` and no hint yet.
    pub(crate) fn hint_if(mut self, code: &str, hint: &str) -> Self {
        if self.code == code && self.hint.is_none() {
            self.hint = Some(hint.into());
        }
        self
    }

    /// Records the tasks changed before the failure; nothing when there are none.
    pub(crate) fn with_applied(mut self, tasks: &[Task]) -> Self {
        if !tasks.is_empty() {
            self.applied = Some(serde_json::to_value(tasks).expect("tasks serialize"));
        }
        self
    }

    /// The error object printed to stderr with `--json`.
    pub(crate) fn to_json(&self) -> Value {
        let mut body = json!({ "error": self.message, "code": self.code, "hint": self.hint });
        if let Some(applied) = &self.applied {
            body["applied"] = applied.clone();
        }
        body
    }
}

impl From<Error> for Failure {
    fn from(err: Error) -> Self {
        let mut failure = Failure::new(err.code(), err.to_string());
        failure.shown = Some(err.localized().into());
        failure
    }
}

impl From<nudo_core::Error> for Failure {
    fn from(err: nudo_core::Error) -> Self {
        Error::Core(err).into()
    }
}

pub(crate) type Result<T> = std::result::Result<T, Failure>;

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::model::Task;
    use uuid::Uuid;

    use super::Failure;
    use crate::error::Error;

    fn task(title: &str) -> Task {
        Task {
            id: Uuid::now_v7(),
            project_id: Uuid::now_v7(),
            parent_id: None,
            title: title.into(),
            notes_md: String::new(),
            due_date: None,
            completed_at: None,
            position: 1.0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
        }
    }

    #[test]
    fn json_error_keeps_the_server_text_when_a_translation_is_shown() {
        let failure = Failure::from(Error::Api {
            code: "not_found".into(),
            message: "not found: task 1a2b".into(),
        });
        assert_eq!(failure.text(), "not found: task 1a2b");
        let body = failure.to_json();
        assert_eq!(body["error"], "not found: task 1a2b");
        assert_eq!(body["code"], "not_found");
        assert!(body["hint"].is_null());
    }

    #[test]
    fn json_error_omits_applied_when_nothing_changed() {
        let body = Failure::new("not_found", "no such task")
            .with_applied(&[])
            .to_json();
        assert_eq!(body["code"], "not_found");
        assert_eq!(body["error"], "no such task");
        assert!(body["hint"].is_null());
        assert!(body.get("applied").is_none());
    }

    #[test]
    fn json_error_lists_the_applied_tasks_with_their_short_id() {
        let done = task("first");
        let body = Failure::new("not_found", "no such task")
            .with_applied(std::slice::from_ref(&done))
            .to_json();
        assert_eq!(body["applied"][0]["title"], "first");
        assert_eq!(body["applied"][0]["short_id"], done.short_id());
    }
}
