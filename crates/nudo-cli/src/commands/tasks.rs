use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::io::{self, Write};

use chrono::Local;
use nudo_core::api::{API_VERSION_DEPENDENCIES, API_VERSION_STAGES};
use nudo_core::model::{
    Completion, DueFilter, NewTask, Project, StageId, StatusFilter, Task, TaskFilter, TaskId,
    TaskPatch, short_id,
};
use serde::Serialize;

use super::Ctx;
use crate::author;
use crate::cli::{AddArgs, DoneArgs, EditArgs, IdsArgs, LsArgs, SearchArgs, ShowArgs};
use crate::error::{Error, Result};
use crate::output::stage::StageNames;
use crate::output::{self, JsonLayout, JsonOutput};

/// `nudo show`: a task with its notes and everything under it.
#[derive(Serialize)]
pub(crate) struct Shown {
    pub(crate) task: Task,
    pub(crate) subtasks: Vec<Task>,
}

impl JsonOutput for Shown {
    const LAYOUT: JsonLayout = JsonLayout::PrettySorted;
}

/// `nudo rm`: the tasks deleted, subtasks included when named.
#[derive(Serialize)]
pub(crate) struct Deleted {
    pub(crate) deleted: Vec<Task>,
}

impl JsonOutput for Deleted {
    const LAYOUT: JsonLayout = JsonLayout::PrettySorted;
}

impl From<Vec<Task>> for Deleted {
    fn from(deleted: Vec<Task>) -> Self {
        Self { deleted }
    }
}

impl AsRef<[Task]> for Deleted {
    fn as_ref(&self) -> &[Task] {
        &self.deleted
    }
}

impl Ctx<'_> {
    pub(crate) fn add(&self, args: &AddArgs) -> Result<()> {
        if args.stage.is_some() {
            // An older server would ignore the stage and still answer with success.
            self.client.require_api_version(API_VERSION_STAGES)?;
        }
        let (due_date, due_time) = match args.due.as_deref() {
            Some(due) => {
                let (day, time) = self.parse_due_at(due)?;
                (Some(day), time)
            }
            None => (None, None),
        };
        let (project_id, parent_id) = if args.inbox {
            (self.client.inbox()?.id, None)
        } else if let Some(parent) = &args.parent {
            let parent = self.client.task(parent)?;
            (parent.project_id, Some(parent.id))
        } else if let Some(wanted) = &args.project {
            (self.find_project(wanted)?.id, None)
        } else {
            let project = self
                .current_project()
                .map_err(|f| f.hint_if("no_project", &fl!("cli-hint-no-project-add")))?;
            (project.id, None)
        };

        let task = self
            .client
            .add_task(&NewTask {
                stage: args.stage,
                id: None,
                project_id,
                parent_id,
                title: args.title.join(" "),
                notes_md: args.notes.clone().unwrap_or_default(),
                due_date,
                due_time,
                labels: args.labels.clone(),
            })
            .map_err(Error::with_stage_hints)?;
        if lost_labels(&args.labels, &task) {
            let err = Error::Invalid(fl!("cli-labels-unsupported"));
            return Err(self.failed_after_saving(&mut io::stdout().lock(), &task, err));
        }
        let stages = self.stage_names(std::slice::from_ref(&task))?;
        self.confirmed(&task, || output::task_line(&task, 0, &self.render(&stages)))
    }

    /// With `--project`, the task `edit` moves and the project it moves to. A subtask
    /// stays with its parent, so it is refused here without asking the server.
    fn move_target(&self, args: &EditArgs) -> Result<Option<(Task, Project)>> {
        let Some(wanted) = args.project.as_deref() else {
            return Ok(None);
        };
        let project = self.find_project(wanted)?;
        let task = self.client.task(&args.id)?;
        if let Some(top) = self.ancestors(&task, &mut HashMap::new())?.last() {
            return Err(Error::Invalid(fl!("cli-subtask-moves-with-parent"))
                .with_hint(fl!("cli-hint-move-parent", parent = short_id(top))));
        }
        Ok(Some((task, project)))
    }

    pub(crate) fn ls(&self, args: &LsArgs) -> Result<()> {
        let due = [
            (args.today, DueFilter::Today),
            (args.overdue, DueFilter::Overdue),
            (args.upcoming, DueFilter::Upcoming),
            (args.no_date, DueFilter::NoDate),
        ]
        .into_iter()
        .find_map(|(on, due)| on.then_some(due));
        if args.unblocked {
            // An older server would ignore the filter and list blocked tasks.
            self.client.require_api_version(API_VERSION_DEPENDENCIES)?;
        }
        if args.stage.is_some() {
            // An older server would ignore the filter and list every stage.
            self.client.require_api_version(API_VERSION_STAGES)?;
        }
        let mut filter = TaskFilter {
            unblocked: args.unblocked,
            stage: args.stage,
            status: if args.done {
                StatusFilter::Completed
            } else {
                StatusFilter::Open
            },
            due,
            today: due.map(|_| self.today),
            ..Default::default()
        };

        let header = if args.all {
            None
        } else {
            let project = match &args.project {
                Some(wanted) => self.find_project(wanted)?,
                None => self
                    .current_project()
                    .map_err(|f| f.hint_if("no_project", &fl!("cli-hint-no-project-ls")))?,
            };
            filter.project_id = Some(project.id);
            Some(crate::i18n::project_name(&project).into_owned())
        };

        let tasks = self.client.tasks(&filter)?;
        let stages = self.stage_names(&tasks)?;
        let names = match header {
            Some(_) => None,
            None if self.json => None,
            None => Some(self.project_names()?),
        };
        self.emit(&tasks, || {
            let list = output::task_list(&tasks, names.as_ref(), &self.render(&stages));
            output::under_header(header.as_deref(), list, &self.style)
        })
    }

    pub(crate) fn show(&self, args: &ShowArgs) -> Result<()> {
        let task = self.client.task(&args.id)?;
        let filter = TaskFilter {
            parent_id: Some(task.id),
            descendants: true,
            status: StatusFilter::All,
            ..Default::default()
        };
        // Only what hangs from the task: an older nudod ignores `parent_id`.
        let subtasks = output::subtree(task.id, &self.client.tasks(&filter)?);
        let names = if self.json {
            None
        } else {
            Some(self.project_names()?)
        };
        let shown = Shown { task, subtasks };
        let stages = self.stage_names(std::slice::from_ref(&shown.task))?;
        self.emit(&shown, || {
            let Shown { task, subtasks } = &shown;
            let project = names.as_ref().and_then(|names| names.get(&task.project_id));
            let project = project.map_or("?", String::as_str);
            output::task_detail(task, project, subtasks, &self.render(&stages))
        })
    }

    pub(crate) fn complete(&self, args: &DoneArgs) -> Result<()> {
        let body = args
            .at
            .as_deref()
            .map(|at| nudo_core::due::parse_done_at(at, &Local::now()))
            .transpose()?
            .map(|at| Completion {
                completed_at: Some(at),
            });
        self.toggle(&args.ids, |id| self.client.complete(id, body.as_ref()))
    }

    pub(crate) fn uncomplete(&self, args: &IdsArgs) -> Result<()> {
        self.toggle(&args.ids, |id| self.client.uncomplete(id))
    }

    fn toggle(&self, ids: &[String], change: impl Fn(TaskId) -> Result<Task>) -> Result<()> {
        // A task changed here is done or open again, and has no stage to name.
        let stages = StageNames::default();
        self.change_each::<Vec<Task>>(
            self.resolve_all(ids)?,
            |task, _| change(task.id),
            |task| output::task_line(task, 0, &self.render(&stages)),
        )
    }

    /// The patch `nudo edit` asks for, without its preconditions (`if_notes_hash`, `author`),
    /// and the project the task moves to, if any.
    fn edit_patch(&self, args: &EditArgs) -> Result<(TaskPatch, Option<(Task, Project)>)> {
        // `--due` writes the whole value, so a text without a time removes the time; `--no-due`
        // removes the date, and the time with it.
        let (due_date, due_time) = if args.no_due {
            (Some(None), None)
        } else {
            match args.due.as_deref() {
                Some(due) => {
                    let (day, time) = self.parse_due_at(due)?;
                    (Some(Some(day)), Some(time))
                }
                None => (None, None),
            }
        };
        let parent_id = if args.no_parent {
            Some(None)
        } else {
            let parent = args.parent.as_deref();
            parent
                .map(|p| self.client.task(p).map(|t| Some(t.id)))
                .transpose()?
        };
        let stage = self.stage_change(args)?;
        let target = self.move_target(args)?;
        let (notes_prepend, notes_append) = Self::notes_additions(args);
        let patch = TaskPatch {
            title: args.title.clone(),
            notes_md: args.notes.clone(),
            notes_prepend,
            notes_append,
            due_date,
            due_time,
            parent_id,
            project_id: target.as_ref().map(|(_, project)| project.id),
            add_labels: args.labels.clone(),
            remove_labels: args.unlabels.clone(),
            stage,
            ..TaskPatch::default()
        };
        Ok((patch, target))
    }

    pub(crate) fn edit(&self, args: &EditArgs, author: Option<&str>) -> Result<()> {
        let (changes, target) = self.edit_patch(args)?;
        if changes == TaskPatch::default() {
            return Err(Error::Invalid(fl!("cli-nothing-to-change")));
        }
        let touches_notes = changes.notes_md.is_some()
            || changes.notes_prepend.is_some()
            || changes.notes_append.is_some();
        let patch = TaskPatch {
            if_notes_hash: args.if_unchanged.clone(),
            author: touches_notes.then(|| author::resolve(args.author.as_deref(), author)),
            ..changes
        };
        let task = self
            .client
            .edit_task(&args.id, &patch)
            .map_err(|err| self.edit_error(err, &args.id).with_stage_hints())?;
        if let Err(err) = self.check_edit_applied(args, patch.parent_id, &task) {
            return Err(self.failed_after_saving(&mut io::stdout().lock(), &task, err));
        }
        let stages = self.stage_names(std::slice::from_ref(&task))?;
        let moved_to = target
            .filter(|(before, project)| before.project_id != project.id)
            .map(|(_, project)| project);
        self.confirmed(&task, || {
            let line = output::task_line(&task, 0, &self.render(&stages));
            match moved_to {
                Some(project) => {
                    let name = crate::i18n::project_name(&project);
                    let moved = fl!("cli-task-moved", project = name.as_ref());
                    format!("{line}\n{}", self.style.dim(&moved))
                }
                None => line,
            }
        })
    }

    /// `err`, from editing the task `reference`, with the ids of its open questions and what
    /// to do about them when the server refused to take it out of `needs-input`.
    fn edit_error(&self, err: Error, reference: &str) -> Error {
        if err.code() == "notes_changed" {
            return err.hint_if("notes_changed", &fl!("cli-hint-notes-changed"));
        }
        if err.code() != "open_questions" {
            return err;
        }
        match self.client.task(reference) {
            Ok(task) => super::comments::open_questions_error(&task).unwrap_or(err),
            Err(_) => err,
        }
    }

    /// The text `edit` adds at the start and at the end of the notes; blank text counts as
    /// absent.
    fn notes_additions(args: &EditArgs) -> (Option<String>, Option<String>) {
        let text = |text: &Option<String>| text.clone().filter(|text| !text.trim().is_empty());
        (text(&args.prepend_notes), text(&args.append_notes))
    }

    /// The stage `edit` writes: `Some(None)` clears it, `None` leaves it. Asking for either
    /// needs a server that knows stages, which would otherwise ignore it and still succeed.
    #[allow(clippy::option_option)]
    fn stage_change(&self, args: &EditArgs) -> Result<Option<Option<StageId>>> {
        let stage = if args.no_stage {
            Some(None)
        } else {
            args.stage.map(Some)
        };
        if stage.is_some() {
            self.client.require_api_version(API_VERSION_STAGES)?;
        }
        Ok(stage)
    }

    /// Fails when the server that answered `edit` with `task` did not apply all of it: first
    /// the parent, then the labels.
    #[allow(clippy::option_option)]
    fn check_edit_applied(
        &self,
        args: &EditArgs,
        parent_asked: Option<Option<TaskId>>,
        task: &Task,
    ) -> Result<()> {
        // An older nudod ignores `parent_id` and still answers with success.
        if parent_asked.is_some_and(|parent| parent != task.parent_id) {
            return Err(Error::Invalid(fl!("cli-parent-unsupported")));
        }
        self.check_labels_applied(args, task)
    }

    /// The error of a command that failed after saving `task`. A person sees the saved
    /// task on `out` (otherwise a retry would save it twice); `--json` finds it in the
    /// error's `applied`, which a failed write never replaces.
    fn failed_after_saving(&self, out: &mut impl Write, task: &Task, err: Error) -> Error {
        if !self.json {
            let stages = self
                .stage_names(std::slice::from_ref(task))
                .unwrap_or_default();
            let _ = self.emit_to(out, task, || {
                self.style
                    .confirm(&output::task_line(task, 0, &self.render(&stages)))
            });
        }
        err.with_applied(std::slice::from_ref(task))
    }

    /// Fails with `cli-labels-unsupported` when the server that answered `edit` with
    /// `task` is an older nudod, which ignores labels and still answers with success. Labels
    /// added are missing from `task`. Labels only removed leave nothing to tell by, so
    /// when `task` has none left the server is asked for the labels of its project. An older
    /// nudod has no such route and answers `not_found` (its fallback for unknown routes); a
    /// current one answers, since the project of a task it just changed exists. A bare
    /// HTTP 404 (a proxy in between) counts as a missing route too.
    fn check_labels_applied(&self, args: &EditArgs, task: &Task) -> Result<()> {
        let unsupported = || Err(Error::Invalid(fl!("cli-labels-unsupported")));
        if lost_labels(&args.labels, task) {
            return unsupported();
        }
        if args.unlabels.is_empty() || !task.labels.is_empty() {
            return Ok(());
        }
        match self.client.labels(task.project_id) {
            Err(Error::Api { code, .. }) if code == "not_found" || code == "404" => unsupported(),
            // The edit went through; a failure to ask is not the edit's.
            _ => Ok(()),
        }
    }

    pub(crate) fn rm(&self, args: &IdsArgs) -> Result<()> {
        let (tasks, covered) = self.under_others(self.resolve_all(&args.ids)?)?;
        self.change_each::<Deleted>(
            tasks,
            |task, _| {
                // Deleting a task takes everything below it along.
                if !covered.contains(&task.id) {
                    self.client.delete_task(task.id)?;
                }
                Ok(task)
            },
            |task| output::deleted_line(task, &self.style),
        )
    }

    /// The ids of the parent of `task`, its parent and so on, the nearest first. `parents`
    /// holds the parent of each task already known, and takes those asked for.
    fn ancestors(
        &self,
        task: &Task,
        parents: &mut HashMap<TaskId, Option<TaskId>>,
    ) -> Result<Vec<TaskId>> {
        let mut above = Vec::new();
        let mut next = task.parent_id;
        while let Some(id) = next.filter(|id| !above.contains(id)) {
            above.push(id);
            next = match parents.entry(id) {
                Entry::Occupied(known) => *known.get(),
                Entry::Vacant(unknown) => {
                    *unknown.insert(self.client.task(&id.to_string())?.parent_id)
                }
            };
        }
        Ok(above)
    }

    /// `tasks` with each one that is below another of them, at any depth, right after it,
    /// and the ids of those. Asked before anything is deleted: the parents of a deleted
    /// task are not found.
    fn under_others(&self, tasks: Vec<Task>) -> Result<(Vec<Task>, HashSet<TaskId>)> {
        if tasks.len() < 2 {
            return Ok((tasks, HashSet::new()));
        }
        let listed: HashSet<TaskId> = tasks.iter().map(|t| t.id).collect();
        let mut roots = Vec::new();
        let mut below: HashMap<TaskId, Vec<Task>> = HashMap::new();
        let mut parents = tasks.iter().map(|t| (t.id, t.parent_id)).collect();
        for task in tasks {
            let above = self.ancestors(&task, &mut parents)?;
            match above.into_iter().rev().find(|id| listed.contains(id)) {
                Some(top) => below.entry(top).or_default().push(task),
                None => roots.push(task),
            }
        }
        let covered = below.values().flatten().map(|t| t.id).collect();
        let ordered = roots.into_iter().flat_map(|root| {
            let under = below.remove(&root.id).unwrap_or_default();
            std::iter::once(root).chain(under)
        });
        Ok((ordered.collect(), covered))
    }

    /// [`Ctx::change_each_to`] into stdout.
    fn change_each<T: JsonOutput + From<Vec<Task>> + AsRef<[Task]>>(
        &self,
        tasks: Vec<Task>,
        change: impl FnMut(Task, &[Task]) -> Result<Task>,
        line: impl Fn(&Task) -> String,
    ) -> Result<()> {
        self.change_each_to::<T>(&mut io::stdout().lock(), tasks, change, line)
    }

    /// Applies `change` to each task in turn, which also gets the tasks changed so far,
    /// until one fails. Then shows the tasks it changed on `out`: as `T` with `--json`,
    /// one `line` each otherwise. After a failure a person sees them all the same, and
    /// `--json` finds them in the error, which a failed write never replaces.
    fn change_each_to<T: JsonOutput + From<Vec<Task>> + AsRef<[Task]>>(
        &self,
        out: &mut impl Write,
        tasks: Vec<Task>,
        mut change: impl FnMut(Task, &[Task]) -> Result<Task>,
        line: impl Fn(&Task) -> String,
    ) -> Result<()> {
        let lines = |tasks: &[Task]| {
            let confirmed = tasks.iter().map(|task| self.style.confirm(&line(task)));
            confirmed.collect::<Vec<_>>().join("\n")
        };
        let mut changed = Vec::new();
        for task in tasks {
            match change(task, &changed) {
                Ok(task) => changed.push(task),
                Err(err) => {
                    if !self.json && !changed.is_empty() {
                        // The error with `applied` tells the caller what not to retry;
                        // a failed write must not hide it.
                        let _ = self.emit_to(out, &changed, || lines(&changed));
                    }
                    return Err(err.with_applied(&changed));
                }
            }
        }
        let changed = T::from(changed);
        self.emit_to(out, &changed, || lines(changed.as_ref()))
    }

    /// Looks up every ID before anything changes, so a typo fails with no task touched.
    /// An ID given twice (or as short and full ID) yields its task once.
    fn resolve_all(&self, ids: &[String]) -> Result<Vec<Task>> {
        let mut tasks: Vec<Task> = Vec::new();
        for id in ids {
            let task = self.client.task(id)?;
            if !tasks.iter().any(|t| t.id == task.id) {
                tasks.push(task);
            }
        }
        Ok(tasks)
    }

    pub(crate) fn search(&self, args: &SearchArgs) -> Result<()> {
        let mut filter = TaskFilter {
            status: match (args.open, args.done) {
                (true, _) => StatusFilter::Open,
                (_, true) => StatusFilter::Completed,
                _ => StatusFilter::All,
            },
            ..Default::default()
        };
        let header = if args.here {
            let project = self
                .current_project()
                .map_err(|f| f.hint_if("no_project", &fl!("cli-hint-no-project-search")))?;
            filter.project_id = Some(project.id);
            Some(crate::i18n::project_name(&project).into_owned())
        } else {
            None
        };

        let query = args.query.join(" ");
        let hits = self.client.search(&query, &filter)?;
        let names = match header {
            Some(_) => None,
            None if self.json => None,
            None => Some(self.project_names()?),
        };
        let found: Vec<Task> = hits.iter().map(|hit| hit.task.clone()).collect();
        let stages = self.stage_names(&found)?;
        self.emit(&hits, || {
            let list = output::search_results(&query, &hits, names.as_ref(), &self.render(&stages));
            output::under_header(header.as_deref(), list, &self.style)
        })
    }
}

/// Whether `task` came back without labels it was given: an older nudod ignores them and
/// still answers with success.
fn lost_labels(added: &[String], task: &Task) -> bool {
    !added.is_empty() && task.labels.is_empty()
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::path::PathBuf;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use chrono::{NaiveDate, Utc};

    use super::*;
    use crate::client::Client;
    use crate::output::Style;
    use crate::output::tests::Failing;

    fn ctx(client: &Client, json: bool) -> Ctx<'_> {
        Ctx {
            client,
            json,
            dir: PathBuf::from("/"),
            today: NaiveDate::from_ymd_opt(2026, 11, 9).unwrap(),
            style: Style::plain(),
            server_is_local: true,
        }
    }

    fn task(title: &str) -> Task {
        Task {
            stage: None,
            completed_from: None,
            stage_entered_at: None,
            created_by: None,
            completed_by: None,
            id: TaskId::now_v7(),
            project_id: nudo_core::model::ProjectId::now_v7(),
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

    #[test]
    fn a_patch_with_only_preconditions_changes_nothing() {
        let preconditions = TaskPatch {
            if_notes_hash: Some("abc".into()),
            author: Some("me".into()),
            ..TaskPatch::default()
        };
        assert_ne!(preconditions, TaskPatch::default());
        let without = TaskPatch {
            if_notes_hash: None,
            author: None,
            ..preconditions
        };
        assert_eq!(without, TaskPatch::default());
    }

    fn titles(tasks: &[Task]) -> Vec<&str> {
        tasks.iter().map(|t| t.title.as_str()).collect()
    }

    /// Changes each task but the one titled `fails`, recording how many tasks each call
    /// was told had changed before it.
    fn change_all_but(
        ctx: &Ctx,
        out: &mut impl Write,
        fails: &str,
        tasks: &[&str],
    ) -> (Result<()>, Vec<usize>) {
        let mut seen = Vec::new();
        let result = ctx.change_each_to::<Vec<Task>>(
            out,
            tasks.iter().map(|title| task(title)).collect(),
            |task, changed| {
                seen.push(changed.len());
                if task.title == fails {
                    Err(Error::Invalid("refused".into()))
                } else {
                    Ok(task)
                }
            },
            |task| task.title.clone(),
        );
        (result, seen)
    }

    /// `nudo edit <id>` with only these labels removed.
    fn unlabel(id: &str, names: &[&str]) -> EditArgs {
        EditArgs {
            id: id.into(),
            title: None,
            due: None,
            no_due: false,
            notes: None,
            append_notes: None,
            if_unchanged: None,
            author: None,
            prepend_notes: None,
            parent: None,
            project: None,
            no_parent: false,
            labels: Vec::new(),
            unlabels: names.iter().map(|&n| n.into()).collect(),
            stage: None,
            no_stage: false,
        }
    }

    /// Reads one HTTP request from `stream`, its body included, and returns its head.
    fn read_request(stream: &mut TcpStream) -> String {
        let mut reader = BufReader::new(stream);
        let mut head = String::new();
        let mut length = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                length = value.trim().parse().unwrap();
            }
            head.push_str(&line);
            if line == "\r\n" || line.is_empty() {
                break;
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        head
    }

    /// A server that answers as a nudod from before labels: a `PATCH` with `task` as it
    /// was, without labels, and for `GET /labels`, a route it lacks, the `not_found` its
    /// fallback for unknown routes answers.
    /// Each request it gets is sent to the channel before the response is written.
    fn old_nudod(task: &Task) -> (Client, mpsc::Receiver<String>) {
        let mut json = serde_json::to_value(task).unwrap();
        json.as_object_mut().unwrap().remove("labels");
        let body = json.to_string();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        let (sent, requests) = mpsc::channel();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let head = read_request(&mut stream);
                let response = if head.starts_with("PATCH /tasks/")
                    || head.starts_with("POST /tasks")
                    || head.starts_with("GET /tasks/")
                {
                    format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\
                         content-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    )
                } else {
                    let body = r#"{"error":"no such route","code":"not_found"}"#;
                    format!(
                        "HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\n\
                         content-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    )
                };
                // Report the request before answering, so that the client, once it has its
                // response, finds the request already in the channel.
                let _ = sent.send(head.lines().next().unwrap_or_default().to_string());
                stream.write_all(response.as_bytes()).unwrap();
            }
        });
        (
            Client::with_timeout(server, None, Duration::from_secs(5)),
            requests,
        )
    }

    /// A server with `tasks`, which reports each request as `old_nudod` does.
    fn nudod_with(tasks: &[Task]) -> (Client, mpsc::Receiver<String>) {
        let bodies: HashMap<String, String> = (tasks.iter())
            .map(|t| (t.id.to_string(), serde_json::to_string(t).unwrap()))
            .collect();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        let (sent, requests) = mpsc::channel();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let head = read_request(&mut stream);
                let line = head.lines().next().unwrap_or_default();
                let line = line.trim_end_matches(" HTTP/1.1").to_string();
                let response = match line.strip_prefix("GET /tasks/") {
                    Some(id) => format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\
                         content-length: {}\r\nconnection: close\r\n\r\n{}",
                        bodies[id].len(),
                        bodies[id]
                    ),
                    None => "HTTP/1.1 204 No Content\r\nconnection: close\r\n\r\n".to_string(),
                };
                let _ = sent.send(line);
                stream.write_all(response.as_bytes()).unwrap();
            }
        });
        (
            Client::with_timeout(server, None, Duration::from_secs(5)),
            requests,
        )
    }

    #[test]
    fn rm_asks_for_each_ancestor_once() {
        let under = |title: &str, parent: &Task| Task {
            parent_id: Some(parent.id),
            ..task(title)
        };
        let top = task("top");
        let middle = under("middle", &top);
        let lower = under("lower", &middle);
        let (first, second) = (under("first", &lower), under("second", &lower));
        let all = [&top, &middle, &lower, &first, &second].map(Clone::clone);
        let (client, requests) = nudod_with(&all);
        let ids = [&first, &second, &top].map(|t| t.id.to_string()).to_vec();

        ctx(&client, false).rm(&IdsArgs { ids }).unwrap();

        let get = |t: &Task| format!("GET /tasks/{}", t.id);
        let asked: Vec<String> = requests.try_iter().collect();
        let expected = [
            get(&first),
            get(&second),
            get(&top),
            get(&lower),
            get(&middle),
            format!("DELETE /tasks/{}", top.id),
        ];
        assert_eq!(asked, expected);
    }

    #[test]
    fn a_lone_unlabel_on_a_server_without_labels_fails() {
        let task = task("old");
        let (client, requests) = old_nudod(&task);
        let result = ctx(&client, true).edit(&unlabel(&task.id.to_string(), &["bug"]), None);
        match result {
            Err(Error::Partial { error, applied }) => {
                assert_eq!(error.code(), "invalid");
                assert_eq!(applied[0].id, task.id);
            }
            other => panic!("{other:?}"),
        }
        let asked: Vec<String> = requests.try_iter().collect();
        assert!(asked[0].starts_with("PATCH /tasks/"), "{asked:?}");
        assert!(asked[1].starts_with("GET /labels?project="), "{asked:?}");
    }

    #[test]
    fn an_add_with_labels_on_an_old_server_reports_the_saved_task() {
        let task = task("old");
        let (client, _requests) = old_nudod(&task);
        let args = AddArgs {
            title: vec!["new".into()],
            due: None,
            notes: None,
            parent: Some(task.id.to_string()),
            inbox: false,
            project: None,
            labels: vec!["bug".into()],
            stage: None,
        };
        match ctx(&client, true).add(&args) {
            Err(Error::Partial { error, applied }) => {
                assert_eq!(error.code(), "invalid");
                assert_eq!(applied[0].id, task.id);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn failed_after_saving_shows_the_task_in_text_mode() {
        let client = crate::client::tests::nudod();
        let saved = task("saved title");
        let mut out = Vec::new();
        let err =
            ctx(&client, false).failed_after_saving(&mut out, &saved, Error::Invalid("x".into()));
        assert!(String::from_utf8(out).unwrap().contains("saved title"));
        assert!(matches!(err, Error::Partial { .. }), "{err:?}");

        let mut out = Vec::new();
        ctx(&client, true).failed_after_saving(&mut out, &saved, Error::Invalid("x".into()));
        assert_eq!(out.len(), 0);
    }

    #[test]
    fn a_lone_unlabel_on_a_server_with_labels_succeeds() {
        let client = crate::client::tests::nudod();
        let request = crate::client::tests::resolve_request("/tmp/unlabel");
        let project = client.init(&request).unwrap().project;
        let new = |title: &str, labels: &[&str]| NewTask {
            project_id: project.id,
            title: title.into(),
            labels: labels.iter().map(|&l| l.into()).collect(),
            ..Default::default()
        };
        let both = client.add_task(&new("both", &["bug", "ui"])).unwrap();
        let none = client.add_task(&new("none", &[])).unwrap();
        let ctx = ctx(&client, true);
        // The last label goes, and one the task does not have is a no-op.
        ctx.edit(&unlabel(&both.id.to_string(), &["bug", "ui"]), None)
            .unwrap();
        ctx.edit(&unlabel(&none.id.to_string(), &["bug"]), None)
            .unwrap();
        assert_eq!(client.task(&both.id.to_string()).unwrap().labels, []);
        // One that keeps a label asks nothing more.
        let one = client.add_task(&new("one", &["bug", "ui"])).unwrap();
        ctx.edit(&unlabel(&one.id.to_string(), &["bug"]), None)
            .unwrap();
        let left = client.task(&one.id.to_string()).unwrap().labels;
        assert_eq!(
            left.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(),
            ["ui"]
        );
    }

    #[test]
    fn change_each_stops_at_the_first_failure_and_reports_what_changed() {
        let client = crate::client::tests::nudod();
        for json in [true, false] {
            let ctx = ctx(&client, json);
            let (result, seen) = change_all_but(&ctx, &mut Vec::new(), "b", &["a", "b", "c"]);
            assert_eq!(seen, [0, 1], "json: {json}");
            match result {
                Err(Error::Partial { error, applied }) => {
                    assert_eq!(titles(&applied), ["a"]);
                    assert_eq!(error.code(), "invalid");
                }
                other => panic!("json: {json}: {other:?}"),
            }

            // A failure on the first task leaves nothing to report.
            let (result, _) = change_all_but(&ctx, &mut Vec::new(), "a", &["a", "b"]);
            assert!(matches!(result, Err(Error::Invalid(_))), "{result:?}");

            let (result, seen) = change_all_but(&ctx, &mut Vec::new(), "none", &["a", "b", "c"]);
            assert!(result.is_ok(), "{result:?}");
            assert_eq!(seen, [0, 1, 2]);
        }
    }

    /// `nudo rm`, `nudo done` and `nudo undone` all report a partial failure through
    /// `change_each_to`; a stdout that fails (not a closed pipe) must not hide it.
    #[test]
    fn a_failed_write_keeps_the_partial_failure_error() {
        let client = crate::client::tests::nudod();
        let ctx = ctx(&client, false);
        let mut full = Failing(io::ErrorKind::StorageFull);
        let (result, _) = change_all_but(&ctx, &mut full, "b", &["a", "b", "c"]);
        match result {
            Err(Error::Partial { error, applied }) => {
                assert_eq!(titles(&applied), ["a"]);
                assert_eq!(error.code(), "invalid");
            }
            other => panic!("{other:?}"),
        }

        // With nothing failing, a failed write is still the command's error.
        let (result, _) = change_all_but(&ctx, &mut full, "none", &["a", "b"]);
        assert_eq!(result.unwrap_err().code(), "io");
    }
}
