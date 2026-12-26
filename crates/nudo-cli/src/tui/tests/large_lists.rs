//! Lists of thousands of tasks: what they show, and how long a frame of them and a rebuild
//! of their rows take.
//!
//! [`frame_time`] is a benchmark, ignored by default. Run it in a release build only (a
//! debug build is about 11 times slower, and its numbers mean nothing):
//!
//! ```text
//! cargo test -p nudo --release --all-features --locked --bin nudo -- --ignored frame_time --nocapture --test-threads=1
//! ```
//!
//! The `bench` job of the CI runs it on pull requests that touch `tui/` and by hand,
//! without blocking the merge.

use std::time::{Duration, Instant};

use chrono::{DateTime, Days, NaiveDate, Utc};
use nudo_core::config::Density;
use nudo_core::model::{Project, ProjectKind, ProjectSummary, Task};
use nudo_core::model::{ProjectId, StageId, TaskId};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use uuid::Uuid;

use super::fixture::{dismiss_status, load, set_tasks};
use super::{Drive, TODAY, buffer_text, day, draw, found_tasks, key, selected_section, type_text};
use crate::tui::app::{App, CompletedFilter, Row, SectionKey, View};
use crate::tui::runtime::load::Loaded;
use crate::tui::shared::factory_layout::FactoryLayout;
use crate::tui::shared::layout::SIDEBAR_MIN_WIDTH;
use crate::tui::view;
use crate::tui::view::row_layout::ListRows;
use crate::tui::view::task_row::row_text;

/// The terminal the benchmark draws on.
pub(super) const WIDTH: u16 = 120;
pub(super) const HEIGHT: u16 = 40;

/// Projects besides the inbox.
const PROJECTS: usize = 8;

/// When every task was created and last changed: a week before [`TODAY`].
const MADE: &str = "2026-10-12";

/// Noon of `date`, in the local time zone, as the server stores a time.
fn noon(date: NaiveDate) -> DateTime<Utc> {
    date.and_hms_opt(12, 0, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .unwrap()
        .to_utc()
}

fn days_from_today(days: i64) -> NaiveDate {
    let today = day(TODAY);
    let by = Days::new(days.unsigned_abs());
    if days < 0 { today - by } else { today + by }
}

fn project_id(p: usize) -> ProjectId {
    ProjectId::from_uuid(Uuid::from_u128(
        0x5eed_0000_0000_0000_0000_0000_0000_0000 + p as u128,
    ))
}

fn task_id(i: usize) -> TaskId {
    TaskId::from_uuid(Uuid::from_u128(
        0x5eed_0000_0000_0000_0000_0001_0000_0000 + i as u128,
    ))
}

/// `PROJECTS` projects and the inbox, last.
fn seeded_projects() -> Vec<ProjectSummary> {
    (0..=PROJECTS)
        .map(|p| {
            let (name, kind) = if p == PROJECTS {
                ("Inbox".to_string(), ProjectKind::Inbox)
            } else {
                (format!("project-{p}"), ProjectKind::Git)
            };
            ProjectSummary {
                project: Project {
                    id: project_id(p),
                    key: name.clone(),
                    name,
                    kind,
                    created_at: noon(day(MADE)),
                    updated_at: noon(day(MADE)),
                    archived_at: None,
                    stages: Vec::new(),
                    role: nudo_core::model::Role::Owner,
                    shared: false,
                },
                open_tasks: 0,
                overdue_tasks: 0,
            }
        })
        .collect()
}

/// Task `i` of the seeded list. Tasks come in blocks of ten of one project, and in each
/// block, by `i % 10`:
///
/// - 0, 1, 5 and 6 are completed (40 %): today, yesterday or before, in turns;
/// - 9 is a subtask of 2, which is open (10 %);
/// - 2, 4 and 7 have notes (30 %);
/// - 3 has Markdown in its title, and 4 a title long enough to wrap at 120 columns.
///
/// Due dates go from 10 days ago to 20 days ahead; one task in seven has none.
fn seeded_task(i: usize) -> Task {
    let project = project_id(i / 10 % (PROJECTS + 1));
    let title = match i % 10 {
        3 => match i / 10 % 3 {
            0 => format!("Run `cargo test` for task {i}"),
            1 => format!("Task {i} is **really** important"),
            _ => format!("Read [the docs](https://example.com/{i}) for task {i}"),
        },
        4 => format!(
            "Task {i} has a title long enough to wrap in the list, because it goes on and on \
             about everything there is to do before it can be called done"
        ),
        _ => format!("Task {i} of the seeded list"),
    };
    let completed_at = matches!(i % 10, 0 | 1 | 5 | 6).then(|| {
        let ago = match i / 10 % 3 {
            0 => 0,
            1 => 1,
            _ => 2 + i64::try_from(i % 30).unwrap(),
        };
        noon(days_from_today(-ago))
    });
    let due_date =
        (!i.is_multiple_of(7)).then(|| days_from_today(i64::try_from(i * 7 % 31).unwrap() - 10));
    let notes_md = if matches!(i % 10, 2 | 4 | 7) {
        format!("Notes of task {i}.")
    } else {
        String::new()
    };
    Task {
        stage: None,
        completed_from: None,
        stage_entered_at: None,
        created_by: None,
        completed_by: None,
        id: task_id(i),
        project_id: project,
        parent_id: (i % 10 == 9).then(|| task_id(i - 7)),
        title,
        notes_md,
        due_date,
        due_time: None,
        completed_at,
        position: f64::from(u32::try_from(i).unwrap()),
        created_at: noon(day(MADE)),
        updated_at: noon(day(MADE)),
        deleted_at: None,
        labels: Vec::new(),
        comments: Vec::new(),
        links: if matches!(i % 10, 3 | 4) {
            vec![super::fixture::remote_link(
                &format!("https://example.com/issues/{i}"),
                "Remote",
                nudo_core::model::LinkState::Open,
            )]
        } else {
            Vec::new()
        },
        depends_on: Vec::new(),
        blocks: Vec::new(),
    }
}

/// The tasks of an app of `n` seeded tasks, as a reload brings them.
fn seeded_tasks(n: usize) -> Vec<Task> {
    (0..n).map(seeded_task).collect()
}

/// An app with `n` tasks over [`PROJECTS`] projects and the inbox, on a terminal wide
/// enough for the sidebar, in the All view with every completed task shown: every task
/// is a row. The same `n` always gives the same app.
pub(super) fn seeded(n: usize) -> App {
    let mut app = App::new(None, day(TODAY), "bench:7878".into());
    app.set_sidebar_fits(WIDTH >= SIDEBAR_MIN_WIDTH);
    load(&mut app, seeded_projects(), seeded_tasks(n));
    app.open_view(View::All);
    for _ in 0..3 {
        if app.list().done() == CompletedFilter::All {
            break;
        }
        app.handle_key(key(KeyCode::Char('c')));
    }
    assert_eq!(app.list().done(), CompletedFilter::All);
    dismiss_status(&mut app);
    app
}

/// How many tasks the list shows.
fn task_rows(app: &App) -> usize {
    app.rows()
        .iter()
        .filter(|row| matches!(row, Row::Task { .. }))
        .count()
}

/// The task an id leads to is the one in `app.data().tasks()` with that id, for each of them.
fn assert_every_task_found(app: &App) {
    for task in app.data().tasks() {
        let found = app.task(task.id).expect("a loaded task is found");
        assert!(
            std::ptr::eq(found, task),
            "{} finds {}",
            task.title,
            found.title
        );
    }
}

#[test]
fn every_loaded_task_is_found_by_id_after_reloads_and_moves() {
    let mut app = seeded(1_000);
    assert_every_task_found(&app);

    // `J` and `K` on the first open task with no date of a project move it among its
    // siblings in the data.
    app.open_view(View::Project(project_id(0)));
    app.handle_key(key(KeyCode::Home));
    while !(selected_section(&app) == Some(SectionKey::NoDate)
        && app
            .selected_task()
            .is_some_and(|t| t.parent_id.is_none() && !t.is_completed()))
    {
        app.handle_key(key(KeyCode::Down));
    }
    let moved = app.selected_task().unwrap().id;
    let at = |app: &App| {
        app.data()
            .tasks()
            .iter()
            .position(|t| t.id == moved)
            .unwrap()
    };
    let mut places = vec![at(&app)];
    for reorder in ['j', 'j', 'k'] {
        app.handle_key(key(KeyCode::Char(reorder)));
        places.push(at(&app));
        assert_every_task_found(&app);
    }
    assert!(
        places.windows(2).all(|w| w[0] != w[1]),
        "each press moves the task in the data: {places:?}"
    );

    // A reload without every third task: they are gone, the rest are found.
    let tasks = app.data().tasks().to_vec();
    let (gone, kept): (Vec<_>, Vec<_>) =
        tasks.into_iter().enumerate().partition(|(i, _)| i % 3 == 0);
    set_tasks(&mut app, kept.into_iter().map(|(_, t)| t).collect());
    assert_every_task_found(&app);
    for (_, task) in gone {
        assert_eq!(app.task(task.id), None, "{} is gone", task.title);
    }
}

#[test]
fn search_hits_that_are_not_loaded_are_found_by_id() {
    let mut app = seeded(1_000);
    app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut app, "task");
    app.handle_key(key(KeyCode::Enter));
    // Every other hit is one no reload brought: a task of a later page, say.
    let hits: Vec<Task> = app
        .data()
        .tasks()
        .iter()
        .enumerate()
        .map(|(i, task)| match i % 2 {
            0 => task.clone(),
            _ => Task {
                id: task_id(10_000 + i),
                title: format!("Found task {i}"),
                ..task.clone()
            },
        })
        .collect();
    found_tasks(&mut app, hits.clone());
    for hit in &hits {
        let found = app.task(hit.id).map(|t| t.title.as_str());
        assert_eq!(found, Some(hit.title.as_str()));
    }
    assert_eq!(app.task(task_id(9_999)), None);
    assert_every_task_found(&app);
}

/// Widths of the list to measure rows at: from narrower than a pill to the whole terminal.
const WIDTHS: [usize; 6] = [12, 20, 33, 47, 80, 119];

/// Checks that every row of the list is as tall as measured, at every width, selected
/// or not.
fn assert_rows_measured(app: &App, case: &str) {
    let mut at = WIDTHS.map(|width| ListRows::new(view::row_context(app), width));
    let mut section = None;
    for (i, row) in app.rows().iter().enumerate() {
        if let Row::Section { key, .. } = row {
            section = Some(*key);
        }
        for (rows, width) in at.iter_mut().zip(WIDTHS) {
            let height = rows.height(row, section);
            for selected in [false, true] {
                let text = row_text(rows, row, section, selected);
                assert_eq!(
                    text.height(),
                    height,
                    "{case}: row {i} ({row:?}) at {width} columns, selected: {selected}"
                );
            }
        }
    }
}

#[test]
fn row_heights_match_the_rows_drawn() {
    for (icons, density) in [
        (false, Density::Compact),
        (true, Density::Compact),
        (false, Density::Comfortable),
        (true, Density::Comfortable),
    ] {
        // With and without the ids, whose column the lines of a wrapped title start at.
        for ids in [false, true] {
            let views = [
                View::All,
                View::Today,
                View::Upcoming,
                View::Project(project_id(0)),
                View::Project(project_id(PROJECTS)),
            ];
            for view in views {
                let mut app = seeded(100);
                app.set_icons(icons);
                app.set_density(density);
                if ids {
                    app.toggle_ids();
                }
                app.open_view(view);
                assert_eq!(app.list().done(), CompletedFilter::All);
                assert!(app.rows().len() > 10, "{view:?}");
                assert_rows_measured(
                    &app,
                    &format!("{view:?}, icons: {icons}, {density:?}, ids: {ids}"),
                );
            }
            // The results of a search: not nested, and no section dates.
            let mut app = seeded(100);
            app.set_icons(icons);
            app.set_density(density);
            if ids {
                app.toggle_ids();
            }
            app.handle_key(key(KeyCode::Char('s')));
            type_text(&mut app, "task");
            app.handle_key(key(KeyCode::Enter));
            let hits = app.data().tasks().to_vec();
            found_tasks(&mut app, hits);
            assert!(app.searched());
            assert_rows_measured(
                &app,
                &format!("search, icons: {icons}, {density:?}, ids: {ids}"),
            );
        }
    }
}

/// The screen at the benchmark's size, where the list's lines are, and the lines of its
/// scrollbar's thumb.
fn list_screen(app: &mut App) -> (String, Rect, Vec<u16>) {
    let mut terminal = Terminal::new(TestBackend::new(WIDTH, HEIGHT)).unwrap();
    draw(&mut terminal, app);
    let (area, inner) = {
        let map = app.frame_map();
        let list = map.list.as_ref().expect("a list");
        (list.rows.area, list.rows.inner)
    };
    let buffer = terminal.backend().buffer();
    let thumb = (inner.top()..inner.bottom())
        .filter(|&y| buffer[(area.right() - 1, y)].symbol() == view::panel::SCROLL_THUMB)
        .collect();
    (buffer_text(buffer), inner, thumb)
}

#[test]
fn the_end_of_a_long_list_shows_the_last_task_and_the_thumb_at_the_bottom() {
    let mut app = seeded(1_000);
    let Some(Row::Section { title: first, .. }) = app.rows().first().cloned() else {
        panic!("the list starts with a section");
    };
    let (screen, inner, thumb) = list_screen(&mut app);
    assert!(screen.contains(&first), "{screen}");
    assert_eq!(thumb.first(), Some(&inner.top()), "{screen}");

    app.handle_key(key(KeyCode::End));
    let last = app.rows().len() - 1;
    let Some(Row::Task { id, .. }) = app.rows().last() else {
        panic!("the list ends with a task");
    };
    let title = app.task(*id).unwrap().title.clone();
    let (screen, inner, thumb) = list_screen(&mut app);
    assert!(screen.contains(&title), "{title} at the end:\n{screen}");
    assert_eq!(thumb.last(), Some(&(inner.bottom() - 1)), "{screen}");
    // The mouse finds it on the last line drawn, above the blank one below the list.
    let lines = app.frame_map().list.as_ref().unwrap().rows.lines.clone();
    assert_eq!(lines.len(), inner.height as usize - 1);
    assert_eq!(lines.last(), Some(&Some(last)), "{lines:?}");

    app.handle_key(key(KeyCode::Home));
    let (screen, inner, thumb) = list_screen(&mut app);
    assert!(screen.contains(&first), "{screen}");
    assert!(!screen.contains(&title), "{screen}");
    assert_eq!(thumb.first(), Some(&inner.top()), "{screen}");
}

/// Draws one frame and says how long it took.
pub(super) fn timed_frame(terminal: &mut Terminal<TestBackend>, app: &mut App) -> Duration {
    let start = Instant::now();
    draw(terminal, app);
    start.elapsed()
}

/// Frames drawn before timing any, and frames timed per measurement.
pub(super) const WARM_UP: usize = 3;
pub(super) const FRAMES: usize = 30;

/// Median and maximum, in milliseconds.
pub(super) fn stats(mut times: Vec<Duration>) -> (f64, f64) {
    times.sort();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    (ms(times[times.len() / 2]), ms(times[times.len() - 1]))
}

/// What one size takes, as the median and the maximum in milliseconds: a frame at the
/// top, a frame after `End`, a `j` and the frame after it, a reload's `set_data`, and a
/// rebuild of the rows with the same data (another day, then back).
struct Timings {
    top: (f64, f64),
    end: (f64, f64),
    key_and_frame: (f64, f64),
    set_data: (f64, f64),
    rebuild: (f64, f64),
}

fn time_size(n: usize, width: u16) -> Timings {
    let mut app = seeded(n);
    app.set_sidebar_fits(width >= SIDEBAR_MIN_WIDTH);
    assert_eq!(task_rows(&app), n, "every seeded task is a row");
    let mut terminal = Terminal::new(TestBackend::new(width, HEIGHT)).unwrap();
    for _ in 0..WARM_UP {
        timed_frame(&mut terminal, &mut app);
    }
    let top = (0..FRAMES).map(|_| timed_frame(&mut terminal, &mut app));
    let top = stats(top.collect());

    app.handle_key(key(KeyCode::End));
    let end = (0..FRAMES).map(|_| timed_frame(&mut terminal, &mut app));
    let end = stats(end.collect());

    app.handle_key(key(KeyCode::Home));
    timed_frame(&mut terminal, &mut app);
    let mut keys = Vec::with_capacity(FRAMES);
    for _ in 0..FRAMES {
        let start = Instant::now();
        app.handle_key(key(KeyCode::Down));
        draw(&mut terminal, &mut app);
        keys.push(start.elapsed());
    }
    let key_and_frame = stats(keys);

    let mut reloads = Vec::with_capacity(FRAMES);
    for _ in 0..FRAMES {
        let loaded = Loaded::of(app.data().projects().to_vec(), app.data().tasks().to_vec())
            .with_older(app.data().older().clone());
        let start = Instant::now();
        loaded.apply(&mut app);
        reloads.push(start.elapsed());
    }
    let set_data = stats(reloads);

    let mut rebuilds = Vec::with_capacity(FRAMES);
    let tomorrow = days_from_today(1);
    for i in 0..FRAMES {
        let date = if i % 2 == 0 { tomorrow } else { day(TODAY) };
        let start = Instant::now();
        app.set_today(date);
        rebuilds.push(start.elapsed());
    }
    let rebuild = stats(rebuilds);
    Timings {
        top,
        end,
        key_and_frame,
        set_data,
        rebuild,
    }
}

#[test]
#[ignore = "a benchmark: run it in release, see the module docs"]
#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a benchmark whose output is its table of timings"
)]
fn frame_time() {
    if cfg!(debug_assertions) {
        eprintln!(
            "warning: this is a debug build, about 11 times slower than a release one; \
             these numbers mean nothing. Run it with --release."
        );
    }
    println!(
        "frame_time: {WIDTH}x{HEIGHT}, View All, completed All; median / max of {FRAMES}, in ms"
    );
    println!("| tasks | frame at the top | frame at the end | j + frame | set_data | rebuild |");
    println!("|------:|-----------------:|-----------------:|----------:|---------:|--------:|");
    let cell = |(median, max): (f64, f64)| format!("{median:.3} / {max:.3}");
    // The last one is a narrow pane with no sidebar and no frame around the list.
    for (n, width) in [(100, WIDTH), (1_000, WIDTH), (5_000, WIDTH), (5_000, 60)] {
        let t = time_size(n, width);
        let size = if width == WIDTH {
            n.to_string()
        } else {
            format!("{n} at {width} columns")
        };
        println!(
            "| {size} | {} | {} | {} | {} | {} |",
            cell(t.top),
            cell(t.end),
            cell(t.key_and_frame),
            cell(t.set_data),
            cell(t.rebuild)
        );
        if n == 5_000 && !cfg!(debug_assertions) {
            for (place, (median, _)) in [("top", t.top), ("end", t.end)] {
                assert!(
                    median < FRAME_BUDGET_MS,
                    "a frame of {n} tasks at the {place} takes {median:.3} ms, \
                     over {FRAME_BUDGET_MS} ms ({width} columns)"
                );
            }
        }
    }
}

/// What a frame of 5,000 tasks may take in a release build, in milliseconds.
pub(super) const FRAME_BUDGET_MS: f64 = 10.0;

/// The factory view of one project with 5,000 tasks spread over its stages, as a board.
fn seeded_board(width: u16) -> App {
    let stages = [
        StageId::OPEN,
        StageId::NEEDS_INPUT,
        StageId::READY,
        StageId::IN_PROGRESS,
        StageId::ON_REVIEW,
    ];
    let tasks = seeded_tasks(5_000).into_iter().enumerate();
    let tasks = tasks.map(|(i, task)| Task {
        project_id: project_id(0),
        stage: Some(stages[i % stages.len()]),
        ..task
    });
    let mut app = App::new(None, day(TODAY), "bench:7878".into());
    app.set_sidebar_fits(width >= SIDEBAR_MIN_WIDTH);
    load(&mut app, seeded_projects(), tasks.collect());
    app.open_view(View::Project(project_id(0)));
    app.set_factory_layout(FactoryLayout::Kanban);
    app.set_factory(true);
    dismiss_status(&mut app);
    app
}

#[test]
#[ignore = "a benchmark: run it in release, see the module docs"]
#[expect(clippy::print_stdout, reason = "a benchmark reports its timings")]
fn board_frame_time() {
    let width = 200;
    let mut app = seeded_board(width);
    let mut terminal = Terminal::new(TestBackend::new(width, HEIGHT)).unwrap();
    for _ in 0..WARM_UP {
        timed_frame(&mut terminal, &mut app);
    }
    assert!(app.frame_map().board.is_some());
    let top = (0..FRAMES).map(|_| timed_frame(&mut terminal, &mut app));
    let top = stats(top.collect());
    app.handle_key(key(KeyCode::End));
    let end = (0..FRAMES).map(|_| timed_frame(&mut terminal, &mut app));
    let end = stats(end.collect());
    println!("board of 5000 tasks at {width} columns: top {top:?} ms, end {end:?} ms");
    if !cfg!(debug_assertions) {
        for (place, (median, _)) in [("top", top), ("end", end)] {
            assert!(
                median < FRAME_BUDGET_MS,
                "a frame of the board at the {place} takes {median:.3} ms"
            );
        }
    }
}
