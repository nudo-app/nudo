use super::*;

#[test]
fn starts_on_the_home_project_with_dated_sections() {
    let f = fixture();
    assert_eq!(f.app.view, View::Project(f.nudo));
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
    assert_eq!(f.app.view, View::Today);
    assert_eq!(titles(&f.app), ["late one", "due today", "other today"]);
    assert_eq!(f.app.view_count(View::Today), 3);
}

#[test]
fn upcoming_groups_by_date() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('2')));
    let names: Vec<String> = f
        .app
        .rows()
        .iter()
        .filter_map(|r| match r {
            Row::Section { title, .. } => Some(title.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(names, ["Tomorrow", "Sat 24 Oct"]);
}

#[test]
fn tab_cycles_through_views() {
    let mut f = fixture();
    let views = f.app.views();
    // Smart views, then the inbox first, then projects by name.
    assert_eq!(views[..3], [View::Today, View::Upcoming, View::All]);
    assert_eq!(f.app.view_title(views[3]), "Inbox");
    assert_eq!(views[4], View::Project(f.nudo));
    assert_eq!(views[5], View::Project(f.other));

    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(f.app.view, View::Project(f.other));
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(f.app.view, View::Today);
    f.app.handle_key(key(KeyCode::BackTab));
    assert_eq!(f.app.view, View::Project(f.other));
    f.app.handle_key(key(KeyCode::Char('0')));
    assert_eq!(f.app.view, View::Project(f.nudo));
}

#[test]
fn sections_fold() {
    let mut f = fixture();
    // Selection starts on a task, not on a header.
    assert!(f.app.selected_task().is_some());
    f.app.selected = 0; // the Overdue header
    f.app.handle_key(key(KeyCode::Enter));
    assert!(!titles(&f.app).contains(&"late one".to_string()));
    f.app.handle_key(key(KeyCode::Char(' ')));
    assert!(titles(&f.app).contains(&"late one".to_string()));
}

#[test]
fn x_toggles_done_and_enter_opens_detail() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('x'))),
        Some(Command::SetDone(f.today, true))
    );
    f.app.handle_key(key(KeyCode::Enter));
    assert!(f.app.detail_open());
    f.app.handle_key(key(KeyCode::Esc));
    assert!(!f.app.detail_open());
}

#[test]
fn search_filters_as_you_type_ignoring_accents() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "TODÁY");
    assert_eq!(titles(&f.app), ["due today", "other today"]);
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.filter, "TODÁY", "enter keeps the filter");
    f.app.handle_key(key(KeyCode::Esc));
    assert!(f.app.filter.is_empty(), "esc clears it");
}

#[test]
fn arrows_move_through_search_results_while_typing() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "today");
    let first = f.app.selected;
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.selected, first + 1);
    assert!(matches!(f.app.mode, Mode::Input(_)), "still typing");
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(
        f.app.selected,
        first + 1,
        "moving the cursor keeps the selection"
    );
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(f.app.selected, first);
    type_text(&mut f.app, " ");
    assert_eq!(f.app.filter, "toda y", "typing still edits the search");
}

#[test]
fn typing_a_search_selects_the_first_matching_task() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "today");
    assert_eq!(titles(&f.app), ["due today", "other today"]);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
}

#[test]
fn reload_keeps_the_selection() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    let projects = f.app.projects.clone();
    let mut tasks = f.app.tasks.clone();
    // A new overdue task shifts rows above the selection.
    tasks.push(task("new and late", f.nudo, Some("2026-10-01"), None));
    f.app.set_data(projects, tasks);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.later));
}

#[test]
fn reload_keeps_a_selected_section_header() {
    let mut f = fixture();
    f.app.selected = f
        .app
        .rows()
        .iter()
        .position(|r| {
            matches!(
                r,
                Row::Section {
                    key: SectionKey::NoDate,
                    ..
                }
            )
        })
        .unwrap();
    let projects = f.app.projects.clone();
    let mut tasks = f.app.tasks.clone();
    // A new overdue task shifts rows above the selection.
    tasks.push(task("new and late", f.nudo, Some("2026-10-01"), None));
    f.app.set_data(projects, tasks);
    assert!(matches!(
        f.app.rows()[f.app.selected],
        Row::Section {
            key: SectionKey::NoDate,
            ..
        }
    ));
}

#[test]
fn folding_a_section_keeps_its_header_selected() {
    let mut f = fixture();
    f.app.selected = f
        .app
        .rows()
        .iter()
        .position(|r| {
            matches!(
                r,
                Row::Section {
                    key: SectionKey::Today,
                    ..
                }
            )
        })
        .unwrap();
    f.app.handle_key(key(KeyCode::Enter));
    assert!(matches!(
        f.app.rows()[f.app.selected],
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
