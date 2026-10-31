use nudo_core::model::Task;
use serde_json::{Value, json};

use crate::error::Error;

/// An error to report to the user, with an optional hint on how to fix it.
pub(crate) struct Failure {
    pub(crate) code: String,
    pub(crate) message: String,
    pub(crate) hint: Option<String>,
    /// Tasks a command on several IDs had already changed when it failed.
    pub(crate) applied: Option<Value>,
}

impl Failure {
    pub(crate) fn new(code: &str, message: impl Into<String>) -> Self {
        Failure {
            code: code.into(),
            message: message.into(),
            hint: None,
            applied: None,
        }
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
        Failure::new(err.code(), err.to_string())
    }
}

impl From<nudo_core::Error> for Failure {
    fn from(err: nudo_core::Error) -> Self {
        Failure::new(err.code(), err.to_string())
    }
}

pub(crate) type Result<T> = std::result::Result<T, Failure>;

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::model::Task;
    use uuid::Uuid;

    use super::Failure;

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
