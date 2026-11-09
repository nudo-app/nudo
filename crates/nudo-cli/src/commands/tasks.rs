use chrono::Local;
use nudo_core::model::{
    Completion, DueFilter, NewTask, StatusFilter, Task, TaskFilter, TaskId, TaskPatch,
};
use serde::Serialize;

use super::Ctx;
use crate::cli::{AddArgs, DoneArgs, EditArgs, IdsArgs, LsArgs, SearchArgs, ShowArgs};
use crate::error::{Error, Result};
use crate::output::{self, JsonLayout, JsonOutput};

/// `nudo show`: a task and its subtasks.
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
        let due_date = args.due.as_deref().map(|d| self.parse_due(d)).transpose()?;
        let (project_id, parent_id) = if args.inbox {
            (self.client.inbox()?.id, None)
        } else if let Some(parent) = &args.parent {
            let parent = self.client.task(parent)?;
            (parent.project_id, Some(parent.id))
        } else {
            let project = self
                .current_project()
                .map_err(|f| f.hint_if("no_project", &fl!("cli-hint-no-project-add")))?;
            (project.id, None)
        };

        let task = self.client.add_task(&NewTask {
            project_id,
            parent_id,
            title: args.title.join(" "),
            notes_md: args.notes.clone().unwrap_or_default(),
            due_date,
            labels: args.labels.clone(),
        })?;
        if lost_labels(&args.labels, &task) {
            let err = Error::Invalid(fl!("cli-labels-unsupported"));
            return Err(err.with_applied(&[task]));
        }
        self.emit(&task, || {
            output::task_line(&task, self.today, 0, &self.style)
        });
        Ok(())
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
        let mut filter = TaskFilter {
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
            let project = self
                .current_project()
                .map_err(|f| f.hint_if("no_project", &fl!("cli-hint-no-project-ls")))?;
            filter.project_id = Some(project.id);
            Some(crate::i18n::project_name(&project).into_owned())
        };

        let tasks = self.client.tasks(&filter)?;
        let names = match header {
            Some(_) => None,
            None if self.json => None,
            None => Some(self.project_names()?),
        };
        self.emit(&tasks, || {
            let list = output::task_list(&tasks, self.today, names.as_ref(), &self.style);
            output::under_header(header.as_deref(), list, &self.style)
        });
        Ok(())
    }

    pub(crate) fn show(&self, args: &ShowArgs) -> Result<()> {
        let task = self.client.task(&args.id)?;
        let filter = TaskFilter {
            parent_id: Some(task.id),
            status: StatusFilter::All,
            ..Default::default()
        };
        // The filter guards against an older nudod, which ignores `parent_id`.
        let subtasks: Vec<Task> = self
            .client
            .tasks(&filter)?
            .into_iter()
            .filter(|t| t.parent_id == Some(task.id))
            .collect();
        let names = if self.json {
            None
        } else {
            Some(self.project_names()?)
        };
        let shown = Shown { task, subtasks };
        self.emit(&shown, || {
            let Shown { task, subtasks } = &shown;
            let project = names.as_ref().and_then(|names| names.get(&task.project_id));
            let project = project.map_or("?", String::as_str);
            output::task_detail(task, project, subtasks, self.today, &self.style)
        });
        Ok(())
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
        self.change_each::<Vec<Task>>(
            self.resolve_all(ids)?,
            |task, _| change(task.id),
            |task| output::task_line(task, self.today, 0, &self.style),
        )
    }

    pub(crate) fn edit(&self, args: &EditArgs) -> Result<()> {
        let due_date = if args.no_due {
            Some(None)
        } else {
            let due = args.due.as_deref();
            due.map(|d| self.parse_due(d).map(Some)).transpose()?
        };
        let parent_id = if args.no_parent {
            Some(None)
        } else {
            let parent = args.parent.as_deref();
            parent
                .map(|p| self.client.task(p).map(|t| Some(t.id)))
                .transpose()?
        };
        if args.title.is_none()
            && args.notes.is_none()
            && due_date.is_none()
            && parent_id.is_none()
            && args.labels.is_empty()
            && args.unlabels.is_empty()
        {
            return Err(Error::Invalid(fl!("cli-nothing-to-change")));
        }
        let patch = TaskPatch {
            title: args.title.clone(),
            notes_md: args.notes.clone(),
            due_date,
            parent_id,
            add_labels: args.labels.clone(),
            remove_labels: args.unlabels.clone(),
            ..Default::default()
        };
        let task = self.client.edit_task(&args.id, &patch)?;
        // An older nudod ignores `parent_id` and still answers with success.
        if parent_id.is_some_and(|parent| parent != task.parent_id) {
            return Err(Error::Invalid(fl!("cli-parent-unsupported")));
        }
        if lost_labels(&args.labels, &task) {
            return Err(Error::Invalid(fl!("cli-labels-unsupported")));
        }
        self.emit(&task, || {
            output::task_line(&task, self.today, 0, &self.style)
        });
        Ok(())
    }

    pub(crate) fn rm(&self, args: &IdsArgs) -> Result<()> {
        self.change_each::<Deleted>(
            self.resolve_all(&args.ids)?,
            |task, deleted| {
                // Deleting a parent already took its subtasks with it.
                let gone_with_parent = task
                    .parent_id
                    .is_some_and(|parent| deleted.iter().any(|d| d.id == parent));
                if !gone_with_parent {
                    self.client.delete_task(task.id)?;
                }
                Ok(task)
            },
            |task| output::deleted_line(task, &self.style),
        )
    }

    /// Applies `change` to each task in turn, which also gets the tasks changed so far,
    /// until one fails. Then shows the tasks it changed: as `T` with `--json`, one `line`
    /// each otherwise. After a failure a person sees them all the same, and `--json`
    /// finds them in the error.
    fn change_each<T: JsonOutput + From<Vec<Task>> + AsRef<[Task]>>(
        &self,
        tasks: Vec<Task>,
        mut change: impl FnMut(Task, &[Task]) -> Result<Task>,
        line: impl Fn(&Task) -> String,
    ) -> Result<()> {
        let lines = |tasks: &[Task]| tasks.iter().map(&line).collect::<Vec<_>>().join("\n");
        let mut changed = Vec::new();
        for task in tasks {
            match change(task, &changed) {
                Ok(task) => changed.push(task),
                Err(err) => {
                    if !self.json && !changed.is_empty() {
                        self.emit(&changed, || lines(&changed));
                    }
                    return Err(err.with_applied(&changed));
                }
            }
        }
        let changed = T::from(changed);
        self.emit(&changed, || lines(changed.as_ref()));
        Ok(())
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

        let hits = self.client.search(&args.query.join(" "), &filter)?;
        let names = match header {
            Some(_) => None,
            None if self.json => None,
            None => Some(self.project_names()?),
        };
        self.emit(&hits, || {
            let list = output::search_results(&hits, self.today, names.as_ref(), &self.style);
            output::under_header(header.as_deref(), list, &self.style)
        });
        Ok(())
    }
}

/// Whether `task` came back without labels it was given: an older nudod ignores them and
/// still answers with success.
fn lost_labels(added: &[String], task: &Task) -> bool {
    !added.is_empty() && task.labels.is_empty()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use chrono::{NaiveDate, Utc};

    use super::*;
    use crate::client::Client;
    use crate::output::Style;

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
            id: TaskId::now_v7(),
            project_id: nudo_core::model::ProjectId::now_v7(),
            parent_id: None,
            title: title.into(),
            notes_md: String::new(),
            due_date: None,
            completed_at: None,
            position: 1.0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
            labels: Vec::new(),
        }
    }

    fn titles(tasks: &[Task]) -> Vec<&str> {
        tasks.iter().map(|t| t.title.as_str()).collect()
    }

    /// Changes each task but the one titled `fails`, recording how many tasks each call
    /// was told had changed before it.
    fn change_all_but(ctx: &Ctx, fails: &str, tasks: &[&str]) -> (Result<()>, Vec<usize>) {
        let mut seen = Vec::new();
        let result = ctx.change_each::<Vec<Task>>(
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

    #[test]
    fn change_each_stops_at_the_first_failure_and_reports_what_changed() {
        let client = crate::client::tests::nudod();
        for json in [true, false] {
            let ctx = ctx(&client, json);
            let (result, seen) = change_all_but(&ctx, "b", &["a", "b", "c"]);
            assert_eq!(seen, [0, 1], "json: {json}");
            match result {
                Err(Error::Partial { error, applied }) => {
                    assert_eq!(titles(&applied), ["a"]);
                    assert_eq!(error.code(), "invalid");
                }
                other => panic!("json: {json}: {other:?}"),
            }

            // A failure on the first task leaves nothing to report.
            let (result, _) = change_all_but(&ctx, "a", &["a", "b"]);
            assert!(matches!(result, Err(Error::Invalid(_))), "{result:?}");

            let (result, seen) = change_all_but(&ctx, "none", &["a", "b", "c"]);
            assert!(result.is_ok(), "{result:?}");
            assert_eq!(seen, [0, 1, 2]);
        }
    }
}
