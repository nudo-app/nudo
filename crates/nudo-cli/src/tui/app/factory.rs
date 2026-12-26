//! The factory view of the list.

use nudo_core::model::{LinkKind, LinkState, StageId, Task};
use nudo_core::remote::item_reference;

use super::{App, BoardScroll, View};
use crate::i18n::stage_label;
use crate::tui::shared::factory_layout::FactoryLayout;

impl App {
    /// Where `o` sends `task`: its stage afterwards (`None` for no stage), and, for a `ready` task
    /// that goes back to `open`, the reference of its linked issue that is still open on the
    /// forge. Or why it stays as it is: it is completed, or in another stage.
    pub(in crate::tui) fn open_target(
        &self,
        task: &Task,
    ) -> Result<(Option<StageId>, Option<String>), String> {
        let still_open = |kind, state| {
            kind == LinkKind::Issue && matches!(state, LinkState::Open | LinkState::Unknown)
        };
        match task.stage {
            _ if task.is_completed() => Err(fl!("tui-error-open-completed")),
            None if !task.open_questions().is_empty() => Ok((Some(StageId::NEEDS_INPUT), None)),
            None => Ok((Some(StageId::OPEN), None)),
            Some(StageId::OPEN | StageId::NEEDS_INPUT) => Ok((None, None)),
            Some(StageId::READY) => {
                let issue = (task.links.iter())
                    .find(|l| still_open(l.kind, l.state))
                    .map(|l| item_reference(l).unwrap_or_else(|| l.url.clone()));
                Ok((Some(StageId::OPEN), issue))
            }
            Some(other) => Err(fl!(
                "tui-error-open-in-stage",
                stage = stage_label(other, self.data().stage_def(task.project_id, other))
            )),
        }
    }

    /// Shows the list grouped by stage, or the usual one, as a past session left it.
    pub fn set_factory(&mut self, on: bool) {
        if let Some(rows) = self.list.set_factory(on, &self.data) {
            self.board = BoardScroll::default();
            self.rows_changed(rows);
            self.follow_selection();
        }
    }

    /// Draws the factory view as `layout` says, keeping the selection in sight.
    pub fn set_factory_layout(&mut self, layout: FactoryLayout) {
        self.list.set_factory_layout(layout);
        self.follow_selection();
    }

    /// After the rows changed: keeps the open task on the selection and ends the search
    /// under way when the factory view is on, which has no search: the view may
    /// have turned on by itself, on a view or data change.
    pub(super) fn sync_detail_and_end_factory_search(&mut self) {
        self.sync_detail();
        if self.list.factory() && !self.search.filter().is_empty() {
            self.set_filter(String::new());
        }
    }

    /// Switches between the factory view and the usual one, and says which.
    pub(in crate::tui) fn toggle_factory(&mut self) {
        if !self.list.factory_available() {
            // The global views have no Factory tab to point at.
            let text = match self.list.view() {
                View::Project(_) => fl!("tui-factory-hint"),
                View::Today | View::Upcoming | View::All => fl!("tui-factory-hint-all"),
            };
            self.set_status(text, false);
            return;
        }
        // A list off the row comes into sight to show it.
        if self.list_off_row() {
            self.back_to_list();
        }
        let on = !self.list.factory();
        // The factory view has no search, so turning it on ends the one under way.
        if on && !self.search.filter().is_empty() {
            self.set_filter(String::new());
        }
        self.set_factory(on);
        let text = if on {
            fl!("tui-factory-on")
        } else {
            fl!("tui-factory-off")
        };
        self.set_status(text, false);
    }
}
