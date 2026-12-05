//! The panel that takes the whole screen, asked for with `x` or its button, and the
//! sidebar, which `b` shows and hides.

use super::{App, Focus};

impl App {
    /// Whether the open task takes the whole screen, over the sidebar and the list.
    pub fn detail_maximized(&self) -> bool {
        self.chrome.maximized() == Some(Focus::Detail)
            && self.focus == Focus::Detail
            && self.detail_open()
    }

    /// Whether the list takes the whole screen, over the sidebar and the open task.
    pub fn list_maximized(&self) -> bool {
        self.chrome.maximized() == Some(Focus::List)
            && self.focus == Focus::List
            && self.detail_open()
    }

    /// Whether the list or the open task takes the whole screen.
    pub fn any_maximized(&self) -> bool {
        self.detail_maximized() || self.list_maximized()
    }

    /// `x`: the focused panel over the whole screen, or back to its place. Only the list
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
            self.chrome.set_maximized(None);
            return;
        }
        if panel == Focus::Detail {
            self.enter_open_detail();
        } else {
            self.focus = panel;
        }
        self.chrome.set_maximized(Some(panel));
    }

    /// What `b` does: shows or hides the sidebar's column, or, too narrow for it, shows
    /// the sidebar over the whole width or goes back from it to the list.
    pub(in crate::tui) fn toggle_sidebar(&mut self) {
        // Over a panel that takes the whole screen, it brings the sidebar back.
        if self.any_maximized() {
            self.chrome.set_maximized(None);
            if self.chrome.sidebar_fits() {
                self.chrome.set_sidebar(true);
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
}
