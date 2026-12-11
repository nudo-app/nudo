//! A task's labels, shown read-only as pills in its own colors: on the line below its
//! title in the list, after the due date and the project, and on a line under the title
//! in the detail, and under each subtask in the detail.

use nudo_core::model::Label;
use ratatui::style::{Color, Style};

use super::*;
use crate::tui::shared::theme::Theme;

/// A 24-bit terminal, which shows the labels in their own colors.
fn truecolor() -> Theme {
    Theme::new(false, true)
}

/// Gives the task `id` these labels, reloading as the worker does.
pub(super) fn give_labels(app: &mut App, id: TaskId, labels: &[(&str, &str)]) {
    let mut tasks = app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == id).unwrap();
    let project = task.project_id;
    task.labels = labels
        .iter()
        .map(|(name, color)| label(name, color, project))
        .collect::<Vec<Label>>();
    set_tasks(app, tasks);
}

/// The screen `width`×`height`, as its rows, without the selection bar.
fn rows(app: &mut App, width: u16, height: u16) -> Vec<String> {
    render(app, width, height)
        .lines()
        .map(|l| l.replace(['▌', '▐'], " ").trim_end().to_string())
        .collect()
}

/// The rows from the one holding `title` on, `width` columns wide.
fn rows_from(app: &mut App, title: &str, width: u16) -> Vec<String> {
    let rows = rows(app, width, 30);
    let at = rows
        .iter()
        .position(|r| r.contains(title))
        .unwrap_or_else(|| panic!("no row for {title}: {rows:#?}"));
    rows[at..].to_vec()
}

/// The style of the first cell of `text` on the first row, at or after the one holding
/// `title`, that has it, on a screen `width` columns wide.
fn style_of(app: &mut App, title: &str, text: &str, width: u16) -> Style {
    let mut terminal = Terminal::new(TestBackend::new(width, 30)).unwrap();
    draw(&mut terminal, app);
    let buffer = terminal.backend().buffer();
    let line = |y: u16| -> String { (0..width).map(|x| buffer[(x, y)].symbol()).collect() };
    let from = (0..30).find(|&y| line(y).contains(title)).unwrap();
    let y = (from..30).find(|&y| line(y).contains(text)).unwrap();
    let row = line(y);
    let x = row[..row.find(text).unwrap()].chars().count();
    buffer[(u16::try_from(x).unwrap(), y)].style()
}

fn colors(style: Style) -> (Option<Color>, Option<Color>) {
    (style.bg, style.fg)
}

#[test]
fn labels_follow_the_due_date_below_the_title_in_their_colors() {
    let mut f = Fixture::standard().with_theme(truecolor()).build();
    give_labels(&mut f.app, f.late, &[("bug", "d93f0b"), ("ui", "fbca04")]);
    let rows = rows_from(&mut f.app, "late one", 50);
    assert_eq!(rows[1], "     ◷ 15 Oct  bug   ui", "{rows:#?}");
    assert_eq!(rows[2], "", "the row ends there: {rows:#?}");
    let bug = style_of(&mut f.app, "late one", "bug", 50);
    assert_eq!(
        colors(bug),
        (
            Some(Color::Rgb(0xd9, 0x3f, 0x0b)),
            Some(Color::Rgb(255, 255, 255))
        )
    );
    let ui = style_of(&mut f.app, "late one", "ui", 50);
    assert_eq!(
        colors(ui),
        (
            Some(Color::Rgb(0xfb, 0xca, 0x04)),
            Some(Color::Rgb(0, 0, 0))
        )
    );
    // The pill box starts a column before the name.
    assert_eq!(style_of(&mut f.app, "late one", " bug", 50).bg, bug.bg);
}

#[test]
fn without_truecolor_labels_take_the_nearest_of_256_colors() {
    let mut f = fixture();
    give_labels(&mut f.app, f.late, &[("bug", "d93f0b")]);
    let bug = style_of(&mut f.app, "late one", "bug", 50);
    assert_eq!(
        colors(bug),
        (Some(Color::Indexed(166)), Some(Color::Indexed(231)))
    );
}

#[test]
fn a_task_without_a_due_date_gets_a_line_for_its_labels_alone() {
    let mut f = fixture();
    let someday = f.app.data().tasks().iter().find(|t| t.title == "someday");
    let someday = someday.unwrap().id;
    assert!(!rows_from(&mut f.app, "someday", 50)[1].contains("bug"));
    give_labels(&mut f.app, someday, &[("bug", "d93f0b")]);
    let rows = rows_from(&mut f.app, "someday", 50);
    assert_eq!(rows[1], "      bug", "{rows:#?}");
}

#[test]
fn a_subtask_shows_its_labels_too() {
    let mut f = fixture();
    give_labels(&mut f.app, f.child, &[("waiting", "c5def5")]);
    let rows = rows_from(&mut f.app, "a subtask", 50);
    assert_eq!(rows[1], "         waiting", "{rows:#?}");
}

#[test]
fn in_a_global_view_the_project_leads_the_title_and_the_labels_go_below() {
    let mut f = fixture();
    give_labels(&mut f.app, f.today, &[("bug", "d93f0b")]);
    f.app.handle_key(key(KeyCode::Char('3')));
    assert_eq!(f.app.list().view(), View::All);
    let rows = rows_from(&mut f.app, "due today", 50);
    assert!(rows[0].starts_with("   ○ nudo › due today "), "{rows:#?}");
    assert!(rows[0].ends_with('⏶'), "{rows:#?}");
    assert_eq!(rows[1], "   │  bug", "{rows:#?}");
}

#[test]
fn with_icons_a_label_pill_has_round_caps_and_the_date_has_none() {
    let mut f = Fixture::standard()
        .with_theme(truecolor())
        .with_icons()
        .build();
    give_labels(&mut f.app, f.late, &[("bug", "d93f0b")]);
    let rows = rows_from(&mut f.app, "late one", 50);
    assert_eq!(rows[1], "     ⏰ 15 Oct \u{e0b6}bug\u{e0b4}", "{rows:#?}");
    let cap = style_of(&mut f.app, "late one", "\u{e0b6}bug", 50);
    assert_eq!(cap.fg, Some(Color::Rgb(0xd9, 0x3f, 0x0b)));
    assert_ne!(cap.bg, Some(Color::Rgb(0xd9, 0x3f, 0x0b)));
}

#[test]
fn labels_that_do_not_fit_wrap_and_a_long_one_is_cut() {
    let mut f = fixture();
    give_labels(
        &mut f.app,
        f.late,
        &[
            ("priority: high", "b60205"),
            ("type/bug", "d93f0b"),
            ("a label far too long to fit in a row this narrow", "0e8a16"),
        ],
    );
    let rows = rows_from(&mut f.app, "late one", 34);
    let below: Vec<&str> = rows[1..5].iter().map(String::as_str).collect();
    assert_eq!(
        below,
        [
            "     ◷ 15 Oct  priority: high",
            "      type/bug",
            "      a label far too long to…",
            "",
        ],
        "{rows:#?}"
    );
    // Every row fits in the list, at any width.
    for width in 8..=60 {
        for row in render(&mut f.app, width, 30).lines() {
            assert!(row.chars().count() <= usize::from(width), "{width}: {row}");
        }
    }
}

#[test]
fn a_completed_task_fades_its_labels() {
    let mut f = fixture_with_recent_work();
    let done = f
        .app
        .data()
        .tasks()
        .iter()
        .find(|t| t.title == "done here today");
    let done = done.unwrap().id;
    give_labels(&mut f.app, done, &[("bug", "d93f0b")]);
    f.app.handle_key(key(KeyCode::Char('1')));
    let (bg, fg) = f.app.chrome().theme().done_pill();
    let style = style_of(&mut f.app, "done here today", "bug", 50);
    assert_eq!(colors(style), (Some(bg), Some(fg)));
}

#[test]
fn clicking_the_label_line_selects_the_task() {
    let mut f = fixture();
    give_labels(&mut f.app, f.later, &[("bug", "d93f0b")]);
    select(&mut f.app, f.late);
    let screen = render(&mut f.app, 50, 20);
    let (_, title_row) = spot(&screen, "next week");
    let (x, row) = spot(&screen, "bug");
    // On the line of its due date.
    assert_eq!(row, title_row + 1, "{screen}");
    click(&mut f.app, (x, row));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.later));
}

#[test]
fn the_detail_shows_the_labels_under_the_title() {
    let mut f = Fixture::standard().with_theme(truecolor()).build();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let rows = rows(&mut f.app, 127, 24);
    let title = rows
        .iter()
        .position(|r| r.contains("│ ○ due today"))
        .unwrap();
    assert!(
        rows[title + 1].contains("│╭───────────┬"),
        "no labels, no line: {rows:#?}"
    );

    give_labels(
        &mut f.app,
        f.today,
        &[("bug", "d93f0b"), ("type/ui", "fbca04")],
    );
    let rows = render(&mut f.app, 127, 35);
    let rows: Vec<&str> = rows.lines().collect();
    let title = rows
        .iter()
        .position(|r| r.contains("│ ○ due today"))
        .unwrap();
    assert!(
        rows[title + 1].ends_with("│    bug   type/ui                          │"),
        "{rows:#?}"
    );
    assert!(rows[title + 2].contains("│╭───────────┬"), "{rows:#?}");
    // In the detail as in the list, a label has its own colors.
    let style = style_of(&mut f.app, "│ ○ due today", "type/ui", 127);
    assert_eq!(style.bg, Some(Color::Rgb(0xfb, 0xca, 0x04)));
}

#[test]
fn a_narrow_detail_wraps_its_labels_and_keeps_the_subtasks_clickable() {
    let mut f = Fixture::standard().with_size(40, 40).build();
    give_labels(
        &mut f.app,
        f.today,
        &[
            ("priority: high", "b60205"),
            ("type/bug", "d93f0b"),
            ("ui", "fbca04"),
            ("needs review", "0e8a16"),
        ],
    );
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    assert!(f.app.detail_open());
    let screen = render(&mut f.app, 40, 40);
    let rows: Vec<&str> = screen.lines().collect();
    let title = rows.iter().position(|r| r.contains("○ due today")).unwrap();
    assert_eq!(
        rows[title + 1].trim(),
        "priority: high   type/bug   ui",
        "{screen}"
    );
    assert_eq!(rows[title + 2].trim(), "needs review", "{screen}");
    assert!(rows[title + 3].contains("───"), "{screen}");
    // The lines below still map to the subtasks they show.
    click(&mut f.app, spot(&screen, "a subtask"));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
}

/// Opens `due today` in the detail, its subtask having these labels.
fn subtask_with_labels(theme: Theme, labels: &[(&str, &str)]) -> Fixture {
    let mut f = Fixture::standard().with_theme(theme).build();
    give_labels(&mut f.app, f.child, labels);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    assert!(f.app.detail_open());
    f
}

/// The detail's row under its subtask's title on a screen `width`×24, with where the
/// last `text` is on it, as (column, row).
fn under_the_subtask(app: &mut App, text: &str, width: u16) -> (String, (u16, u16)) {
    let screen = render(app, width, 35);
    let rows: Vec<&str> = screen.lines().collect();
    let title = (rows.iter())
        .position(|r| r.contains("│  ○ a subtask") || r.contains("│▐ ○ a subtask"))
        .unwrap_or_else(|| panic!("no subtask in the detail:\n{screen}"));
    let row = rows[title + 1];
    let at = row
        .rfind(text)
        .unwrap_or_else(|| panic!("no {text}:\n{screen}"));
    let x = u16::try_from(row[..at].chars().count()).unwrap();
    (row.to_string(), (x, u16::try_from(title + 1).unwrap()))
}

#[test]
fn the_detail_shows_a_subtasks_labels_under_its_title() {
    let mut f = subtask_with_labels(truecolor(), &[("waiting", "c5def5")]);
    let (row, (x, y)) = under_the_subtask(&mut f.app, "waiting", 127);
    // Lined up with the subtask's title, after the selection bar's column and the check.
    assert!(
        row.ends_with("│     waiting                               │"),
        "{row}"
    );
    let mut terminal = Terminal::new(TestBackend::new(127, 35)).unwrap();
    draw(&mut terminal, &mut f.app);
    let style = terminal.backend().buffer()[(x, y)].style();
    assert_eq!(style.bg, Some(Color::Rgb(0xc5, 0xde, 0xf5)));
}

/// The detail's rows from the subtask `a subtask` on, comfortable, on a screen `width`x30.
fn comfortable_subtask_rows(labels: &[(&str, &str)], width: u16) -> Vec<String> {
    let mut f = subtask_with_labels(truecolor(), labels);
    f.app.set_density(nudo_core::config::Density::Comfortable);
    let screen = render(&mut f.app, width, 40);
    let rows: Vec<String> = screen.lines().map(str::to_string).collect();
    let at = (rows.iter())
        .position(|r| r.contains("a subtask"))
        .unwrap_or_else(|| panic!("no subtask:\n{screen}"));
    rows[at..].to_vec()
}

#[test]
fn a_comfortable_subtask_s_labels_follow_its_title_when_they_all_fit() {
    let rows = comfortable_subtask_rows(&[("waiting", "c5def5"), ("ui", "fbca04")], 127);
    assert!(rows[0].contains("a subtask  waiting   ui"), "{rows:#?}");
    assert!(!rows[1].contains("waiting"), "{rows:#?}");
}

#[test]
fn a_comfortable_subtask_s_labels_go_below_when_one_does_not_fit() {
    // "waiting" fits after the title, "needs review" does not: both go below it.
    let labels = [("waiting", "c5def5"), ("needs review", "0e8a16")];
    let rows = comfortable_subtask_rows(&labels, 32);
    assert!(!rows[0].contains("waiting"), "{rows:#?}");
    assert!(rows[1].contains("waiting   needs review"), "{rows:#?}");
}

#[test]
fn clicking_a_subtasks_label_line_highlights_the_subtask() {
    let mut f = subtask_with_labels(truecolor(), &[("waiting", "c5def5")]);
    let (_, at) = under_the_subtask(&mut f.app, "waiting", 127);
    click(&mut f.app, at);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    // The click takes no label off it.
    let child = f.app.data().tasks().iter().find(|t| t.id == f.child);
    assert_eq!(child.unwrap().labels.len(), 1);
}

#[test]
fn a_highlighted_subtask_marks_its_label_lines_too() {
    let mut f = subtask_with_labels(truecolor(), &[("waiting", "c5def5")]);
    let (row, _) = under_the_subtask(&mut f.app, "waiting", 127);
    assert!(!row.contains("│▐"), "{row}");
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    let (row, _) = under_the_subtask(&mut f.app, "waiting", 127);
    assert!(row.contains("│▐    waiting"), "{row}");
}

#[test]
fn a_completed_subtask_fades_its_labels_in_the_detail() {
    let mut f = subtask_with_labels(truecolor(), &[("waiting", "c5def5")]);
    let mut tasks = f.app.data().tasks().to_vec();
    let child = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    child.completed_at = Some(chrono::Utc::now());
    set_tasks(&mut f.app, tasks);
    let screen = render(&mut f.app, 127, 35);
    let title = (screen.lines())
        .position(|r| r.contains("│  ◉ a subtask"))
        .unwrap_or_else(|| panic!("{screen}"));
    let row: &str = screen.lines().nth(title + 1).unwrap();
    let x = u16::try_from(row[..row.rfind("waiting").unwrap()].chars().count()).unwrap();
    let mut terminal = Terminal::new(TestBackend::new(127, 35)).unwrap();
    draw(&mut terminal, &mut f.app);
    let style = terminal.backend().buffer()[(x, u16::try_from(title + 1).unwrap())].style();
    let (bg, fg) = f.app.chrome().theme().done_pill();
    assert_eq!(colors(style), (Some(bg), Some(fg)));
}

#[test]
fn a_narrow_detail_wraps_a_subtasks_labels_and_each_line_is_the_subtasks() {
    for text in ["priority", "needs review"] {
        let mut f = Fixture::standard().with_size(40, 40).build();
        give_labels(
            &mut f.app,
            f.child,
            &[
                ("priority: high", "b60205"),
                ("type/bug", "d93f0b"),
                ("needs review", "0e8a16"),
            ],
        );
        select(&mut f.app, f.today);
        f.app.handle_key(key(KeyCode::Right));
        let screen = render(&mut f.app, 40, 40);
        let rows: Vec<&str> = screen.lines().collect();
        let title = rows.iter().position(|r| r.contains("○ a subtask")).unwrap();
        assert_eq!(
            rows[title + 1].trim(),
            "priority: high   type/bug",
            "{screen}"
        );
        assert_eq!(rows[title + 2].trim(), "needs review", "{screen}");
        click(&mut f.app, spot(&screen, text));
        assert_eq!(
            f.app.detail_subtask().map(|t| t.id),
            Some(f.child),
            "{text}"
        );
    }
}
