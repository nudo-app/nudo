//! What the dashboard's Stats tab asks of the server in a reload: the completions of the
//! project it shows, from the start of the window the tab draws.

use chrono::{DateTime, Local, Utc};
use nudo_core::api::API_VERSION_COMPLETIONS;
use nudo_core::model::{ProjectId, ProjectSummary};

use crate::client::Client;
use crate::error::Result;
use crate::tui::app::{App, Stats, StatsState};

/// The completions a reload asks for.
#[derive(Debug, Clone, PartialEq)]
pub struct StatsQuery {
    project: ProjectId,
    /// The first moment of the first day of the window, in the client's time zone.
    since: DateTime<Utc>,
}

impl StatsQuery {
    /// The answer to `query`, if there is one and its project is still among `projects`: one
    /// deleted since they were asked for has no completions to ask.
    pub fn answer(
        query: Option<&Self>,
        client: &Client,
        projects: &[ProjectSummary],
    ) -> Result<Option<StatsState>> {
        match query {
            Some(q) if projects.iter().any(|p| p.project.id == q.project) => {
                q.run(client).map(Some)
            }
            _ => Ok(None),
        }
    }

    /// What the app needs now: only with the dashboard open on the Stats tab.
    pub fn of(app: &App) -> Option<Self> {
        Some(Self {
            project: app.stats_project()?,
            since: nudo_core::due::start_of_day(Stats::window_start(app.today()), &Local),
        })
    }

    /// Asks for the completions. A server without the route gives
    /// [`StatsState::Unsupported`] instead of an error.
    pub fn run(&self, client: &Client) -> Result<StatsState> {
        if let Err(err) = client.require_api_version(API_VERSION_COMPLETIONS) {
            return if err.code() == "server_too_old" {
                Ok(StatsState::Unsupported)
            } else {
                Err(err)
            };
        }
        let history = client.completions(self.project, Some(self.since))?;
        Ok(StatsState::Ready(Stats::from_history(
            self.project,
            &history,
            &Local,
        )))
    }
}
