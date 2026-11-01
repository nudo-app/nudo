use chrono::Local;
use nudo_core::model::{Completion, DueFilter, NewTask, StatusFilter, Task, TaskFilter, TaskPatch};
use serde_json::json;
use uuid::Uuid;

use super::Ctx;
use crate::cli::LsArgs;
use crate::error::{self, Error};
use crate::failure::{Failure, Result};
use crate::output;

const NO_PROJECT_ADD_HINT: &str =
    "run `nudo init` to make this directory a project, or use `--inbox`";
const NO_PROJECT_LS_HINT: &str =
    "run `nudo init` to make this directory a project, or use `nudo ls --all`";
const NO_PROJECT_SEARCH_HINT: &str =
    "run `nudo init` to make this directory a project, or search without `--here`";

impl Ctx<'_> {
    pub(crate) fn add(
        &self,
        title: String,
        due: Option<String>,
        notes: Option<String>,
        parent: Option<String>,
        inbox: bool,
    ) -> Result<()> {
        let due_date = due.map(|d| self.parse_due(&d)).transpose()?;
        let (project_id, parent_id) = if inbox {
            (self.client.inbox()?.id, None)
        } else if let Some(parent) = parent {
            let parent = self.client.task(&parent)?;
            (parent.project_id, Some(parent.id))
        } else {
            let project = self
                .current_project()
                .map_err(|f| f.hint_if("no_project", NO_PROJECT_ADD_HINT))?;
            (project.id, None)
        };

        let task = self.client.add_task(&NewTask {
            project_id,
            parent_id,
            title,
            notes_md: notes.unwrap_or_default(),
            due_date,
        })?;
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
                .map_err(|f| f.hint_if("no_project", NO_PROJECT_LS_HINT))?;
            filter.project_id = Some(project.id);
            Some(project.name)
        };

        let tasks = self.client.tasks(&filter)?;
        let names = match header {
            Some(_) => None,
            None if self.json => None,
            None => Some(self.project_names()?),
        };
        self.emit(&tasks, || {
            let list = output::task_list(&tasks, self.today, names.as_ref(), &self.style);
            match &header {
                Some(name) => format!("{}\n{list}", self.style.bold(name)),
                None => list,
            }
        });
        Ok(())
    }

    pub(crate) fn show(&self, id: &str) -> Result<()> {
        let task = self.client.task(id)?;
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

        if self.json {
            self.emit(&json!({ "task": task, "subtasks": subtasks }), String::new);
            return Ok(());
        }
        let names = self.project_names()?;
        let project = names.get(&task.project_id).map_or("?", String::as_str);
        println!(
            "{}",
            output::task_detail(&task, project, &subtasks, self.today, &self.style)
        );
        Ok(())
    }

    pub(crate) fn complete(&self, ids: &[String], at: Option<String>) -> Result<()> {
        let body = at
            .map(|at| nudo_core::due::parse_done_at(&at, &Local::now()))
            .transpose()?
            .map(|at| Completion {
                completed_at: Some(at),
            });
        self.toggle(ids, |id| self.client.complete(id, body.as_ref()))
    }

    pub(crate) fn uncomplete(&self, ids: &[String]) -> Result<()> {
        self.toggle(ids, |id| self.client.uncomplete(id))
    }

    fn toggle(&self, ids: &[String], change: impl Fn(Uuid) -> error::Result<Task>) -> Result<()> {
        let mut tasks = Vec::new();
        for resolved in self.resolve_all(ids)? {
            let task = change(resolved.id).map_err(|e| Failure::from(e).with_applied(&tasks))?;
            if !self.json {
                println!("{}", output::task_line(&task, self.today, 0, &self.style));
            }
            tasks.push(task);
        }
        if self.json {
            self.emit(&tasks, String::new);
        }
        Ok(())
    }

    pub(crate) fn edit(
        &self,
        id: &str,
        title: Option<String>,
        due: Option<String>,
        no_due: bool,
        notes: Option<String>,
    ) -> Result<()> {
        let due_date = if no_due {
            Some(None)
        } else {
            due.map(|d| self.parse_due(&d).map(Some)).transpose()?
        };
        if title.is_none() && notes.is_none() && due_date.is_none() {
            return Err(Error::Invalid(
                "nothing to change: use --title, --due, --no-due or --notes".into(),
            )
            .into());
        }
        let patch = TaskPatch {
            title,
            notes_md: notes,
            due_date,
            ..Default::default()
        };
        let task = self.client.edit_task(id, &patch)?;
        self.emit(&task, || {
            output::task_line(&task, self.today, 0, &self.style)
        });
        Ok(())
    }

    pub(crate) fn rm(&self, ids: &[String]) -> Result<()> {
        let mut deleted: Vec<Task> = Vec::new();
        for task in self.resolve_all(ids)? {
            // Deleting a parent already took its subtasks with it.
            let gone_with_parent = task
                .parent_id
                .is_some_and(|parent| deleted.iter().any(|d| d.id == parent));
            if !gone_with_parent {
                self.client
                    .delete_task(task.id)
                    .map_err(|e| Failure::from(e).with_applied(&deleted))?;
            }
            if !self.json {
                println!(
                    "Deleted {} {}",
                    self.style.dim(&task.short_id()),
                    task.title
                );
            }
            deleted.push(task);
        }
        if self.json {
            self.emit(&json!({ "deleted": deleted }), String::new);
        }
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

    pub(crate) fn search(&self, query: &str, here: bool, open: bool, done: bool) -> Result<()> {
        let mut filter = TaskFilter {
            status: match (open, done) {
                (true, _) => StatusFilter::Open,
                (_, true) => StatusFilter::Completed,
                _ => StatusFilter::All,
            },
            ..Default::default()
        };
        let header = if here {
            let project = self
                .current_project()
                .map_err(|f| f.hint_if("no_project", NO_PROJECT_SEARCH_HINT))?;
            filter.project_id = Some(project.id);
            Some(project.name)
        } else {
            None
        };

        let hits = self.client.search(query, &filter)?;
        if self.json {
            self.emit(&hits, String::new);
            return Ok(());
        }
        let list = match &header {
            Some(name) => format!(
                "{}\n{}",
                self.style.bold(name),
                output::search_results(&hits, self.today, None, &self.style)
            ),
            None => {
                let names = self.project_names()?;
                output::search_results(&hits, self.today, Some(&names), &self.style)
            }
        };
        println!("{list}");
        Ok(())
    }
}
