//! TUI logic and rendering, without a terminal or a server.

use chrono::{NaiveDate, Utc};
use nudo_core::model::{Project, ProjectKind, ProjectSummary, Task};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use uuid::Uuid;

use super::app::{App, Command, InputKind, Mode, Row, SectionKey, View};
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
    done.completed_at = Some(Utc::now());
    let elsewhere = task("other today", o, Some(TODAY), None);
    let tomorrow = task("tomorrow thing", o, Some("2026-10-20"), None);

    let ids = (late.id, today.id, child.id, later.id);
    let mut app = App::new(Some(n), day(TODAY), "host:7878".into());
    app.set_data(
        vec![nudo, other, inbox],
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
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('c'))),
        Some(Command::Reload)
    );
    assert!(f.app.show_completed);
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
    f.app.handle_key(key(KeyCode::Char('/')));
    type_text(&mut f.app, "TODÁY");
    assert_eq!(titles(&f.app), ["due today", "other today"]);
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.filter, "TODÁY", "enter keeps the filter");
    f.app.handle_key(key(KeyCode::Esc));
    assert!(f.app.filter.is_empty(), "esc clears it");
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
    assert!(screen.contains("No notes"), "{screen}");
}
