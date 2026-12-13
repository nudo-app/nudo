use super::*;

/// The fixture with the focus on the sidebar.
fn in_sidebar() -> Fixture {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    f
}

fn footer(app: &mut App, width: u16) -> String {
    let screen = render(app, width, 24);
    let rows: Vec<_> = without_band_end(&screen)
        .into_iter()
        .rev()
        .take(4)
        .collect();
    rows.into_iter().rev().collect::<Vec<_>>().join("\n")
}

#[test]
fn delete_in_the_sidebar_asks_about_the_project_of_the_view() {
    for code in [KeyCode::Delete, KeyCode::Backspace] {
        let mut f = in_sidebar();
        assert_eq!(
            f.app.handle_key(key(code)),
            Some(Effect::AskDeleteProject {
                id: f.nudo,
                name: "nudo".into()
            })
        );
    }
}

#[test]
fn delete_does_nothing_on_the_smart_views() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Left));
    for view in [View::Today, View::Upcoming, View::All] {
        assert_eq!(f.app.list().view(), view);
        assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);
        assert!(f.app.chrome().status().is_none());
        f.app.handle_key(key(KeyCode::Down));
    }
}

#[test]
fn the_inbox_is_refused_in_the_footer() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('4')));
    f.app.handle_key(key(KeyCode::Left));

    assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);

    let status = f.app.chrome().status().unwrap();
    assert!(status.error);
    assert_eq!(status.text, "The inbox can't be deleted");
}

#[test]
fn delete_still_acts_on_tasks_outside_the_sidebar() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    // A task is asked about once its subtasks are counted on the server.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Delete)),
        Some(Effect::AskDeleteTask {
            id: f.today,
            title: "due today".into()
        })
    );
    assert_eq!(*f.app.modal(), Modal::None);

    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Delete)),
        Some(Effect::AskDeleteTask {
            id: f.today,
            title: "due today".into()
        })
    );
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn a_subtask_is_asked_about_at_once() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));

    // It can't have subtasks of its own: there is nothing to count.
    assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);
    assert_eq!(
        *f.app.modal(),
        Modal::Confirm(asking_task(f.child, "a subtask", 0, 0))
    );
}

#[test]
fn a_subtask_selected_in_the_list_is_asked_about_at_once() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    select(&mut f.app, f.child);
    assert_eq!(f.app.handle_key(key(KeyCode::Backspace)), None);
    assert_eq!(
        *f.app.modal(),
        Modal::Confirm(asking_task(f.child, "a subtask", 0, 0))
    );
}

#[test]
fn y_deletes_the_task_and_n_or_esc_keep_it() {
    let mut f = fixture();
    let asking = asking_task(f.today, "due today", 1, 0);
    f.app.ask(asking.clone());
    assert_eq!(f.app.handle_key(key(KeyCode::Char('x'))), None);
    assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);
    assert_eq!(
        *f.app.modal(),
        Modal::Confirm(asking.clone()),
        "other keys wait"
    );
    for code in [KeyCode::Char('y'), KeyCode::Char('Y')] {
        f.app.ask(asking.clone());
        assert_eq!(f.app.handle_key(key(code)), Some(Effect::Delete(f.today)));
        assert_eq!(*f.app.modal(), Modal::None);
    }

    for code in [KeyCode::Char('n'), KeyCode::Esc] {
        f.app.ask(asking.clone());
        assert_eq!(f.app.handle_key(key(code)), None);
        assert_eq!(*f.app.modal(), Modal::None);
        assert!(f.app.task(f.today).is_some());
    }
}

#[test]
fn esc_on_the_question_leaves_the_detail_open() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Delete));
    assert_eq!(
        *f.app.modal(),
        Modal::Confirm(asking_task(f.child, "a subtask", 0, 0))
    );
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert!(f.app.detail_open());
}

#[test]
fn only_the_keys_that_confirm_deleting_a_task_wait_for_the_writes() {
    let mut f = fixture();
    f.app.ask(asking_task(f.today, "due today", 0, 0));
    for code in [KeyCode::Char('y'), KeyCode::Char('Y')] {
        assert!(f.app.key_may_write(key(code)), "{code:?}");
    }
    for code in [
        KeyCode::Char('n'),
        KeyCode::Esc,
        KeyCode::Char('x'),
        KeyCode::Enter,
        KeyCode::Delete,
    ] {
        assert!(!f.app.key_may_write(key(code)), "{code:?}");
    }
}

#[test]
fn the_task_question_names_it_and_counts_its_subtasks() {
    let mut f = fixture();
    f.app.ask(asking_task(f.today, "Buy milk", 0, 0));
    let alone = footer(&mut f.app, 100);
    assert!(alone.contains("Delete task “Buy milk”? y/n"), "{alone}");
    for (open, completed, subtasks) in [
        (1, 2, "its 3 subtasks (1 open, 2 completed)"),
        (2, 0, "its 2 subtasks (2 open)"),
        (0, 2, "its 2 subtasks (2 completed)"),
        (1, 0, "its 1 subtask (1 open)"),
        (0, 1, "its 1 subtask (1 completed)"),
    ] {
        f.app.ask(asking_task(f.today, "Buy milk", open, completed));
        let question = format!("Delete task “Buy milk” and {subtasks}? y/n");
        let footer = footer(&mut f.app, 100);
        assert!(footer.contains(&question), "{footer}");
    }
}

#[test]
fn a_long_task_title_is_shortened_and_the_answer_stays_in_view() {
    let mut f = fixture();
    for completed in [0, 2] {
        let title = "a very long task title ".repeat(20);
        f.app.ask(asking_task(f.today, &title, 1, completed));
        let footer = footer(&mut f.app, 50);
        assert!(footer.contains('…'), "{footer}");
        assert!(footer.ends_with("y/n"), "{footer}");
    }
}

#[test]
fn deleting_a_project_still_asks() {
    let mut f = in_sidebar();
    f.app.ask(asking_project(f.nudo, "nudo", 2, 1));
    assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);
    assert_eq!(
        *f.app.modal(),
        Modal::Confirm(asking_project(f.nudo, "nudo", 2, 1)),
        "only y deletes"
    );
}

#[test]
fn y_confirms_and_n_or_esc_cancel() {
    let mut f = fixture();
    f.app.ask(asking_project(f.nudo, "nudo", 2, 1));
    assert_eq!(f.app.handle_key(key(KeyCode::Char('x'))), None);
    assert_eq!(
        *f.app.modal(),
        Modal::Confirm(asking_project(f.nudo, "nudo", 2, 1)),
        "other keys wait"
    );
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('y'))),
        Some(Effect::DeleteProject {
            id: f.nudo,
            name: "nudo".into()
        })
    );
    assert_eq!(*f.app.modal(), Modal::None);

    for code in [KeyCode::Char('n'), KeyCode::Esc] {
        f.app.ask(asking_project(f.nudo, "nudo", 2, 1));
        assert_eq!(f.app.handle_key(key(code)), None);
        assert_eq!(*f.app.modal(), Modal::None);
    }
}

#[test]
fn the_question_counts_open_and_completed_tasks() {
    let mut f = fixture();
    for (open, completed, tasks) in [
        (3, 9, "its 12 tasks (3 open, 9 completed)"),
        (2, 0, "its 2 tasks (2 open)"),
        (0, 2, "its 2 tasks (2 completed)"),
        (1, 0, "its 1 task (1 open)"),
        (0, 1, "its 1 task (1 completed)"),
    ] {
        f.app.ask(asking_project(f.nudo, "nudo", open, completed));
        let question = format!("Delete project “nudo” and {tasks}? y/n");
        let footer = footer(&mut f.app, 100);
        assert!(footer.contains(&question), "{footer}");
    }
}

#[test]
fn only_the_keys_that_confirm_the_deletion_wait_for_the_writes() {
    let mut f = fixture();
    f.app.ask(asking_project(f.nudo, "nudo", 1, 0));
    for code in [KeyCode::Char('y'), KeyCode::Char('Y')] {
        assert!(f.app.key_may_write(key(code)), "{code:?}");
    }
    for code in [
        KeyCode::Char('n'),
        KeyCode::Esc,
        KeyCode::Char('x'),
        KeyCode::Enter,
    ] {
        assert!(!f.app.key_may_write(key(code)), "{code:?}");
    }
}

#[test]
fn a_long_name_is_shortened_and_the_answer_stays_in_view() {
    let mut f = fixture();
    let name = "a very long project name ".repeat(20);
    f.app.ask(asking_project(f.nudo, &name, 3, 9));
    let footer = footer(&mut f.app, 50);
    assert!(footer.contains('…'), "{footer}");
    assert!(footer.ends_with("y/n"), "{footer}");
}

#[test]
fn leaving_a_project_goes_to_the_next_view() {
    let mut f = in_sidebar();
    assert_eq!(f.app.list().view(), View::Project(f.nudo));

    f.app.leave_project(f.nudo);

    assert_eq!(f.app.list().view(), View::Project(f.other));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    assert_eq!(f.app.session().home_project(), None);
}

#[test]
fn leaving_the_last_project_goes_to_the_previous_view() {
    let mut f = in_sidebar();
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.list().view(), View::Project(f.other));

    f.app.leave_project(f.other);

    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_eq!(f.app.session().home_project(), Some(f.nudo));
}

#[test]
fn leaving_a_project_not_in_view_stays_on_the_view() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('2')));

    f.app.leave_project(f.other);

    assert_eq!(f.app.list().view(), View::Upcoming);
}

#[test]
fn the_starting_project_is_forgotten_when_another_client_deletes_it() {
    let mut f = fixture();
    let (projects, tasks) = (
        f.app.data().projects().to_vec(),
        f.app.data().tasks().to_vec(),
    );
    let left = projects
        .into_iter()
        .filter(|p| p.project.id != f.nudo)
        .collect();

    f.app.set_data(left, tasks, f.app.data().older().clone());

    assert_eq!(f.app.session().home_project(), None);
    assert_eq!(f.app.list().view(), View::Today);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('0'))), None);
    assert_eq!(f.app.list().view(), View::Today, "0 has nowhere to go");
}

#[test]
fn e_in_the_sidebar_renames_the_project_of_the_view() {
    let mut f = in_sidebar();
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(matches!(
        f.app.modal(),
        Modal::Input(i) if i.kind == InputKind::ProjectName(f.nudo) && i.field.text() == "nudo"
    ));
    type_text(&mut f.app, "2");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::RenameProject(f.nudo, "nudo2".into()))
    );
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.focus(), Focus::Sidebar);
}

#[test]
fn a_project_name_has_its_own_limit() {
    use nudo_core::model::{MAX_PROJECT_NAME_CHARS, MAX_TITLE_CHARS};
    const { assert!(MAX_PROJECT_NAME_CHARS < MAX_TITLE_CHARS) };

    let mut f = in_sidebar();
    f.app.handle_key(key(KeyCode::Char('e')));
    let counter = format!("(4/{MAX_PROJECT_NAME_CHARS}");
    assert!(footer(&mut f.app, 127).contains(&counter));
    f.app.handle_key(ctrl('u'));
    f.app.handle_paste(&"a".repeat(MAX_TITLE_CHARS));
    type_text(&mut f.app, "b");
    let longest = "a".repeat(MAX_PROJECT_NAME_CHARS);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == longest));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::RenameProject(f.nudo, longest))
    );

    // A task title in the same session still counts against its own limit.
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('a')));
    let counter = format!(" 0/{MAX_TITLE_CHARS}  ");
    assert!(footer(&mut f.app, 127).contains(&counter));
}

#[test]
fn renaming_a_project_to_nothing_or_cancelling_sends_nothing() {
    let mut f = in_sidebar();
    f.app.handle_key(key(KeyCode::Char('e')));
    f.app.handle_key(ctrl('u'));
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert_eq!(*f.app.modal(), Modal::None);

    f.app.handle_key(key(KeyCode::Char('e')));
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn e_in_the_sidebar_does_nothing_on_the_smart_views_and_refuses_the_inbox() {
    let mut f = in_sidebar();
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('e')));
    assert_eq!(*f.app.modal(), Modal::None);
    assert!(!footer(&mut f.app, 127).contains("rename"));

    f.app.handle_key(key(KeyCode::Char('4')));
    f.app.handle_key(key(KeyCode::Char('e')));
    assert_eq!(*f.app.modal(), Modal::None);
    assert!(footer(&mut f.app, 127).contains("The inbox can't be renamed"));
}

#[test]
fn e_still_edits_the_task_outside_the_sidebar() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(
        matches!(f.app.modal(), Modal::Input(i) if matches!(i.kind, InputKind::Edit { id, .. } if id == f.today))
    );
}

#[test]
fn the_sidebar_footer_offers_to_rename_the_project() {
    let mut f = in_sidebar();
    assert!(footer(&mut f.app, 127).contains("e rename"));
}

/// The fixture's tasks, as a reload brings them, without these.
fn tasks_without(f: &Fixture, gone: &[TaskId]) -> Vec<Task> {
    let tasks = f
        .app
        .data()
        .tasks()
        .iter()
        .filter(|t| !gone.contains(&t.id));
    tasks.cloned().collect()
}

/// Whether any cell of the screen has the selection's background.
fn selection_drawn(app: &mut App) -> bool {
    let mut terminal = Terminal::new(TestBackend::new(127, 24)).unwrap();
    draw(&mut terminal, app);
    let bg = app.chrome().theme().selection_bg();
    let buffer = terminal.backend().buffer();
    // Right of the sidebar, which marks its current view the same way, and below the list's
    // top edge, whose written buttons have that background too.
    let area = buffer.area;
    (view::SIDEBAR_WIDTH..area.width).any(|x| (3..area.height).any(|y| buffer[(x, y)].bg == bg))
}

/// `due today` open in the detail and deleted, with its subtask.
fn open_task_deleted() -> Fixture {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert!(selection_drawn(&mut f.app));
    let tasks = tasks_without(&f, &[f.today, f.child]);
    set_tasks(&mut f.app, tasks);
    f
}

#[test]
fn deleting_the_open_task_leaves_the_list_with_nothing_selected() {
    let mut f = open_task_deleted();
    assert!(!f.app.detail_open());
    assert_eq!(f.app.focus(), Focus::List);
    assert!(f.app.selected_task().is_none());
    assert!(!f.app.has_selection());
    assert!(!selection_drawn(&mut f.app));
    for code in [
        KeyCode::Char('x'),
        KeyCode::Delete,
        KeyCode::Enter,
        KeyCode::Right,
    ] {
        assert_eq!(f.app.handle_key(key(code)), None, "{code:?}");
        assert!(!f.app.detail_open(), "{code:?}");
        assert!(!f.app.has_selection(), "{code:?}");
    }
}

#[test]
fn down_selects_the_task_that_took_the_deleted_ones_place() {
    let mut f = open_task_deleted();
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.later));
    assert!(selection_drawn(&mut f.app));
    assert!(!f.app.detail_open());

    let mut f = open_task_deleted();
    let at = f.app.list().selected();
    f.app.handle_key(key(KeyCode::Up));
    assert!(f.app.has_selection());
    assert_eq!(f.app.list().selected(), at - 1);
}

#[test]
fn a_deleted_subtask_goes_back_to_its_parent_when_the_view_lists_it() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    select(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));

    let tasks = tasks_without(&f, &[f.child]);
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert!(f.app.detail_subtask().is_none());
}

#[test]
fn a_deleted_subtask_closes_when_the_view_does_not_list_its_parent() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "subtask");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["a subtask"]);
    select(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert!(f.app.parent_in_view().is_none());

    let tasks = tasks_without(&f, &[f.child]);
    set_tasks(&mut f.app, tasks);
    assert!(!f.app.detail_open());
    assert!(!f.app.has_selection());
}

#[test]
fn undo_brings_the_deleted_task_back_selected() {
    let mut f = fixture();
    let tasks = f.app.data().tasks().to_vec();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let without = tasks_without(&f, &[f.today, f.child]);
    set_tasks(&mut f.app, without);
    assert!(!f.app.has_selection());

    // The reload after the undo brings it back, then the task is selected.
    set_tasks(&mut f.app, tasks);
    f.app.select_added(f.today);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
    assert!(selection_drawn(&mut f.app));
}

#[test]
fn with_the_detail_closed_a_deleted_task_leaves_the_next_one_selected() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    let tasks = tasks_without(&f, &[f.later]);
    set_tasks(&mut f.app, tasks);
    assert!(f.app.has_selection());
    assert_eq!(f.app.selected_task().unwrap().title, "someday");
}

#[test]
fn a_task_that_only_left_the_view_still_moves_the_detail_on() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Right));
    let mut tasks = f.app.data().tasks().to_vec();
    let later = tasks.iter_mut().find(|t| t.id == f.later).unwrap();
    later.project_id = f.other;
    set_tasks(&mut f.app, tasks);
    assert!(f.app.has_selection());
    assert_eq!(f.app.open_task().unwrap().title, "someday");
}

#[test]
fn changing_view_or_clicking_a_row_shows_the_selection_again() {
    let mut f = open_task_deleted();
    f.app.handle_key(key(KeyCode::Char('3')));
    assert!(f.app.has_selection());
    assert!(f.app.selected_task().is_some());

    let mut f = open_task_deleted();
    let screen = render(&mut f.app, 127, 24);
    click(&mut f.app, spot(&screen, "someday"));
    assert_eq!(f.app.selected_task().unwrap().title, "someday");
    assert!(selection_drawn(&mut f.app));
}
