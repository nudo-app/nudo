//! The search at the top of the sidebar (ADR 0125): the text typed, and the view highlighted
//! among the matches, which is no more than a highlight until `enter` opens it. Typing and the
//! arrows leave the view of the list alone, so that no key reloads or closes the open task.

use super::{App, Modal, View};
use crate::tui::components::picker::rank_words;
use crate::tui::components::text_input::TextInput;

/// What is typed in the sidebar's search and which view it highlights. It is a modal of its own
/// and not an input, because the footer, the prompt and the drafts have nothing to do with it.
#[derive(Debug, Clone, PartialEq)]
pub struct SidebarSearch {
    field: TextInput,
    /// The view highlighted, until the text changes; then the first match.
    highlight: Option<View>,
}

impl SidebarSearch {
    /// An empty search, highlighting `current`.
    pub fn new(current: View) -> Self {
        Self {
            field: TextInput::new(""),
            highlight: Some(current),
        }
    }

    pub fn field(&self) -> &TextInput {
        &self.field
    }

    pub fn field_mut(&mut self) -> &mut TextInput {
        &mut self.field
    }

    /// The text changed: the first match is the one highlighted.
    pub fn text_changed(&mut self) {
        self.highlight = None;
    }
}

impl App {
    /// The views the sidebar lists for the search `query`: all of them while it is empty, and
    /// otherwise the inbox and the projects whose name matches it word by word, ignoring case
    /// and accents, best match first and in sidebar order among equals.
    pub(in crate::tui) fn sidebar_matches(&self, query: &str) -> Vec<View> {
        let views = self.views();
        if query.trim().is_empty() {
            return views;
        }
        let mut ranked: Vec<(usize, View)> = views
            .into_iter()
            .filter(|view| matches!(view, View::Project(_)))
            .filter_map(|view| Some((rank_words(&self.view_title(view), query)?, view)))
            .collect();
        // Stable: ties keep the sidebar's order.
        ranked.sort_by_key(|(rank, _)| *rank);
        ranked.into_iter().map(|(_, view)| view).collect()
    }

    /// The view the search highlights: the one it holds if it is still among the matches,
    /// else the first match.
    pub(in crate::tui) fn sidebar_highlight(&self, search: &SidebarSearch) -> Option<View> {
        let matches = self.sidebar_matches(search.field.text());
        search
            .highlight
            .filter(|view| matches.contains(view))
            .or_else(|| matches.first().copied())
    }

    /// Moves the highlight by `delta` among the matches, stopping at both ends.
    pub(in crate::tui) fn step_sidebar_highlight(&self, search: &mut SidebarSearch, delta: isize) {
        let matches = self.sidebar_matches(search.field.text());
        let at = self
            .sidebar_highlight(search)
            .and_then(|view| matches.iter().position(|v| *v == view))
            .unwrap_or(0);
        let last = matches.len().saturating_sub(1);
        search.highlight = matches
            .get(at.saturating_add_signed(delta).min(last))
            .copied();
    }

    /// What the sidebar lists: its views, the one marked and, while its search is open, the
    /// text and cursor of the search. The search marks the view it highlights, or the current
    /// one when nothing matches, and the current view carries no mark.
    pub(in crate::tui) fn sidebar_listing(&self) -> (Vec<View>, View, Option<(String, usize)>) {
        let current = self.list.view();
        match &self.modal {
            Modal::SidebarSearch(search) => {
                let text = search.field.text();
                let marked = self.sidebar_highlight(search).unwrap_or(current);
                let typed = (text.to_string(), search.field.cursor());
                (self.sidebar_matches(text), marked, Some(typed))
            }
            _ => (self.views(), current, None),
        }
    }
}
