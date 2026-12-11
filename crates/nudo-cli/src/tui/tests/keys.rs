use super::*;

#[test]
fn starts_on_the_home_project_with_dated_sections() {
    let f = fixture();
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_eq!(
        sections(&f.app),
        [
            (SectionKey::Overdue, 1),
            (SectionKey::Today, 2),
            (SectionKey::Upcoming, 1),
            (SectionKey::NoDate, 1),
        ]
    );
    // The subtask follows its parent, whatever its own date.
    assert_eq!(
        titles(&f.app),
        [
            "late one",
            "due today",
            "  a subtask",
            "next week",
            "someday"
        ]
    );
}

#[test]
fn today_mixes_projects_and_includes_overdue() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    assert_eq!(f.app.list().view(), View::Today);
    assert_eq!(titles(&f.app), ["late one", "due today", "other today"]);
    assert_eq!(f.app.view_count(View::Today), 3);
}

#[test]
fn upcoming_groups_by_date_soonest_first() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('2')));
    let names: Vec<String> = f
        .app
        .rows()
        .iter()
        .filter_map(|r| match r {
            Row::Section { title, .. } => Some(title.clone()),
            Row::Task { .. } => None,
        })
        .collect();
    assert_eq!(names, ["Tomorrow", "Sat 24 Oct"]);
}

#[test]
fn tab_cycles_through_views() {
    let mut f = fixture();
    let views = f.app.views();
    // Smart views, then the inbox first, then projects in the server's order.
    assert_eq!(views[..3], [View::Today, View::Upcoming, View::All]);
    assert_eq!(f.app.view_title(views[3]), "Inbox");
    assert_eq!(views[4], View::Project(f.nudo));
    assert_eq!(views[5], View::Project(f.other));

    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(f.app.list().view(), View::Project(f.other));
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(f.app.list().view(), View::Today);
    f.app.handle_key(key(KeyCode::BackTab));
    assert_eq!(f.app.list().view(), View::Project(f.other));
    f.app.handle_key(key(KeyCode::Char('0')));
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn views_keep_the_server_order_with_the_inbox_first() {
    let mut f = fixture();
    edit_projects(&mut f.app, |projects| {
        *projects = vec![
            project("b", ProjectKind::Dir),
            project("a", ProjectKind::Dir),
            project("Inbox", ProjectKind::Inbox),
        ];
    });
    let id = |i: usize| f.app.data().projects()[i].project.id;
    let (b_id, a_id, inbox) = (id(0), id(1), id(2));
    assert_eq!(
        f.app.views()[3..],
        [
            View::Project(inbox),
            View::Project(b_id),
            View::Project(a_id)
        ]
    );
}

#[test]
fn sections_fold() {
    let mut f = fixture();
    // Selection starts on a task, not on a header.
    assert!(f.app.selected_task().is_some());
    f.app.handle_key(key(KeyCode::Home)); // the Overdue header
    f.app.handle_key(key(KeyCode::Char(' ')));
    assert!(!titles(&f.app).contains(&"late one".to_string()));
    f.app.handle_key(key(KeyCode::Char(' ')));
    assert!(titles(&f.app).contains(&"late one".to_string()));
}

#[test]
fn x_toggles_done_and_right_opens_detail() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('x'))),
        Some(Effect::set_done(&f.app, f.today, true))
    );
    f.app.handle_key(key(KeyCode::Right));
    assert!(f.app.detail_open());
    f.app.handle_key(key(KeyCode::Esc));
    assert!(!f.app.detail_open());
}

#[test]
fn i_shows_and_hides_the_short_ids() {
    let mut f = fixture();
    assert!(!f.app.chrome().ids(), "hidden to begin with");
    f.app.handle_key(key(KeyCode::Char('i')));
    assert!(f.app.chrome().ids());
    f.app.handle_key(key(KeyCode::Char('i')));
    assert!(!f.app.chrome().ids());
}

#[test]
fn removed_keys_do_nothing() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    let selected = f.app.list().selected();
    for c in ['J', 'K', 'G', 'X'] {
        assert_eq!(f.app.handle_key(key(KeyCode::Char(c))), None, "{c}");
        assert_eq!(*f.app.modal(), Modal::None, "{c}");
        assert_eq!(f.app.list().selected(), selected, "{c}");
        assert_eq!(f.app.focus(), Focus::List, "{c}");
    }

    f.app.handle_key(key(KeyCode::Home)); // the Overdue header
    f.app.handle_key(key(KeyCode::Enter));
    assert!(
        titles(&f.app).contains(&"late one".to_string()),
        "enter does not fold a section"
    );
    f.app.handle_key(key(KeyCode::Char('x')));
    assert!(
        titles(&f.app).contains(&"late one".to_string()),
        "x does not fold a section"
    );
}

#[test]
fn enter_opens_the_selected_task_like_right() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Enter));
    assert!(f.app.detail_open());
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

#[test]
fn space_folds_a_parent_and_does_nothing_on_a_task_without_subtasks_or_a_subtask() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Char(' ')));
    assert!(f.app.list().folded().contains(&f.today));
    for task in [f.late, f.child] {
        select(&mut f.app, task);
        let rows = f.app.rows().to_vec();
        assert_eq!(f.app.handle_key(key(KeyCode::Char(' '))), None);
        assert_eq!(f.app.rows(), rows);
    }
}

#[test]
fn j_and_k_reorder_and_only_the_arrows_move() {
    use crate::tui::shared::keymap::{Action, action};
    assert_eq!(action(key(KeyCode::Down)), Some(Action::MoveDown));
    assert_eq!(action(key(KeyCode::Up)), Some(Action::MoveUp));
    assert_eq!(action(key(KeyCode::Char('j'))), Some(Action::ReorderDown));
    assert_eq!(action(key(KeyCode::Char('k'))), Some(Action::ReorderUp));
    assert_eq!(action(key(KeyCode::Char('J'))), None);
    assert_eq!(action(key(KeyCode::Char('K'))), None);
}

#[test]
fn the_arrows_move_in_the_list_and_the_open_task() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    let selected = f.app.list().selected();
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.list().selected(), selected + 1);
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(f.app.list().selected(), selected);

    // The open task: they go through its subtasks.
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.list().selected(), selected);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(f.app.detail_subtask(), None);
}

#[test]
fn enter_in_the_sidebar_goes_back_to_the_list_without_opening_a_task() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.focus(), Focus::List);
    assert!(!f.app.detail_open());
}

#[test]
fn the_arrows_change_the_view_in_the_sidebar() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    let start = f.app.list().view();
    f.app.handle_key(key(KeyCode::Up));
    assert_ne!(f.app.list().view(), start);
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.list().view(), start);
}

#[test]
fn home_and_end_go_to_the_top_and_the_bottom() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::End));
    assert_eq!(f.app.list().selected(), f.app.rows().len() - 1);
    f.app.handle_key(key(KeyCode::Home));
    assert_eq!(f.app.list().selected(), 0);
}

#[test]
fn search_shows_what_the_server_found_until_esc() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "TODÁY");
    found(&mut f.app, &["due today", "other today"]);
    assert_eq!(titles(&f.app), ["due today", "other today"]);
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.search().filter(), "TODÁY", "enter keeps the filter");
    f.app.handle_key(key(KeyCode::Esc));
    assert!(f.app.search().filter().is_empty(), "esc clears it");
}

#[test]
fn arrows_move_through_search_results_while_typing() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "today");
    let first = f.app.list().selected();
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.list().selected(), first + 1);
    assert!(matches!(f.app.modal(), Modal::Input(_)), "still typing");
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(
        f.app.list().selected(),
        first + 1,
        "moving the cursor keeps the selection"
    );
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(f.app.list().selected(), first);
    type_text(&mut f.app, " ");
    assert_eq!(
        f.app.search().filter(),
        "toda y",
        "typing still edits the search"
    );
}

#[test]
fn typing_a_search_selects_the_first_matching_task() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "today");
    let before = f.app.list().selected();
    found(&mut f.app, &["due today", "other today"]);
    assert_ne!(f.app.list().selected(), before, "once the results are in");
    assert_eq!(titles(&f.app), ["due today", "other today"]);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
}

#[test]
fn reload_keeps_the_selection() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    let projects = f.app.data().projects().to_vec();
    let mut tasks = f.app.data().tasks().to_vec();
    // A new overdue task shifts rows above the selection.
    tasks.push(task("new and late", f.nudo, Some("2026-10-01"), None));
    f.app
        .set_data(projects, tasks, f.app.data().older().clone());
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.later));
}

#[test]
fn reload_keeps_a_selected_section_header() {
    let mut f = fixture();
    f.select_header(SectionKey::NoDate);
    let projects = f.app.data().projects().to_vec();
    let mut tasks = f.app.data().tasks().to_vec();
    // A new overdue task shifts rows above the selection.
    tasks.push(task("new and late", f.nudo, Some("2026-10-01"), None));
    f.app
        .set_data(projects, tasks, f.app.data().older().clone());
    assert!(matches!(
        f.app.rows()[f.app.list().selected()],
        Row::Section {
            key: SectionKey::NoDate,
            ..
        }
    ));
}

#[test]
fn folding_a_section_keeps_its_header_selected() {
    let mut f = fixture();
    f.select_header(SectionKey::Today);
    f.app.handle_key(key(KeyCode::Char(' ')));
    assert!(matches!(
        f.app.rows()[f.app.list().selected()],
        Row::Section {
            key: SectionKey::Today,
            collapsed: true,
            ..
        }
    ));
}

#[test]
fn changing_today_moves_tasks_between_sections() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    assert_eq!(selected_section(&f.app), Some(SectionKey::Today));
    f.app.set_today(day("2026-10-20"));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
    assert_eq!(selected_section(&f.app), Some(SectionKey::Overdue));
}

#[test]
fn n_on_multi_line_notes_goes_to_the_editor_and_capital_n_always_does() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    // N skips the inline input whatever the notes are.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('N'))),
        Some(Effect::EditInEditor(InEditor::Notes(f.later)))
    );
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('n'))), None);
    assert!(matches!(f.app.modal(), Modal::Input(_)));
    f.app.handle_key(key(KeyCode::Esc));

    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.later).unwrap().notes_md = "one\ntwo".into();
    set_tasks(&mut f.app, tasks);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('n'))),
        Some(Effect::EditInEditor(InEditor::Notes(f.later)))
    );
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('N'))),
        Some(Effect::EditInEditor(InEditor::Notes(f.later)))
    );
}

#[test]
fn both_notes_keys_act_on_the_highlighted_subtask() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('N'))),
        Some(Effect::EditInEditor(InEditor::Notes(f.child)))
    );
    assert_eq!(f.app.handle_key(key(KeyCode::Char('n'))), None);
    match f.app.modal() {
        Modal::Input(input) => assert_eq!(input.kind, InputKind::Notes(f.child)),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn question_mark_h_and_ctrl_p_open_the_help_and_p_the_dashboard() {
    use ratatui::crossterm::event::KeyModifiers;

    use crate::tui::shared::keymap::{Action, action};
    assert_eq!(action(key(KeyCode::Char('?'))), Some(Action::Help));
    assert_eq!(action(key(KeyCode::Char('h'))), Some(Action::Help));
    let ctrl_p = KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL);
    assert_eq!(action(ctrl_p), Some(Action::Help));
    assert_eq!(action(key(KeyCode::Char('p'))), Some(Action::Dashboard));

    let mut f = fixture();
    f.app.handle_key(ctrl_p);
    assert!(matches!(f.app.modal(), Modal::Help(_)), "ctrl+p opens it");
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Char('h')));
    assert!(matches!(f.app.modal(), Modal::Help(_)), "h opens it");
}
