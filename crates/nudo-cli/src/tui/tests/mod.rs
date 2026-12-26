//! TUI logic and rendering, without a terminal or a server.

use std::time::{Duration, Instant};

use chrono::{NaiveDate, NaiveTime};
use nudo_core::model::{ProjectId, ProjectKind, Task, TaskId};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, CellWidth};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use uuid::Uuid;

use super::app::drafts::DraftKey;
use super::app::{App, CompletedFilter, Focus, InputKind, Live, Modal, Row, SectionKey, View};
use super::components::confirm::Confirm;
use super::update::update;
use super::{server_label, view};
use crate::tui::shared::effect::{DueTime, Effect, InEditor, Search};
use crate::tui::shared::live::Offline;
use crate::tui::shared::msg::Msg;
use crate::tui::shared::text;
use crate::tui::update::delete_question;
use fixture::*;
use polled_worker::{PolledWorker, fake_channels};

const TODAY: &str = "2026-10-19";

/// The rows of a screen above the blank row the footer band ends with.
fn without_band_end(screen: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = screen.lines().collect();
    if lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines
}

/// The effect that saves `notes` over notes that were `saved` when the editing opened.
fn notes_effect(id: TaskId, notes: &str, saved: &str) -> Effect {
    Effect::SetNotes {
        id,
        notes: notes.into(),
        base: Some(nudo_core::model::notes_hash(saved)),
        author: String::new(),
    }
}

fn day(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

/// The time of the day, at the minute.
fn time(hour: u32, minute: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, minute, 0).unwrap()
}

/// What the tests hand the app, as the input queue does once it lets it through: each call
/// is one [`Msg`] through [`update`].
trait Drive {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Effect>;
    /// A click, a drag or the wheel, that came at `now`.
    fn handle_mouse(&mut self, event: MouseEvent, now: Instant) -> Option<Effect>;
    fn handle_paste(&mut self, text: &str) -> Option<Effect>;
}

impl Drive for App {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Effect> {
        update(self, Msg::Key(key))
    }

    fn handle_mouse(&mut self, event: MouseEvent, now: Instant) -> Option<Effect> {
        update(self, Msg::Mouse(event, now))
    }

    fn handle_paste(&mut self, text: &str) -> Option<Effect> {
        update(self, Msg::Paste(text.into()))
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

/// Answers the search of the moment with the tasks of these titles, as the server would.
fn found(app: &mut App, titles: &[&str]) {
    let hits = titles
        .iter()
        .map(|title| {
            let task = app.data().tasks().iter().find(|t| t.title == *title);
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
            Row::Task { .. } => None,
        })
        .collect()
}

fn titles(app: &App) -> Vec<String> {
    app.rows()
        .iter()
        .filter_map(|r| match *r {
            Row::Task { id, depth, .. } => Some(format!(
                "{}{}",
                "  ".repeat(depth.into()),
                app.task(id).unwrap().title
            )),
            Row::Section { .. } => None,
        })
        .collect()
}

/// The section header of the selected row, or the selected header itself.
fn selected_section(app: &App) -> Option<SectionKey> {
    app.rows()[..=app.list().selected()]
        .iter()
        .rev()
        .find_map(|r| match *r {
            Row::Section { key, .. } => Some(key),
            Row::Task { .. } => None,
        })
        // A lone section has no header.
        .or_else(|| {
            let id = app.selected_task()?.id;
            app.list().siblings(id)?.section
        })
}

fn select(app: &mut App, id: TaskId) {
    app.select_task(id);
    assert_eq!(app.selected_task().map(|t| t.id), Some(id));
}

/// The question before deleting the project `name`, as the worker asks it once its tasks
/// are counted.
fn asking_project(id: ProjectId, name: &str, open: u64, completed: u64) -> Confirm<Effect> {
    delete_question::project(id, name.into(), open, completed)
}

/// The question before deleting the task `title`, as the worker asks it once its subtasks
/// are counted, or as a subtask is asked about at once.
fn asking_task(id: TaskId, title: &str, open: u64, completed: u64) -> Confirm<Effect> {
    delete_question::task(id, title.into(), open, completed)
}

/// Draws a frame of `app` on `terminal` and keeps what it drew, as the event loop does:
/// the only way the tests draw, so that every frame is followed by `App::drawn`.
fn draw(terminal: &mut Terminal<TestBackend>, app: &mut App) {
    let mut map = None;
    terminal.draw(|f| map = Some(view::draw(f, app))).unwrap();
    app.drawn(map.expect("a frame"));
}

fn render(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    draw(&mut terminal, app);
    buffer_text(terminal.backend().buffer())
}

/// The text of a drawn screen, a line per row without the spaces at its end.
fn buffer_text(buffer: &Buffer) -> String {
    let Rect { width, height, .. } = buffer.area;
    (0..height)
        .map(|y| {
            // A wide character fills two cells; the second one is blank, not text. A
            // hyperlink's cell shows its text, without the sequence around it.
            let mut covered = 0;
            let mut line = String::new();
            for x in 0..width {
                if covered > 0 {
                    covered -= 1;
                    continue;
                }
                let cell = &buffer[(x, y)];
                covered = usize::from(cell.cell_width()).saturating_sub(1);
                line.push_str(view::hyperlink::visible(cell.symbol()));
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

fn click(app: &mut App, at: (u16, u16)) -> Option<Effect> {
    click_at(app, at, Instant::now())
}

/// The button down and no more, for what goes on to drag it.
fn button_down(app: &mut App, at: (u16, u16)) {
    let down = mouse(MouseEventKind::Down(MouseButton::Left), at);
    app.handle_mouse(down, Instant::now());
}

/// A click that came at `now`, to tell double clicks.
fn click_at(app: &mut App, at: (u16, u16), now: Instant) -> Option<Effect> {
    let pressed = app.handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), at), now);
    // The button comes up too: the columns stay as they are while it is down.
    let released = app.handle_mouse(mouse(MouseEventKind::Up(MouseButton::Left), at), now);
    pressed.or(released)
}

/// Two clicks at the same spot, quick enough to be a double click.
fn double_click(app: &mut App, at: (u16, u16)) -> Option<Effect> {
    let now = Instant::now();
    click_at(app, at, now);
    click_at(app, at, now + Duration::from_millis(100))
}

/// Where the first `text` is on a screen from [`render`], as (column, row). Only for
/// text with no wide character before it on its line.
/// Where the fold marker (`⏶` or `⏷`) is on the row of the task titled `title`, at the end
/// of its first line.
fn fold_marker(screen: &str, title: &str) -> (u16, u16) {
    let (_, y) = spot(screen, title);
    let line = screen.lines().nth(usize::from(y)).unwrap();
    let at = line
        .find(['⏶', '⏷'])
        .unwrap_or_else(|| panic!("no fold marker beside {title} in:\n{screen}"));
    (u16::try_from(line[..at].chars().count()).unwrap(), y)
}

fn spot(screen: &str, text: &str) -> (u16, u16) {
    screen
        .lines()
        .enumerate()
        .find_map(|(row, line)| {
            let at = line.find(text)?;
            Some((
                u16::try_from(line[..at].chars().count()).unwrap(),
                u16::try_from(row).unwrap(),
            ))
        })
        .unwrap_or_else(|| panic!("no {text} in:\n{screen}"))
}

/// Like [`render`], without the scrollbars, for tests about what they sit next to.
fn render_text(app: &mut App, width: u16, height: u16) -> String {
    render(app, width, height)
        .lines()
        .map(|line| {
            line.replace(view::panel::SCROLL_THUMB, " ")
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(in crate::tui) mod fixture;
#[macro_use]
mod language;
mod polled_worker;

mod adding;
mod board;
mod comments;
mod completed;
mod control_chars;
mod dashboard;
mod dashboard_factory;
mod dashboard_labels;
mod dashboard_settings;
mod dashboard_settings_backup;
mod dashboard_stats;
mod date_buttons;
mod deleting;
mod dependencies;
mod detail;
mod detail_alone;
mod detail_clicks;
mod detail_tree;
mod drafts;
mod edit_row;
mod effects;
mod event_loop;
mod factory;
mod factory_layout;
mod fake_io;
mod focus;
mod folding;
mod following;
mod frame_map;
mod highlight;
mod hyperlinks;
mod input;
mod invitations;
mod keys;
mod label_filter;
mod label_toggles;
mod labels;
mod labels_editing;
mod languages;
mod large_lists;
mod layout;
mod links;
mod list_clicks;
mod list_off_row;
mod loop_decisions;
mod marking;
mod marking_labels;
mod marking_mouse;
mod mouse;
mod moving;
mod nesting;
mod news;
mod opening;
mod ordering;
mod panel_row;
mod panels;
mod postponing;
mod press_hold;
mod questions;
mod reordering;
mod screens;
mod scrollbar_drag;
mod searching;
mod selecting;
mod server;
mod settings_language;
mod shared_projects;
mod sidebar_connection;
mod sidebar_peek;
mod sidebar_search;
mod spanish;
mod sync;
mod tick;
mod undo;
mod update;
mod update_notice;
mod upgrading;
mod versions;
mod waiting;
mod welcome;
mod wheel;
mod worker;
