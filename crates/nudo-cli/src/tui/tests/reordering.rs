use nudo_core::api::Anchor;

use super::*;

fn press(app: &mut App, c: char) -> Option<Command> {
    app.handle_key(key(KeyCode::Char(c)))
}

fn message(app: &App) -> Option<(&str, bool)> {
    app.status.as_ref().map(|s| (s.text.as_str(), s.error))
}

/// Three tasks without a date in the starting project, and the rest of the fixture.
fn three() -> (Fixture, [Uuid; 3]) {
    let mut f = fixture();
    let mut tasks = f.app.tasks.clone();
    let extra: Vec<Task> = ["one", "two", "three"]
        .into_iter()
        .map(|t| task(t, f.nudo, None, None))
        .collect();
    let ids = [extra[0].id, extra[1].id, extra[2].id];
    tasks.extend(extra);
    set_tasks(&mut f.app, tasks);
    (f, ids)
}

#[test]
fn j_and_k_move_a_task_next_to_its_neighbour_in_the_section() {
    let (mut f, [one, two, three]) = three();
    select(&mut f.app, two);
    // No date lists them against their position: three, two, one.
    assert_eq!(
        press(&mut f.app, 'J'),
        Some(Command::Reorder(two, Anchor::Before(one)))
    );
    assert_eq!(
        press(&mut f.app, 'K'),
        Some(Command::Reorder(two, Anchor::After(three)))
    );
}

#[test]
fn nothing_moves_past_the_edges_of_a_section() {
    let (mut f, [one, _, three]) = three();
    select(&mut f.app, three);
    assert_eq!(press(&mut f.app, 'K'), None);
    select(&mut f.app, one);
    // "someday" comes after them in the section, so the last one still has a neighbour.
    assert!(press(&mut f.app, 'J').is_some());
    assert_eq!(message(&f.app), None);
    // The only task of its section has no neighbour either.
    select(&mut f.app, f.today);
    assert_eq!(press(&mut f.app, 'K'), None);
    assert_eq!(press(&mut f.app, 'J'), None);
    assert_eq!(message(&f.app), None);
}

#[test]
fn the_neighbour_is_a_task_not_a_subtask() {
    let mut f = fixture();
    let other = task("today two", f.nudo, Some(TODAY), None);
    let other_id = other.id;
    let mut tasks = f.app.tasks.clone();
    tasks.push(other);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    assert_eq!(
        press(&mut f.app, 'J'),
        Some(Command::Reorder(f.today, Anchor::After(other_id)))
    );
    select(&mut f.app, other_id);
    assert_eq!(
        press(&mut f.app, 'K'),
        Some(Command::Reorder(other_id, Anchor::Before(f.today)))
    );
}

#[test]
fn the_selection_follows_the_moved_task() {
    let (mut f, [one, two, _]) = three();
    select(&mut f.app, two);
    assert_eq!(
        press(&mut f.app, 'J'),
        Some(Command::Reorder(two, Anchor::Before(one)))
    );
    // What the server does before the TUI reloads.
    let mut tasks = f.app.tasks.clone();
    let at = tasks.iter().position(|t| t.id == two).unwrap();
    let moved = tasks.remove(at);
    let before = tasks.iter().position(|t| t.id == one).unwrap();
    tasks.insert(before, moved);
    set_tasks(&mut f.app, tasks);
    f.app.select_moved(two);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(two));
    assert_eq!(
        press(&mut f.app, 'K'),
        Some(Command::Reorder(two, Anchor::After(one)))
    );
}

#[test]
fn a_highlighted_subtask_moves_among_its_siblings() {
    let mut f = fixture();
    let second = task("second subtask", f.nudo, None, Some(f.today));
    let second_id = second.id;
    let mut tasks = f.app.tasks.clone();
    tasks.push(second);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus, Focus::Detail);
    press(&mut f.app, 'j');
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));

    assert_eq!(press(&mut f.app, 'K'), None);
    assert_eq!(
        press(&mut f.app, 'J'),
        Some(Command::Reorder(f.child, Anchor::After(second_id)))
    );

    // The highlight follows it after the move.
    f.app.select_moved(second_id);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(second_id));
    assert_eq!(
        press(&mut f.app, 'K'),
        Some(Command::Reorder(second_id, Anchor::Before(f.child)))
    );
}

#[test]
fn subtasks_move_in_views_that_mix_projects() {
    let mut f = fixture();
    let second = task("second subtask", f.nudo, None, Some(f.today));
    let second_id = second.id;
    let mut tasks = f.app.tasks.clone();
    tasks.push(second);
    set_tasks(&mut f.app, tasks);
    press(&mut f.app, '3');
    assert_eq!(f.app.view, View::All);
    select(&mut f.app, f.child);
    assert_eq!(
        press(&mut f.app, 'J'),
        Some(Command::Reorder(f.child, Anchor::After(second_id)))
    );
}

#[test]
fn overdue_and_upcoming_do_not_move_and_say_why() {
    let mut f = fixture();
    let mut tasks = f.app.tasks.clone();
    tasks.push(task("late two", f.nudo, Some("2026-10-14"), None));
    tasks.push(task("next month", f.nudo, Some("2026-11-24"), None));
    set_tasks(&mut f.app, tasks);

    select(&mut f.app, f.late);
    assert_eq!(press(&mut f.app, 'J'), None);
    let (text, error) = message(&f.app).unwrap();
    assert!(text.contains("Overdue"), "{text}");
    assert!(error);

    f.app.status = None;
    select(&mut f.app, f.later);
    assert_eq!(press(&mut f.app, 'K'), None);
    assert!(message(&f.app).unwrap().0.contains("Upcoming"));
}

#[test]
fn global_views_do_not_reorder_tasks_and_say_why() {
    let mut f = fixture();
    for view in ['1', '2', '3'] {
        press(&mut f.app, view);
        f.app.status = None;
        let id = f.app.rows().iter().find_map(|r| match r {
            Row::Task { id, depth: 0 } => Some(*id),
            _ => None,
        });
        select(&mut f.app, id.unwrap());
        assert_eq!(press(&mut f.app, 'J'), None);
        let (text, error) = message(&f.app).unwrap();
        assert!(text.contains("within a project"), "{text}");
        assert!(error);
    }
}

#[test]
fn completed_tasks_do_not_move() {
    let mut f = fixture_with_recent_work();
    let done = f
        .app
        .tasks
        .iter()
        .find(|t| t.title == "done here today")
        .unwrap()
        .id;
    select(&mut f.app, done);
    assert_eq!(press(&mut f.app, 'J'), None);
    assert!(message(&f.app).unwrap().0.contains("Completed"));
}

#[test]
fn the_keys_are_in_the_help() {
    assert!(crate::tui::keymap::help_rows().any(|(keys, _)| keys == "J K"));
}

#[test]
fn reordering_over_a_server_moves_the_task_and_keeps_it_selected() {
    use nudo_core::model::NewTask;

    use crate::client::tests::nudod;

    let client = nudod();
    let project = client
        .init(&nudo_core::api::ResolveRequest {
            identity: nudo_core::project::ProjectIdentity {
                aliases: Vec::new(),
                key: "/tmp/reorder".into(),
                name: "reorder".into(),
                kind: ProjectKind::Dir,
                root: "/tmp/reorder".into(),
            },
            machine: "laptop".into(),
            create: true,
        })
        .unwrap()
        .project;
    let ids: Vec<Uuid> = ["a", "b", "c"]
        .into_iter()
        .map(|title| {
            client
                .add_task(&NewTask {
                    project_id: project.id,
                    title: title.into(),
                    ..Default::default()
                })
                .unwrap()
                .id
        })
        .collect();

    let mut app = App::new(Some(project.id), day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();
    assert_eq!(titles(&app), ["c", "b", "a"]);
    select(&mut app, ids[2]);
    let command = press(&mut app, 'J').unwrap();
    crate::tui::apply(&client, &mut app, command, |_, _| Ok(None));
    assert_eq!(titles(&app), ["b", "c", "a"]);
    assert_eq!(app.selected_task().map(|t| t.id), Some(ids[2]));
}
