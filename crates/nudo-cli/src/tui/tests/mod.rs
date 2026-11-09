//! TUI logic and rendering, without a terminal or a server.

use std::time::{Duration, Instant};

use chrono::{NaiveDate, Utc};
use nudo_core::model::{Project, ProjectKind, ProjectSummary, Task, TaskCount};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use uuid::Uuid;

use super::app::{
    App, Command, CompletedFilter, Focus, InputKind, Live, Mode, Row, SectionKey, View,
};
use super::job::Search;
use super::live::Offline;
use super::{server_label, text, ui};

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
        overdue_tasks: 0,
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

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
}

fn alt(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT)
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

/// Answers the search of the moment with the tasks of these titles, as the server would.
fn found(app: &mut App, titles: &[&str]) {
    let hits = titles
        .iter()
        .map(|title| {
            let task = app.tasks.iter().find(|t| t.title == *title);
            task.expect("a task of the fixture").clone()
        })
        .collect();
    found_tasks(app, hits);
}

fn found_tasks(app: &mut App, hits: Vec<Task>) {
    let search = Search::of(app).expect("a search is active");
    app.search_sent();
    app.search_ended(search, Ok(hits));
}

fn sections(app: &App) -> Vec<(SectionKey, usize)> {
    app.rows()
        .iter()
        .filter_map(|r| match *r {
            Row::Section { key, count, .. } => Some((key, count)),
            _ => None,
        })
        .collect()
}

fn titles(app: &App) -> Vec<String> {
    app.rows()
        .iter()
        .filter_map(|r| match *r {
            Row::Task { id, depth } => Some(format!(
                "{}{}",
                "  ".repeat(depth.into()),
                app.task(id).unwrap().title
            )),
            _ => None,
        })
        .collect()
}

/// The section header of the selected row, or the selected header itself.
fn selected_section(app: &App) -> Option<SectionKey> {
    app.rows()[..=app.selected]
        .iter()
        .rev()
        .find_map(|r| match *r {
            Row::Section { key, .. } => Some(key),
            _ => None,
        })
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
            // A wide character fills two cells; the second one is blank, not text.
            let mut covered = 0;
            let mut line = String::new();
            for x in 0..width {
                if covered > 0 {
                    covered -= 1;
                    continue;
                }
                let symbol = buffer[(x, y)].symbol();
                covered = unicode_width::UnicodeWidthStr::width(symbol).saturating_sub(1);
                line.push_str(symbol);
            }
            line.trim_end().to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn mouse(kind: MouseEventKind, (column, row): (u16, u16)) -> MouseEvent {
    MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

fn click(app: &mut App, at: (u16, u16)) -> Option<Command> {
    click_at(app, at, Instant::now())
}

/// A click that came at `now`, to tell double clicks.
fn click_at(app: &mut App, at: (u16, u16), now: Instant) -> Option<Command> {
    app.handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), at), now)
}

/// Two clicks at the same spot, quick enough to be a double click.
fn double_click(app: &mut App, at: (u16, u16)) -> Option<Command> {
    let now = Instant::now();
    click_at(app, at, now);
    click_at(app, at, now + Duration::from_millis(100))
}

/// Where the first `text` is on a screen from [`render`], as (column, row). Only for
/// text with no wide character before it on its line.
fn spot(screen: &str, text: &str) -> (u16, u16) {
    screen
        .lines()
        .enumerate()
        .find_map(|(row, line)| {
            let at = line.find(text)?;
            Some((line[..at].chars().count() as u16, row as u16))
        })
        .unwrap_or_else(|| panic!("no {text} in:\n{screen}"))
}

/// Like [`render`], without the scrollbars, for tests about what they sit next to.
fn render_text(app: &App, width: u16, height: u16) -> String {
    render(app, width, height)
        .lines()
        .map(|line| line.replace(ui::SCROLL_THUMB, " ").trim_end().to_string())
        .collect::<Vec<_>>()
        .join("\n")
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

#[macro_use]
mod language;

mod adding;
mod completed;
mod control_chars;
mod deleting;
mod detail;
mod focus;
mod following;
mod goto;
mod highlight;
mod input;
mod keys;
mod languages;
mod layout;
mod mouse;
mod moving;
mod ordering;
mod postponing;
mod reordering;
mod searching;
mod selecting;
mod server;
mod spanish;
mod tick;
mod undo;
mod waiting;
mod worker;
