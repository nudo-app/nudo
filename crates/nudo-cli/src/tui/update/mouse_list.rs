//! Selecting the id and the title of a task of the list with the mouse (ADR 0060). It
//! works as selecting in the open task does, on the text each task of the list drew
//! (`FrameMap::list_text`), with two differences: the selection never leaves the task it
//! started in, and the list does not scroll while dragging.

use ratatui::layout::Position;

use crate::tui::app::App;
use crate::tui::app::frame_map::FrameMap;
use crate::tui::app::select::{Selection, TextPanel};

/// A press on the id or the title of a task of the list marks where a drag would start
/// selecting. The press has already selected the task and done what a click does.
pub(super) fn anchor_in_list(app: &mut App, map: &FrameMap, at: Position) {
    let Some((text, point)) = map
        .list_text()
        .iter()
        .find_map(|text| Some((text, text.text_at(at.x, at.y)?)))
    else {
        return;
    };
    app.select_text(Selection {
        panel: TextPanel::List,
        task: text.text.task,
        width: text.text.inner.width,
        anchor: point,
        head: point,
        dragged: false,
        held: true,
    });
}

/// Dragging with the button down after a press on a task of the list selects up to the
/// pointer, kept inside that task.
pub(super) fn select_in_list(app: &mut App, map: &FrameMap, at: Position) {
    let selected = app.text_selection();
    let Some(selection) = selected.filter(|s| s.held && s.panel == TextPanel::List) else {
        return;
    };
    let Some(text) = map
        .list_text()
        .iter()
        .find(|t| t.text.task == selection.task)
    else {
        return;
    };
    app.select_text(Selection {
        head: text.point_at(at.x, at.y),
        dragged: true,
        ..selection
    });
}

/// Letting go after a drag copies the text dragged over, with a notice in the footer; it
/// stays on screen until the next click or key. A click alone selects nothing.
pub(super) fn release_in_list(app: &mut App, map: &FrameMap, selection: Selection) {
    if !selection.dragged {
        return;
    }
    let Some(text) = map
        .list_text()
        .iter()
        .find(|t| t.text.task == selection.task)
    else {
        return;
    };
    let (start, end) = selection.range();
    let copied = text.text.copy(start, end);
    if copied.is_empty() {
        return;
    }
    app.select_text(Selection {
        held: false,
        ..selection
    });
    app.copy_to_clipboard(copied);
    app.set_status(fl!("tui-copied"), false);
}
