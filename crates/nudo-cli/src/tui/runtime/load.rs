//! What a reload asks of the server and what it brings back ([`Load`], [`Loaded`]), and the
//! two other reads of the worker: a search and the subtasks of a task.

use chrono::{DateTime, Local, NaiveDate, Utc};
use nudo_core::api::ProjectInvitation;
use nudo_core::model::{
    LabelSummary, ProjectId, ProjectPath, ProjectSummary, StatusFilter, Task, TaskCount,
    TaskFilter, TaskId,
};

use super::stats::StatsQuery;
use crate::client::Client;
use crate::error::Result;
use crate::tui::app::{App, CompletedFilter, StatsState, View};
use crate::tui::shared::effect::Search;

// These cross to another thread.
const _: () = {
    const fn sendable<T: Send>() {}
    sendable::<Load>();
    sendable::<Result<Loaded>>();
};

/// What a reload asks for: the open tasks, those completed since yesterday and, while the
/// Completed section shows, a page of the older ones for the current view. Two equal
/// loads bring the same, so what differs between views is only here if it matters.
#[derive(Debug, Clone, PartialEq)]
pub struct Load {
    /// The inbox is created on first use; asking for it makes it show in the sidebar from
    /// the start.
    ensure_inbox: bool,
    today: NaiveDate,
    /// The first moment of yesterday in the client's time zone: the tasks completed
    /// since then are the ones of the day.
    since: DateTime<Utc>,
    /// The page of older completed tasks, if they are showing.
    older_limit: Option<u64>,
    /// The project of the view, which that page is limited to, if there is a page.
    project: Option<ProjectId>,
    /// The completions of the project the dashboard shows, while it is open on the Stats tab.
    stats: Option<StatsQuery>,
    /// The project whose labels the dashboard shows, while it is open on the Labels tab.
    labels: Option<ProjectId>,
}

impl Search {
    pub fn run(&self, client: &Client) -> Result<Vec<Task>> {
        let filter = TaskFilter {
            project_id: self.project,
            status: StatusFilter::All,
            ..Default::default()
        };
        let hits = client.search(&self.query, &filter)?;
        Ok(hits.into_iter().map(|hit| hit.task).collect())
    }
}

/// Everything under a task, done or not. A server without the `descendants` filter
/// ignores it and gives the direct subtasks, all it has.
pub fn subtasks(client: &Client, id: TaskId) -> Result<Vec<Task>> {
    client.tasks(&TaskFilter {
        parent_id: Some(id),
        descendants: true,
        status: StatusFilter::All,
        ..Default::default()
    })
}

/// What a [`Load`] brought.
#[derive(Debug)]
pub struct Loaded {
    projects: Vec<ProjectSummary>,
    tasks: Vec<Task>,
    older: TaskCount,
    /// Only the header needs them, so a server that can't answer costs just the path.
    paths: Option<Vec<ProjectPath>>,
    /// The pending invitations to projects, unless the server cannot tell them.
    invitations: Option<Vec<ProjectInvitation>>,
    /// The answer to [`Load::stats`], when it asked.
    stats: Option<StatsState>,
    /// The labels of the project [`Load::labels`] asked for.
    labels: Option<(ProjectId, Vec<LabelSummary>)>,
}

impl Load {
    /// The reload the app needs now.
    pub fn of(app: &App) -> Self {
        let older_limit =
            (app.list().done() == CompletedFilter::All).then_some(app.data().older_limit());
        Self {
            ensure_inbox: app.inbox().is_none(),
            today: app.today(),
            since: nudo_core::due::start_of_day(app.yesterday(), &Local),
            older_limit,
            project: match app.list().view() {
                View::Project(id) if older_limit.is_some() => Some(id),
                _ => None,
            },
            stats: StatsQuery::of(app),
            labels: app.labels_project(),
        }
    }

    pub fn run(&self, client: &Client) -> Result<Loaded> {
        if self.ensure_inbox {
            client.inbox()?;
        }
        let projects = client.projects(Some(self.today))?;
        let mut tasks = client.tasks(&TaskFilter {
            status: StatusFilter::All,
            completed_since: Some(self.since),
            ..Default::default()
        })?;
        let mut older = TaskFilter {
            status: StatusFilter::Completed,
            completed_before: Some(self.since),
            ..Default::default()
        };
        let older_count = client.count_tasks(&older)?;
        if let Some(limit) = self.older_limit {
            older.project_id = self.project;
            older.limit = Some(limit);
            tasks.extend(client.tasks(&older)?);
        }
        let stats = StatsQuery::answer(self.stats.as_ref(), client, &projects)?;
        // A project deleted since the projects were asked for has no labels to ask.
        let labels = match self
            .labels
            .filter(|id| projects.iter().any(|p| p.project.id == *id))
        {
            Some(id) => Some((id, client.labels(id)?)),
            None => None,
        };
        Ok(Loaded {
            projects,
            tasks,
            older: older_count,
            stats,
            labels,
            // The paths are a nicety: a server that cannot answer them leaves the app
            // with the paths it already had, and the reload goes on.
            paths: client.project_paths(&nudo_core::machine_name()).ok(),
            // Likewise: a server older than sharing by invitation has no such route.
            invitations: client.project_invitations().ok(),
        })
    }
}

impl Loaded {
    #[cfg(test)]
    pub fn of(projects: Vec<ProjectSummary>, tasks: Vec<Task>) -> Self {
        Self {
            projects,
            tasks,
            older: TaskCount::default(),
            paths: None,
            invitations: None,
            stats: None,
            labels: None,
        }
    }

    /// With these pending invitations.
    #[cfg(test)]
    pub fn with_invitations(self, invitations: Vec<ProjectInvitation>) -> Self {
        Self {
            invitations: Some(invitations),
            ..self
        }
    }

    /// With this count of older completed tasks, as the server answers it.
    #[cfg(test)]
    pub fn with_older(self, older: TaskCount) -> Self {
        Self { older, ..self }
    }

    pub fn apply(self, app: &mut App) {
        app.older_page_ended();
        if let Some(paths) = self.paths {
            app.set_paths(paths);
        }
        app.set_data(self.projects, self.tasks, self.older);
        if let Some(invitations) = self.invitations {
            app.set_invitations(invitations);
        }
        if let Some(stats) = self.stats {
            app.set_stats(stats);
        }
        if let Some((project, labels)) = self.labels {
            app.set_labels(project, labels);
        }
    }
}
