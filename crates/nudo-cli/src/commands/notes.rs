//! `nudo notes history|restore`: the versions of a task's notes that changes replaced
//! (ADR 0116).

use chrono::Local;
use nudo_core::model::{NotesVersion, notes_hash};
use nudo_core::text::{escape_line, escape_notes};

use super::Ctx;
use crate::author;
use crate::cli::{NotesAction, NotesArgs};
use crate::client_settings::Config;
use crate::error::{Error, Result};
use crate::output::{self, JsonOutput, Style, done_label};

impl JsonOutput for NotesVersion {}

impl Ctx<'_> {
    pub(crate) fn notes(&self, args: &NotesArgs, config: &Config) -> Result<()> {
        match &args.action {
            NotesAction::History { task, version } => self.notes_history(task, *version),
            NotesAction::Restore {
                task,
                version,
                author,
            } => self.notes_restore(
                task,
                *version,
                &author::resolve(author.as_deref(), config.author()),
            ),
        }
    }

    fn notes_history(&self, task: &str, version: Option<u32>) -> Result<()> {
        let versions = self.client.notes_history(task)?;
        let Some(seq) = version else {
            return self.emit(&versions, || version_list(&versions, &self.style));
        };
        let found = find_version(versions, task, seq)?;
        self.emit(&found, || version_text(&found, &self.style))
    }

    /// Puts a version back from here, with the hash of the notes as they are now, so that
    /// the write fails if they change in between, and the notes it replaces become a
    /// version too.
    fn notes_restore(&self, reference: &str, seq: u32, author: &str) -> Result<()> {
        // The history first: it is what a server that does not keep one refuses.
        let versions = self.client.notes_history(reference)?;
        let version = find_version(versions, reference, seq)?;
        let task = self.client.task(reference)?;
        let patch = nudo_core::model::TaskPatch {
            notes_md: Some(version.notes_md),
            if_notes_hash: Some(notes_hash(&task.notes_md)),
            author: Some(author.to_string()),
            ..Default::default()
        };
        let task = self
            .client
            .edit_task(reference, &patch)
            .map_err(|err| err.hint_if("notes_changed", &fl!("cli-hint-notes-restore-changed")))?;
        let stages = self.stage_names(std::slice::from_ref(&task))?;
        self.emit(&task, || {
            let line = output::task_line(&task, self.today, 0, &self.style, &stages);
            let restored = fl!("cli-notes-restored", seq = seq);
            format!("{line}\n{}", self.style.dim(&restored))
        })
    }
}

/// The version `seq` of `versions`, or the error that says the task has no such version.
fn find_version(versions: Vec<NotesVersion>, task: &str, seq: u32) -> Result<NotesVersion> {
    versions
        .into_iter()
        .find(|version| version.seq == seq)
        .ok_or_else(|| Error::Refused {
            code: "not_found",
            message: fl!("cli-notes-no-version", task = task, seq = seq),
        })
}

/// `when`, the author if there is one, and the length of a version.
fn version_header(version: &NotesVersion) -> String {
    let when = done_label(version.replaced_at, &Local);
    let chars = version.notes_md.chars().count();
    let size = fl!("cli-notes-chars", count = chars);
    match version.replaced_by.as_str() {
        "" => format!("v{}  {when}  {size}", version.seq),
        by => format!("v{}  {when}  {}  {size}", version.seq, escape_line(by)),
    }
}

/// One line for each version: its header and the start of its text.
fn version_list(versions: &[NotesVersion], style: &Style) -> String {
    if versions.is_empty() {
        return style.dim(&fl!("cli-no-notes-history"));
    }
    let line = |version: &NotesVersion| {
        let first = version.notes_md.lines().find(|l| !l.trim().is_empty());
        let first = escape_line(first.unwrap_or_default().trim());
        format!("{}  {first}", style.dim(&version_header(version)))
    };
    let lines: Vec<String> = versions.iter().map(line).collect();
    lines.join("\n")
}

/// A version in full, under its header.
fn version_text(version: &NotesVersion, style: &Style) -> String {
    let header = style.dim(&version_header(version));
    format!("{header}\n{}", escape_notes(&version.notes_md))
}
