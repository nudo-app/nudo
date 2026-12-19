//! Keys in the list, and the keys of the sidebar and the open task that act as they do here.
//! [`key`] sends each group of actions to a function of its own.

use std::time::Instant;

use nudo_core::api::Anchor;
use nudo_core::model::{LinkKind, LinkState, ProjectId, StageId, Task, TaskId};
use nudo_core::remote::item_reference;

use super::{Selected, marked};
use crate::i18n::stage_label;
use crate::tui::app::drafts::DraftKey;
use crate::tui::app::{
    AddDraft, AddPlace, App, CompletedFilter, Focus, Input, InputKind, Modal, Row, SectionKey, View,
};
use crate::tui::components::help::Help;
use crate::tui::components::picker::{Destination, Picker, Purpose};
use crate::tui::shared::at_date::edit_text;
use crate::tui::shared::effect::{Effect, InEditor};
use crate::tui::shared::keymap::{Action, PAGE};
use crate::tui::update::delete_question;

/// A key in the list, on the selected row and its task. A key for a task with no task
/// selected does nothing.
pub(super) fn key(app: &mut App, action: Action, selected: Selected) -> Option<Effect> {
    // Spelled out, the variants of most arms would not fit a line.
    use Action::*;
    let Selected { row, task } = selected;
    // The range lives while the keys that grow it, `m` and `del` follow one another: any other
    // action ends it, and `esc` only that.
    if !matches!(action, SelectDown | SelectUp | Move | Delete)
        && app.clear_marked()
        && action == Back
    {
        return None;
    }
    match action {
        SelectDown | SelectUp => {
            app.extend_marked(action == SelectDown);
            None
        }
        Delete if !app.marked().is_empty() => marked::delete(app),
        Move if !app.marked().is_empty() => {
            marked::start_move(app);
            None
        }
        MoveDown | MoveUp | PageDown | PageUp | Top | Bottom => {
            move_selection(app, action);
            None
        }
        NextView | PrevView | ViewToday | ViewUpcoming | ViewAll | ViewInbox | ViewHome => {
            open_view(app, action)
        }
        ToggleDone => toggle_done(app, row, task),
        ToggleOpen => toggle_open(app, row, task),
        Fold => {
            fold(app, row, task);
            None
        }
        // The factory view has no place for a new task, and one would have no stage: it would
        // vanish on saving. A subtask is added from the open detail.
        Add if app.list().factory() && app.focus() == Focus::List => None,
        Add => add(app, task),
        EditTitle | EditDue | EditNotes | EditNotesExternal => edit(app, action, &task?),
        Comment => {
            super::detail::open_comment_input(app, task?.id);
            None
        }
        DueToday | PostponeDue | BringForwardDue => reschedule(app, action, &task?),
        Move => {
            start_move(app, task?);
            None
        }
        Depend => {
            start_depend(app, task?);
            None
        }
        EditLabels => task.map(|task| Effect::AskLabels {
            id: task.id,
            project: task.project_id,
        }),
        FilterLabels => {
            app.open_label_filter();
            None
        }
        Delete => delete(app, task?),
        ReorderDown | ReorderUp => reorder(app, &task?, action == ReorderDown),
        Undo => undo(app),
        CycleDone => cycle_done(app),
        ToggleFactory => {
            app.toggle_factory();
            None
        }
        // The factory view has no search: its results would come without the stages.
        Search if app.list().factory() => None,
        Search => {
            let input = Input::new(InputKind::Search, app.search().filter());
            app.open(Modal::Input(input));
            None
        }
        GoBack => app.go_back(),
        NextLink | PrevLink => {
            links_from_the_list(app, action == NextLink);
            None
        }
        // `enter` opens the task as `→` does; a link is followed from the open task.
        Dashboard => {
            app.open_dashboard();
            app.dashboard_needs_reload().then_some(Effect::Reload)
        }
        // A reply goes to a highlighted comment, which only the open task has; before the
        // first load, `r` tries it again.
        Reply => app
            .session()
            .load_state()
            .is_failed()
            .then_some(Effect::Reload),
        Quit | Back | ToggleSidebar | Maximize | ToggleIds | Help | WhatsNew | Versions
        | FocusLeft | FocusRight | FollowLink => {
            panel_key(app, action);
            None
        }
    }
}

/// `]` or `[` out of the open task: with one open, the focus goes there and the link is
/// chosen in it.
fn links_from_the_list(app: &mut App, forward: bool) {
    if app.detail().task().is_some() {
        app.enter_open_detail();
        app.step_link(forward);
    }
}

/// The arrows, the page keys, `Home` and `End`.
fn move_selection(app: &mut App, action: Action) {
    match action {
        Action::MoveDown => app.move_selection(1),
        Action::MoveUp => app.move_selection(-1),
        Action::PageDown => app.move_selection(PAGE),
        Action::PageUp => app.move_selection(-PAGE),
        // As far up as it goes: the first row, brought into sight.
        Action::Top => app.move_selection(isize::MIN / 2),
        Action::Bottom => app.move_selection(isize::MAX / 2),
        _ => {}
    }
}

/// The keys that open a view; older completed tasks are loaded for the new one if they
/// show.
fn open_view(app: &mut App, action: Action) -> Option<Effect> {
    let changed = match action {
        Action::NextView => app.switch_view(1),
        Action::PrevView => app.switch_view(-1),
        Action::ViewToday => app.set_view(View::Today),
        Action::ViewUpcoming => app.set_view(View::Upcoming),
        Action::ViewAll => app.set_view(View::All),
        Action::ViewInbox => app
            .inbox()
            .is_some_and(|inbox| app.set_view(View::Project(inbox))),
        Action::ViewHome => app
            .session()
            .home_project()
            .is_some_and(|home| app.set_view(View::Project(home))),
        _ => false,
    };
    app.view_changed(changed)
}

/// `x`: marks the task done or not done; a section header has nothing to complete.
fn toggle_done(app: &App, row: Option<Row>, task: Option<Task>) -> Option<Effect> {
    match (row, task) {
        (Some(Row::Section { .. }), _) => None,
        (_, Some(task)) => Some(Effect::set_done(app, task.id, !task.is_completed())),
        _ => None,
    }
}

/// `o`: hands a task with no stage to agents (`open`), or takes an `open` one back; a
/// `ready` one goes back to `open`, naming its issue when that is still open on the forge. A task in `needs-input` loses its stage, its questions staying open, and a
/// task with no stage and open questions goes back to `needs-input` instead of `open`
/// (ADR 0114). Any other stage and a completed task are left as they are.
fn toggle_open(app: &mut App, row: Option<Row>, task: Option<Task>) -> Option<Effect> {
    let task = match (row, task) {
        (Some(Row::Section { .. }), _) | (_, None) => return None,
        (_, Some(task)) => task,
    };
    let mut issue = None;
    let stage = match task.stage {
        _ if task.is_completed() => {
            app.set_status(fl!("tui-error-open-completed"), true);
            return None;
        }
        None if !task.open_questions().is_empty() => Some(StageId::NEEDS_INPUT),
        None => Some(StageId::OPEN),
        Some(StageId::OPEN | StageId::NEEDS_INPUT) => None,
        Some(StageId::READY) => {
            issue = task
                .links
                .iter()
                .find(|l| {
                    l.kind == LinkKind::Issue
                        && matches!(l.state, LinkState::Open | LinkState::Unknown)
                })
                .map(|l| item_reference(l).unwrap_or_else(|| l.url.clone()));
            Some(StageId::OPEN)
        }
        Some(other) => {
            app.set_status(
                fl!(
                    "tui-error-open-in-stage",
                    stage = stage_label(other, app.data().stage_def(task.project_id, other))
                ),
                true,
            );
            return None;
        }
    };
    if task.stage.is_none() && stage == Some(StageId::OPEN) {
        app.offer_factory(task.project_id);
    }
    Some(Effect::SetStage {
        id: task.id,
        stage,
        issue,
    })
}

/// `space`: folds or unfolds the section of a header, or the subtasks of the task. A task
/// with no subtasks in the list, a subtask included, stays as it is.
fn fold(app: &mut App, row: Option<Row>, task: Option<Task>) {
    match (row, task) {
        (Some(Row::Section { key: section, .. }), _) => app.toggle_section(section),
        (_, Some(task)) => app.toggle_subtasks(task.id),
        _ => {}
    }
}

/// Opens the input of a new task. In the open task, a subtask; one level only, so in an
/// open subtask nothing opens and the status says why.
fn add(app: &mut App, task: Option<Task>) -> Option<Effect> {
    if app.focus() == Focus::Detail && app.open_task().is_some_and(|t| t.parent_id.is_some()) {
        app.set_status(fl!("tui-error-subtask-has-no-subtasks"), true);
        return None;
    }
    let today = app.list().view() == View::Today;
    let ((project, parent, due_today), place) = match task {
        Some(task) if app.focus() == Focus::Detail => (
            (Some(task.project_id), Some(task.id), false),
            AddPlace::Detail,
        ),
        // On a subtask of the list, a sibling of it.
        Some(task) if task.parent_id.is_some() => (
            (Some(task.project_id), task.parent_id, today),
            AddPlace::List,
        ),
        _ => ((app.target_project(), None, today), AddPlace::List),
    };
    let kind = InputKind::Add {
        project,
        parent,
        due_today,
        place,
        draft: AddDraft::default(),
    };
    app.open(Modal::Input(Input::new(kind, "")));
    // The labels to offer come from the server; the input is usable meanwhile.
    Some(Effect::AskProjectLabels { project })
}

/// Opens the input for the title, the due date or the notes, or the editor for the notes.
fn edit(app: &mut App, action: Action, task: &Task) -> Option<Effect> {
    let input = match action {
        // In the list the title is typed in the task's own row, like a new task.
        Action::EditTitle if app.focus() != Focus::Detail => {
            let draft = AddDraft {
                chosen: task.labels.iter().map(|l| l.name.clone()).collect(),
                pinned: task.labels.iter().map(|l| l.name.clone()).collect(),
                ..AddDraft::default()
            };
            let kind = InputKind::Edit {
                id: task.id,
                project: task.project_id,
                draft,
            };
            app.open(Modal::Input(Input::new(
                kind,
                &edit_text(task, app.today()),
            )));
            return Some(Effect::AskProjectLabels {
                project: Some(task.project_id),
            });
        }
        Action::EditTitle => Input::new(InputKind::Title(task.id), &task.title),
        Action::EditDue => {
            let current = task
                .due_date
                .map(|d| match task.due_time {
                    Some(time) => format!("{d} {}", time.format("%H:%M")),
                    None => d.to_string(),
                })
                .unwrap_or_default();
            Input::new(InputKind::Due(task.id), &current)
        }
        // Notes that already span lines were written in an editor, and an inline input
        // would be a poor place to change them.
        // A draft is reopened in the input whatever its lines.
        Action::EditNotes
            if !task.notes_md.contains(['\n', '\r']) || app.has_draft(DraftKey::Notes(task.id)) =>
        {
            let input = app.input_with_draft(InputKind::Notes(task.id), &task.notes_md);
            // A draft that was dropped for being what is saved has no base to keep.
            app.open_notes_base(task.id, !app.has_draft(DraftKey::Notes(task.id)));
            input
        }
        Action::EditNotes | Action::EditNotesExternal => {
            return Some(Effect::EditInEditor(InEditor::Notes(task.id)));
        }
        _ => return None,
    };
    app.open(Modal::Input(input));
    None
}

/// Makes the task due today, puts it off a day (from the later of the due date and
/// today, so an overdue task goes to tomorrow rather than to another past date) or
/// brings it forward a day (no floor at today: it may become overdue; nothing without
/// a due date).
fn reschedule(app: &App, action: Action, task: &Task) -> Option<Effect> {
    let today = app.today();
    let due = match action {
        Action::DueToday if task.due_date != Some(today) => today,
        Action::PostponeDue => task.due_date.map_or(today, |d| d.max(today)).succ_opt()?,
        Action::BringForwardDue => task.due_date?.pred_opt()?,
        _ => return None,
    };
    Some(Effect::set_due(app, task.id, Some(due)))
}

/// Always asked first; once deleted, `u` still brings the task back.
fn delete(app: &mut App, task: Task) -> Option<Effect> {
    // A subtask has none of its own: there is nothing to count.
    if task.parent_id.is_some() {
        app.ask(delete_question::task(task.id, task.title, 0, 0));
        return None;
    }
    Some(Effect::AskDeleteTask {
        id: task.id,
        title: task.title,
    })
}

/// Takes back the last change made in this session, or says there is none.
fn undo(app: &mut App) -> Option<Effect> {
    let Some(entry) = app.pop_undo() else {
        app.set_status(fl!("tui-nothing-to-undo"), false);
        return None;
    };
    Some(Effect::Undo {
        entry,
        last: app.session().undo().is_empty(),
    })
}

/// Only "all" needs the server: the other ways filter the loaded tasks.
fn cycle_done(app: &mut App) -> Option<Effect> {
    (app.cycle_done() && app.list().done() == CompletedFilter::All).then_some(Effect::Reload)
}

/// The keys that leave, go back, show the sidebar or the help, or move between panels.
fn panel_key(app: &mut App, action: Action) {
    match action {
        Action::Quit => app.quit(),
        Action::Back if app.detail().task().is_some() => app.close_detail(),
        Action::Back if !app.search().filter().is_empty() => app.set_filter(String::new()),
        Action::Back => {
            app.clear_label_filter();
        }
        Action::ToggleSidebar => app.toggle_sidebar(),
        Action::Maximize => app.toggle_maximized(),
        Action::ToggleIds => app.toggle_ids(),
        Action::Help => app.open(Modal::Help(Help::default())),
        Action::WhatsNew => app.open_news(),
        Action::Versions => app.open_versions(),
        Action::FocusLeft => {
            // Too narrow for its column, it takes the whole width, which leaves the
            // saved choice as it is.
            if app.chrome().sidebar_fits() && !app.any_maximized() {
                app.set_sidebar(true);
            }
            app.set_focus(Focus::Sidebar);
        }
        Action::FocusRight | Action::FollowLink => {
            // Over the whole screen, the task opens over the whole screen too.
            let maximized = app.list_maximized();
            app.focus_detail();
            if maximized && app.focus() == Focus::Detail {
                app.maximize(Focus::Detail);
            }
        }
        _ => {}
    }
}

/// Opens the popup that chooses where a task goes, or says why it cannot move. It lists,
/// in this order: out of its parent (a subtask only), the tasks it can go under (none when
/// it has subtasks itself, as only one level is supported), and the other projects in
/// sidebar order (a top-level task only: the server does not move a subtask to another
/// project).
fn start_move(app: &mut App, task: Task) {
    let mut targets = Vec::new();
    if task.parent_id.is_some() {
        targets.push((Destination::TopLevel, fl!("tui-picker-no-parent")));
    }
    let has_subtasks = !app.subtasks(task.id).is_empty();
    if !has_subtasks {
        targets.extend(
            app.parent_candidates(&task)
                .into_iter()
                .map(|t| (Destination::Parent(t.id), t.title.clone())),
        );
    }
    if task.parent_id.is_none() {
        targets.extend(
            picker_targets(app, |id| id != task.project_id)
                .into_iter()
                .map(|(id, name)| (Destination::Project(id), name)),
        );
    }
    if targets.is_empty() {
        let why = if has_subtasks {
            fl!("tui-picker-has-subtasks")
        } else {
            fl!("tui-error-no-move-target")
        };
        app.set_status(why, true);
        return;
    }
    let purpose = Purpose::Move {
        id: task.id,
        title: task.title,
    };
    let mut picker = Picker::new(purpose, targets);
    if has_subtasks {
        picker = picker.with_note(fl!("tui-picker-has-subtasks"));
    }
    app.open(Modal::Pick(picker));
}

/// Opens the popup that chooses the task `task` depends on, among the open tasks loaded, or
/// says there is none.
fn start_depend(app: &mut App, task: Task) {
    let targets: Vec<_> = (app.dependency_candidates(&task).into_iter())
        .map(|t| (Destination::Task(t.id), t.title.clone()))
        .collect();
    if targets.is_empty() {
        app.set_status(fl!("tui-error-no-depend-target"), true);
        return;
    }
    let purpose = Purpose::DependOn {
        id: task.id,
        title: task.title,
    };
    app.open(Modal::Pick(Picker::new(purpose, targets)));
}

/// The projects that `keep` keeps, in sidebar order, with the names to show in the
/// picker.
pub(super) fn picker_targets(
    app: &App,
    keep: impl Fn(ProjectId) -> bool,
) -> Vec<(ProjectId, String)> {
    app.views()
        .into_iter()
        .filter_map(|view| match view {
            View::Project(id) if keep(id) => Some((id, app.project_name(id).into_owned())),
            _ => None,
        })
        .collect()
}

/// `J`/`K`: puts the task next to its neighbour in the direction, if the list shows its
/// order. The server places it among all its siblings, so hidden ones stay where they were.
fn reorder(app: &mut App, task: &Task, down: bool) -> Option<Effect> {
    if let Some(why) = order_hidden(app, task) {
        app.set_status(why, true);
        return None;
    }
    let (neighbour, reversed) = match task.parent_id {
        // The order of subtasks always comes from their position under the parent.
        Some(parent) => (subtask_neighbour(app, task.id, parent, down)?, false),
        None => top_level_neighbour(app, task.id, down)?,
    };
    let anchor = if down == reversed {
        Anchor::Before(neighbour)
    } else {
        Anchor::After(neighbour)
    };
    app.reorder_locally(task.id, anchor, Instant::now());
    None
}

/// Why the order of `task` does not show, if it does not: a completed task has none, and
/// the results of a search go by ranking. Only the subtasks listed in the open task show
/// their order there, so only they can move.
fn order_hidden(app: &App, task: &Task) -> Option<String> {
    if task.is_completed() {
        return Some(fl!("tui-error-completed-no-order"));
    }
    let in_detail =
        app.focus() == Focus::Detail && app.detail_subtask().is_some_and(|t| t.id == task.id);
    (app.searched() && !in_detail).then(|| fl!("tui-error-order-in-search"))
}

/// The open subtask next to `id` under `parent` in the direction.
fn subtask_neighbour(app: &App, id: TaskId, parent: TaskId, down: bool) -> Option<TaskId> {
    let open: Vec<TaskId> = app
        .subtasks(parent)
        .into_iter()
        .filter(|t| !t.is_completed())
        .map(|t| t.id)
        .collect();
    let at = open.iter().position(|sub| *sub == id)?;
    neighbour_in(&open, at, down)
}

/// The top-level task next to `id` in its section in the direction, and whether the list
/// shows that section against the tasks' positions; or none, saying why when the list
/// does not show their order: only a project view does, and not in the sections that go
/// by due date or by entry into a stage.
fn top_level_neighbour(app: &mut App, id: TaskId, down: bool) -> Option<(TaskId, bool)> {
    if !matches!(app.list().view(), View::Project(_)) {
        app.set_status(fl!("tui-error-order-in-project"), true);
        return None;
    }
    let siblings = app.list().siblings(id)?;
    let section = siblings.section;
    if matches!(section, Some(SectionKey::Overdue | SectionKey::Upcoming)) {
        app.set_status(fl!("tui-error-order-by-due"), true);
        return None;
    }
    if matches!(section, Some(SectionKey::Stage(..))) {
        app.set_status(fl!("tui-error-order-by-stage"), true);
        return None;
    }
    let reversed = section == Some(SectionKey::NoDate);
    Some((neighbour_in(&siblings.ids, siblings.at, down)?, reversed))
}

/// The item next to `at` in the direction, or none at the edge.
fn neighbour_in(items: &[TaskId], at: usize, down: bool) -> Option<TaskId> {
    let next = if down {
        at.checked_add(1)?
    } else {
        at.checked_sub(1)?
    };
    items.get(next).copied()
}

#[cfg(test)]
mod tests {
    use nudo_core::model::TaskId;

    use super::neighbour_in;

    #[test]
    fn the_neighbour_is_the_next_item_in_the_direction_and_none_past_either_end() {
        let items: Vec<TaskId> = (0..3).map(|_| TaskId::now_v7()).collect();
        assert_eq!(neighbour_in(&items, 0, true), Some(items[1]));
        assert_eq!(neighbour_in(&items, 1, false), Some(items[0]));
        assert_eq!(neighbour_in(&items, 2, true), None);
        assert_eq!(neighbour_in(&items, 0, false), None);
        assert_eq!(neighbour_in(&items, usize::MAX, true), None);
    }
}
