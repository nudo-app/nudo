use super::*;

fn asking(id: Uuid, open: u64, completed: u64) -> Mode {
    Mode::ConfirmDeleteProject {
        id,
        name: "nudo".into(),
        open,
        completed,
    }
}

/// The fixture with the focus on the sidebar.
fn in_sidebar() -> Fixture {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus, Focus::Sidebar);
    f
}

fn footer(app: &App, width: u16) -> String {
    let screen = render(app, width, 24);
    let rows: Vec<_> = screen.lines().rev().take(4).collect();
    rows.into_iter().rev().collect::<Vec<_>>().join("\n")
}

#[test]
fn delete_in_the_sidebar_asks_about_the_project_of_the_view() {
    for code in [KeyCode::Delete, KeyCode::Backspace] {
        let mut f = in_sidebar();
        assert_eq!(
            f.app.handle_key(key(code)),
            Some(Command::AskDeleteProject(f.nudo))
        );
    }
}

#[test]
fn delete_does_nothing_on_the_smart_views() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Left));
    for view in [View::Today, View::Upcoming, View::All] {
        assert_eq!(f.app.view, view);
        assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);
        assert!(f.app.status.is_none());
        f.app.handle_key(key(KeyCode::Down));
    }
}

#[test]
fn the_inbox_is_refused_in_the_footer() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('4')));
    f.app.handle_key(key(KeyCode::Left));

    assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);

    let status = f.app.status.as_ref().unwrap();
    assert!(status.error);
    assert_eq!(status.text, "The inbox can't be deleted");
}

#[test]
fn delete_still_acts_on_tasks_outside_the_sidebar() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    // A task is deleted straight away: `u` brings it back.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Delete)),
        Some(Command::Delete(f.today))
    );
    assert_eq!(f.app.mode, Mode::Normal);

    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus, Focus::Detail);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Delete)),
        Some(Command::Delete(f.today))
    );
    assert_eq!(f.app.mode, Mode::Normal);
}

#[test]
fn deleting_a_project_still_asks() {
    let mut f = in_sidebar();
    f.app.mode = asking(f.nudo, 2, 1);
    assert_eq!(f.app.handle_key(key(KeyCode::Delete)), None);
    assert_eq!(f.app.mode, asking(f.nudo, 2, 1), "only y deletes");
}

#[test]
fn y_confirms_and_n_or_esc_cancel() {
    let mut f = fixture();
    f.app.mode = asking(f.nudo, 2, 1);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('x'))), None);
    assert_eq!(f.app.mode, asking(f.nudo, 2, 1), "other keys wait");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('y'))),
        Some(Command::DeleteProject(f.nudo))
    );
    assert_eq!(f.app.mode, Mode::Normal);

    for code in [KeyCode::Char('n'), KeyCode::Esc] {
        f.app.mode = asking(f.nudo, 2, 1);
        assert_eq!(f.app.handle_key(key(code)), None);
        assert_eq!(f.app.mode, Mode::Normal);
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
        f.app.mode = asking(f.nudo, open, completed);
        let question = format!("Delete project “nudo” and {tasks}? y/n");
        let footer = footer(&f.app, 100);
        assert!(footer.contains(&question), "{footer}");
    }
}

#[test]
fn only_the_keys_that_confirm_the_deletion_wait_for_the_writes() {
    let mut f = fixture();
    f.app.mode = asking(f.nudo, 1, 0);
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
    f.app.mode = Mode::ConfirmDeleteProject {
        id: f.nudo,
        name: "a very long project name ".repeat(20),
        open: 3,
        completed: 9,
    };
    let footer = footer(&f.app, 50);
    assert!(footer.contains('…'), "{footer}");
    assert!(footer.ends_with("y/n"), "{footer}");
}

#[test]
fn leaving_a_project_goes_to_the_next_view() {
    let mut f = in_sidebar();
    f.app.view = View::Project(f.nudo);

    f.app.leave_project(f.nudo);

    assert_eq!(f.app.view, View::Project(f.other));
    assert_eq!(f.app.focus, Focus::Sidebar);
    assert_eq!(f.app.home_project, None);
}

#[test]
fn leaving_the_last_project_goes_to_the_previous_view() {
    let mut f = in_sidebar();
    f.app.view = View::Project(f.other);

    f.app.leave_project(f.other);

    assert_eq!(f.app.view, View::Project(f.nudo));
    assert_eq!(f.app.home_project, Some(f.nudo));
}

#[test]
fn leaving_a_project_not_in_view_stays_on_the_view() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('2')));

    f.app.leave_project(f.other);

    assert_eq!(f.app.view, View::Upcoming);
}

#[test]
fn the_starting_project_is_forgotten_when_another_client_deletes_it() {
    let mut f = fixture();
    let (projects, tasks) = (f.app.projects.clone(), f.app.tasks.clone());
    let left = projects
        .into_iter()
        .filter(|p| p.project.id != f.nudo)
        .collect();

    f.app.set_data(left, tasks);

    assert_eq!(f.app.home_project, None);
    assert_eq!(f.app.view, View::Today);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('0'))), None);
    assert_eq!(f.app.view, View::Today, "0 has nowhere to go");
}

#[test]
fn e_in_the_sidebar_renames_the_project_of_the_view() {
    let mut f = in_sidebar();
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(matches!(
        &f.app.mode,
        Mode::Input(i) if i.kind == InputKind::ProjectName(f.nudo) && i.text == "nudo"
    ));
    type_text(&mut f.app, "2");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Command::RenameProject(f.nudo, "nudo2".into()))
    );
    assert_eq!(f.app.mode, Mode::Normal);
    assert_eq!(f.app.focus, Focus::Sidebar);
}

#[test]
fn renaming_a_project_to_nothing_or_cancelling_sends_nothing() {
    let mut f = in_sidebar();
    f.app.handle_key(key(KeyCode::Char('e')));
    f.app.handle_key(ctrl('u'));
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert_eq!(f.app.mode, Mode::Normal);

    f.app.handle_key(key(KeyCode::Char('e')));
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(f.app.mode, Mode::Normal);
}

#[test]
fn e_in_the_sidebar_does_nothing_on_the_smart_views_and_refuses_the_inbox() {
    let mut f = in_sidebar();
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('e')));
    assert_eq!(f.app.mode, Mode::Normal);
    assert!(!footer(&f.app, 120).contains("rename"));

    f.app.handle_key(key(KeyCode::Char('4')));
    f.app.handle_key(key(KeyCode::Char('e')));
    assert_eq!(f.app.mode, Mode::Normal);
    assert!(footer(&f.app, 120).contains("The inbox can't be renamed"));
}

#[test]
fn e_still_edits_the_task_outside_the_sidebar() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(matches!(&f.app.mode, Mode::Input(i) if i.kind == InputKind::Title(f.today)));
}

#[test]
fn the_sidebar_footer_offers_to_rename_the_project() {
    let f = in_sidebar();
    assert!(footer(&f.app, 120).contains("e rename"));
}
