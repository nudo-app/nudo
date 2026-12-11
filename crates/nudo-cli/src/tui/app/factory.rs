//! The factory view of the list (ADR 0097).

use super::{App, View};

impl App {
    /// Shows the list grouped by stage, or the usual one, as a past session left it.
    pub fn set_factory(&mut self, on: bool) {
        if let Some(rows) = self.list.set_factory(on, &self.data) {
            self.rows_changed(rows);
            self.follow_selection();
        }
    }

    /// After the rows changed: keeps the open task on the selection and ends the search
    /// under way when the factory view is on, which has no search (ADR 0107): the view may
    /// have turned on by itself, on a view or data change (ADR 0128).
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
