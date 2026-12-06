//! The keys of the settings tab, which has no content yet.

use ratatui::crossterm::event::KeyEvent;

use crate::tui::app::App;
use crate::tui::shared::effect::Effect;

pub(super) fn key(_app: &mut App, _key: KeyEvent) -> Option<Effect> {
    None
}
