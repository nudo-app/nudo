use super::*;

fn open_move(app: &mut App, id: Uuid) {
    select(app, id);
    assert_eq!(app.handle_key(key(KeyCode::Char('m'))), None);
}

fn targets(app: &App) -> Vec<String> {
    match &app.mode {
        Mode::Pick(picker) => picker
            .matches(app)
            .iter()
            .map(|id| app.project_name(*id).to_string())
            .collect(),
        mode => panic!("not choosing a project: {mode:?}"),
    }
}

#[test]
fn m_offers_the_other_projects_in_sidebar_order() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    assert_eq!(targets(&f.app), ["Inbox", "other"]);
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(f.app.mode, Mode::Normal);
}

#[test]
fn enter_moves_the_task_to_the_chosen_project() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Command::Move(f.late, f.other))
    );
    assert_eq!(f.app.mode, Mode::Normal);
}

#[test]
fn j_and_k_are_typed_into_the_filter() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Char('j')));
    f.app.handle_key(key(KeyCode::Char('k')));
    assert_eq!(targets(&f.app), Vec::<String>::new());
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    f.app.handle_key(key(KeyCode::Backspace));
    f.app.handle_key(key(KeyCode::Backspace));
    f.app.handle_key(key(KeyCode::Char('t')));
    assert_eq!(targets(&f.app), ["other"]);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Command::Move(f.late, f.other))
    );
}

#[test]
fn the_arrows_stop_at_both_ends_of_the_projects() {
    let mut f = fixture();
    let inbox = f.app.inbox().unwrap();
    open_move(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Up));
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Command::Move(f.late, inbox))
    );
}

#[test]
fn a_subtask_does_not_move_alone() {
    let mut f = fixture();
    open_move(&mut f.app, f.child);
    assert_eq!(f.app.mode, Mode::Normal);
    let status = f.app.status.as_ref().unwrap();
    assert!(status.error);
    assert_eq!(status.text, "A subtask moves with its parent");
}

#[test]
fn a_section_header_and_the_sidebar_have_nothing_to_move() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Home));
    f.app.handle_key(key(KeyCode::Char('m')));
    assert_eq!(f.app.mode, Mode::Normal);

    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus, Focus::Sidebar);
    f.app.handle_key(key(KeyCode::Char('m')));
    assert_eq!(f.app.mode, Mode::Normal);
}

#[test]
fn the_open_task_moves_too() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus, Focus::Detail);
    f.app.handle_key(key(KeyCode::Char('m')));
    assert_eq!(targets(&f.app), ["Inbox", "other"]);
}

#[test]
fn the_popup_shows_the_task_and_the_selected_project_in_a_short_window() {
    let mut f = fixture();
    let many: Vec<_> = (0..20)
        .map(|i| project(&format!("project {i:02}"), ProjectKind::Dir))
        .collect();
    edit_projects(&mut f.app, |projects| projects.extend(many));
    open_move(&mut f.app, f.late);
    for _ in 0..21 {
        f.app.handle_key(key(KeyCode::Down));
    }

    let screen = render(&f.app, 80, 12);

    assert!(screen.contains("Move “late one”"), "{screen}");
    assert!(screen.contains("project 19"), "{screen}");
    assert!(!screen.contains("project 09"), "{screen}");
    assert!(screen.contains("enter move · esc cancel"), "{screen}");
}

#[test]
fn a_typed_filter_narrows_where_the_task_goes() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    for c in "oth".chars() {
        f.app.handle_key(key(KeyCode::Char(c)));
    }
    assert_eq!(targets(&f.app), ["other"]);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Command::Move(f.late, f.other))
    );
}
