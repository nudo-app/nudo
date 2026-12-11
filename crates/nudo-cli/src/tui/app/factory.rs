//! The factory view of the list (ADR 0097).

use super::App;

impl App {
    /// Shows the list grouped by stage, or the usual one, as a past session left it.
    pub fn set_factory(&mut self, on: bool) {
        if let Some(rows) = self.list.set_factory(on, &self.data) {
            self.rows_changed(rows);
            self.follow_selection();
        }
    }

    /// Whether the list says how to set up a factory: it is the factory view of a project
    /// that has none.
    pub fn factory_hint(&self) -> bool {
        self.list.factory_hint(&self.data)
    }

    /// Switches between the factory view and the usual one, and says which.
    pub(in crate::tui) fn toggle_factory(&mut self) {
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
