//! The panel that takes the whole screen, asked for with `z` or its button, and the
//! sidebar, which `b` shows and hides.

use super::{App, Focus};

impl App {
    /// Whether the open task takes the whole screen, over the sidebar and the list.
    pub fn detail_maximized(&self) -> bool {
        self.chrome.maximized() == Some(Focus::Detail)
            && matches!(self.focus, Focus::Detail | Focus::Sidebar)
            && self.detail_open()
    }

    /// Whether the list takes the whole screen, over the sidebar and the open task.
    pub fn list_maximized(&self) -> bool {
        self.chrome.maximized() == Some(Focus::List)
            && matches!(self.focus, Focus::List | Focus::Sidebar)
            && self.detail_open()
    }

    /// Whether the list or the open task takes the whole screen.
    pub fn any_maximized(&self) -> bool {
        self.detail_maximized() || self.list_maximized()
    }

    /// `z`: the focused panel over the whole screen, or back to its place. Only the list
    /// beside an open task, and the open task beside the list or the sidebar's column can:
    /// alone already, there is nothing to hide.
    pub(in crate::tui) fn toggle_maximized(&mut self) {
        let beside = self.frame_map().beside && self.detail_open();
        let sidebar = self.chrome.sidebar_fits() && self.chrome.sidebar();
        let panel = match self.focus {
            Focus::Detail
                if self.detail_maximized() || beside || (sidebar && self.detail_open()) =>
            {
                Focus::Detail
            }
            Focus::List if self.list_maximized() || beside => Focus::List,
            _ => return,
        };
        self.maximize(panel);
    }

    /// The button of `panel`: it takes the whole screen, with the focus, or goes back.
    pub(in crate::tui) fn maximize(&mut self, panel: Focus) {
        if self.any_maximized() && self.chrome.maximized() == Some(panel) {
            self.unmaximize();
            return;
        }
        if panel == Focus::Detail {
            self.set_focus(panel);
        } else {
            self.focus = panel;
        }
        self.chrome.set_maximized(Some(panel));
    }

    /// What `b` does: keeps the sidebar's column or hides it, or, too narrow for it, shows
    /// the sidebar over the whole width or goes back from it to the list.
    pub(in crate::tui) fn toggle_sidebar(&mut self) {
        // Over a panel that takes the whole screen, the sidebar is a drawer beside it: the
        // focus goes to it and back, and the panel keeps the whole screen.
        if self.any_maximized() {
            if self.focus == Focus::Sidebar {
                self.leave_sidebar();
            } else {
                self.focus = Focus::Sidebar;
            }
            return;
        }
        if !self.chrome.sidebar_fits() {
            self.focus = match self.focus {
                Focus::Sidebar => Focus::List,
                _ => Focus::Sidebar,
            };
            return;
        }
        let shown = !self.chrome.sidebar();
        self.chrome.set_sidebar(shown);
        if !shown && self.focus == Focus::Sidebar {
            self.focus = Focus::List;
        }
    }

    /// Goes back from the sidebar: to the panel that takes the whole screen, otherwise to
    /// the list.
    pub(in crate::tui) fn leave_sidebar(&mut self) {
        self.focus = match self.chrome.maximized() {
            Some(panel) if self.any_maximized() => panel,
            _ => Focus::List,
        };
    }

    /// Whether the sidebar is to be on screen beside the panels: kept there with `b`, or
    /// hidden and with the keys, which shows it until they leave.
    pub(in crate::tui) fn sidebar_wanted(&self) -> bool {
        self.chrome.sidebar() || self.focus == Focus::Sidebar
    }

    /// Ends the full screen.
    pub(in crate::tui) fn unmaximize(&mut self) {
        self.chrome.set_maximized(None);
    }
}
