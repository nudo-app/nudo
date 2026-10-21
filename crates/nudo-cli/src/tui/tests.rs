//! TUI logic and rendering, without a terminal or a server.

use chrono::{NaiveDate, Utc};
use nudo_core::model::{Project, ProjectKind, ProjectSummary, Task, TaskCount};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use uuid::Uuid;

use super::app::{App, Command, Done, InputKind, Live, Mode, Row, SectionKey, View};
use super::ui;

const TODAY: &str = "2026-10-19";

fn day(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

fn project(name: &str, kind: ProjectKind) -> ProjectSummary {
    ProjectSummary {
        project: Project {
            id: Uuid::now_v7(),
            key: name.into(),
            name: name.into(),
            kind,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            archived_at: None,
        },
        open_tasks: 0,
    }
}

fn task(title: &str, project: Uuid, due: Option<&str>, parent: Option<Uuid>) -> Task {
    Task {
        id: Uuid::now_v7(),
        project_id: project,
        parent_id: parent,
        title: title.into(),
        notes_md: String::new(),
        due_date: due.map(day),
        completed_at: None,
        position: 1.0,
        created_at: Utc::now(),
        updated_at: Utc::now(),
        deleted_at: None,
    }
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        assert_eq!(app.handle_key(key(KeyCode::Char(c))), None);
    }
}

/// An app with a project `nudo` (the starting one), another project and the inbox.
struct Fixture {
    app: App,
    nudo: Uuid,
    other: Uuid,
    late: Uuid,
    today: Uuid,
    child: Uuid,
    later: Uuid,
}

fn fixture() -> Fixture {
    let nudo = project("nudo", ProjectKind::Git);
    let other = project("other", ProjectKind::Git);
    let inbox = project("Inbox", ProjectKind::Inbox);
    let (n, o) = (nudo.project.id, other.project.id);

    let late = task("late one", n, Some("2026-10-15"), None);
    let today = task("due today", n, Some(TODAY), None);
    let child = task("a subtask", n, None, Some(today.id));
    let later = task("next week", n, Some("2026-10-24"), None);
    let someday = task("someday", n, None, None);
    let mut done = task("finished", n, None, None);
    done.completed_at = Some(local_noon("2026-10-01"));
    let elsewhere = task("other today", o, Some(TODAY), None);
    let tomorrow = task("tomorrow thing", o, Some("2026-10-20"), None);

    let ids = (late.id, today.id, child.id, later.id);
    let mut app = App::new(Some(n), day(TODAY), "host:7878".into());
    app.projects = vec![nudo, other, inbox];
    set_tasks(
        &mut app,
        vec![
            late, today, child, later, someday, done, elsewhere, tomorrow,
        ],
    );
    Fixture {
        app,
        nudo: n,
        other: o,
        late: ids.0,
        today: ids.1,
        child: ids.2,
        later: ids.3,
    }
}

/// Replaces the tasks and counts the older completed ones, as the server would.
fn set_tasks(app: &mut App, tasks: Vec<Task>) {
    let yesterday = app.yesterday();
    let mut older = TaskCount::default();
    for t in &tasks {
        if let Some(at) = t.completed_at
            && at.with_timezone(&chrono::Local).date_naive() < yesterday
        {
            older.total += 1;
            *older.by_project.entry(t.project_id).or_default() += 1;
        }
    }
    app.older = older;
    app.set_data(app.projects.clone(), tasks);
}

fn sections(app: &App) -> Vec<(SectionKey, usize)> {
    app.rows()
        .into_iter()
        .filter_map(|r| match r {
            Row::Section { key, count, .. } => Some((key, count)),
            _ => None,
        })
        .collect()
}

fn titles(app: &App) -> Vec<String> {
    app.rows()
        .into_iter()
        .filter_map(|r| match r {
            Row::Task { id, depth } => Some(format!(
                "{}{}",
                "  ".repeat(depth.into()),
                app.task(id).unwrap().title
            )),
            _ => None,
        })
        .collect()
}

fn select(app: &mut App, id: Uuid) {
    app.select_task(id);
    assert_eq!(app.selected_task().map(|t| t.id), Some(id));
}

fn render(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|f| ui::draw(f, app)).unwrap();
    let buffer = terminal.backend().buffer().clone();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol().to_string())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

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
fn completed_tasks_show_on_request() {
    let mut f = fixture();
    assert!(
        !sections(&f.app)
            .iter()
            .any(|(k, _)| *k == SectionKey::Completed)
    );
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Command::Reload)
    );
    assert_eq!(f.app.done, Done::All);
    assert_eq!(sections(&f.app).last(), Some(&(SectionKey::Completed, 1)));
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
        .into_iter()
        .filter_map(|r| match r {
            Row::Section { title, .. } => Some(title),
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
    assert!(f.app.detail);
    f.app.handle_key(key(KeyCode::Esc));
    assert!(!f.app.detail);
}

#[test]
fn moving_in_an_open_task_scrolls_it_and_keeps_the_selection() {
    let mut f = fixture();
    let mut tasks = f.app.tasks.clone();
    let notes: Vec<String> = (1..=30).map(|i| format!("line {i}")).collect();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n");
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Enter));
    let selected = f.app.selected;

    assert!(!render(&f.app, 120, 20).contains("line 30"));
    for _ in 0..5 {
        f.app.handle_key(key(KeyCode::Down));
    }
    assert_eq!(f.app.selected, selected);
    let screen = render(&f.app, 120, 20);
    assert!(
        !screen.contains("│ ○ due today"),
        "scrolled past the title: {screen}"
    );

    f.app.handle_key(key(KeyCode::Char('G')));
    let screen = render(&f.app, 120, 20);
    assert!(screen.contains("line 30"), "{screen}");
    // Scrolling past the end is capped, so one step up moves at once.
    f.app.handle_key(key(KeyCode::Up));
    assert!(!render(&f.app, 120, 20).contains("line 30"));
    assert_eq!(f.app.selected, selected);

    // Closed, the arrows move through the list again.
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Down));
    assert_ne!(f.app.selected, selected);
}

#[test]
fn arrows_in_an_open_task_go_through_its_subtasks() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Enter));
    let selected = f.app.selected;
    let screen = render(&f.app, 120, 20);
    assert!(screen.contains("Subtasks  0/1"), "{screen}");

    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.selected, selected);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    // Keys act on the highlighted subtask.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('x'))),
        Some(Command::SetDone(f.child, true))
    );
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(matches!(&f.app.mode, Mode::Input(i) if i.kind == InputKind::Title(f.child)));
    f.app.handle_key(key(KeyCode::Esc));

    // Up goes back to the task itself.
    f.app.handle_key(key(KeyCode::Char('k')));
    assert_eq!(f.app.detail_subtask(), None);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('x'))),
        Some(Command::SetDone(f.today, true))
    );

    // ⏎ opens the highlighted subtask.
    f.app.handle_key(key(KeyCode::Char('j')));
    f.app.handle_key(key(KeyCode::Enter));
    assert!(f.app.detail);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.child));
}

#[test]
fn completed_subtasks_go_last_the_most_recent_first() {
    let mut f = fixture();
    let mut tasks = f.app.tasks.clone();
    let mut first = task("done first", f.nudo, None, Some(f.today));
    first.completed_at = Some(local_noon("2026-10-17"));
    let mut second = task("done second", f.nudo, None, Some(f.today));
    second.completed_at = Some(local_noon("2026-10-18"));
    let open = task("still open", f.nudo, None, Some(f.today));
    tasks.splice(0..0, [first, second, open]);
    set_tasks(&mut f.app, tasks);
    let order: Vec<_> = f
        .app
        .subtasks(f.today)
        .iter()
        .map(|t| t.title.clone())
        .collect();
    assert_eq!(
        order,
        ["still open", "a subtask", "done second", "done first"]
    );
}

#[test]
fn left_and_right_open_the_previous_and_next_task() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Enter));
    f.app.handle_key(key(KeyCode::Down));

    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.detail_cursor, None);
    // Over the section header, to the task of the previous one.
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.late));
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.late));
    assert!(f.app.detail);
}

#[test]
fn adding_a_task_and_a_subtask() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "Write tests");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Command::Add {
            project: Some(f.nudo),
            parent: None,
            title: "Write tests".into(),
            due_today: false,
        })
    );
    assert_eq!(f.app.mode, Mode::Normal);

    // On a subtask, A adds to its parent (one level only).
    select(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Char('A')));
    type_text(&mut f.app, "x");
    match f.app.handle_key(key(KeyCode::Enter)) {
        Some(Command::Add { parent, .. }) => assert_eq!(parent, Some(f.today)),
        other => panic!("unexpected {other:?}"),
    }

    // Adding from Today dates the task today.
    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('a')));
    match &f.app.mode {
        Mode::Input(input) => {
            assert!(matches!(
                input.kind,
                InputKind::Add {
                    due_today: true,
                    ..
                }
            ))
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn input_editing_and_cancel() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('e')));
    // Prefilled with the title; ctrl-u clears it.
    f.app
        .handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    type_text(&mut f.app, "Revisar ñandú");
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Backspace));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Command::SetTitle(f.later, "Revisar ñanú".into()))
    );

    // Esc cancels without a command; empty titles are ignored.
    f.app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    f.app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
}

#[test]
fn due_dates_and_delete_confirmation() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Char('d')));
    f.app
        .handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    type_text(&mut f.app, "viernes");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Command::SetDue(f.late, "viernes".into()))
    );

    f.app.handle_key(key(KeyCode::Char('D')));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('z'))),
        None,
        "other keys wait"
    );
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('y'))),
        Some(Command::Delete(f.late))
    );
    f.app.handle_key(key(KeyCode::Char('D')));
    assert_eq!(f.app.handle_key(key(KeyCode::Char('n'))), None);
    assert_eq!(f.app.mode, Mode::Normal);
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
fn wide_layout_has_a_sidebar() {
    let f = fixture();
    let screen = render(&f.app, 100, 16);
    assert!(screen.contains("nudo ▸ nudo"), "{screen}");
    assert!(screen.contains("host:7878"), "{screen}");
    assert!(screen.contains("Upcoming"), "{screen}");
    assert!(screen.contains("○ due today"), "{screen}");
    assert!(screen.contains("today"), "{screen}");
    assert!(screen.contains("▾ Overdue"), "{screen}");
    assert!(screen.contains("╵ ╵ ╰─╯ └─╯ ╰─╯"), "{screen}");
}

#[test]
fn b_hides_and_shows_the_sidebar() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('b')));
    assert!(!f.app.sidebar);
    let screen = render(&f.app, 100, 16);
    assert!(!screen.contains("╰─╯"), "{screen}");
    assert!(screen.contains("○ due today"), "{screen}");
    f.app.handle_key(key(KeyCode::Char('b')));
    assert!(render(&f.app, 100, 16).contains("╰─╯"));
}

#[test]
fn short_sidebar_drops_the_logo_but_keeps_the_views() {
    let f = fixture();
    let screen = render(&f.app, 100, 8);
    assert!(!screen.contains("╰─╯"), "{screen}");
    assert!(screen.contains("Today"), "{screen}");
    assert!(screen.contains("All"), "{screen}");
}

#[test]
fn narrow_layout_is_just_the_list() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    let screen = render(&f.app, 40, 12);
    let body: Vec<&str> = screen.lines().skip(1).collect();
    assert!(!body.iter().any(|l| l.contains("Upcoming")), "{screen}");
    assert!(screen.contains("nudo ▸ Today"), "{screen}");
    // Mixed views show each task's project.
    assert!(screen.contains("other"), "{screen}");
    assert!(screen.lines().all(|l| l.chars().count() <= 40));
}

#[test]
fn help_and_detail_render() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    assert!(render(&f.app, 100, 24).contains("keys · any key closes"));
    f.app.handle_key(key(KeyCode::Char('j')));
    assert_eq!(f.app.mode, Mode::Normal, "any key closes help");

    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Enter));
    let screen = render(&f.app, 120, 20);
    assert!(screen.contains("project  nudo"), "{screen}");
    assert!(screen.contains("○ a subtask"), "{screen}");
    assert!(screen.contains("None yet"), "{screen}");
    assert!(screen.contains("Subtasks  0/1"), "{screen}");
    let id = crate::output::short_id(&f.today);
    assert!(screen.contains(&format!("id       {id}")), "{screen}");
    assert!(
        screen.contains("○ due today\n") || screen.contains("○ due today "),
        "{screen}"
    );
    assert!(screen.contains("⏎ close"), "{screen}");

    f.app.handle_key(key(KeyCode::Esc));
    assert!(render(&f.app, 120, 20).contains("⏎ open"));
}

#[test]
fn moving_up_keeps_the_scroll_until_the_top_edge() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('G')));
    // Three list rows: header and footer take the other two.
    let screen = render(&f.app, 40, 5);
    assert!(screen.contains("someday"), "{screen}");
    f.app.handle_key(key(KeyCode::Char('k')));
    let screen = render(&f.app, 40, 5);
    assert!(screen.contains("someday"), "{screen}");
    assert!(!screen.contains("Upcoming"), "{screen}");
}

#[test]
fn sections_are_separated_by_a_blank_line() {
    let f = fixture();
    let screen = render(&f.app, 40, 14);
    let lines: Vec<&str> = screen.lines().collect();
    let today = lines.iter().position(|l| l.contains("▾ Today")).unwrap();
    assert_eq!(lines[today - 1], "", "{screen}");
    assert_eq!(lines[1], "", "a blank line below the header: {screen}");
    assert!(
        lines[2].contains("▾ Overdue"),
        "no gap above the first: {screen}"
    );
}

#[test]
fn the_end_of_the_list_leaves_a_blank_line() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('G')));
    let screen = render(&f.app, 40, 6);
    let lines: Vec<&str> = screen.lines().collect();
    assert!(lines[3].contains("someday"), "{screen}");
    assert_eq!(lines[4], "", "{screen}");
}

#[test]
fn a_taller_window_resets_the_scroll() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('G')));
    let screen = render(&f.app, 40, 5);
    assert!(!screen.contains("Overdue"), "{screen}");
    let screen = render(&f.app, 40, 30);
    assert!(
        screen.lines().nth(2).unwrap().contains("Overdue"),
        "{screen}"
    );
}

#[test]
fn wrap_breaks_between_words_and_splits_long_ones() {
    assert_eq!(ui::wrap("one two three", 7), ["one two", "three"]);
    assert_eq!(ui::wrap("abcdefghij", 4), ["abcd", "efgh", "ij"]);
    assert_eq!(ui::wrap("", 5), [""]);
}

#[test]
fn long_titles_wrap_instead_of_being_cut() {
    let mut f = fixture();
    let mut tasks = f.app.tasks.clone();
    tasks.push(task(
        "a very long title that does not fit on one line",
        f.nudo,
        None,
        None,
    ));
    set_tasks(&mut f.app, tasks);
    let screen = render(&f.app, 30, 30);
    assert!(!screen.contains('…'), "{screen}");
    let lines: Vec<&str> = screen.lines().collect();
    let first = lines
        .iter()
        .position(|l| l.contains("a very long"))
        .unwrap();
    // Continuation lines line up under the title, after the check mark.
    assert!(lines[first + 1].starts_with("     ") && !lines[first + 1].trim().is_empty());
    assert!(screen.contains("one line"), "{screen}");
}

#[test]
fn a_title_too_long_for_its_date_puts_the_date_below() {
    let mut f = fixture();
    let mut tasks = f.app.tasks.clone();
    tasks.push(task(
        "buy biscuits and doughnuts",
        f.nudo,
        Some("2026-10-14"),
        None,
    ));
    set_tasks(&mut f.app, tasks);
    let screen = render(&f.app, 30, 30);
    let lines: Vec<&str> = screen.lines().collect();
    let first = lines
        .iter()
        .position(|l| l.contains("buy biscuits"))
        .unwrap();
    assert_eq!(lines[first], "   ○ buy biscuits and", "{screen}");
    assert_eq!(lines[first + 1], "     doughnuts", "{screen}");
    assert_eq!(lines[first + 2], "     14 Oct", "{screen}");
    // Short titles keep the date beside them.
    assert!(screen.contains("late one          15 Oct"), "{screen}");
}

#[test]
fn a_narrow_header_puts_the_connection_above_the_view() {
    let f = fixture();
    let screen = render(&f.app, 30, 12);
    let lines: Vec<&str> = screen.lines().collect();
    assert_eq!(lines[0], " ○ connecting  host:7878", "{screen}");
    assert_eq!(lines[1], " nudo ▸ nudo", "{screen}");
    assert_eq!(lines[2], "", "{screen}");
    assert!(lines[3].contains("▾ Overdue"), "{screen}");
}

#[test]
fn due_dates_are_left_out_when_the_section_says_them() {
    let f = fixture();
    let screen = render(&f.app, 40, 20);
    let line = |text: &str| {
        screen
            .lines()
            .find(|l| l.contains(text))
            .unwrap_or_else(|| panic!("{text} in {screen}"))
            .to_string()
    };
    assert_eq!(line("○ due today").trim_end(), "   ○ due today", "{screen}");
    assert!(line("late one").ends_with("15 Oct"), "{screen}");
    assert!(line("next week").ends_with("Sat"), "{screen}");

    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('2')));
    let screen = render(&f.app, 40, 20);
    // Each day is a section: no date on the tasks.
    let tomorrow = screen
        .lines()
        .find(|l| l.contains("tomorrow thing"))
        .unwrap();
    assert!(tomorrow.ends_with("other"), "{screen}");
}

/// Noon of a day, in the local time zone.
fn local_noon(date: &str) -> chrono::DateTime<Utc> {
    day(date)
        .and_hms_opt(12, 0, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .unwrap()
        .to_utc()
}

/// The fixture plus work done today and yesterday.
fn fixture_with_recent_work() -> Fixture {
    let mut f = fixture();
    let mut tasks = f.app.tasks.clone();
    let mut today = task("done here today", f.nudo, None, None);
    today.completed_at = Some(local_noon(TODAY));
    let mut here = task("done here yesterday", f.nudo, None, None);
    here.completed_at = Some(local_noon("2026-10-18"));
    let mut there = task("done there yesterday", f.other, Some("2026-10-30"), None);
    there.completed_at = Some(local_noon("2026-10-18"));
    tasks.extend([today, here, there]);
    set_tasks(&mut f.app, tasks);
    f
}

#[test]
fn recent_work_shows_by_default() {
    let mut f = fixture_with_recent_work();
    // The starting project: today's at the end of Today, yesterday's last.
    assert_eq!(
        titles(&f.app)[1..4],
        ["due today", "  a subtask", "done here today"]
    );
    assert_eq!(sections(&f.app).last(), Some(&(SectionKey::Yesterday, 1)));
    assert!(
        !sections(&f.app)
            .iter()
            .any(|(k, _)| *k == SectionKey::Completed)
    );

    // Today lists all of yesterday's work, whatever its due date; Upcoming none.
    f.app.handle_key(key(KeyCode::Char('1')));
    assert_eq!(sections(&f.app).last(), Some(&(SectionKey::Yesterday, 2)));
    f.app.handle_key(key(KeyCode::Char('2')));
    assert!(
        !sections(&f.app)
            .iter()
            .any(|(k, _)| *k == SectionKey::Yesterday)
    );
}

#[test]
fn c_cycles_through_completed_tasks() {
    let mut f = fixture_with_recent_work();
    let done_sections = |app: &App| {
        let mut keys: Vec<SectionKey> = sections(app)
            .into_iter()
            .map(|(k, _)| k)
            .filter(|k| matches!(k, SectionKey::Yesterday | SectionKey::Completed))
            .collect();
        if titles(app).iter().any(|t| t == "done here today") {
            keys.insert(0, SectionKey::Today);
        }
        keys
    };
    use SectionKey::{Completed, Today, Yesterday};
    assert_eq!(done_sections(&f.app), [Today, Yesterday]);
    f.app.cycle_done();
    assert_eq!(f.app.done, Done::All);
    assert_eq!(done_sections(&f.app), [Today, Yesterday, Completed]);
    assert!(render(&f.app, 60, 30).contains("done: all"));
    f.app.cycle_done();
    assert_eq!(f.app.done, Done::Hidden);
    assert_eq!(done_sections(&f.app), []);
    f.app.cycle_done();
    assert_eq!(f.app.done, Done::Today);
    assert_eq!(done_sections(&f.app), [Today]);
    f.app.cycle_done();
    assert_eq!(f.app.done, Done::Recent);
    assert_eq!(done_sections(&f.app), [Today, Yesterday]);
}

#[test]
fn c_skips_steps_that_change_nothing() {
    // Nothing done today or yesterday: only "all" and "none" differ.
    let mut f = fixture();
    f.app.cycle_done();
    assert_eq!(f.app.done, Done::All);
    f.app.cycle_done();
    assert_eq!(f.app.done, Done::Hidden);
    f.app.cycle_done();
    assert_eq!(f.app.done, Done::All);

    // No completed task at all: c does nothing.
    let mut f = fixture();
    let open: Vec<Task> = f
        .app
        .tasks
        .iter()
        .filter(|t| !t.is_completed())
        .cloned()
        .collect();
    set_tasks(&mut f.app, open);
    f.app.cycle_done();
    assert_eq!(f.app.done, Done::Recent);
}

#[test]
fn completed_loads_a_page_at_a_time() {
    let mut f = fixture();
    // The server has many more older completed tasks than the one loaded.
    f.app.older.total = 250;
    f.app.older.by_project.insert(f.nudo, 240);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Command::Reload)
    );
    assert_eq!(f.app.done, Done::All);
    assert_eq!(f.app.older_not_loaded(), 239);
    assert!(render(&f.app, 60, 30).contains("Completed  1 · 239 more"));

    // The page depends on the view, so switching views reloads.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('3'))),
        Some(Command::Reload)
    );
    assert_eq!(f.app.older_not_loaded(), 249);
}

#[test]
fn scrolling_search_results_loads_older_pages() {
    let mut f = fixture();
    f.app.older.total = 250;
    f.app.older.by_project.insert(f.nudo, 240);
    f.app.handle_key(key(KeyCode::Char('c')));
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, "fin");
    assert_eq!(f.app.older_limit, 100, "typing alone loads nothing");
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), Some(Command::Reload));
    assert_eq!(f.app.older_limit, 200);
    assert!(matches!(f.app.mode, Mode::Input(_)), "still typing");
}

#[test]
fn c_counts_older_tasks_that_are_not_loaded() {
    let mut f = fixture();
    let open: Vec<Task> = f
        .app
        .tasks
        .iter()
        .filter(|t| !t.is_completed())
        .cloned()
        .collect();
    set_tasks(&mut f.app, open);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Command::Reload)
    );
    assert_eq!(f.app.done, Done::Recent, "nothing completed at all");

    f.app.older.total = 3;
    f.app.older.by_project.insert(f.nudo, 3);
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.done, Done::All);
}

#[test]
fn reaching_the_end_loads_the_next_page() {
    let mut f = fixture();
    f.app.older.total = 250;
    f.app.older.by_project.insert(f.nudo, 240);
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.older_limit, 100);
    // The fixture's list is short: any move is within ten rows of the end.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('j'))),
        Some(Command::Reload)
    );
    assert_eq!(f.app.older_limit, 200);

    // Everything loaded: moving is just moving.
    f.app.older.by_project.insert(f.nudo, 1);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('j'))), None);
    assert_eq!(f.app.older_limit, 200);
}

#[test]
fn the_footer_always_shows_how_to_get_help() {
    let f = fixture();
    for width in [30, 50, 80, 140] {
        let screen = render(&f.app, width, 10);
        let footer = screen.lines().last().unwrap();
        assert!(footer.ends_with("? help"), "{width}: {footer:?}");
    }
    let wide = render(&f.app, 140, 10);
    assert!(wide.lines().last().unwrap().contains("c completed"));
}

#[test]
fn long_input_scrolls_sideways_with_the_cursor() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "abcdefghijklmnopqrstuvwxyz");
    let footer = |app: &App| render(app, 30, 10).lines().last().unwrap().to_string();
    // The end stays in view, with the hidden start marked.
    assert_eq!(footer(&f.app), " New task: …jklmnopqrstuvwxyz");
    // Moving left does not scroll until the cursor reaches the edge.
    for _ in 0..10 {
        f.app.handle_key(key(KeyCode::Left));
    }
    assert_eq!(footer(&f.app), " New task: …jklmnopqrstuvwxyz");
    for _ in 0..10 {
        f.app.handle_key(key(KeyCode::Left));
    }
    assert_eq!(footer(&f.app), " New task: …ghijklmnopqrstuvw…");
    f.app.handle_key(key(KeyCode::Home));
    assert_eq!(footer(&f.app), " New task: abcdefghijklmnopqr…");
}

#[test]
fn long_prompts_shorten_when_narrow() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Char('d')));
    let footer = render(&f.app, 40, 10).lines().last().unwrap().to_string();
    assert!(footer.starts_with(" Due: "), "{footer:?}");
}

#[test]
fn logo_draws_itself_stroke_by_stroke() {
    let mut f = fixture();
    f.app.logo_since = Some(std::time::Instant::now());
    let screen = render(&f.app, 100, 16);
    assert!(!screen.contains("╰─╯"), "{screen}");
    assert!(screen.contains("Today"), "{screen}");
    f.app.logo_since = std::time::Instant::now().checked_sub(std::time::Duration::from_secs(5));
    assert!(render(&f.app, 100, 16).contains("╰─╯ └─╯ ╰─╯"));
}

#[test]
fn narrow_detail_wraps_values_under_themselves() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Enter));
    let screen = render(&f.app, 27, 20);
    let lines: Vec<&str> = screen.lines().collect();
    let due = lines.iter().position(|l| l.contains(" due")).unwrap();
    assert_eq!(lines[due], " due      Thu 15 Oct 2026", "{screen}");
    assert_eq!(lines[due + 1], "          · 4 days ago", "{screen}");

    // Narrower still, values go below their labels.
    let screen = render(&f.app, 20, 20);
    let lines: Vec<&str> = screen.lines().collect();
    let due = lines.iter().position(|l| l.contains(" due")).unwrap();
    assert_eq!(lines[due], " due", "{screen}");
    assert_eq!(lines[due + 1], "   Thu 15 Oct 2026", "{screen}");
    assert_eq!(lines[due + 2], "   · 4 days ago", "{screen}");
}

#[test]
fn the_header_spells_out_the_connection_only_when_not_live() {
    let mut f = fixture();
    f.app.live = Live::Connected;
    let screen = render(&f.app, 60, 6);
    let header = screen.lines().next().unwrap();
    assert!(header.ends_with("● host:7878"), "{screen}");
    assert!(!header.contains("live"), "{screen}");
    f.app.live = Live::Offline;
    let screen = render(&f.app, 60, 6);
    assert!(
        screen
            .lines()
            .next()
            .unwrap()
            .ends_with("○ offline  host:7878"),
        "{screen}"
    );
}
