//! The task detail: how it lays out, and how long a frame of it takes.
//!
//! [`detail_frame_time`] is a benchmark, ignored by default, and so are the other frame
//! benchmarks (`long_detail_frame_time`, [`detail_key_frame_time`],
//! `three_details_frame_time`). Run them in a release
//! build only, one at a time so that they are not measured together:
//!
//! ```text
//! cargo test -p nudo --release --all-features --locked --bin nudo -- --ignored frame_time --nocapture --test-threads=1
//! ```
//!
//! The `bench` job of the CI runs that command on pull requests that touch `tui/` and by
//! hand, without blocking the merge: the table stays in its log.

use ratatui::buffer::Buffer;

use super::large_lists::{
    FRAME_BUDGET_MS, FRAMES, HEIGHT, WARM_UP, WIDTH, seeded, stats, timed_frame,
};
use super::*;
use crate::tui::app::frame_map::FrameMap;
use crate::tui::view::{self, panel::PanelProps};

#[test]
fn a_wrapped_subtask_continues_under_its_id() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let sub = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    sub.title = "a subtask title that wraps over the line".into();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('i')));
    let screen = render(&mut f.app, 83, 30);
    let lines: Vec<&str> = screen.lines().collect();
    let row = lines
        .iter()
        .position(|l| l.contains("a subtask title"))
        .unwrap_or_else(|| panic!("no subtask in:\n{screen}"));
    // The id of the subtask with the column it starts at, and the panel's border before it.
    let id = lines[row].chars().position(|c| c == '[').expect("the id");
    let edge = (lines[row].chars().take(id).collect::<Vec<_>>())
        .iter()
        .rposition(|c| *c == '│')
        .expect("the panel")
        + 1;
    // The line below starts under the id, not under the title.
    let below: Vec<char> = lines[row + 1].chars().collect();
    assert_eq!(
        below[edge..id].iter().collect::<String>(),
        " ".repeat(id - edge),
        "under the id, at column {id}"
    );
    assert!(
        below[id..].iter().any(|c| c.is_alphanumeric()),
        "the rest of the title: {below:?}"
    );
}

/// The foreground of the cell that holds `needle`'s first character, on the painted frame.
fn fg_of(app: &mut App, needle: &str) -> ratatui::style::Color {
    let mut terminal = Terminal::new(TestBackend::new(127, 30)).unwrap();
    draw(&mut terminal, app);
    let buffer = terminal.backend().buffer();
    let text = buffer_text(buffer);
    let (row, line) = text
        .lines()
        .enumerate()
        .find(|(_, l)| l.contains(needle))
        .unwrap_or_else(|| panic!("no {needle:?} in:\n{text}"));
    let col = line[..line.find(needle).unwrap()].chars().count();
    buffer[(u16::try_from(col).unwrap(), u16::try_from(row).unwrap())].fg
}

#[test]
fn the_highlighted_subtask_keeps_the_color_of_its_code_unless_it_is_completed() {
    let code = crate::tui::shared::theme::Theme::default().code_style().fg;
    let code = code.expect("a code color");
    for completed in [false, true] {
        let mut f = fixture();
        let mut tasks = f.app.data().tasks().to_vec();
        let sub = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
        sub.title = "run `zzcode` now".into();
        if completed {
            sub.completed_at = Some(sub.created_at);
        }
        set_tasks(&mut f.app, tasks);
        select(&mut f.app, f.today);
        f.app.handle_key(key(KeyCode::Right));
        f.app.handle_key(key(KeyCode::Down));
        assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
        let fg = fg_of(&mut f.app, "zzcode");
        assert_eq!(fg == code, !completed, "completed: {completed}, fg: {fg:?}");
    }
}

#[test]
fn moving_in_an_open_task_scrolls_it_and_keeps_the_selection() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let notes: Vec<String> = (1..=30).map(|i| format!("line {i}")).collect();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n");
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let selected = f.app.list().selected();

    assert!(!render(&mut f.app, 127, 20).contains("line 30"));
    for _ in 0..5 {
        f.app.handle_key(key(KeyCode::Down));
    }
    assert_eq!(f.app.list().selected(), selected);
    let screen = render(&mut f.app, 127, 20);
    assert!(
        !screen.contains("│ ○ due today"),
        "scrolled past the title: {screen}"
    );

    f.app.handle_key(key(KeyCode::End));
    let end = render(&mut f.app, 127, 20);
    assert!(end.contains("line 30"), "{end}");
    assert!(end.contains("+ comment"), "the comments come last: {end}");
    // Scrolling past the end is capped, so one step up moves at once.
    f.app.handle_key(key(KeyCode::Up));
    assert_ne!(render(&mut f.app, 127, 20), end);
    assert_eq!(f.app.list().selected(), selected);

    // Closed, the arrows move through the list again.
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Down));
    assert_ne!(f.app.list().selected(), selected);
}

#[test]
fn arrows_in_an_open_task_go_through_its_subtasks() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let selected = f.app.list().selected();
    let screen = render(&mut f.app, 127, 30);
    assert!(screen.contains("SUBTASKS  1/1"), "{screen}");

    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.list().selected(), selected);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    // Keys act on the highlighted subtask.
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('x'))),
        Some(Effect::set_done(&f.app, f.child, true))
    );
    f.app.handle_key(key(KeyCode::Char('e')));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Title(f.child)));
    f.app.handle_key(key(KeyCode::Esc));
    // With a subtask highlighted, a adds to the open task.
    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(matches!(
        f.app.modal(),
        Modal::Input(i) if matches!(i.kind, InputKind::Add { parent, .. } if parent == Some(f.today))
    ));
    f.app.handle_key(key(KeyCode::Esc));

    // Up goes back to the task itself.
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(f.app.detail_subtask(), None);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('x'))),
        Some(Effect::set_done(&f.app, f.today, true))
    );

    // → opens the highlighted subtask.
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    assert!(f.app.detail_open());
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.child));
}

#[test]
fn a_in_an_open_subtask_adds_a_subtask_to_it() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));

    f.app.handle_key(key(KeyCode::Char('a')));
    let Modal::Input(input) = f.app.modal() else {
        panic!("no input: {:?}", f.app.modal());
    };
    assert!(matches!(input.kind, InputKind::Add { parent, .. } if parent == Some(f.child)));
}

#[test]
fn enter_in_the_open_task_opens_the_highlighted_subtask_like_right() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.child));
    // With nothing highlighted and no link chosen, it does nothing.
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
}

#[test]
fn left_in_an_open_subtask_goes_back_to_its_parent() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.focus(), Focus::Detail);

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.focus(), Focus::Detail);

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn left_in_an_open_subtask_without_its_parent_in_the_view_goes_to_the_list() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let child = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    child.due_date = Some(day(TODAY));
    let today = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    today.due_date = Some(day("2026-10-24"));
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('1')));
    assert_eq!(f.app.parent_in_view(), None);
    select(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.parent_in_view(), None);

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn right_on_a_subtask_outside_the_view_opens_it_alone_and_left_goes_back() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.child).unwrap().due_date = Some(day("2026-10-24"));
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));

    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.focus(), Focus::Detail);
    // The list stays where it was, and keeps the subtask open through a redraw.
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
    render(&mut f.app, 140, 20);
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
}

#[test]
fn a_task_chosen_in_the_list_replaces_a_subtask_opened_alone() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.child).unwrap().due_date = Some(day("2026-10-24"));
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));

    f.focus(Focus::List);
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.late));
}

#[test]
fn completed_subtasks_go_last_the_most_recent_first() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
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
fn switching_view_closes_the_task_and_forgets_its_place() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.detail_scroll(), Some(1));

    f.app.handle_key(key(KeyCode::Char('2')));
    assert!(matches!(f.app.focus(), Focus::List));
    f.app.handle_key(key(KeyCode::Char('1')));
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.detail_subtask(), None);
    assert_eq!(f.app.detail_scroll(), Some(0));
}

#[test]
fn top_in_an_open_task_clears_the_highlight_and_the_scroll() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_scroll(), Some(1));

    f.app.handle_key(key(KeyCode::Home));
    assert!(f.app.detail_open());
    assert_eq!(f.app.detail_subtask(), None);
    assert_eq!(f.app.detail_scroll(), Some(0));
}

#[test]
fn help_wraps_long_descriptions() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    let screen = render(&mut f.app, 30, 200);
    assert!(screen.contains("esc close"), "{screen}");
    super::language::assert_help_is_whole(&screen);
    // A continuation row has no bullet: it starts under the description.
    assert!(
        (screen.lines()).any(|l| l.starts_with("    ") && !l[4..].starts_with(' ')),
        "{screen}"
    );

    // When the wrapped rows do not fit, it scrolls to the last one.
    let screen = render(&mut f.app, 30, 8);
    assert!(screen.contains("↑↓ scroll"), "{screen}");
    let (_, quit) = crate::tui::shared::keymap::help_rows().last().unwrap();
    let last_word = quit.split_whitespace().last().unwrap().to_string();
    f.app.handle_key(key(KeyCode::End));
    let screen = render(&mut f.app, 30, 8);
    assert!(screen.contains(&last_word), "{screen}");
}

#[test]
fn help_scrolls_when_it_does_not_fit() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    let screen = render(&mut f.app, 60, 12);
    assert!(screen.contains("↑↓ scroll"), "{screen}");
    assert!(!screen.contains("Quit"), "{screen}");

    f.app.handle_key(key(KeyCode::Down));
    assert!(matches!(f.app.modal(), Modal::Help(_)), "the arrows scroll");
    let screen = render(&mut f.app, 60, 12);
    assert!(!screen.contains("Navigation"), "{screen}");

    f.app.handle_key(key(KeyCode::Up));
    assert!(
        matches!(f.app.modal(), Modal::Help(_)),
        "up scrolls back up"
    );
    let screen = render(&mut f.app, 60, 12);
    assert!(screen.contains("Navigation"), "{screen}");
    f.app.handle_key(key(KeyCode::Down));
    assert!(matches!(f.app.modal(), Modal::Help(_)), "down scrolls down");

    f.app.handle_key(key(KeyCode::End));
    f.app.handle_key(key(KeyCode::Down));
    assert!(
        matches!(f.app.modal(), Modal::Help(_)),
        "the last row does not close it"
    );
    let screen = render(&mut f.app, 60, 12);
    assert!(screen.contains("Quit"), "{screen}");

    // A taller window brings the offset back; movement keeps the help open and any other
    // key closes it.
    let screen = render(&mut f.app, 60, 80);
    assert!(screen.contains("esc close"), "{screen}");
    assert!(screen.contains("Navigation"), "{screen}");
    f.app.handle_key(key(KeyCode::Down));
    assert!(
        matches!(f.app.modal(), Modal::Help(_)),
        "it fits, down keeps it open"
    );
    f.app.handle_key(key(KeyCode::Char('x')));
    assert_eq!(*f.app.modal(), Modal::None);

    // It opens at the top, and a key that does not move closes it.
    f.app.handle_key(key(KeyCode::Char('?')));
    let screen = render(&mut f.app, 60, 12);
    assert!(screen.contains("Navigation"), "{screen}");
    f.app.handle_key(key(KeyCode::Char('x')));
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn help_and_detail_render() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    assert!(render(&mut f.app, 100, 80).contains("esc close"));
    f.app.handle_key(key(KeyCode::Down));
    assert!(
        matches!(f.app.modal(), Modal::Help(_)),
        "down keeps help open"
    );
    f.app.handle_key(key(KeyCode::Char('x')));
    assert_eq!(*f.app.modal(), Modal::None, "any other key closes help");

    f.app.handle_key(key(KeyCode::Char('?')));
    let screen = render(&mut f.app, 127, 80);
    for (keys, what) in crate::tui::shared::keymap::help_rows() {
        assert!(
            (screen.lines()).any(|l| l.contains(&format!("• {what} ")) && l.contains(keys)),
            "{keys} {what} in:\n{screen}"
        );
    }
    f.app.handle_key(key(KeyCode::Esc));

    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 127, 44);
    assert!(screen.contains("project   │ nudo"), "{screen}");
    assert!(screen.contains("○ a subtask"), "{screen}");
    assert!(screen.contains("None yet"), "{screen}");
    assert!(screen.contains("SUBTASKS  1/1"), "{screen}");
    let id = nudo_core::model::short_id(&f.today);
    assert!(screen.contains(&format!("id        │ {id}")), "{screen}");
    assert!(
        screen.contains("○ due today\n") || screen.contains("○ due today "),
        "{screen}"
    );
    assert!(!screen.contains("a add"), "{screen}");

    f.app.handle_key(key(KeyCode::Esc));
    assert!(render(&mut f.app, 127, 20).contains("a add"));
}

#[test]
fn long_subtask_title_wraps_under_itself() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let sub = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    sub.title = "wrapped ".repeat(10);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));

    let column = |line: &str| line.chars().position(|c| c == 'w');
    let rows = |screen: &str| -> Vec<String> {
        let lines = screen.lines().filter(|l| l.contains("wrapped"));
        lines.map(String::from).collect()
    };
    let screen = render(&mut f.app, 40, 30);
    let wrapped = rows(&screen);
    assert!(wrapped.len() > 1, "{screen}");
    assert!(wrapped[0].contains("○ wrapped"), "{screen}");
    let title_column = column(&wrapped[0]);
    assert!(
        wrapped.iter().all(|l| column(l) == title_column),
        "{screen}"
    );

    // Selected, every row of the subtask is marked.
    f.app.handle_key(key(KeyCode::Down));
    let screen = render(&mut f.app, 40, 30);
    let wrapped = rows(&screen);
    assert!(wrapped.iter().all(|l| l.contains('▐')), "{screen}");
    assert!(
        wrapped.iter().all(|l| column(l) == title_column),
        "{screen}"
    );
}

#[test]
fn a_detail_narrower_than_a_panel_is_cut_at_the_right_edge_not_squeezed() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render_text(&mut f.app, 20, 20);
    let lines: Vec<&str> = screen.lines().collect();
    let due = lines
        .iter()
        .position(|l| l.contains(" due"))
        .expect(&screen);
    // Drawn as at the least width of a panel, 32 columns, and cut at the 20th: the table
    // keeps its columns, where a squeezed one would wrap its values under their labels.
    assert!(lines[due].starts_with("│ due       │ Thu 15"), "{screen}");
    // It scrolls: the column before the scrollbar stays blank, so the date wraps once more.
    assert!(lines[due + 1].starts_with("│           │ 2026"), "{screen}");
    assert!(
        lines[due + 2].starts_with("│           │ · 4 da"),
        "{screen}"
    );
    assert!(lines.iter().all(|l| l.chars().count() <= 20), "{screen}");
}

/// `time` of `date`, in the local time zone.
fn local(date: &str, time: &str) -> chrono::DateTime<chrono::Utc> {
    day(date)
        .and_time(time.parse().unwrap())
        .and_local_timezone(chrono::Local)
        .unwrap()
        .to_utc()
}

#[test]
fn comments_follow_the_notes_oldest_first() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 127, 50);
    assert!(
        screen.contains("COMMENTS  0") && screen.contains("+ comment"),
        "no comments, a header with its button: {screen}"
    );

    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.notes_md = "the notes".into();
    task.comments = vec![
        comment(f.today, "the first comment", local("2026-10-15", "12:00")),
        comment(f.today, "a **second** one", local(TODAY, "09:05")),
    ];
    set_tasks(&mut f.app, tasks);
    let screen = render(&mut f.app, 127, 50);
    let order = [
        "the notes",
        "COMMENTS  2",
        "15 Oct 12:00",
        "the first comment",
        "today 09:05",
        "a second one",
    ]
    .map(|text| spot(&screen, text).1);
    assert!(order.is_sorted(), "{order:?}: {screen}");
    // The byline and the body start at the same column.
    let (date_col, _) = spot(&screen, "15 Oct 12:00");
    let (body_col, _) = spot(&screen, "the first comment");
    assert_eq!(body_col, date_col, "{screen}");
}

/// Opens `due today`, goes down to its subtask and returns the fixture.
fn subtask_opened_from_its_parent() -> Fixture {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    f
}

#[test]
fn left_in_a_subtask_opened_from_the_list_goes_to_the_list() {
    let mut f = fixture();
    select(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Right));
    assert!(f.app.parent_in_view().is_some());
    assert_eq!(f.app.focus(), Focus::Detail);

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.child));
}

#[test]
fn left_goes_to_the_list_when_the_subtask_changed_parent() {
    let mut f = subtask_opened_from_its_parent();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks
        .iter_mut()
        .find(|t| t.id == f.child)
        .unwrap()
        .parent_id = Some(f.late);
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.parent_in_view(), Some(f.late));

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
}

#[test]
fn left_goes_back_to_a_parent_that_a_reload_takes_out_of_the_view() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.child).unwrap().due_date = Some(day(TODAY));
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('1')));
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.parent_in_view(), Some(f.today));

    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().due_date = Some(day("2026-10-24"));
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.parent_in_view(), None);

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

#[test]
fn coming_back_to_a_subtask_from_the_list_keeps_where_it_was_opened_from() {
    let mut f = subtask_opened_from_its_parent();
    f.app.set_focus(Focus::List);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

/// What a frame of a large detail may take in a release build, in milliseconds.
const DETAIL_FRAME_BUDGET_MS: f64 = 2.0;

/// A Markdown block of notes: a heading, a paragraph with inline styles, a list and code.
fn notes_block(i: usize) -> String {
    format!(
        "## Part {i}\n\nA paragraph with **bold**, `code` and a [link](https://example.com/{i}) \
         that goes on long enough to wrap in the detail more than once.\n\n- first item of {i}\n\
         - second item of {i}\n\n```\nlet x = {i};\n```\n\n"
    )
}

#[test]
#[ignore = "a benchmark: run it in release, see the module docs"]
#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a benchmark whose output is its timing"
)]
fn detail_frame_time() {
    if cfg!(debug_assertions) {
        eprintln!(
            "warning: this is a debug build, about 11 times slower than a release one; \
             this number means nothing. Run it with --release."
        );
    }
    let mut app = seeded(5_000);
    let mut tasks = app.data().tasks().to_vec();
    let sub = tasks
        .iter()
        .position(|t| t.title == "Task 9 of the seeded list")
        .expect("a subtask, with its parent");
    let id = tasks[sub].id;
    tasks[sub].notes_md = (0..12).map(notes_block).collect();
    let now = chrono::Utc::now();
    tasks[sub].comments = (0..30)
        .map(|i| {
            super::fixture::comment(
                id,
                &format!(
                    "Comment {i} with **bold** and `code`, long enough to wrap in the detail."
                ),
                now,
            )
        })
        .collect();
    tasks[sub].depends_on = tasks
        .iter()
        .skip(20)
        .take(10)
        .map(|t| nudo_core::model::TaskRef {
            id: t.id,
            project_id: t.project_id,
            title: t.title.clone(),
            completed_at: t.completed_at,
        })
        .collect();
    // A tree under it: 10 chains of 6 levels, so three show and three are counted.
    let mut parent = id;
    for (n, at) in (100..160).enumerate() {
        tasks[at].parent_id = Some(if n % 6 == 0 { id } else { parent });
        tasks[at].project_id = tasks[sub].project_id;
        parent = tasks[at].id;
    }
    set_tasks(&mut app, tasks);
    select(&mut app, id);
    app.handle_key(key(KeyCode::Right));
    assert_eq!(app.open_task().map(|t| t.id), Some(id));
    assert_eq!(app.detail_tree(id).total, 60);

    // The detail alone, beside nothing: the 5,000 tasks cost a frame of the list, not this.
    let area = Rect::new(0, 0, WIDTH, HEIGHT);
    let panel = PanelProps {
        focused: true,
        framed: true,
        nav: None,
    };
    let mut buf = Buffer::empty(area);
    let mut render = || {
        let start = std::time::Instant::now();
        view::draw_detail(
            &app,
            &mut FrameMap::default(),
            area,
            panel,
            app.detail().task().unwrap(),
            &mut buf,
        );
        start.elapsed()
    };
    for _ in 0..WARM_UP {
        render();
    }
    let (median, max) = stats((0..FRAMES).map(|_| render()).collect());
    println!(
        "detail_frame_time: {WIDTH}x{HEIGHT}, 5000 tasks, an open one with 12 notes blocks, 30 \
         comments, a parent, 10 dependencies and 60 tasks under it; median / max of {FRAMES}: {median:.3} / {max:.3} ms"
    );
    if !cfg!(debug_assertions) {
        assert!(
            median < DETAIL_FRAME_BUDGET_MS,
            "a frame of the detail takes {median:.3} ms, over {DETAIL_FRAME_BUDGET_MS} ms"
        );
    }
}

/// A note of `lines` list items of about 105 characters each, with inline styles and links.
fn long_notes(lines: usize) -> String {
    (0..lines)
        .map(|i| {
            format!(
                "- Item {i} with **bold**, `code` and a [link](https://example.com/{i}) in a \
                 line that goes on to fill it up.\n"
            )
        })
        .collect()
}

/// The median and maximum of a full frame of 5,000 tasks with a task open whose note has
/// `lines` lines and that has `comments` comments, in a terminal `width` columns wide.
fn long_detail_timing(lines: usize, comments: usize, width: u16) -> (f64, f64, f64) {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut app = seeded(5_000);
    let mut tasks = app.data().tasks().to_vec();
    let sub = tasks
        .iter()
        .position(|t| t.title == "Task 9 of the seeded list")
        .expect("a task");
    let id = tasks[sub].id;
    tasks[sub].notes_md = long_notes(lines);
    let now = chrono::Utc::now();
    tasks[sub].comments = (0..comments)
        .map(|i| {
            super::fixture::comment(
                id,
                &format!(
                    "Comment {i} with **bold** and `code`, long enough to wrap in the detail."
                ),
                now,
            )
        })
        .collect();
    set_tasks(&mut app, tasks);
    app.set_sidebar_fits(width >= crate::tui::shared::layout::SIDEBAR_MIN_WIDTH);
    select(&mut app, id);
    app.handle_key(key(KeyCode::Right));
    assert_eq!(app.open_task().map(|t| t.id), Some(id));
    let mut terminal = Terminal::new(TestBackend::new(width, HEIGHT)).unwrap();
    for _ in 0..WARM_UP {
        timed_frame(&mut terminal, &mut app);
    }
    let times: Vec<_> = (0..FRAMES)
        .map(|_| timed_frame(&mut terminal, &mut app))
        .collect();
    let min = times.iter().min().map_or(0.0, |d| d.as_secs_f64() * 1000.0);
    let (median, max) = stats(times);
    (median, max, min)
}

/// A task open with a note of about 100,000 characters, with and without 100 comments, at
/// 120 columns (the detail beside the list) and at 80 (alone), must still draw within a
/// frame's budget. The shorter notes and the 2,000 lines with 100 comments, which no note
/// can hold (`MAX_NOTES_CHARS`), are only printed.
#[test]
#[ignore = "a benchmark: run it in release, see the module docs"]
#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a benchmark whose output is its timing"
)]
fn long_detail_frame_time() {
    if cfg!(debug_assertions) {
        eprintln!(
            "warning: this is a debug build; the numbers mean nothing. Run it with --release."
        );
    }
    println!(
        "long_detail_frame_time: 5000 tasks, median / max (min) of {FRAMES} full frames, in ms"
    );
    for (lines, comments) in [(100, 0), (300, 20), (2_000, 100)] {
        for width in [120, 80] {
            let (median, max, min) = long_detail_timing(lines, comments, width);
            println!(
                "  {lines} lines, {comments} comments, {width} columns: {median:.3} / {max:.3} (min {min:.3})"
            );
        }
    }
    let mut over = Vec::new();
    for comments in [0, 100] {
        for width in [120, 80] {
            let (median, max, min) = long_detail_timing(900, comments, width);
            println!(
                "  900 lines, {comments} comments, {width} columns: {median:.3} / {max:.3} (min {min:.3})"
            );
            if median >= FRAME_BUDGET_MS {
                over.push(format!(
                    "{comments} comments at {width} columns: {median:.3} ms"
                ));
            }
        }
    }
    assert!(
        cfg!(debug_assertions) || over.is_empty(),
        "a frame with a 900-line note takes over {FRAME_BUDGET_MS} ms with {over:?}"
    );
}

/// `j` and the frame after it with the detail open beside the list: each `j` changes the
/// open task, so each frame lays out another note. 5,000 tasks, 300-line notes on the first
/// ones, which are the ones the keys go through.
#[test]
#[ignore = "a benchmark: run it in release, see the module docs"]
#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a benchmark whose output is its timing"
)]
fn detail_key_frame_time() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    if cfg!(debug_assertions) {
        eprintln!(
            "warning: this is a debug build; the numbers mean nothing. Run it with --release."
        );
    }
    let mut app = seeded(5_000);
    let ids: Vec<TaskId> = app
        .rows()
        .iter()
        .filter_map(|row| {
            if let Row::Task { id, .. } = row {
                Some(*id)
            } else {
                None
            }
        })
        .take(WARM_UP + FRAMES + 1)
        .collect();
    let mut tasks = app.data().tasks().to_vec();
    for task in tasks.iter_mut().filter(|t| ids.contains(&t.id)) {
        task.notes_md = long_notes(300);
    }
    set_tasks(&mut app, tasks);
    select(&mut app, ids[0]);
    app.handle_key(key(KeyCode::Right));
    // Back to the list with the task still open beside it, so that `j` moves the selection.
    app.handle_key(key(KeyCode::Left));
    assert_eq!(app.focus(), Focus::List);
    assert_eq!(app.open_task().map(|t| t.id), Some(ids[0]));

    let mut terminal = Terminal::new(TestBackend::new(WIDTH, HEIGHT)).unwrap();
    timed_frame(&mut terminal, &mut app);
    let mut step = |app: &mut App| {
        let start = std::time::Instant::now();
        app.handle_key(key(KeyCode::Down));
        draw(&mut terminal, app);
        start.elapsed()
    };
    for _ in 0..WARM_UP {
        step(&mut app);
    }
    let before = app.open_task().map(|t| t.id);
    let (median, max) = stats((0..FRAMES).map(|_| step(&mut app)).collect());
    assert_ne!(
        app.open_task().map(|t| t.id),
        before,
        "each j opens another task"
    );
    println!(
        "detail_key_frame_time: {WIDTH}x{HEIGHT}, 5000 tasks, the detail open beside the list \
         with 300-line notes; j + frame, median / max of {FRAMES}: {median:.3} / {max:.3} ms"
    );
    if !cfg!(debug_assertions) {
        assert!(
            median < FRAME_BUDGET_MS,
            "j and a frame of the detail take {median:.3} ms, over {FRAME_BUDGET_MS} ms"
        );
    }
}

/// A task with a quote in its notes and in a comment, opened in a detail `width` columns
/// wide: beside the list (framed) or alone (unframed).
fn quoted_screen(width: u16) -> String {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.notes_md = "> quoted note\n\n---\n\nplain".into();
    task.comments = vec![comment(f.today, "> quoted comment", local(TODAY, "09:05"))];
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    render(&mut f.app, width, 50)
}

#[test]
fn a_quote_in_the_notes_or_a_comment_stays_where_its_text_is() {
    for width in [127, 60] {
        let screen = quoted_screen(width);
        let row = |text: &str| {
            let (col, row) = spot(&screen, text);
            screen.lines().nth(usize::from(row)).unwrap()[..]
                .chars()
                .take(usize::from(col))
                .collect::<String>()
        };
        for text in ["quoted note", "quoted comment"] {
            let before = row(text);
            assert!(
                !before.ends_with("││ "),
                "{width}: {before:?} in:\n{screen}"
            );
            // The bar of the quote has a space on each side: a box's edge would sit in the
            // margin, against the one before it.
            assert!(before.ends_with(" │ "), "{width}: {before:?} in:\n{screen}");
        }
    }
}

/// The detail of `due today` with its subtask "a subtask" waiting for "late one", due
/// `due`, in `density`.
fn subtask_pills_screen(density: nudo_core::config::Density, due: Option<&str>) -> String {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    super::dependencies::depend(&mut tasks, f.child, f.late);
    let sub = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    sub.due_date = due.map(|d| d.parse().unwrap());
    set_tasks(&mut f.app, tasks);
    f.app.set_density(density);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    render(&mut f.app, 127, 44)
}

#[test]
fn a_blocked_subtask_shows_waiting_after_its_date_inline_in_comfortable() {
    let screen = subtask_pills_screen(nudo_core::config::Density::Comfortable, Some("2026-10-24"));
    let line = screen
        .lines()
        .find(|l| l.contains("○ a subtask"))
        .unwrap_or_else(|| panic!("no subtask in:\n{screen}"));
    let (date, waiting) = (line.find("Sat"), line.find("waiting"));
    assert!(date.is_some() && waiting.is_some(), "{screen}");
    assert!(date < waiting, "{screen}");
}

#[test]
fn a_blocked_subtask_shows_waiting_below_its_title_in_compact() {
    let screen = subtask_pills_screen(nudo_core::config::Density::Compact, None);
    let lines: Vec<&str> = screen.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.contains("○ a subtask"))
        .unwrap_or_else(|| panic!("no subtask in:\n{screen}"));
    assert!(!lines[at].contains("waiting"), "{screen}");
    assert!(lines[at + 1].contains("waiting"), "{screen}");
}

#[test]
fn a_completed_subtask_shows_neither_its_date_nor_waiting() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    super::dependencies::depend(&mut tasks, f.child, f.late);
    let sub = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    sub.due_date = Some("2026-10-24".parse().unwrap());
    sub.completed_at = Some(sub.created_at);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 127, 44);
    let line = screen
        .lines()
        .find(|l| l.contains("a subtask") && l.contains('✓'))
        .or_else(|| screen.lines().rfind(|l| l.contains("a subtask")))
        .unwrap_or_else(|| panic!("no subtask in:\n{screen}"));
    assert!(
        !line.contains("waiting") && !line.contains("Sat"),
        "{screen}"
    );
}

/// The detail of the task `f.today`, with the keys on it.
fn focused_detail() -> Fixture {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    f
}

/// The line of the screen that has `text`.
fn line_of(screen: &str, text: &str) -> usize {
    (screen.lines())
        .position(|l| l.contains(text))
        .unwrap_or_else(|| panic!("no {text} in:\n{screen}"))
}

#[test]
fn a_in_the_detail_drafts_after_the_last_subtask() {
    let mut f = focused_detail();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let screen = render(&mut f.app, 100, 30);
    let (sub, draft) = (line_of(&screen, "a subtask"), line_of(&screen, "brand new"));
    assert!(sub < draft, "{screen}");
    assert!(draft < line_of(&screen, "NOTES"), "{screen}");
    // It is a row like the subtask's, with its check and the buttons under it.
    let row = screen.lines().nth(draft).unwrap();
    assert!(row.contains("○ brand new"), "{screen}");
    assert!(
        screen.lines().nth(draft + 1).unwrap().contains("@today"),
        "{screen}"
    );
    // Nothing is darkened or highlighted, the footer has the keys, and the cursor is in it.
    assert!(!f.app.modal().dims_main());
    assert!(
        !screen
            .lines()
            .any(|l| l.contains('▌') && l.contains("a subtask"))
    );
    assert!(!screen.contains("enter adds another"), "{screen}");
    assert!(
        screen.contains(&fl!("tui-prompt-add-dates-hint")),
        "{screen}"
    );
    let map = f.app.frame_map();
    assert!(map.text_cursor.is_some_and(|at| usize::from(at.y) == draft));
    assert!(
        map.input_area
            .is_some_and(|area| usize::from(area.y) == draft)
    );
    assert_eq!(map.add_chips.len(), 4);
    // Its lines select no subtask when clicked.
    let items = map.detail_items().unwrap();
    let inner = items.inner;
    let at = usize::from(u16::try_from(draft).unwrap() - inner.y);
    assert_eq!(items.lines[at], None);
}

#[test]
fn a_task_with_no_subtasks_shows_the_section_with_the_draft() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Right));
    let before = render(&mut f.app, 100, 30);
    assert!(!before.contains("SUBTASKS"), "{before}");
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "first one");
    for density in [
        nudo_core::config::Density::Compact,
        nudo_core::config::Density::Comfortable,
    ] {
        f.app.set_density(density);
        let screen = render(&mut f.app, 100, 30);
        assert!(screen.contains("SUBTASKS"), "{screen}");
        assert!(
            line_of(&screen, "SUBTASKS") < line_of(&screen, "first one"),
            "{screen}"
        );
        assert!(
            line_of(&screen, "first one") < line_of(&screen, "NOTES"),
            "{screen}"
        );
    }
    // Closed, the section goes again.
    f.app.handle_key(key(KeyCode::Esc));
    assert!(!render(&mut f.app, 100, 30).contains("SUBTASKS"));
}

#[test]
fn the_draft_closes_and_highlights_the_new_subtask() {
    let mut f = focused_detail();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let effect = f.app.handle_key(key(KeyCode::Enter));
    assert!(matches!(
        effect,
        Some(Effect::Add { parent: Some(parent), .. }) if parent == f.today
    ));
    f.app.take_added().unwrap();
    assert_eq!(*f.app.modal(), Modal::None);
    // The server's answer: the new subtask, which the app selects once it arrives.
    let added = task("brand new", f.nudo, None, Some(f.today));
    let id = added.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(added);
    set_tasks(&mut f.app, tasks);
    f.app.select_added(id);
    let screen = render(&mut f.app, 100, 30);
    // It shows after the open subtask, highlighted, with no draft left.
    assert!(
        line_of(&screen, "a subtask") < line_of(&screen, "brand new"),
        "{screen}"
    );
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(id));
    assert!(f.app.subtask_draft().is_none());
    assert_eq!(*f.app.modal(), Modal::None);
}

/// The detail of `f.today` with its subtasks replaced by `open` open ones and `done` completed
/// ones, the draft of a new subtask typed, drawn at `density`.
fn drafted(open: &[&str], done: &[&str], density: nudo_core::config::Density) -> String {
    let mut f = focused_detail();
    let mut tasks: Vec<_> = (f.app.data().tasks().iter())
        .filter(|t| t.parent_id != Some(f.today))
        .cloned()
        .collect();
    for title in open {
        tasks.push(task(title, f.nudo, None, Some(f.today)));
    }
    for title in done {
        let mut sub = task(title, f.nudo, None, Some(f.today));
        sub.completed_at = Some(local_noon("2026-10-18"));
        tasks.push(sub);
    }
    set_tasks(&mut f.app, tasks);
    f.app.set_density(density);
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    render(&mut f.app, 100, 60)
}

#[test]
fn the_draft_goes_before_the_completed_subtasks() {
    for density in [
        nudo_core::config::Density::Compact,
        nudo_core::config::Density::Comfortable,
    ] {
        let screen = drafted(&["open one", "open two"], &["done one"], density);
        let draft = line_of(&screen, "brand new");
        assert!(line_of(&screen, "open two") < draft, "{screen}");
        assert!(draft < line_of(&screen, "done one"), "{screen}");
        assert!(
            line_of(&screen, "done one") < line_of(&screen, "NOTES"),
            "{screen}"
        );
    }
}

#[test]
fn with_only_completed_subtasks_the_draft_goes_first() {
    for density in [
        nudo_core::config::Density::Compact,
        nudo_core::config::Density::Comfortable,
    ] {
        let screen = drafted(&[], &["done one", "done two"], density);
        let draft = line_of(&screen, "brand new");
        assert!(line_of(&screen, "SUBTASKS") < draft, "{screen}");
        assert!(draft < line_of(&screen, "done one"), "{screen}");
        assert!(
            line_of(&screen, "done one") < line_of(&screen, "done two"),
            "{screen}"
        );
    }
}

#[test]
fn a_failed_subtask_write_reopens_the_draft_in_the_detail() {
    let mut f = focused_detail();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "brand new");
    let effect = f.app.handle_key(key(KeyCode::Enter)).unwrap();
    let pending = crate::tui::runtime::write::begin(&mut f.app, &effect);
    assert_eq!(*f.app.modal(), Modal::None);
    let failed = Err(crate::error::Error::Invalid("no".into()));
    crate::tui::runtime::write::finish(&mut f.app, &pending, failed, true);
    let draft = f.app.subtask_draft().expect("the draft is back");
    assert_eq!(draft.field.text(), "brand new");
}

#[test]
fn a_draft_whose_parent_closes_is_dropped_with_a_message() {
    let mut f = focused_detail();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "orphan");
    render(&mut f.app, 100, 30);
    // Another client deletes the open task.
    let tasks = (f.app.data().tasks().iter())
        .filter(|t| t.id != f.today && t.id != f.child)
        .cloned()
        .collect();
    set_tasks(&mut f.app, tasks);
    assert_eq!(*f.app.modal(), Modal::None);
    let status = f.app.chrome().status().expect("the reason");
    assert!(status.error);
    assert_eq!(
        status.text,
        "The task it was going under is no longer here: the subtask was discarded"
    );
    // A change that leaves the task open keeps the draft.
    let mut f = focused_detail();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "kept");
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task("another", f.nudo, None, None));
    set_tasks(&mut f.app, tasks);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "kept"));
}

#[test]
fn a_long_detail_scrolls_to_keep_the_draft_in_sight() {
    let mut f = focused_detail();
    let mut tasks = f.app.data().tasks().to_vec();
    for n in 0..12 {
        tasks.push(task(&format!("more {n}"), f.nudo, None, Some(f.today)));
    }
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "at the end");
    let screen = render(&mut f.app, 100, 16);
    assert!(screen.contains("at the end"), "{screen}");
    assert!(screen.contains("@today"), "{screen}");
}

/// The seeded list with a chain of three tasks, one under another, each with 900 lines of
/// notes and 100 comments, and their ids.
fn heavy_chain() -> (App, [TaskId; 3]) {
    let mut app = seeded(5_000);
    app.set_sidebar_fits(true);
    let mut tasks = app.data().tasks().to_vec();
    let top = (tasks.iter())
        .position(|t| t.title == "Task 9 of the seeded list")
        .expect("a subtask, with its parent");
    // It, a subtask of it and one of that, each with 900 lines of notes and 100 comments.
    let way = [top, 100, 101];
    let now = chrono::Utc::now();
    let project = tasks[top].project_id;
    for (level, &at) in way.iter().enumerate() {
        let id = tasks[at].id;
        if level > 0 {
            tasks[at].parent_id = Some(tasks[way[level - 1]].id);
            tasks[at].project_id = project;
        }
        tasks[at].completed_at = None;
        tasks[at].notes_md = (0..90).map(|i| notes_block(1_000 * level + i)).collect();
        tasks[at].comments = (0..100)
            .map(|i| {
                super::fixture::comment(
                    id,
                    &format!(
                        "Comment {i} of {level} with **bold** and `code`, long enough to wrap \
                         in the detail."
                    ),
                    now,
                )
            })
            .collect();
    }
    let ids = way.map(|at| tasks[at].id);
    set_tasks(&mut app, tasks);
    (app, ids)
}

#[test]
#[ignore = "a benchmark: run it in release, see the module docs"]
#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a benchmark whose output is its timing"
)]
fn three_details_frame_time() {
    if cfg!(debug_assertions) {
        eprintln!(
            "warning: this is a debug build, about 11 times slower than a release one; \
             these numbers mean nothing. Run it with --release."
        );
    }
    // Wide enough, besides the sidebar, for the list and three details.
    let area = Rect::new(0, 0, 217, HEIGHT);
    let (mut app, ids) = heavy_chain();
    let mut terminal = Terminal::new(TestBackend::new(area.width, area.height)).unwrap();
    draw(&mut terminal, &mut app);
    select(&mut app, ids[0]);
    app.handle_key(key(KeyCode::Right));
    for id in &ids[1..] {
        draw(&mut terminal, &mut app);
        app.highlight_subtask(Some(*id));
        app.handle_key(key(KeyCode::Right));
    }
    let first = timed_frame(&mut terminal, &mut app);
    for _ in 0..WARM_UP {
        timed_frame(&mut terminal, &mut app);
    }
    let drawn: Vec<_> = (app.frame_map().details.iter())
        .map(|drawn| (drawn.task, drawn.area))
        .collect();
    assert_eq!(drawn.iter().map(|d| d.0).collect::<Vec<_>>(), ids);
    let frames = (0..FRAMES).map(|_| timed_frame(&mut terminal, &mut app));
    let (median, max) = stats(frames.collect());
    let mut buf = Buffer::empty(area);
    let details: Vec<(f64, f64)> = (drawn.iter())
        .map(|&(id, area)| {
            let panel = PanelProps {
                focused: app.detail().task() == Some(id),
                framed: true,
                nav: None,
            };
            stats(
                (0..FRAMES)
                    .map(|_| {
                        let start = std::time::Instant::now();
                        view::draw_detail(
                            &app,
                            &mut FrameMap::default(),
                            area,
                            panel,
                            id,
                            &mut buf,
                        );
                        start.elapsed()
                    })
                    .collect(),
            )
        })
        .collect();
    println!(
        "three_details_frame_time: {}x{}, 5000 tasks and three details of 900 lines of notes \
         and 100 comments; median / max of {FRAMES}: frame {median:.3} / {max:.3} ms (the \
         first one {:.3} ms), each detail {details:.3?}",
        area.width,
        area.height,
        first.as_secs_f64() * 1000.0
    );
    if !cfg!(debug_assertions) {
        assert!(
            median < FRAME_BUDGET_MS,
            "a frame with three details takes {median:.3} ms, over {FRAME_BUDGET_MS} ms"
        );
        for (median, _) in details {
            assert!(
                median < DETAIL_FRAME_BUDGET_MS,
                "a frame of one of three details takes {median:.3} ms, over \
                 {DETAIL_FRAME_BUDGET_MS} ms"
            );
        }
    }
}
