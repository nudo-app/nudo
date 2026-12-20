//! A range of sibling tasks marked with `shift+↑`/`shift+↓`, and moved together with `m`.

#![allow(
    clippy::many_single_char_names,
    reason = "the tasks of a list are told by their first letters"
)]

use ratatui::style::{Color, Modifier};

use super::undo::server;
use super::*;
use crate::tui::runtime::effect::{EffectResult, Feedback, reverted};
use crate::tui::runtime::write;
use crate::tui::shared::effect::MoveTo;
use crate::tui::shared::keymap::{self, Action};
use crate::tui::shared::theme::Theme;
use crate::tui::shared::undo::Undo;
use crate::tui::update::delete_question;
use nudo_core::model::NewTask;

fn shift(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::SHIFT)
}

pub(super) fn shift_down(app: &mut App) {
    assert_eq!(app.handle_key(shift(KeyCode::Down)), None);
}

fn shift_up(app: &mut App) {
    assert_eq!(app.handle_key(shift(KeyCode::Up)), None);
}

/// `nudo` with four top-level tasks due next week, `alpha` to `delta` from the top of the list.
pub(super) fn flat() -> (Fixture, [TaskId; 4]) {
    let mut f = fixture();
    let mut tasks: Vec<Task> = (f.app.data().tasks().iter())
        .filter(|t| t.project_id != f.nudo)
        .cloned()
        .collect();
    let mut mine: Vec<Task> = ["alpha", "bravo", "charlie", "delta"]
        .into_iter()
        .map(|title| task(title, f.nudo, Some("2026-10-24"), None))
        .collect();
    in_order(&mut mine);
    let ids: Vec<TaskId> = mine.iter().map(|t| t.id).collect();
    tasks.extend(mine);
    set_tasks(&mut f.app, tasks);
    assert_eq!(titles(&f.app), ["alpha", "bravo", "charlie", "delta"]);
    (f, ids.try_into().unwrap())
}

/// Gives the tasks the positions that keep the order they are in.
fn in_order(tasks: &mut [Task]) {
    for (position, task) in (1..).zip(tasks.iter_mut()) {
        task.position = f64::from(position);
    }
}

fn names(app: &App) -> Vec<String> {
    (app.marked().iter())
        .map(|id| app.task(*id).unwrap().title.clone())
        .collect()
}

fn on(app: &App) -> String {
    app.selected_task().unwrap().title.clone()
}

#[test]
fn shift_arrows_are_the_range_keys_in_the_list_and_the_plain_arrows_elsewhere() {
    assert_eq!(
        keymap::action(shift(KeyCode::Down)),
        Some(Action::SelectDown)
    );
    assert_eq!(keymap::action(shift(KeyCode::Up)), Some(Action::SelectUp));
    assert_eq!(Action::SelectDown.plain(), Action::MoveDown);
    assert_eq!(Action::SelectUp.plain(), Action::MoveUp);
    assert_eq!(keymap::action(key(KeyCode::Down)), Some(Action::MoveDown));

    // In the sidebar it is the arrow it was.
    let mut f = fixture();
    f.focus(Focus::Sidebar);
    let before = f.app.focus();
    f.press(KeyCode::Down);
    f.app.handle_key(shift(KeyCode::Up));
    assert_eq!(f.app.focus(), before);
    assert_eq!(f.app.marked(), []);
}

#[test]
fn shift_down_extends_and_shift_up_shrinks_the_range() {
    let (mut f, [a, ..]) = flat();
    select(&mut f.app, a);
    shift_down(&mut f.app);
    assert_eq!(names(&f.app), ["alpha", "bravo"]);
    assert_eq!(on(&f.app), "bravo");
    shift_down(&mut f.app);
    assert_eq!(names(&f.app), ["alpha", "bravo", "charlie"]);
    shift_up(&mut f.app);
    assert_eq!(names(&f.app), ["alpha", "bravo"]);
    assert_eq!(on(&f.app), "bravo");
    // Back at the anchor, there is no range.
    shift_up(&mut f.app);
    assert_eq!(f.app.marked(), []);
    assert_eq!(on(&f.app), "alpha");
}

#[test]
fn shift_up_goes_up_from_the_anchor() {
    let (mut f, [_, _, c, _]) = flat();
    select(&mut f.app, c);
    shift_up(&mut f.app);
    shift_up(&mut f.app);
    assert_eq!(names(&f.app), ["alpha", "bravo", "charlie"]);
    assert_eq!(on(&f.app), "alpha");
    // Past the first task nothing moves.
    shift_up(&mut f.app);
    assert_eq!(names(&f.app), ["alpha", "bravo", "charlie"]);
    assert_eq!(on(&f.app), "alpha");
    shift_down(&mut f.app);
    assert_eq!(
        names(&f.app),
        ["bravo", "charlie"].map(String::from).to_vec()
    );
}

#[test]
fn the_range_stops_at_a_task_of_another_level_or_parent() {
    let mut f = fixture();
    let n = f.nudo;
    let (p1, p2) = (
        task("p1", n, Some("2026-10-24"), None),
        task("p2", n, Some("2026-10-24"), None),
    );
    let subs: Vec<Task> = [("s1", p1.id), ("s2", p1.id), ("s3", p2.id)]
        .into_iter()
        .map(|(title, parent)| task(title, n, Some("2026-10-24"), Some(parent)))
        .collect();
    let mut tasks = vec![p1.clone(), p2.clone()];
    tasks.extend(subs.clone());
    in_order(&mut tasks);
    set_tasks(&mut f.app, tasks);
    assert_eq!(titles(&f.app), ["p1", "  s1", "  s2", "p2", "  s3"]);

    // The siblings of a subtask end where its parent's subtasks do.
    select(&mut f.app, subs[0].id);
    shift_down(&mut f.app);
    assert_eq!(names(&f.app), ["s1", "s2"]);
    shift_down(&mut f.app);
    assert_eq!(names(&f.app), ["s1", "s2"]);
    assert_eq!(on(&f.app), "s2");

    // From a parent, the next row of another parent does not go in.
    select(&mut f.app, subs[2].id);
    shift_up(&mut f.app);
    assert_eq!(f.app.marked(), []);
    assert_eq!(on(&f.app), "s3");
}

#[test]
fn the_unfolded_subtasks_of_a_marked_parent_are_skipped() {
    let mut f = fixture();
    let n = f.nudo;
    let mut tasks: Vec<Task> = Vec::new();
    let (a, b, c) = (
        task("alpha", n, Some("2026-10-24"), None),
        task("bravo", n, Some("2026-10-24"), None),
        task("charlie", n, Some("2026-10-24"), None),
    );
    let (sa, sb) = (
        task("sa", n, Some("2026-10-24"), Some(a.id)),
        task("sb", n, Some("2026-10-24"), Some(b.id)),
    );
    tasks.extend([a.clone(), sa, b.clone(), sb, c.clone()]);
    in_order(&mut tasks);
    set_tasks(&mut f.app, tasks);
    assert_eq!(
        titles(&f.app),
        ["alpha", "  sa", "bravo", "  sb", "charlie"]
    );

    select(&mut f.app, a.id);
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), [a.id, b.id]);
    assert_eq!(on(&f.app), "bravo");
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), [a.id, b.id, c.id]);
    shift_up(&mut f.app);
    shift_up(&mut f.app);
    assert_eq!(f.app.marked(), []);
    assert_eq!(on(&f.app), "alpha");
    // Going up from `c` passes the subtask of `b`.
    select(&mut f.app, c.id);
    shift_up(&mut f.app);
    assert_eq!(f.app.marked(), [b.id, c.id]);
}

#[test]
fn the_range_does_not_cross_the_sections() {
    let mut f = fixture();
    // `late one` is overdue, `due today` is today's.
    select(&mut f.app, f.late);
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), []);
    assert_eq!(on(&f.app), "late one");
}

#[test]
fn esc_plain_arrows_and_a_view_switch_clear_the_range() {
    let (mut f, [a, ..]) = flat();
    let mark = |f: &mut Fixture| {
        select(&mut f.app, a);
        shift_down(&mut f.app);
        shift_down(&mut f.app);
        assert_eq!(f.app.marked().len(), 3);
    };

    mark(&mut f);
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.marked(), []);
    assert_eq!(on(&f.app), "delta");

    // Esc only clears it, before closing anything else.
    mark(&mut f);
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(f.app.marked(), []);
    assert_eq!(on(&f.app), "charlie");

    mark(&mut f);
    f.app.handle_key(key(KeyCode::Char('3')));
    assert_eq!(f.app.marked(), []);

    // Any other action does, `m` apart; so does a click and a change of focus.
    f.app.open_view(View::Project(f.nudo));
    mark(&mut f);
    f.app.handle_key(key(KeyCode::Char('/')));
    assert_eq!(f.app.marked(), []);
    f.app.handle_key(key(KeyCode::Esc));

    f.app.open_view(View::Project(f.nudo));
    mark(&mut f);
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.marked(), []);
}

#[test]
fn a_plain_click_on_a_row_clears_the_range() {
    let (mut f, [a, ..]) = flat();
    select(&mut f.app, a);
    shift_down(&mut f.app);
    let screen = f.screen();
    let at = spot(&screen, "charlie");
    click(&mut f.app, at);
    assert_eq!(f.app.marked(), []);
    assert_eq!(on(&f.app), "charlie");
}

#[test]
fn a_reload_drops_the_marked_tasks_that_moved_or_went_away() {
    let (mut f, [a, b, c, d]) = flat();
    select(&mut f.app, a);
    for _ in 0..3 {
        shift_down(&mut f.app);
    }
    assert_eq!(f.app.marked(), [a, b, c, d]);

    // `b` went to another project and `d` was done.
    let tasks: Vec<Task> = f
        .app
        .data()
        .tasks()
        .iter()
        .cloned()
        .map(|mut t| {
            if t.id == b {
                t.project_id = f.other;
            }
            if t.id == d {
                t.completed_at = Some(local_noon(TODAY));
            }
            t
        })
        .collect();
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.marked(), [a, c]);

    // With fewer than two left, there is no range.
    let tasks: Vec<Task> = (f.app.data().tasks().iter())
        .filter(|t| t.id != c)
        .cloned()
        .collect();
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.marked(), []);
}

#[test]
fn the_marked_rows_and_the_count_show() {
    let (mut f, [a, ..]) = flat();
    select(&mut f.app, a);
    shift_down(&mut f.app);
    shift_down(&mut f.app);
    shift_up(&mut f.app);
    f.app.handle_key(key(KeyCode::Char('x')));
    // `x` ended the range; mark again.
    select(&mut f.app, a);
    shift_down(&mut f.app);
    shift_down(&mut f.app);
    shift_up(&mut f.app);
    assert_eq!(f.app.marked().len(), 2);

    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buf = terminal.backend().buffer();
    let screen = buffer_text(buf);
    assert!(screen.contains("2 tasks selected"), "{screen}");
    let background = |title: &str| -> Color {
        let (x, y) = spot(&screen, title);
        buf[(x, y)].bg
    };
    let selection = Theme::default().selection_bg();
    assert_eq!(background("alpha"), selection);
    assert_eq!(background("bravo"), selection);
    assert_ne!(background("charlie"), selection);
    assert_ne!(background("delta"), selection);
}

fn pick(f: &mut Fixture) -> Vec<String> {
    assert_eq!(f.app.handle_key(key(KeyCode::Char('m'))), None);
    match f.app.modal() {
        Modal::Pick(picker) => picker.matches().into_iter().map(|(_, name)| name).collect(),
        modal => panic!("not choosing: {modal:?}"),
    }
}

#[test]
fn m_with_a_range_offers_only_the_common_destinations() {
    let (mut f, [a, b, ..]) = flat();
    select(&mut f.app, a);
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), [a, b]);
    // The tasks of the range are no destination of their own.
    assert_eq!(
        pick(&mut f),
        [
            "Under: charlie",
            "Under: delta",
            "Project: Inbox",
            "Project: other"
        ]
    );
    match f.app.modal() {
        Modal::Pick(picker) => {
            assert_eq!(
                *picker.purpose(),
                crate::tui::components::picker::Purpose::MoveMany { ids: vec![a, b] }
            );
        }
        _ => unreachable!(),
    }
    // Esc closes it and keeps the range.
    f.app.handle_key(key(KeyCode::Esc));
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.marked(), [a, b]);
}

#[test]
fn m_with_a_range_of_subtasks_offers_no_project_and_one_with_subtasks_no_parent() {
    let mut f = fixture();
    let n = f.nudo;
    let (p, q, r) = (
        task("p", n, Some("2026-10-24"), None),
        task("q", n, Some("2026-10-24"), None),
        task("r", n, Some("2026-10-24"), None),
    );
    let (s1, s2) = (
        task("s1", n, Some("2026-10-24"), Some(p.id)),
        task("s2", n, Some("2026-10-24"), Some(p.id)),
    );
    let mut tasks = vec![p.clone(), s1.clone(), s2, q.clone(), r.clone()];
    in_order(&mut tasks);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, s1.id);
    shift_down(&mut f.app);
    assert_eq!(pick(&mut f), ["No parent task", "Under: q", "Under: r"]);
    f.app.handle_key(key(KeyCode::Esc));

    // A range with a task that has subtasks goes to a project, not under a task.
    select(&mut f.app, p.id);
    f.app.handle_key(key(KeyCode::Char('x')));
    select(&mut f.app, p.id);
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), [p.id, q.id]);
    assert_eq!(pick(&mut f), ["Project: Inbox", "Project: other"]);
    match f.app.modal() {
        Modal::Pick(picker) => {
            assert_eq!(
                picker.note(),
                Some("Has subtasks, so it cannot go under another task")
            );
        }
        _ => unreachable!(),
    }
}

#[test]
fn moving_a_range_sends_the_tasks_in_list_order() {
    let (mut f, [a, b, c, _]) = flat();
    select(&mut f.app, a);
    shift_down(&mut f.app);
    shift_down(&mut f.app);
    pick(&mut f);
    f.app.handle_key(key(KeyCode::End));
    let effect = f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(
        effect,
        Some(Effect::MoveMany {
            tasks: [a, b, c].map(|id| (id, f.app.task(id).cloned())).to_vec(),
            to: MoveTo::Project {
                id: f.other,
                name: "other".into()
            },
        })
    );
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.marked(), []);

    // Under a task.
    select(&mut f.app, a);
    shift_down(&mut f.app);
    pick(&mut f);
    let effect = f.app.handle_key(key(KeyCode::Enter));
    let Some(Effect::MoveMany { tasks, to }) = effect else {
        panic!("{effect:?}");
    };
    assert_eq!(tasks.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [a, b]);
    assert!(matches!(
        to,
        MoveTo::Parent {
            id: Some(_),
            name: Some(_)
        }
    ));
}

/// Adds `n` tasks to the server's first project and moves them to the second with one
/// effect.
fn moved_together(n: usize) -> (super::undo::Server, Vec<Task>, EffectResult) {
    let s = server();
    let tasks: Vec<Task> = (0..n).map(|i| s.add(&format!("t{i}"))).collect();
    let effect = Effect::MoveMany {
        tasks: tasks.iter().map(|t| (t.id, Some(t.clone()))).collect(),
        to: MoveTo::Project {
            id: s.other.id,
            name: "two".into(),
        },
    };
    let result = effect.run(&s.client).unwrap();
    (s, tasks, result)
}

#[test]
fn a_range_goes_to_the_end_of_the_destination_in_order() {
    let (s, tasks, result) = moved_together(3);
    assert_eq!(result.feedback, Some(Feedback::MovedMany(3)));
    assert!(result.failed.is_none());
    let moved: Vec<Task> = tasks.iter().map(|t| s.task(t.id)).collect();
    assert!(moved.iter().all(|t| t.project_id == s.other.id));
    assert!(moved[0].position < moved[1].position && moved[1].position < moved[2].position);
}

#[test]
fn one_u_undoes_the_whole_move_in_order() {
    let (s, tasks, result) = moved_together(3);
    let Some(undo) = result.undo.clone() else {
        panic!("no undo");
    };
    assert!(matches!(&undo, Undo::Many(entries) if entries.len() == 3));
    assert_eq!(undo.label(), "3 changes");
    reverted(&s.client, &undo).unwrap();
    let back: Vec<Task> = tasks.iter().map(|t| s.task(t.id)).collect();
    assert!(back.iter().all(|t| t.project_id == s.project.id));
    assert!(back[0].position < back[1].position && back[1].position < back[2].position);

    // Through the app: the entry is one, and `u` asks for it as a whole.
    let mut f = fixture();
    let mut pending = None;
    let effect = Effect::MoveMany {
        tasks: vec![(f.late, None)],
        to: MoveTo::Parent {
            id: None,
            name: None,
        },
    };
    pending.get_or_insert(write::begin(&mut f.app, &effect));
    write::finish(
        &mut f.app,
        pending.as_ref().unwrap(),
        Ok(EffectResult {
            undo: result.undo.clone(),
            ..EffectResult::default()
        }),
        true,
    );
    assert_eq!(f.app.session().undo(), std::slice::from_ref(&undo));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('u'))),
        Some(Effect::Undo {
            entry: undo,
            last: true
        })
    );
}

#[test]
fn a_failed_move_stops_and_keeps_the_undo_of_the_ones_done() {
    let s = server();
    let (t0, t1, t2) = (s.add("t0"), s.add("t1"), s.add("t2"));
    let gone = TaskId::now_v7();
    let effect = Effect::MoveMany {
        tasks: vec![
            (t0.id, Some(t0.clone())),
            (t1.id, Some(t1.clone())),
            (gone, None),
            (t2.id, Some(t2.clone())),
        ],
        to: MoveTo::Project {
            id: s.other.id,
            name: "two".into(),
        },
    };
    let result = effect.clone().run(&s.client).unwrap();
    let failed = result.failed.as_ref().expect("the move failed");
    assert_eq!(failed.code(), "not_found");
    assert!(result.feedback.is_none());
    assert_eq!(
        result.undo,
        Some(Undo::Many(vec![
            Undo::Moved {
                id: t0.id,
                project: s.project.id
            },
            Undo::Moved {
                id: t1.id,
                project: s.project.id
            },
        ]))
    );
    // The ones before are moved, and the one after it was not tried.
    assert_eq!(s.task(t0.id).project_id, s.other.id);
    assert_eq!(s.task(t1.id).project_id, s.other.id);
    assert_eq!(s.task(t2.id).project_id, s.project.id);

    // The app keeps the undo, tells why it stopped, and reloads what was done.
    let mut f = fixture();
    let pending = write::begin(&mut f.app, &effect);
    let after = write::finish(&mut f.app, &pending, Ok(result), true);
    assert!(after.is_some());
    assert_eq!(f.app.session().undo().len(), 1);
    let status = f.app.chrome().status().unwrap();
    assert!(status.error);

    // Nothing moved: it fails as a single move would, with nothing to undo.
    let none = Effect::MoveMany {
        tasks: vec![(gone, None)],
        to: MoveTo::Project {
            id: s.other.id,
            name: "two".into(),
        },
    };
    assert_eq!(none.run(&s.client).unwrap_err().code(), "not_found");
}

#[test]
fn undo_of_one_task_moved_is_the_plain_entry() {
    let s = server();
    let t = s.add("alone");
    let result = Effect::MoveMany {
        tasks: vec![(t.id, Some(t.clone()))],
        to: MoveTo::Project {
            id: s.other.id,
            name: "two".into(),
        },
    }
    .run(&s.client)
    .unwrap();
    assert_eq!(
        result.undo,
        Some(Undo::Moved {
            id: t.id,
            project: s.project.id
        })
    );
}

/// `nudo` with a parent `mother` with four subtasks, `one` to `four`, open in the detail
/// with the first highlighted.
fn with_subtasks() -> (Fixture, TaskId, [TaskId; 4]) {
    let mut f = fixture();
    let mut mother = task("mother", f.nudo, Some("2026-10-24"), None);
    mother.position = 1.0;
    let mut subs: Vec<Task> = ["subone", "subtwo", "subthree", "subfour"]
        .into_iter()
        .map(|title| task(title, f.nudo, Some("2026-10-24"), Some(mother.id)))
        .collect();
    in_order(&mut subs);
    let ids: Vec<TaskId> = subs.iter().map(|t| t.id).collect();
    let mut tasks = vec![mother.clone()];
    tasks.extend(subs);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, mother.id);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(ids[0]));
    (f, mother.id, ids.try_into().unwrap())
}

#[test]
fn shift_arrows_mark_a_range_in_the_detail_subtasks() {
    let (mut f, _, [one, two, three, _]) = with_subtasks();
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), [one, two]);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(two));
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), [one, two, three]);
    shift_up(&mut f.app);
    assert_eq!(f.app.marked(), [one, two]);
    shift_up(&mut f.app);
    assert_eq!(f.app.marked(), []);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(one));
    // The edge of the subtasks stops it.
    shift_up(&mut f.app);
    assert_eq!(f.app.marked(), []);

    // They show: the marked ones with the selection's background, and the count.
    shift_down(&mut f.app);
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buf = terminal.backend().buffer();
    let screen = buffer_text(buf);
    assert!(screen.contains("2 tasks selected"), "{screen}");
    let selection = Theme::default().selection_bg();
    let background = |title: &str| {
        let (x, y) = spot(&screen, title);
        buf[(x, y)].bg
    };
    assert_eq!(background("subone"), selection);
    assert_eq!(background("subtwo"), selection);
    assert_ne!(background("subthree"), selection);
}

#[test]
fn the_detail_range_clears_with_esc_the_plain_arrows_and_leaving() {
    let (mut f, _, [_, two, ..]) = with_subtasks();
    shift_down(&mut f.app);
    f.app.handle_key(key(KeyCode::Esc));
    assert_eq!(f.app.marked(), []);
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(two));

    shift_down(&mut f.app);
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.marked(), []);

    shift_down(&mut f.app);
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.marked(), []);
}

#[test]
fn shift_arrows_with_no_subtask_highlighted_are_the_arrows() {
    let (mut f, _, [one, ..]) = with_subtasks();
    f.app.highlight_subtask(None);
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), []);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(one));
    // With focus in the detail and no task open, the list is not marked either.
    let (mut f, _, _) = with_subtasks();
    f.app.close_detail();
    f.app.set_focus(Focus::Detail);
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), []);
}

#[test]
fn m_moves_the_marked_subtasks_from_the_detail() {
    let (mut f, mother, [one, two, ..]) = with_subtasks();
    shift_down(&mut f.app);
    assert_eq!(pick(&mut f)[0], "No parent task");
    let effect = f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(
        effect,
        Some(Effect::MoveMany {
            tasks: [one, two].map(|id| (id, f.app.task(id).cloned())).to_vec(),
            to: MoveTo::Parent {
                id: None,
                name: None
            },
        })
    );
    assert_eq!(f.app.marked(), []);
    let _ = mother;
}

#[test]
fn marked_subtasks_in_the_detail_are_one_block_of_equal_rows_with_the_bar_all_through() {
    let (mut f, _, _) = with_subtasks();
    f.app.set_density(nudo_core::config::Density::Comfortable);
    shift_down(&mut f.app);
    shift_down(&mut f.app);
    assert_eq!(f.app.marked().len(), 3);
    assert_eq!(
        f.app.detail_subtask().map(|t| t.title.clone()),
        Some("subthree".into())
    );

    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buf = terminal.backend().buffer();
    let screen = buffer_text(buf);
    let selection = Theme::default().selection_bg();
    let rows: Vec<(u16, u16)> = ["subone", "subtwo", "subthree"]
        .iter()
        .map(|title| spot(&screen, title))
        .collect();
    let (x, first, last) = (rows[0].0, rows[0].1, rows[2].1);
    // The same distance from one to the next: no row is taller than another.
    assert_eq!(rows[1].1 - first, last - rows[1].1, "{screen}");
    // From the first row to the last the background never stops, and no rule cuts it.
    for y in first..=last {
        assert_eq!(buf[(x, y)].bg, selection, "row {y} of\n{screen}");
        let line = screen.lines().nth(usize::from(y)).unwrap();
        assert!(!line.contains('╌'), "{line}");
    }
    // The marked rows are coloured as the list's: the background, not the cursor's bold.
    assert!(!buf[(x, first)].modifier.contains(Modifier::BOLD));
    // The bar runs in the margin through every row and gap of the block, the cursor's
    // included, and stops with the half lines at both ends.
    for y in first..=last {
        assert_eq!(buf[(x - 4, y)].symbol(), "▐", "row {y} of\n{screen}");
    }
    assert_eq!(buf[(x - 4, first - 1)].symbol(), " ", "{screen}");
    assert_eq!(buf[(x - 4, last + 1)].symbol(), " ", "{screen}");
    assert_eq!(buf[(x - 3, first - 1)].symbol(), "▄", "{screen}");
    assert_eq!(buf[(x - 3, last + 1)].symbol(), "▀", "{screen}");
}

#[test]
fn a_marked_range_in_the_list_has_the_bar_through_every_row_and_gap() {
    let (mut f, [alpha, ..]) = flat();
    f.app.set_density(nudo_core::config::Density::Comfortable);
    select(&mut f.app, alpha);
    shift_down(&mut f.app);
    shift_down(&mut f.app);
    assert_eq!(f.app.marked().len(), 3);

    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buf = terminal.backend().buffer();
    let screen = buffer_text(buf);
    let (x, first) = spot(&screen, "alpha");
    let last = spot(&screen, "charlie").1;
    let selection = Theme::default().selection_bg();
    // The bar's column is the one left of the text's, where the cursor's row has it.
    let bar = (0..x)
        .find(|column| buf[(*column, last)].symbol() == "▐")
        .unwrap_or_else(|| panic!("no bar on the cursor's row of\n{screen}"));
    for y in first..=last {
        assert_eq!(buf[(bar, y)].symbol(), "▐", "row {y} of\n{screen}");
        assert_eq!(buf[(x, y)].bg, selection, "row {y} of\n{screen}");
    }
    // The half lines at the ends leave the frame's line whole.
    assert_eq!(buf[(bar, first - 1)].symbol(), "│", "{screen}");
    assert_eq!(buf[(bar, last + 1)].symbol(), "│", "{screen}");
    // The tasks outside the range have none.
    let delta = spot(&screen, "delta").1;
    assert_ne!(buf[(bar, delta)].symbol(), "▐", "{screen}");
}

/// `p` with the subtasks `s1`, `s2` and `s3`, then `q`, all due next week.
fn unfolded_subtasks() -> (Fixture, [TaskId; 3]) {
    let mut f = fixture();
    let n = f.nudo;
    let p = task("p", n, Some("2026-10-24"), None);
    let subtasks: Vec<Task> = ["s1", "s2", "s3"]
        .into_iter()
        .map(|title| task(title, n, Some("2026-10-24"), Some(p.id)))
        .collect();
    let ids: Vec<TaskId> = subtasks.iter().map(|t| t.id).collect();
    let mut tasks = vec![p];
    tasks.extend(subtasks);
    in_order(&mut tasks);
    set_tasks(&mut f.app, tasks);
    (f, ids.try_into().unwrap())
}

#[test]
fn delete_on_marked_subtasks_asks_once_with_the_count() {
    let (mut f, [s1, s2, _]) = unfolded_subtasks();
    select(&mut f.app, s1);
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), [s1, s2]);

    // A subtask has none of its own, so there is nothing to count: it asks at once.
    assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);
    assert_eq!(
        *f.app.modal(),
        Modal::Confirm(delete_question::tasks(vec![s1, s2], 0, 0))
    );
    // The range waits for the answer, and goes with a yes.
    assert_eq!(f.app.marked(), [s1, s2]);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('y'))),
        Some(Effect::DeleteMany(vec![s1, s2]))
    );
    assert_eq!(f.app.marked(), []);
}

#[test]
fn a_no_keeps_the_range_and_deletes_nothing() {
    let (mut f, [s1, s2, _]) = unfolded_subtasks();
    select(&mut f.app, s1);
    shift_down(&mut f.app);
    f.app.handle_key(key(KeyCode::Backspace));
    assert!(matches!(f.app.modal(), Modal::Confirm(_)));
    assert_eq!(f.app.handle_key(key(KeyCode::Char('n'))), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.marked(), [s1, s2]);
}

/// A server with the top-level tasks `a`, `b` and `c`; `a` has two open subtasks and `b` one
/// open and one completed.
fn parents() -> (super::undo::Server, [Task; 3]) {
    let s = server();
    let [a, b, c] = ["a", "b", "c"].map(|title| s.add(title));
    let sub = |parent: &Task, title: &str| {
        s.client
            .add_task(&NewTask {
                project_id: s.project.id,
                parent_id: Some(parent.id),
                title: title.into(),
                ..Default::default()
            })
            .unwrap()
    };
    sub(&a, "a1");
    sub(&a, "a2");
    sub(&b, "b1");
    let done = sub(&b, "b2");
    s.client.complete(done.id, None).unwrap();
    (s, [a, b, c])
}

/// An app over the server, in the view of all the tasks.
fn in_all(s: &super::undo::Server) -> App {
    let mut app = super::undo::session(s);
    app.handle_key(key(KeyCode::Char('3')));
    app
}

#[test]
fn delete_on_marked_parents_asks_with_the_summed_subtasks() {
    let (s, [a, b, _]) = parents();
    let mut app = in_all(&s);
    // The view lists the newest first: `b` and then `a`, with their subtasks unfolded in
    // between, which the range skips.
    select(&mut app, b.id);
    shift_down(&mut app);
    assert_eq!(app.marked(), [b.id, a.id]);

    // The subtasks are counted on the server, which the key asks for.
    let ids = vec![b.id, a.id];
    let Some(effect) = app.handle_key(key(KeyCode::Delete)) else {
        panic!("the subtasks are counted first")
    };
    assert_eq!(effect, Effect::AskDeleteTasks { ids: ids.clone() });
    assert_eq!(*app.modal(), Modal::None);
    super::undo::run(&s, &mut app, |_| effect);
    assert_eq!(
        *app.modal(),
        Modal::Confirm(delete_question::tasks(ids.clone(), 3, 1))
    );
    assert_eq!(app.marked(), [b.id, a.id]);
}

/// What the worker counts under the tasks, open and completed.
fn counts(s: &super::undo::Server, ids: &[TaskId]) -> (u64, u64) {
    let result = Effect::AskDeleteTasks { ids: ids.to_vec() }
        .run(&s.client)
        .unwrap();
    let confirm = result.confirm_delete.expect("a question to ask");
    (confirm.open, confirm.completed)
}

#[test]
fn deleting_a_range_deletes_each_in_order_and_one_u_restores_all() {
    let (s, [a, b, c]) = parents();
    let mut app = in_all(&s);
    select(&mut app, c.id);
    shift_down(&mut app);
    shift_down(&mut app);
    assert_eq!(app.marked(), [c.id, b.id, a.id]);

    let ids = vec![c.id, b.id, a.id];
    super::undo::run(&s, &mut app, |_| Effect::DeleteMany(ids.clone()));
    for id in &ids {
        assert_eq!(
            s.client.task(&id.to_string()).unwrap_err().code(),
            "not_found"
        );
    }
    // One entry for the three, and the subtasks went with their parents.
    assert_eq!(
        app.session().undo(),
        [Undo::Many(vec![
            Undo::Deleted { id: c.id },
            Undo::Deleted { id: b.id },
            Undo::Deleted { id: a.id },
        ])]
    );
    assert_eq!(
        super::undo::status(&app),
        ("Deleted 3 tasks, u to undo", false)
    );
    assert_eq!(titles(&app), [] as [&str; 0]);

    // One `u` brings them back, with their subtasks, in the order they had, and the first
    // is the selected one.
    super::undo::press_u(&s, &mut app);
    assert_eq!(app.session().undo(), []);
    for id in &ids {
        assert!(s.client.task(&id.to_string()).is_ok());
    }
    assert_eq!(
        titles(&app),
        ["c", "b", "  b1", "  b2", "a", "  a1", "  a2"]
    );
    assert_eq!(on(&app), "c");
    assert_eq!(counts(&s, &ids), (3, 1));
}

#[test]
fn a_failed_delete_stops_and_keeps_the_undo_of_the_ones_deleted() {
    let s = server();
    let (t0, t1, t2) = (s.add("t0"), s.add("t1"), s.add("t2"));
    let gone = TaskId::now_v7();
    let effect = Effect::DeleteMany(vec![t0.id, t1.id, gone, t2.id]);
    let result = effect.clone().run(&s.client).unwrap();
    let failed = result.failed.as_ref().expect("the delete failed");
    assert_eq!(failed.code(), "not_found");
    assert!(result.feedback.is_none());
    assert_eq!(
        result.undo,
        Some(Undo::Many(vec![
            Undo::Deleted { id: t0.id },
            Undo::Deleted { id: t1.id },
        ]))
    );
    // The ones before are deleted, and the one after it was not tried.
    assert!(s.client.task(&t0.id.to_string()).is_err());
    assert!(s.client.task(&t1.id.to_string()).is_err());
    assert!(s.client.task(&t2.id.to_string()).is_ok());

    // The app keeps the undo, tells why it stopped, and reloads what was done.
    let mut f = fixture();
    let pending = write::begin(&mut f.app, &effect);
    let after = write::finish(&mut f.app, &pending, Ok(result), true);
    assert!(after.is_some());
    assert_eq!(f.app.session().undo().len(), 1);
    assert!(f.app.chrome().status().unwrap().error);

    // Nothing deleted: it fails as a single delete would, with nothing to undo.
    let none = Effect::DeleteMany(vec![gone]);
    assert_eq!(none.run(&s.client).unwrap_err().code(), "not_found");
}

#[test]
fn delete_on_a_range_marked_in_the_detail_asks_once() {
    let (mut f, _, [one, two, _, _]) = with_subtasks();
    shift_down(&mut f.app);
    assert_eq!(f.app.marked(), [one, two]);
    assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);
    assert_eq!(
        *f.app.modal(),
        Modal::Confirm(delete_question::tasks(vec![one, two], 0, 0))
    );
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('y'))),
        Some(Effect::DeleteMany(vec![one, two]))
    );
    assert_eq!(f.app.marked(), []);
}
