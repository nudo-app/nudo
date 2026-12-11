//! What the dashboard's Stats tab asks of the server in a reload: the completions of the
//! project it shows, or of every project, from the start of the window the tab draws.

use chrono::{DateTime, Local, Utc};
use nudo_core::api::{API_VERSION_ALL_COMPLETIONS, API_VERSION_COMPLETIONS};
use nudo_core::model::ProjectSummary;

use crate::client::Client;
use crate::error::Result;
use crate::tui::app::{App, DashboardScope, Stats, StatsState};

/// The completions a reload asks for.
#[derive(Debug, Clone, PartialEq)]
pub struct StatsQuery {
    scope: DashboardScope,
    /// The first moment of the first day of the window, in the client's time zone.
    since: DateTime<Utc>,
}

impl StatsQuery {
    /// The answer to `query`, if there is one and, for a project, it is still among
    /// `projects`: one deleted since they were asked for has no completions to ask. The
    /// stats of every project are always answered.
    pub fn answer(
        query: Option<&Self>,
        client: &Client,
        projects: &[ProjectSummary],
    ) -> Result<Option<StatsState>> {
        match query {
            Some(q) if q.exists_in(projects) => q.run(client).map(Some),
            _ => Ok(None),
        }
    }

    fn exists_in(&self, projects: &[ProjectSummary]) -> bool {
        match self.scope {
            DashboardScope::Project(id) => projects.iter().any(|p| p.project.id == id),
            DashboardScope::All => true,
        }
    }

    /// What the app needs now: only with the dashboard open on the Stats tab.
    pub fn of(app: &App) -> Option<Self> {
        Some(Self {
            scope: app.stats_scope()?,
            since: nudo_core::due::start_of_day(Stats::window_start(app.today()), &Local),
        })
    }

    /// Asks for the completions. A server without the route gives
    /// [`StatsState::Unsupported`] instead of an error.
    pub fn run(&self, client: &Client) -> Result<StatsState> {
        let required = match self.scope {
            DashboardScope::Project(_) => API_VERSION_COMPLETIONS,
            DashboardScope::All => API_VERSION_ALL_COMPLETIONS,
        };
        if let Err(err) = client.require_api_version(required) {
            return if err.code() == "server_too_old" {
                Ok(StatsState::Unsupported(self.scope))
            } else {
                Err(err)
            };
        }
        let history = match self.scope {
            DashboardScope::Project(id) => client.completions(id, Some(self.since))?,
            DashboardScope::All => client.all_completions(Some(self.since))?,
        };
        Ok(StatsState::Ready(Stats::from_history(
            self.scope, &history, &Local,
        )))
    }
}
