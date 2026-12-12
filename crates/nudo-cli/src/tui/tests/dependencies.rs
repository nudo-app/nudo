//! Dependencies between tasks in the TUI: the detail lists the tasks the open one depends
//! on and the tasks it blocks, a blocked task shows a pill in the list, `D` opens the
//! picker that makes the task depend on another, and `del` on a highlighted dependency asks
//! before taking it away.

use nudo_core::model::{TaskRef, short_id};

use crate::tui::app::DetailItem;
use crate::tui::app::select::LinkTo;
use crate::tui::components::picker::{Destination, Purpose};
use crate::tui::shared::theme::Theme;

use super::undo::{run, server, session, status};
use super::*;

/// Room for the detail beside the list.
const W: u16 = 127;
const H: u16 = 40;

/// The reference to a task, as the server sends it in `depends_on` and `blocks`.
fn reference(task: &Task) -> TaskRef {
    TaskRef {
        id: task.id,
        project_id: task.project_id,
        title: task.title.clone(),
        completed_at: task.completed_at,
    }
}

/// Makes `waiting` depend on `awaited` in `tasks`, on both ends, as the server answers.
pub(super) fn depend(tasks: &mut [Task], waiting: TaskId, awaited: TaskId) {
    let of = |tasks: &[Task], id| reference(tasks.iter().find(|t| t.id == id).unwrap());
    let (waiting_ref, awaited_ref) = (of(tasks, waiting), of(tasks, awaited));
    for task in tasks.iter_mut() {
        if task.id == waiting {
            task.depends_on.push(awaited_ref.clone());
        }
        if task.id == awaited {
            task.blocks.push(waiting_ref.clone());
        }
    }
}

/// The id of the loaded task with this title.
fn id_of(app: &App, title: &str) -> TaskId {
    app.data()
        .tasks()
        .iter()
        .find(|t| t.title == title)
        .unwrap_or_else(|| panic!("no task {title:?}"))
        .id
}

/// `due today` depends on `late one` and on `next week`, and `other today` depends on it.
/// Opens it beside the list.
pub(super) fn open_with_dependencies(f: &mut Fixture) {
    let mut tasks = f.app.data().tasks().to_vec();
    let blocked = id_of(&f.app, "other today");
    depend(&mut tasks, f.today, f.late);
    depend(&mut tasks, f.today, f.later);
    depend(&mut tasks, blocked, f.today);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert!(f.app.detail_open());
}

fn dependency(task: TaskId, depends_on: TaskId) -> DetailItem {
    DetailItem::Dependency { task, depends_on }
}

#[test]
fn the_detail_lists_what_the_task_depends_on_and_what_it_blocks() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    let screen = render(&mut f.app, W, H);
    let id = |task| short_id(&task);
    assert!(
        screen.contains(&format!("waiting   │ [{}] late one", id(f.late))),
        "{screen}"
    );
    assert!(
        screen.contains(&format!("│           │ [{}] next week", id(f.later))),
        "{screen}"
    );
    let blocked = id_of(&f.app, "other today");
    assert!(
        screen.contains(&format!("blocks    │ [{}] other today", id(blocked))),
        "{screen}"
    );
}

#[test]
fn a_task_that_is_not_loaded_shows_as_text_with_its_project() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let far = TaskRef {
        id: TaskId::from_uuid(uuid::Uuid::from_u128(0xabc9_0000)),
        project_id: f.other,
        title: "far, far away".into(),
        completed_at: None,
    };
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.depends_on.push(far.clone());
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    let screen = render(&mut f.app, W, H);
    // The project belongs to the entry: it wraps under the title, in the same cell.
    let rows: Vec<&str> = screen.lines().collect();
    let at = rows
        .iter()
        .position(|r| r.contains(&format!("[{}] far, far away", short_id(&far.id))))
        .unwrap_or_else(|| panic!("{screen}"));
    assert!(rows[at + 1].contains("│           │ (other)"), "{screen}");
    let links = &f.app.frame_map().detail_text().unwrap().links;
    assert_eq!(links.len(), 0, "{links:?}");
}

#[test]
fn the_short_ids_of_loaded_dependencies_are_links_to_follow() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    f.screen();
    let links = &f.app.frame_map().detail_text().unwrap().links;
    let to: Vec<_> = links.iter().map(|l| l.to.clone()).collect();
    let blocked = id_of(&f.app, "other today");
    assert_eq!(
        to,
        [
            crate::tui::app::select::LinkTo::Task(f.late),
            crate::tui::app::select::LinkTo::Task(f.later),
            crate::tui::app::select::LinkTo::Task(blocked),
        ]
    );
    f.press(KeyCode::Char(']'));
    f.press(KeyCode::Enter);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.late));
}

/// The row of the list with `title` and the one under it, where the pills go.
fn row_with_pills(screen: &str, title: &str) -> String {
    let list: Vec<String> = (screen.lines())
        .map(|line| line.chars().take(80).collect())
        .collect();
    let at = list.iter().position(|l| l.contains(title)).unwrap();
    format!("{}\n{}", list[at], list[at + 1])
}

#[test]
fn a_task_with_an_open_dependency_has_a_waiting_pill_in_the_list() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, 160, 20);
    assert!(
        row_with_pills(&screen, "due today").contains("waiting"),
        "{screen}"
    );
    assert!(
        !row_with_pills(&screen, "late one").contains("waiting"),
        "{screen}"
    );
}

#[test]
fn a_task_whose_dependencies_are_done_is_not_blocked() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    let mut tasks = f.app.data().tasks().to_vec();
    for task in &mut tasks {
        for done in task.depends_on.iter_mut().filter(|d| d.id != f.today) {
            done.completed_at = Some(local_noon(TODAY));
        }
    }
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, 160, 20);
    assert!(
        !row_with_pills(&screen, "due today").contains("waiting"),
        "{screen}"
    );
    f.press(KeyCode::Right);
    let screen = render(&mut f.app, W, H);
    assert!(screen.contains("depends   │"), "{screen}");
    assert!(!screen.contains("waiting   │"), "{screen}");
}

#[test]
fn a_completed_task_keeps_the_depends_label() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.completed_at = Some(local_noon(TODAY));
    set_tasks(&mut f.app, tasks);
    let screen = render(&mut f.app, W, H);
    assert!(screen.contains("depends   │"), "{screen}");
    assert!(!screen.contains("waiting   │"), "{screen}");
}

#[test]
fn the_waiting_label_is_dim_like_the_others() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buffer = terminal.backend().buffer().clone();
    let screen = buffer_text(&buffer);
    let (x, y) = spot(&screen, "waiting   │");
    let dim = Theme::default().dim_color();
    assert!((x..x + 7).all(|x| buffer[(x, y)].fg == dim), "{screen}");
    let (x, y) = spot(&screen, "blocks    │");
    assert_eq!(buffer[(x, y)].fg, dim);
}

#[test]
fn d_picks_the_task_to_depend_on_and_asks_for_the_dependency() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('D'))), None);
    let Modal::Pick(picker) = f.app.modal() else {
        panic!("{:?}", f.app.modal());
    };
    assert!(matches!(picker.purpose(), Purpose::DependOn { id, .. } if *id == f.today));
    let offered: Vec<_> = picker.matches().into_iter().map(|(to, _)| to).collect();
    assert!(offered.contains(&Destination::Task(f.late)));
    assert!(!offered.contains(&Destination::Task(f.today)), "not itself");
    assert!(
        offered.iter().all(|to| matches!(to, Destination::Task(_))),
        "only tasks"
    );
    let screen = render(&mut f.app, W, H);
    assert!(screen.contains("Make “due today” depend on"), "{screen}");

    type_text(&mut f.app, "late");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::AddDependency {
            task: f.today,
            depends_on: f.late
        })
    );
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn d_leaves_out_what_the_task_depends_on_already_and_the_done_tasks() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    f.app.handle_key(key(KeyCode::Char('D')));
    let Modal::Pick(picker) = f.app.modal() else {
        panic!("{:?}", f.app.modal());
    };
    let offered: Vec<_> = picker.matches().into_iter().map(|(to, _)| to).collect();
    assert!(!offered.contains(&Destination::Task(f.late)));
    assert!(!offered.contains(&Destination::Task(f.later)));
    assert!(offered.contains(&Destination::Task(id_of(&f.app, "someday"))));
    assert!(!offered.contains(&Destination::Task(id_of(&f.app, "finished"))));
}

#[test]
fn esc_closes_the_dependency_picker_and_d_with_no_candidate_says_so() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Char('D')));
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(*f.app.modal(), Modal::None);

    let mut tasks = f.app.data().tasks().to_vec();
    for task in tasks.iter_mut().filter(|t| t.id != f.today) {
        task.completed_at = Some(local_noon(TODAY));
    }
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('D')));
    assert_eq!(*f.app.modal(), Modal::None);
    let status = f.app.chrome().status().unwrap();
    assert_eq!(status.text, "There is no other open task to depend on");
    assert!(status.error);
}

#[test]
fn the_arrows_go_through_the_dependencies_then_the_subtasks() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    let blocked = id_of(&f.app, "other today");
    let order = [
        dependency(f.today, f.late),
        dependency(f.today, f.later),
        dependency(blocked, f.today),
        DetailItem::Subtask(f.child),
    ];
    for item in order {
        f.press(KeyCode::Down);
        assert_eq!(f.app.detail().item(), Some(item));
    }
    f.press(KeyCode::Up);
    assert_eq!(f.app.detail().item(), Some(order[2]));
    f.press(KeyCode::Up);
    f.press(KeyCode::Up);
    assert_eq!(f.app.detail().item(), Some(order[0]));
    f.press(KeyCode::Up);
    assert_eq!(f.app.detail().item(), None);
}

#[test]
fn del_on_a_dependency_asks_and_then_removes_it() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    f.press(KeyCode::Down);
    assert_eq!(f.app.detail().item(), Some(dependency(f.today, f.late)));
    assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);
    let Modal::Confirm(question) = f.app.modal() else {
        panic!("{:?}", f.app.modal());
    };
    let remove = Effect::RemoveDependency {
        task: f.today,
        depends_on: f.late,
    };
    assert_eq!(*question.on_yes(), remove);
    let screen = render(&mut f.app, W, H);
    assert!(
        screen.contains("Remove the dependency on “late one”? y/n"),
        "{screen}"
    );
    assert_eq!(f.app.handle_key(key(KeyCode::Char('y'))), Some(remove));
}

/// The delete button on the screen's row of the dependency titled `title`.
fn delete_button(screen: &str, title: &str) -> (u16, u16) {
    let (_, y) = spot(screen, &format!("] {title}"));
    let row = screen.lines().nth(usize::from(y)).unwrap();
    let x = row.chars().position(|c| c == '✕').expect("a button");
    (u16::try_from(x).unwrap(), y)
}

#[test]
fn the_delete_button_of_a_dependency_asks_and_then_removes_it() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    f.app.handle_key(key(KeyCode::Left));
    let blocked = id_of(&f.app, "other today");
    for (title, task, depends_on) in [
        ("late one", f.today, f.late),
        ("other today", blocked, f.today),
    ] {
        let screen = render(&mut f.app, W, H);
        click(&mut f.app, delete_button(&screen, title));
        assert_eq!(f.app.detail().item(), Some(dependency(task, depends_on)));
        let remove = Effect::RemoveDependency { task, depends_on };
        assert_eq!(f.app.handle_key(key(KeyCode::Char('y'))), Some(remove));
    }
}

#[test]
fn the_parent_has_no_delete_button() {
    let mut f = fixture();
    select(&mut f.app, f.child);
    f.press(KeyCode::Right);
    let screen = render(&mut f.app, W, H);
    // The panels, below the header and its `✕` that hides completed tasks.
    let panels: Vec<&str> = screen.lines().skip_while(|l| !l.contains('╭')).collect();
    assert!(!panels.is_empty(), "{screen}");
    assert!(!panels.concat().contains('✕'), "{screen}");
}

#[test]
fn del_on_a_task_that_depends_on_the_open_one_names_the_open_one_as_awaited() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    let blocked = id_of(&f.app, "other today");
    for _ in 0..3 {
        f.press(KeyCode::Down);
    }
    assert_eq!(f.app.detail().item(), Some(dependency(blocked, f.today)));
    f.app.handle_key(key(KeyCode::Delete));
    let screen = render(&mut f.app, W, H);
    assert!(
        screen.contains("Stop “other today” depending on this task? y/n"),
        "{screen}"
    );
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('y'))),
        Some(Effect::RemoveDependency {
            task: blocked,
            depends_on: f.today
        })
    );
}

#[test]
fn a_click_on_a_dependency_highlights_it_and_a_click_elsewhere_lets_go() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, W, H);
    click(&mut f.app, spot(&screen, "next week"));
    assert_eq!(f.app.detail().item(), Some(dependency(f.today, f.later)));
    let screen = render(&mut f.app, W, H);
    click(&mut f.app, spot(&screen, "NOTES"));
    assert_eq!(f.app.detail().item(), None);
}

/// `due today` with a dependency, `late one`, whose title wraps in its cell, open beside the
/// list.
fn open_with_a_long_title() -> Fixture {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.late).unwrap().title =
        "A dependency whose title is long enough to wrap inside its own cell of the table".into();
    set_tasks(&mut f.app, tasks);
    open_with_dependencies(&mut f);
    f
}

#[test]
fn a_title_that_wraps_flows_under_its_id_and_is_one_dependency() {
    let mut f = open_with_a_long_title();
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, W, H);
    let id = short_id(&f.late);
    assert!(
        screen.contains(&format!("│ [{id}] A dependency")),
        "the title beside the id: {screen}"
    );
    let links = &f.app.frame_map().detail_text().unwrap().links;
    assert!(
        links.iter().any(|l| l.to == LinkTo::Task(f.late)),
        "the id is still a link: {links:?}"
    );
    // A click on the second row of the title highlights the dependency with the background only,
    // no bar in the column after the separator.
    let (x, y) = spot(&screen, "│           │ whose");
    click(&mut f.app, (x + 14, y));
    assert_eq!(f.app.detail().item(), Some(dependency(f.today, f.late)));
    let screen = render(&mut f.app, W, H);
    let row = screen.lines().nth(usize::from(y)).unwrap();
    assert!(row.contains("│ whose") && !row.contains('▌'), "{row}");
    let bg = f.app.chrome().theme().selection_bg();
    let mut terminal = Terminal::new(TestBackend::new(W, H)).unwrap();
    draw(&mut terminal, &mut f.app);
    let cell = &terminal.backend().buffer()[(x + 14, y)];
    assert_eq!(cell.style().bg, Some(bg));
}

#[test]
fn a_dependency_a_reload_took_away_is_no_longer_highlighted() {
    let mut f = fixture();
    open_with_dependencies(&mut f);
    f.press(KeyCode::Down);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks
        .iter_mut()
        .find(|t| t.id == f.today)
        .unwrap()
        .depends_on
        .remove(0);
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.detail().item(), None);
}

#[test]
fn the_effects_reach_the_server_and_u_does_not_take_them_back() {
    let s = server();
    let (waiting, awaited) = (s.add("waiting"), s.add("awaited"));
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    select(&mut app, waiting.id);
    let (task, depends_on) = (waiting.id, awaited.id);

    run(&s, &mut app, |_| Effect::AddDependency { task, depends_on });
    assert_eq!(status(&app), ("Dependency added", false));
    assert_eq!(s.task(task).depends_on.len(), 1);
    assert!(app.task(task).unwrap().is_blocked());
    assert_eq!(app.task(depends_on).unwrap().blocks.len(), 1);

    run(&s, &mut app, |_| Effect::RemoveDependency {
        task,
        depends_on,
    });
    assert_eq!(status(&app), ("Dependency removed", false));
    assert_eq!(s.task(task).depends_on, []);
    assert!(!app.task(task).unwrap().is_blocked());
}

#[test]
fn a_dependency_that_closes_a_cycle_is_refused_in_the_footer() {
    let s = server();
    let (first, second) = (s.add("first"), s.add("second"));
    let mut app = session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    let (a, b) = (first.id, second.id);
    run(&s, &mut app, |_| Effect::AddDependency {
        task: a,
        depends_on: b,
    });
    run(&s, &mut app, |_| Effect::AddDependency {
        task: b,
        depends_on: a,
    });
    let (text, error) = status(&app);
    assert!(error, "{text}");
    assert_eq!(
        text,
        format!(
            "task {} cannot depend on task {}: that would be a cycle",
            short_id(&b),
            short_id(&a)
        )
    );
}
