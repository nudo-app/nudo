use super::*;
use crate::client::tests::nudod;

#[test]
fn adding_over_a_server_closes_the_input_and_selects_the_task() {
    let client = nudod();
    let mut app = App::new(None, day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();

    for title in ["first", "second"] {
        app.handle_key(key(KeyCode::Char('a')));
        type_text(&mut app, title);
        let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
        crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
        assert_eq!(*app.modal(), Modal::None);
        assert_eq!(app.selected_task().map(|t| t.title.as_str()), Some(title));
    }
    assert!(titles(&app).contains(&"first".to_string()));
    assert!(titles(&app).contains(&"second".to_string()));
}

#[test]
fn a_failed_add_over_a_server_reopens_the_prompt_with_the_text() {
    let client = nudod();
    let mut app = App::new(None, day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();
    app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut app, "lost?");
    let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
    let Effect::Add { parent, due, .. } = effect else {
        panic!("{effect:?}");
    };
    // A project the server does not know.
    let effect = Effect::Add {
        project: Some(ProjectId::now_v7()),
        parent,
        title: "lost?".into(),
        due,
        labels: Vec::new(),
    };
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    match app.modal() {
        Modal::Input(input) => {
            assert!(matches!(input.kind, InputKind::Add { parent: None, .. }));
            assert_eq!(input.field.text(), "lost?");
            assert_eq!(input.field.cursor(), 5);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(app.chrome().status().is_some_and(|s| s.error));
}

/// The line of the screen that has `text`.
fn line_of(screen: &str, text: &str) -> usize {
    (screen.lines())
        .position(|l| l.contains(text))
        .unwrap_or_else(|| panic!("no {text} in:\n{screen}"))
}

/// The app in the All view, with a task with no date in each project.
fn all_with_no_date_tasks() -> (Fixture, Vec<Task>) {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task("elsewhere", f.other, None, None));
    set_tasks(&mut f.app, tasks.clone());
    (f, tasks)
}

/// `tasks` with `title`, new in `project`, where the server puts it: last of its project.
fn saved(tasks: &[Task], project: ProjectId, title: &str) -> Vec<Task> {
    let mut tasks = tasks.to_vec();
    let at = tasks.iter().rposition(|t| t.project_id == project).unwrap() + 1;
    tasks.insert(at, task(title, project, None, None));
    tasks
}

#[test]
fn a_shows_the_draft_where_the_task_will_appear() {
    let (mut f, tasks) = all_with_no_date_tasks();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let before = render(&mut f.app, 100, 40);
    let draft = line_of(&before, "brand new");
    // Under the project that comes first in No date: nudo comes after other.
    assert!(line_of(&before, "elsewhere") < draft, "{before}");
    assert!(draft < line_of(&before, "someday"), "{before}");

    // Saved, the task takes the line of the draft.
    f.app.handle_key(key(KeyCode::Esc));
    set_tasks(&mut f.app, saved(&tasks, f.nudo, "brand new"));
    let after = render(&mut f.app, 100, 40);
    assert_eq!(line_of(&after, "brand new"), draft, "{after}");
}

#[test]
fn a_shows_the_draft_in_today_after_the_last_task_of_its_project() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let screen = render(&mut f.app, 100, 40);
    // Today lists "due today" of nudo, then "other today": the draft is in between.
    assert!(
        line_of(&screen, "due today") < line_of(&screen, "brand new"),
        "{screen}"
    );
    assert!(
        line_of(&screen, "brand new") < line_of(&screen, "other today"),
        "{screen}"
    );
}

#[test]
fn an_empty_list_shows_the_draft() {
    let mut f = fixture();
    set_tasks(&mut f.app, Vec::new());
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "first");
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("○ first"), "{screen}");
    assert!(!screen.contains(&fl!("tui-empty-list")), "{screen}");
    // No header comes before the task is saved.
    assert!(!screen.contains("No date"), "{screen}");
}

#[test]
fn the_list_scrolls_to_keep_the_draft_in_sight() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    for n in 0..30 {
        tasks.push(task(
            &format!("overdue {n}"),
            f.nudo,
            Some("2026-10-10"),
            None,
        ));
    }
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let screen = render(&mut f.app, 100, 16);
    assert!(screen.contains("○ brand new"), "{screen}");
    assert!(screen.contains("@tomorrow"), "{screen}");
    // The text cursor is on it.
    let mut terminal = Terminal::new(TestBackend::new(100, 16)).unwrap();
    draw(&mut terminal, &mut f.app);
    let at = terminal.get_cursor_position().unwrap();
    assert_eq!(usize::from(at.y), line_of(&screen, "○ brand new"));
}

#[test]
fn a_live_reload_keeps_the_draft_at_its_anchor() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let first = render(&mut f.app, 100, 40);
    assert!(
        line_of(&first, "brand new") < line_of(&first, "someday"),
        "{first}"
    );
    // Tasks come in above and below it: it stays first of No date.
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task("overdue", f.nudo, Some("2026-10-01"), None));
    tasks.insert(0, task("no date either", f.nudo, None, None));
    set_tasks(&mut f.app, tasks);
    let second = render(&mut f.app, 100, 40);
    assert!(
        line_of(&second, "overdue") < line_of(&second, "brand new"),
        "{second}"
    );
    assert!(
        line_of(&second, "brand new") < line_of(&second, "no date either"),
        "{second}"
    );
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "brand new"));
}

/// Paints the app and gives back the buffer, to read the colors.
fn painted(app: &mut App, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    draw(&mut terminal, app);
    terminal.backend().buffer().clone()
}

#[test]
fn the_draft_dims_what_is_around_it_but_not_itself_nor_the_footer() {
    let mut f = fixture();
    let before = painted(&mut f.app, 100, 30);
    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(!f.app.modal().dims_main());
    assert!(f.app.modal().dims_around_draft());
    let after = painted(&mut f.app, 100, 30);
    // The sidebar and the header are dimmed.
    for (x, y) in [(5, 8), (5, 12), (60, 0)] {
        assert_ne!(after[(x, y)], before[(x, y)], "at {x},{y}");
    }
    // The draft keeps the colors of its buttons, and the footer's band its surface.
    let theme = f.app.chrome().theme();
    let (rect, _) = f.app.frame_map().add_chips[0].clone();
    assert_eq!(after[(rect.x + 1, rect.y)].bg, theme.quiet_pill(true).0);
    assert_eq!(after[(0, 28)].bg, theme.popup());
}

#[test]
fn the_comfortable_draft_has_its_gap() {
    let mut f = fixture();
    f.app.set_density(nudo_core::config::Density::Comfortable);
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let screen = render(&mut f.app, 100, 40);
    let lines: Vec<&str> = screen.lines().collect();
    let draft = line_of(&screen, "brand new");
    // A blank line goes before it, under the header, as before any task.
    assert!(
        lines[draft - 1]
            .replace(['│', '▐', '▌', '█'], "")
            .trim()
            .is_empty(),
        "{screen}"
    );
    // And the rule between siblings, under its buttons, before the task below.
    assert!(lines[draft + 2].contains('╌'), "{screen}");
    assert!(lines[draft + 3].contains("someday"), "{screen}");
}

#[test]
fn a_click_on_the_draft_moves_its_cursor() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let screen = render(&mut f.app, 100, 40);
    let (y, line) = screen
        .lines()
        .enumerate()
        .find(|(_, l)| l.contains("brand new"))
        .unwrap();
    let x = line
        .find("brand")
        .map(|b| line[..b].chars().count())
        .unwrap();
    click(
        &mut f.app,
        (u16::try_from(x + 2).unwrap(), u16::try_from(y).unwrap()),
    );
    match f.app.modal() {
        Modal::Input(input) => assert_eq!(input.field.cursor(), 2),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn a_click_on_the_draft_moves_its_cursor_with_ids_visible() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('i')));
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let screen = render(&mut f.app, 100, 40);
    let (y, line) = screen
        .lines()
        .enumerate()
        .find(|(_, l)| l.contains("brand new"))
        .unwrap();
    assert!(line.contains("○ brand new"), "{screen}");
    let x = line
        .find("brand")
        .map(|b| line[..b].chars().count())
        .unwrap();
    click(
        &mut f.app,
        (u16::try_from(x + 2).unwrap(), u16::try_from(y).unwrap()),
    );
    match f.app.modal() {
        Modal::Input(input) => assert_eq!(input.field.cursor(), 2),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn a_saving_message_leaves_the_draft_in_the_list() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "milk");
    let start = Instant::now();
    f.app.set_work(true, true, start);
    f.app
        .tick(start + Duration::from_millis(1000), day(TODAY), false);
    let shown = render(&mut f.app, 100, 12);
    assert!(shown.contains("○ milk"), "{shown}");
    assert!(shown.contains(&fl!("tui-saving")), "{shown}");
}

/// The fixture on the All view, with `a sibling` and `done sibling` next to its subtask of
/// `due today`, the second completed.
fn all_with_siblings() -> (Fixture, Vec<Task>) {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    let mut tasks = f.app.data().tasks().to_vec();
    let mut done = task("done sibling", f.nudo, None, Some(f.today));
    done.completed_at = Some(crate::tui::tests::fixture::local_noon(TODAY));
    tasks.push(done);
    tasks.push(task("open sibling", f.nudo, None, Some(f.today)));
    set_tasks(&mut f.app, tasks.clone());
    (f, tasks)
}

#[test]
fn a_on_a_subtask_draws_a_sibling_after_the_open_ones_with_the_elbow() {
    let (mut f, _) = all_with_siblings();
    select(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let screen = render(&mut f.app, 100, 40);
    let draft = line_of(&screen, "brand new");
    assert!(line_of(&screen, "open sibling") < draft, "{screen}");
    assert!(draft < line_of(&screen, "done sibling"), "{screen}");
    let lines: Vec<&str> = screen.lines().collect();
    assert!(lines[draft].contains("├──○ brand new"), "{screen}");
    // The open sibling above it is no longer the last one.
    assert!(
        lines[line_of(&screen, "open sibling")].contains("├──"),
        "{screen}"
    );
}

#[test]
fn enter_on_a_sibling_draft_adds_a_subtask_of_the_same_parent_and_project() {
    let (mut f, _) = all_with_siblings();
    select(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    match f.app.handle_key(key(KeyCode::Enter)) {
        Some(Effect::Add {
            project,
            parent,
            title,
            due,
            ..
        }) => {
            assert_eq!(project, Some(f.nudo));
            assert_eq!(parent, Some(f.today));
            assert_eq!(title, "brand new");
            assert_eq!(due, None);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn in_today_a_sibling_is_dated_today() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    let kid = task("today kid", f.nudo, Some(TODAY), Some(f.today));
    let kid_id = kid.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(kid);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, kid_id);
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let screen = render(&mut f.app, 100, 40);
    assert!(screen.contains("╰──○ brand new"), "{screen}");
    match f.app.handle_key(key(KeyCode::Enter)) {
        Some(Effect::Add { parent, due, .. }) => {
            assert_eq!(parent, Some(f.today));
            assert_eq!(due, Some(day(TODAY)));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_on_a_parent_still_adds_a_top_level_task() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(matches!(
        f.app.modal(),
        Modal::Input(i) if matches!(i.kind, InputKind::Add { parent: None, .. })
    ));
}

#[test]
fn a_reload_does_not_close_a_sibling_draft() {
    let (mut f, tasks) = all_with_siblings();
    select(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    set_tasks(&mut f.app, tasks);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "brand new"));
    let screen = render(&mut f.app, 100, 40);
    assert!(screen.contains("brand new"), "{screen}");
}
