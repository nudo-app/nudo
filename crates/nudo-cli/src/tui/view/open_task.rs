//! The open task's panel: its props built from the state, and what it drew put into the
//! [`FrameMap`].

use nudo_core::model::TaskId;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::detail::DetailPane;
use super::detail_deps;
use super::panel::PanelProps;
use crate::tui::app::frame_map::FrameMap;
use crate::tui::app::{App, Focus};

/// The detail of task `id` in `area`, if it is there, and where it drew it and how far it
/// scrolled.
pub(in crate::tui) fn draw_detail(
    app: &App,
    map: &mut FrameMap,
    area: Rect,
    panel: PanelProps,
    id: TaskId,
    buf: &mut Buffer,
) {
    let Some(task) = app.task(id) else {
        return;
    };
    let tree = app.detail_tree(task.id);
    // The draft, the marks and the highlight are those of the current panel. One without the
    // keys, the current one included, shows the subtask open to its right.
    let open = app.detail().task() == Some(id);
    let draft = app.subtask_draft().filter(|_| open);
    let keys = open && app.focus() == Focus::Detail;
    let opened = (!keys && draft.is_none())
        .then(|| next_row(app, id))
        .flatten();
    let detail = DetailPane {
        task,
        stages: app.data().stage_defs(task.project_id),
        project: app.project_name(task.project_id),
        parent: task.parent_id.and_then(|id| app.task(id)),
        subtask_counts: (tree.open, tree.total),
        subtasks: tree.rows,
        draft,
        highlighted: app.detail().item_of(id).filter(|_| open && draft.is_none()),
        opened,
        marked: if open {
            app.marked().to_vec()
        } else {
            Vec::new()
        },
        picked: app.detail().picked_of(id),
        rights: app.comment_rights(task.project_id),
        refs: app.open_task_refs(task),
        unloaded: detail_deps::unloaded(app, task),
        reveal: open && app.detail().reveal_of(id),
        selection: app.detail_selection(task.id),
        scroll: app.detail_scroll_of(task.id).unwrap_or(0),
        anchor: app.detail().anchor_of(id),
        today: app.today(),
        theme: app.chrome().theme(),
        icons: app.chrome().icons(),
        blink: app.chrome().blink_phase(),
        density: app.chrome().density(),
        ids: app.chrome().ids(),
        panel,
    };
    let drawn = detail.render(area, buf);
    map.details.push(drawn.drawn);
    map.take_draft(drawn.draft);
    map.scrollbars.extend(drawn.scrollbar);
    if drawn.nav.is_some() {
        map.nav = drawn.nav;
    }
}

/// The row of the tree of `id` that shows the task of the panel on its right.
fn next_row(app: &App, id: TaskId) -> Option<TaskId> {
    let mut path = app.detail().path().skip_while(|open| *open != id).skip(1);
    app.detail_row_for(id, path.next()?)
}
