//! What `nudo` prints on stderr when a command fails: text for a person, or one line of
//! JSON with `--json`.

use nudo_core::model::Task;
use nudo_core::text::escape_notes;
use serde::Serialize;

use crate::error::Error;
use crate::output::{JsonLayout, JsonOutput, Style, render_json};

/// A failed command's error, ready to print. Only `main` makes one.
pub(crate) struct Report {
    code: String,
    /// The server's own text: what `--json` reports.
    message: String,
    /// The text for a person: the catalog's, when it has one for this error.
    shown: String,
    hint: Option<String>,
    /// Tasks a command on several IDs had already changed when it failed.
    applied: Vec<Task>,
    /// Comments `nudo comment rm` had already deleted when it failed.
    deleted: Vec<String>,
    /// Links `nudo remote rm` had already unlinked when it failed.
    detached: Vec<String>,
}

/// The error object printed to stderr with `--json`.
#[derive(Serialize)]
struct ErrorBody<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    applied: Option<&'a [Task]>,
    code: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    deleted: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    detached: Option<&'a [String]>,
    error: &'a str,
    hint: Option<&'a str>,
}

impl JsonOutput for ErrorBody<'_> {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

impl From<Error> for Report {
    fn from(err: Error) -> Self {
        let mut report = Self {
            code: err.code().to_string(),
            message: err.to_string(),
            shown: err.localized(),
            hint: None,
            applied: Vec::new(),
            deleted: Vec::new(),
            detached: Vec::new(),
        };
        // The outermost hint wins, as it is the one added last.
        let mut err = err;
        loop {
            err = match err {
                Error::Hinted { error, hint } => {
                    report.hint.get_or_insert(hint);
                    *error
                }
                Error::Partial { error, applied } => {
                    if report.applied.is_empty() {
                        report.applied = applied;
                    }
                    *error
                }
                Error::PartialComments { error, deleted } => {
                    if report.deleted.is_empty() {
                        report.deleted = deleted;
                    }
                    *error
                }
                Error::PartialLinks { error, detached } => {
                    if report.detached.is_empty() {
                        report.detached = detached;
                    }
                    *error
                }
                _ => break report,
            };
        }
    }
}

impl Report {
    fn body(&self) -> ErrorBody<'_> {
        ErrorBody {
            applied: (!self.applied.is_empty()).then_some(self.applied.as_slice()),
            code: &self.code,
            deleted: (!self.deleted.is_empty()).then_some(self.deleted.as_slice()),
            detached: (!self.detached.is_empty()).then_some(self.detached.as_slice()),
            error: &self.message,
            hint: self.hint.as_deref(),
        }
    }

    /// What to print on stderr: the JSON object with `json`, otherwise the error and its
    /// hint, each on its own line, their labels painted by `style`.
    pub(crate) fn render(&self, json: bool, style: &Style) -> String {
        if json {
            return render_json(&self.body());
        }
        // Errors and hints may quote user text (a title, a name, a path). Hints may span
        // lines, so line breaks stay.
        let message = escape_notes(&self.shown);
        let label = style.danger(&style.bold(&fl!("cli-error-label")));
        let mut out = fl!("cli-error-line", label = label, message = message.as_ref());
        if let Some(hint) = &self.hint {
            let hint = escape_notes(hint);
            out.push('\n');
            let label = style.accent(&style.bold(&fl!("cli-hint-label")));
            out.push_str(&fl!("cli-hint-line", label = label, hint = hint.as_ref()));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use nudo_core::model::Task;
    use nudo_core::model::{ProjectId, TaskId};
    use serde_json::Value;

    use super::Report;
    use crate::error::Error;
    use crate::output::Style;

    fn task(title: &str) -> Task {
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
            id: TaskId::now_v7(),
            project_id: ProjectId::now_v7(),
            parent_id: None,
            title: title.into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            completed_at: None,
            position: 1.0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
            labels: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
            depends_on: Vec::new(),
            blocks: Vec::new(),
        }
    }

    fn json(err: Error) -> Value {
        serde_json::from_str(&Report::from(err).render(true, &Style::plain())).unwrap()
    }

    fn refused(message: &str) -> Error {
        Error::Refused {
            code: "not_found",
            message: message.into(),
        }
    }

    #[test]
    fn json_error_keeps_the_server_text_when_a_translation_is_shown() {
        let err = Error::Api {
            code: "not_found".into(),
            message: "not found: task 1a2b".into(),
            subject: None,
            reason: None,
        };
        let report = Report::from(err);
        assert_eq!(report.shown, "not found: task 1a2b");
        let body: Value = serde_json::from_str(&report.render(true, &Style::plain())).unwrap();
        assert_eq!(body["error"], "not found: task 1a2b");
        assert_eq!(body["code"], "not_found");
        assert!(body["hint"].is_null());
    }

    #[test]
    fn json_error_omits_applied_when_nothing_changed() {
        let body = json(refused("no such task").with_applied(&[]));
        assert_eq!(body["code"], "not_found");
        assert_eq!(body["error"], "no such task");
        assert!(body["hint"].is_null());
        assert!(body.get("applied").is_none());
    }

    #[test]
    fn json_error_lists_the_applied_tasks_with_their_short_id() {
        let done = task("first");
        let body = json(refused("no such task").with_applied(std::slice::from_ref(&done)));
        assert_eq!(body["applied"][0]["title"], "first");
        assert_eq!(body["applied"][0]["short_id"], done.short_id());
    }

    #[test]
    fn json_error_lists_the_comments_deleted_before_it() {
        let body = json(refused("no such comment").with_deleted_comments(Vec::new()));
        assert!(body.get("deleted").is_none());
        let err = refused("no such comment")
            .with_deleted_comments(vec!["1a2b3c".into()])
            .with_hint("see `nudo comment ls`");
        let body = json(err);
        assert_eq!(body["deleted"], serde_json::json!(["1a2b3c"]));
        assert_eq!(body["code"], "not_found");
        assert_eq!(body["hint"], "see `nudo comment ls`");
    }

    #[test]
    fn hints_and_applied_tasks_are_found_inside_each_other() {
        let err = refused("no such task")
            .with_hint("inner")
            .with_applied(&[task("first")])
            .with_hint("outer");
        let report = Report::from(err);
        assert_eq!(report.hint.as_deref(), Some("outer"));
        assert_eq!(report.applied.len(), 1);
        assert_eq!(report.code, "not_found");
    }

    #[test]
    fn a_coloured_error_paints_the_labels_and_leaves_the_text() {
        let style = Style::themed(crate::theme::default_styles(false), false);
        let err = refused("no task 'a\u{1b}[2Jb'").with_hint("try:\n  nudo ls");
        let text = Report::from(err).render(false, &style);
        insta::assert_snapshot!(text.replace('\x1b', "␛"));
        assert_eq!(
            text.matches('\x1b').count(),
            8,
            "only the two labels are painted, each in bold and a colour: {text:?}"
        );
    }

    #[test]
    fn a_plain_error_is_the_same_text_as_before() {
        let err = refused("gone").with_hint("try again");
        assert_eq!(
            Report::from(err).render(false, &Style::plain()),
            "error: gone\nhint: try again"
        );
    }

    #[test]
    fn text_is_the_error_then_the_hint_with_control_characters_escaped() {
        let err = refused("no task 'a\u{1b}[2Jb'").with_hint("try:\n  nudo ls");
        assert_eq!(
            Report::from(err).render(false, &Style::plain()),
            "error: no task 'a\\u{1b}[2Jb'\nhint: try:\n  nudo ls"
        );
        assert_eq!(
            Report::from(refused("gone")).render(false, &Style::plain()),
            "error: gone"
        );
    }
}
