use ratatui::crossterm::event::MouseEventKind;
use ratatui::style::{Color, Style};
use ratatui::text::Span;

use crate::tui::shared::layout::SIDEBAR_MIN_WIDTH;
use crate::tui::shared::markdown_inline;
use crate::tui::shared::theme::Theme;

use nudo_core::model::{Comment, CommentId, ProjectPath};

use super::*;

#[test]
fn wide_layout_has_a_sidebar() {
    let mut f = fixture();
    let screen = render(&mut f.app, 100, 19);
    assert!(screen.starts_with(" ⚙ nudo [git]  "), "{screen}");
    // The server is in the sidebar, not in the header.
    assert!(
        !screen.lines().next().unwrap().contains("host:7878"),
        "{screen}"
    );
    assert!(sidebar_of(&screen).contains("host:7878"), "{screen}");
    assert!(screen.contains("Upcoming"), "{screen}");
    assert!(screen.contains("○ due today"), "{screen}");
    assert!(screen.contains("today"), "{screen}");
    assert!(screen.contains("⏷ Overdue"), "{screen}");
    assert!(screen.contains("╵╵ ╰╯ └╯ ╰╯"), "{screen}");
}

#[test]
fn the_sidebar_shows_no_project_kind_and_sets_the_inbox_apart() {
    let mut f = fixture();
    // First in the server's order, so it is the first project in the sidebar.
    edit_projects(&mut f.app, |projects| {
        projects.insert(0, project("notes", ProjectKind::Dir));
    });
    let screen = sidebar_of(&render(&mut f.app, 100, 30));
    let lines: Vec<&str> = screen.lines().collect();
    let row = |name: &str| {
        lines
            .iter()
            .position(|line| line.contains(name))
            .unwrap_or_else(|| panic!("no {name} in:\n{screen}"))
    };
    let (inbox, first_project) = (row("Inbox"), row("notes"));
    assert!(lines[inbox + 1].contains('─'), "{screen}");
    assert_eq!(first_project, inbox + 2, "{screen}");
    // Project names line up with the views: no project shows its kind.
    assert!(lines[row("All")].contains("  All"), "{screen}");
    assert!(lines[row("Inbox")].contains("  Inbox"), "{screen}");
    assert!(lines[first_project].contains("  notes"), "{screen}");
    assert!(!screen.contains('±'), "{screen}");
}

#[test]
fn b_hides_and_shows_the_sidebar() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('b')));
    assert!(!f.app.chrome().sidebar());
    let screen = render(&mut f.app, 100, 19);
    assert!(!screen.contains("└╯"), "{screen}");
    assert!(screen.contains("○ due today"), "{screen}");
    f.app.handle_key(key(KeyCode::Char('b')));
    assert!(render(&mut f.app, 100, 19).contains("└╯"));
}

#[test]
fn a_short_sidebar_on_the_first_view_keeps_it_in_sight_and_the_logo_when_both_fit() {
    let mut f = Fixture::standard().at_view(View::Today).build();
    // Four rows: the view's own line is what counts, and the logo scrolls off above it.
    let screen = render(&mut f.app, 100, 9);
    assert!(screen.contains("▌ Today"), "{screen}");
    assert!(!screen.contains("╭╮ ╷╷ ┌╮ ╭╮"), "{screen}");
    // Rows enough for the logo, the version, the server and the view.
    let screen = render(&mut f.app, 100, 14);
    assert!(screen.contains("╭╮ ╷╷ ┌╮ ╭╮"), "{screen}");
    assert!(screen.contains("▌ Today"), "{screen}");
}

/// The sidebar's columns of a rendered screen, without the header's title.
pub(super) fn sidebar_of(screen: &str) -> String {
    let lines = screen.lines().skip(1);
    let lines = lines.map(|l| {
        l.chars()
            .take(view::SIDEBAR_WIDTH as usize)
            .collect::<String>()
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// The fixture with projects `p00`, `p01`… after its own, too many for a short sidebar.
fn with_many_projects() -> (Builder, Vec<ProjectId>) {
    let extra: Vec<_> = (0..12)
        .map(|i| project(&format!("p{i:02}"), ProjectKind::Git))
        .collect();
    let ids = extra.iter().map(|p| p.project.id).collect();
    (Fixture::standard().with_projects(extra), ids)
}

#[test]
fn short_sidebar_starts_scrolled_to_the_current_view() {
    let (many, ids) = with_many_projects();
    let mut f = many.at_view(View::Project(ids[11])).build();
    let screen = sidebar_of(&render(&mut f.app, 100, 9));
    assert!(screen.contains("▌ p11"), "{screen}");
    assert!(!screen.contains("Today"), "{screen}");
}

#[test]
fn a_short_whole_width_sidebar_scrolls_to_the_current_view() {
    let (many, ids) = with_many_projects();
    let mut f = many
        .with_size(40, 8)
        .at_view(View::Project(ids[11]))
        .focused(Focus::Sidebar)
        .build();
    let screen = f.screen();
    assert!(screen.contains("▌ p11"), "{screen}");
    assert!(!screen.contains("Today"), "{screen}");
    // The scrollbar goes in the last column, which the views leave blank.
    assert!(!thumb_rows(&mut f.app, 40, 8, 39).is_empty(), "{screen}");
}

#[test]
fn a_project_view_comes_into_sight_once_the_projects_load() {
    let (many, ids) = with_many_projects();
    let data = many.build().app;
    // Started from the directory of p11, which is drawn before the first data.
    let mut app = App::new(Some(ids[11]), day(TODAY), "host:7878".into());
    render(&mut app, 100, 9);
    load(
        &mut app,
        data.data().projects().to_vec(),
        data.data().tasks().to_vec(),
    );
    assert!(render(&mut app, 100, 9).contains("▌ p11"));
}

/// The lines of `sidebar` that carry the bar of the selected view against the frame.
fn marked(sidebar: &str) -> Vec<&str> {
    let bars = sidebar.lines().filter(|l| l.starts_with('▐'));
    bars.map(|l| l.trim_start_matches('▐').trim()).collect()
}

#[test]
fn moving_through_the_sidebar_keeps_the_view_in_sight() {
    let (many, _) = with_many_projects();
    let mut f = many.at_view(View::Today).focused(Focus::Sidebar).build();
    render(&mut f.app, 100, 9);
    let mut seen = Vec::new();
    for _ in 0..15 {
        f.app.handle_key(key(KeyCode::Down));
        let screen = sidebar_of(&render(&mut f.app, 100, 9));
        let [name] = marked(&screen)[..] else {
            panic!("the selected view is out of sight:\n{screen}");
        };
        seen.push(name.to_string());
    }
    // Each step shows the view it moved to, a different one every time.
    assert!(seen.windows(2).all(|w| w[0] != w[1]), "{seen:?}");
    assert!(!sidebar_of(&render(&mut f.app, 100, 9)).contains("Today"));
    for _ in 0..15 {
        f.app.handle_key(key(KeyCode::Up));
        let screen = sidebar_of(&render(&mut f.app, 100, 9));
        assert_eq!(marked(&screen).len(), 1, "{screen}");
    }
    // Back on the first view, which is in sight.
    let screen = sidebar_of(&render(&mut f.app, 100, 9));
    assert!(marked(&screen)[0].starts_with("Today"), "{screen}");
}

#[test]
fn the_first_view_stays_in_sight_in_a_sidebar_too_short_for_the_logo_with_it() {
    let (many, _) = with_many_projects();
    let mut f = many.at_view(View::Today).focused(Focus::Sidebar).build();
    for height in [8, 9, 10, 15] {
        let screen = sidebar_of(&render(&mut f.app, 100, height));
        assert!(
            marked(&screen)[0].starts_with("Today"),
            "{height}: {screen}"
        );
    }
}

/// A point inside the sidebar of the last frame.
fn in_sidebar(app: &App) -> (u16, u16) {
    let frame_map = app.frame_map();
    let inner = frame_map.sidebar.as_ref().expect("a sidebar").inner;
    (inner.x + 1, inner.y + 1)
}

#[test]
fn the_wheel_scrolls_the_sidebar_without_changing_the_view() {
    let (many, _) = with_many_projects();
    let mut f = many.at_view(View::Today).build();
    render(&mut f.app, 100, 11);
    let at = in_sidebar(&f.app);
    let wheel = |app: &mut App, kind| app.handle_mouse(mouse(kind, at), std::time::Instant::now());
    // Two notches, three lines each.
    for _ in 0..2 {
        assert_eq!(wheel(&mut f.app, MouseEventKind::ScrollDown), None);
    }
    // Wherever the focus is.
    assert_eq!(f.app.focus(), Focus::List);
    let screen = sidebar_of(&render(&mut f.app, 100, 11));
    assert_eq!(f.app.list().view(), View::Today);
    assert!(
        !screen.contains("Today"),
        "the view stays out of sight: {screen}"
    );
    assert!(screen.contains("Inbox"), "{screen}");

    // Stops at the last screenful, and going back up does not wait for the excess.
    for _ in 0..100 {
        wheel(&mut f.app, MouseEventKind::ScrollDown);
    }
    let screen = sidebar_of(&render(&mut f.app, 100, 11));
    assert!(screen.contains("p11"), "{screen}");
    wheel(&mut f.app, MouseEventKind::ScrollUp);
    let screen = sidebar_of(&render(&mut f.app, 100, 11));
    // Three lines up from the end.
    assert!(
        screen.contains("p06") && !screen.contains("p09"),
        "{screen}"
    );

    // The next view comes back into sight.
    f.focus(Focus::Sidebar);
    f.app.handle_key(key(KeyCode::Down));
    let screen = sidebar_of(&render(&mut f.app, 100, 11));
    assert!(screen.contains("▐  Upcoming"), "{screen}");
}

#[test]
fn moving_the_pointer_does_nothing() {
    let (many, _) = with_many_projects();
    let mut f = many.focused(Focus::Sidebar).build();
    render(&mut f.app, 100, 9);
    let at = in_sidebar(&f.app);
    let (view, selected, offset) = (
        f.app.list().view(),
        f.app.list().selected(),
        f.app.scroll().sidebar,
    );
    assert_eq!(
        f.app
            .handle_mouse(mouse(MouseEventKind::Moved, at), std::time::Instant::now()),
        None
    );
    assert_eq!(f.app.scroll().sidebar, offset);
    assert_eq!(
        (f.app.list().view(), f.app.list().selected()),
        (view, selected)
    );
}

#[test]
fn a_shorter_window_keeps_the_view_in_sight_and_a_taller_one_shows_all() {
    let (many, ids) = with_many_projects();
    let mut f = many.at_view(View::Project(ids[5])).build();
    render(&mut f.app, 100, 30);
    assert!(render(&mut f.app, 100, 9).contains("▌ p05"));
    let screen = sidebar_of(&render(&mut f.app, 100, 30));
    assert!(screen.contains("Today"), "{screen}");
    assert!(screen.contains("p11"), "{screen}");
}

#[test]
fn narrow_layout_is_just_the_list() {
    let mut f = fixture();
    // Connected, the header and the label filter's button take one line.
    f.app.set_live(Live::Connected);
    f.app.handle_key(key(KeyCode::Char('1')));
    let screen = render(&mut f.app, 40, 16);
    let body: Vec<&str> = screen.lines().skip(1).collect();
    assert!(!body.iter().any(|l| l.contains("Upcoming")), "{screen}");
    assert!(screen.starts_with(" ⚙ Today  "), "{screen}");
    // Mixed views show each task's project.
    assert!(screen.contains("other"), "{screen}");
    assert!(screen.lines().all(|l| l.chars().count() <= 40));
}

#[test]
fn moving_up_keeps_the_scroll_until_the_top_edge() {
    let mut f = fixture();
    // Connected, the header and the label filter's button take one line.
    f.app.set_live(Live::Connected);
    f.app.handle_key(key(KeyCode::End));
    // Three list rows: the header, the blank row, the top line, and the footer with the
    // row above it take the rest.
    let screen = render(&mut f.app, 40, 9);
    assert!(screen.contains("someday"), "{screen}");
    f.app.handle_key(key(KeyCode::Up));
    let screen = render(&mut f.app, 40, 9);
    assert!(screen.contains("someday"), "{screen}");
    assert!(!screen.contains("Upcoming"), "{screen}");
}

#[test]
fn sections_are_separated_by_a_blank_line() {
    let mut f = fixture();
    // Connected, the header and the label filter's button take one line.
    f.app.set_live(Live::Connected);
    let screen = render_text(&mut f.app, 40, 15);
    let lines: Vec<&str> = screen.lines().collect();
    let today = lines.iter().position(|l| l.contains("⏷ Today")).unwrap();
    assert_eq!(lines[today - 1], "", "{screen}");
    assert_eq!(lines[1], "", "a blank row below the header: {screen}");
    assert!(
        lines[2].starts_with(" «  "),
        "the button below it: {screen}"
    );
    assert!(lines[2].ends_with('─'), "on the top line: {screen}");
    assert!(
        lines[3].contains("⏷ Overdue"),
        "no gap above the first: {screen}"
    );
}

#[test]
fn the_end_of_the_list_leaves_a_blank_line() {
    let mut f = fixture();
    // Connected, the header and the label filter's button take one line.
    f.app.set_live(Live::Connected);
    f.app.handle_key(key(KeyCode::End));
    // The footer takes two rows, and the row above it one.
    let screen = render_text(&mut f.app, 40, 10);
    let lines: Vec<&str> = screen.lines().collect();
    assert!(lines[4].contains("someday"), "{screen}");
    assert_eq!(lines[5], "", "{screen}");
}

#[test]
fn a_taller_window_resets_the_scroll() {
    let mut f = fixture();
    // Connected, the header and the label filter's button take one line.
    f.app.set_live(Live::Connected);
    f.app.handle_key(key(KeyCode::End));
    let screen = render(&mut f.app, 40, 5);
    assert!(!screen.contains("Overdue"), "{screen}");
    let screen = render(&mut f.app, 40, 30);
    assert!(
        screen.lines().nth(3).unwrap().contains("Overdue"),
        "{screen}"
    );
}

#[test]
fn wrap_breaks_between_words_and_splits_long_ones() {
    assert_eq!(text::wrap("one two three", 7), ["one two", "three"]);
    assert_eq!(text::wrap("abcdefghij", 4), ["abcd", "efgh", "ij"]);
    assert_eq!(text::wrap("", 5), [""]);
}

/// Lays out a plain title with no pills; see [`view::task_row::task_row_layout`].
fn row_layout(
    title: &str,
    columns: view::row_layout::TitleColumns,
    marks_width: usize,
    width: usize,
) -> view::task_row::TaskRowLayout {
    view::task_row::task_row_layout(
        vec![Span::raw(title.to_string())],
        columns,
        &[],
        marks_width,
        width,
    )
}

/// The columns of a task of the list at the top level, with the ids hidden.
fn top_level() -> view::row_layout::TitleColumns {
    view::row_layout::TitleColumns::of(0, false)
}

/// The title rows of a layout as plain text.
fn rows(layout: &view::task_row::TaskRowLayout) -> Vec<String> {
    layout
        .title
        .iter()
        .map(|row| row.iter().map(|s| &*s.content).collect())
        .collect()
}

#[test]
fn a_short_title_fits_on_one_line() {
    let layout = row_layout("milk", top_level(), 0, 30);
    assert_eq!(
        layout,
        view::task_row::TaskRowLayout {
            title: vec![vec![Span::raw("milk")]],
            marks_on_first: true,
            pills: vec![],
            pills_inline: false,
            column: 4,
            spaced: vec![false],
        }
    );
}

#[test]
fn a_long_title_wraps_over_the_row() {
    let layout = row_layout("buy biscuits and doughnuts", top_level(), 0, 20);
    assert_eq!(rows(&layout), ["buy biscuits", "and doughnuts"]);
}

#[test]
fn the_marks_follow_the_last_title_line() {
    assert!(row_layout("milk", top_level(), 2, 30).marks_on_first);

    let wrapped = row_layout("buy biscuits and doughnuts", top_level(), 2, 19);
    assert!(!wrapped.marks_on_first);
    assert_eq!(rows(&wrapped), ["buy biscuits", "and", "doughnuts"]);
}

#[test]
fn a_row_narrower_than_its_parts_still_lays_out() {
    let layout = row_layout("milk", top_level(), 2, 6);
    assert_eq!(rows(&layout), ["m", "i", "l", "k"]);
}

/// Lays out the title "milk" with pills of the given widths, 29 columns wide with 4 on
/// the left: 24 columns for the pills.
fn pill_layout(pill_widths: &[usize]) -> view::task_row::TaskRowLayout {
    view::task_row::task_row_layout(
        vec![Span::raw("milk".to_string())],
        top_level(),
        pill_widths,
        0,
        29,
    )
}

#[test]
fn a_row_without_pills_is_just_its_title() {
    let layout = pill_layout(&[]);
    assert_eq!(layout.pills, Vec::<Vec<usize>>::new());
    assert_eq!(rows(&layout), ["milk"]);
}

#[test]
fn a_due_pill_alone_goes_on_a_line_below_the_title() {
    // A due pill on its own, as in a project view.
    let layout = pill_layout(&[8]);
    assert_eq!(layout.pills, [vec![0]]);
    assert_eq!(rows(&layout), ["milk"]);
}

#[test]
fn a_project_pill_alone_goes_on_a_line_below_the_title() {
    // A project pill on its own, as on a task without a date in a global view.
    let layout = pill_layout(&[20]);
    assert_eq!(layout.pills, [vec![0]]);
}

#[test]
fn pills_that_fit_share_a_line_a_space_apart() {
    assert_eq!(pill_layout(&[8, 10]).pills, [vec![0, 1]]);
    // Exactly the room: 8 + 1 + 15 = 24.
    assert_eq!(pill_layout(&[8, 15]).pills, [vec![0, 1]]);
}

#[test]
fn a_pill_that_does_not_fit_goes_whole_to_the_next_line() {
    // 8 + 1 + 16 = 25, one column over the room.
    assert_eq!(pill_layout(&[8, 16]).pills, [vec![0], vec![1]]);
    assert_eq!(pill_layout(&[20, 3, 20]).pills, [vec![0, 1], vec![2]]);
}

#[test]
fn the_title_starts_after_the_check_on_every_line() {
    let layout = view::task_row::task_row_layout(
        vec![Span::raw("buy biscuits and doughnuts".to_string())],
        top_level(),
        &[9],
        0,
        30,
    );
    // 30 columns minus the left and the free column: 24, the same on every line.
    // Without an id, the lines of a wrapped title start under the title.
    assert_eq!(rows(&layout), ["buy biscuits and", "doughnuts"]);
}

#[test]
fn a_title_that_wraps_hangs_under_the_id() {
    // The first line has the room the id leaves it, the lines after it the whole width.
    let layout = view::task_row::task_row_layout(
        vec![Span::raw("one two three four five six seven".to_string())],
        view::row_layout::TitleColumns::of(0, true),
        &[],
        0,
        30,
    );
    // 30 columns minus the 14 of the id and the free column: 15 on the first line; 30
    // minus the 5 of the indent and the check, and the free column: 24 on the others.
    assert_eq!(rows(&layout), ["one two three", "four five six seven"]);
}

/// The rendered row with this title and the line below it, `width` columns wide.
fn row_and_below(app: &mut App, title: &str, width: u16) -> (String, String) {
    let screen = render(app, width, 30);
    let mut lines = screen.lines().skip_while(|line| !line.contains(title));
    let row = lines.next().unwrap_or_else(|| panic!("no row for {title}"));
    let below = lines.next().unwrap_or_default();
    (row.to_string(), below.to_string())
}

#[test]
fn a_title_that_wraps_continues_under_the_id() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let long = task("a task title that wraps over the line", f.nudo, None, None);
    let child = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    child.title = "a subtask title that wraps over the line".into();
    tasks.push(long);
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('i')));
    // The task of the list, and the subtask under another one.
    for (title, below) in [
        ("a task title", "     over the line"),
        ("a subtask title", "        wraps over the line"),
    ] {
        let (row, next) = row_and_below(&mut f.app, title, 40);
        // The id of the row, and the column it starts at.
        let id = row.chars().position(|c| c == '[').expect("the id");
        // The line below starts under the id, not under the title.
        assert_eq!(next, below);
        assert_eq!(
            next.chars().take(id).collect::<String>(),
            " ".repeat(id),
            "under the id, at column {id}"
        );
    }
}

#[test]
fn long_titles_wrap_instead_of_being_cut() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task(
        "a very long title that does not fit on one line",
        f.nudo,
        None,
        None,
    ));
    set_tasks(&mut f.app, tasks);
    let screen = render(&mut f.app, 30, 30);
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
fn the_date_goes_as_a_pill_below_the_title() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task(
        "buy biscuits and cold doughnuts",
        f.nudo,
        Some("2026-10-14"),
        None,
    ));
    set_tasks(&mut f.app, tasks);
    let screen = render(&mut f.app, 32, 30);
    let lines: Vec<&str> = screen.lines().collect();
    let first = lines
        .iter()
        .position(|l| l.contains("buy biscuits"))
        .unwrap();
    // Every title line starts right after the check; the pill goes after the last one.
    assert_eq!(lines[first], "   ○ buy biscuits and cold", "{screen}");
    assert_eq!(lines[first + 1], "     doughnuts", "{screen}");
    assert_eq!(lines[first + 2].trim_end(), "     ◷ 14 Oct", "{screen}");
    assert!(lines[first + 3].contains("late one"), "{screen}");
}

/// The cells of the row holding `title`, drawn `width` columns wide, as (symbol, style).
fn row_cells(app: &mut App, title: &str, width: u16) -> Vec<(String, Style)> {
    let mut terminal = Terminal::new(TestBackend::new(width, 30)).unwrap();
    draw(&mut terminal, app);
    let buffer = terminal.backend().buffer();
    (0..30)
        .map(|y| {
            (0..width)
                .map(|x| {
                    let cell = &buffer[(x, y)];
                    (cell.symbol().to_string(), cell.style())
                })
                .collect::<Vec<_>>()
        })
        .find(|cells| {
            let text: String = cells.iter().map(|(s, _)| s.as_str()).collect();
            text.contains(title)
        })
        .unwrap_or_else(|| panic!("no row for {title}"))
}

/// Background of the first cell of `label` in the row holding `title`.
fn label_bg(app: &mut App, title: &str, label: &str) -> Option<Color> {
    let cells = row_cells(app, title, 50);
    let text: String = cells.iter().map(|(s, _)| s.as_str()).collect();
    let at = text.find(label)?;
    cells[text[..at].chars().count()].1.bg
}

#[test]
fn the_date_keeps_its_color_on_the_selected_row_too() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    assert_eq!(
        style_below(&mut f.app, "late one", "15 Oct").fg,
        Some(Color::Red)
    );
    select(&mut f.app, f.late);
    let date = style_below(&mut f.app, "late one", "15 Oct");
    assert_eq!(date.fg, Some(Color::Red));
    // It has no box: the selection's background shows under it, as under the rest.
    let selection = Some(f.app.chrome().theme().selection_bg());
    assert_eq!(date.bg, selection);
    assert_eq!(label_bg(&mut f.app, "late one", "late one"), selection);
}

#[test]
fn with_icons_the_date_has_an_alarm_clock_and_no_box() {
    let mut f = Fixture::standard().with_icons().build();
    let below = line_below(&mut f.app, "late one", 50);
    assert!(below.trim_end().ends_with("    ⏰ 15 Oct"), "{below}");
    assert!(
        !below.contains('\u{e0b6}') && !below.contains('\u{e0b4}'),
        "{below}"
    );
    let date = style_below(&mut f.app, "late one", "15 Oct");
    assert_eq!(date.fg, Some(Color::Red));
    assert_ne!(date.bg, Some(Color::Red));
}

#[test]
fn completed_tasks_show_no_date_pill() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let late = tasks.iter_mut().find(|t| t.id == f.late).unwrap();
    late.completed_at = Some(local_noon(TODAY));
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('3')));
    let screen = render(&mut f.app, 50, 30);
    let line = screen
        .lines()
        .find(|l| l.contains("late one"))
        .unwrap_or_else(|| panic!("{screen}"));
    assert!(!line.contains("15 Oct"), "{screen}");
}

#[test]
fn the_icons_setting_tells_the_header_state_of_the_connection() {
    let mut f = Fixture::standard().with_icons().build();
    let header = |app: &mut App| render(app, 100, 30).lines().next().unwrap().to_string();

    f.app.set_live(Live::Connected);
    let connected = header(&mut f.app);
    assert!(!connected.contains("host:7878"), "{connected}");
    assert!(!connected.contains(['\u{f4ac}', '\u{f4ad}', '\u{f109}', '\u{f021}']));
    f.app.set_live(Live::Connecting);
    assert!(header(&mut f.app).ends_with("\u{f021} connecting"));
    f.app.set_live(Live::Offline(Offline::Dropped));
    assert!(
        header(&mut f.app).contains('\u{f4ad}'),
        "a cloud crossed out"
    );
}

#[test]
fn a_narrow_header_puts_the_connection_above_the_view() {
    let mut f = fixture();
    let screen = render(&mut f.app, 24, 14);
    let lines: Vec<&str> = screen.lines().collect();
    assert_eq!(lines[0], " ○ connecting", "{screen}");
    assert_eq!(lines[1], " ⚙ nudo [git]", "{screen}");
    // The completed filter goes on a line of its own.
    assert_eq!(lines[2], " done: today ✕", "{screen}");
    assert_eq!(lines[3], "", "{screen}");
    assert!(lines[4].starts_with(" «"), "{screen}");
    assert!(lines[5].contains("⏷ Overdue"), "{screen}");
}

#[test]
fn due_dates_are_left_out_when_the_section_says_them() {
    let mut f = fixture();
    let screen = render(&mut f.app, 40, 24);
    let line = |text: &str| {
        screen
            .lines()
            .find(|l| l.contains(text))
            .unwrap_or_else(|| panic!("{text} in {screen}"))
            .to_string()
    };
    // Its fold marker goes at the end of its line.
    let today = line("○ due today");
    assert!(today.starts_with("   ○ due today "), "{screen}");
    assert!(today.trim_end().ends_with('⏶'), "{screen}");
    let below = |text: &str| {
        let mut lines = screen.lines().skip_while(|l| !l.contains(text));
        lines.next();
        lines.next().unwrap_or_default().trim_end().to_string()
    };
    assert!(line("late one").ends_with("○ late one"), "{screen}");
    assert!(below("late one").ends_with("    ◷ 15 Oct"), "{screen}");
    assert!(line("next week").ends_with("○ next week"), "{screen}");
    assert!(below("next week").ends_with("    ◷ Sat"), "{screen}");

    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('2')));
    let screen = render(&mut f.app, 40, 20);
    // Each day is a section: no date on the tasks, and the project goes before the title.
    let mut lines = screen.lines().skip_while(|l| !l.contains("tomorrow thing"));
    assert!(
        lines.next().unwrap().ends_with("○ other › tomorrow thing"),
        "{screen}"
    );
    assert_eq!(lines.next().unwrap().trim(), "", "{screen}");
}

#[test]
fn the_footer_always_shows_how_to_get_help() {
    let mut f = fixture();
    for width in [30, 50, 80, 140] {
        let screen = render(&mut f.app, width, 10);
        let footer = *without_band_end(&screen).last().unwrap();
        assert!(footer.ends_with("? help"), "{width}: {footer:?}");
    }
    let wide = render(&mut f.app, 140, 10);
    assert!(
        without_band_end(&wide)
            .last()
            .unwrap()
            .contains("del delete")
    );
}

#[test]
fn logo_draws_itself_stroke_by_stroke() {
    let mut f = fixture();
    let today = f.app.today();
    // The first tick with the sidebar on screen starts the logo.
    f.app.tick(std::time::Instant::now(), today, true);
    let screen = render(&mut f.app, 100, 19);
    assert!(!screen.contains("└╯"), "{screen}");
    assert!(screen.contains("Today"), "{screen}");
    // Out of sight and back 5 s ago: drawn whole by now.
    f.app.tick(std::time::Instant::now(), today, false);
    let then = std::time::Instant::now()
        .checked_sub(std::time::Duration::from_secs(5))
        .unwrap();
    f.app.tick(then, today, true);
    assert!(render(&mut f.app, 100, 19).contains("╰╯ └╯ ╰╯"));
}

#[test]
fn the_header_spells_out_the_connection_only_when_not_live() {
    let mut f = fixture();
    f.app.set_live(Live::Connected);
    let screen = render(&mut f.app, 60, 6);
    let header = screen.lines().next().unwrap();
    assert!(!header.contains("host:7878"), "{screen}");
    assert!(!header.contains(['●', '○']), "{screen}");
    assert!(!header.contains("live"), "{screen}");
    f.app.set_live(Live::Offline(Offline::Dropped));
    let screen = render(&mut f.app, 60, 6);
    assert!(
        screen.lines().next().unwrap().ends_with("○ offline"),
        "{screen}"
    );
}

#[test]
fn the_header_never_shows_the_version() {
    for sidebar in [true, false] {
        let mut f = Fixture::standard()
            .with_live(Live::Connected)
            .with_sidebar(sidebar)
            .build();
        for (width, height) in [(30, 6), (80, 6), (140, 6), (140, 40)] {
            let screen = render(&mut f.app, width, height);
            let header = screen.lines().next().unwrap();
            assert!(!header.contains("host:7878"), "{screen}");
            assert!(!header.contains(nudo_core::VERSION), "{screen}");
        }
    }
}

#[test]
fn a_narrow_header_drops_the_version_before_moving_the_connection() {
    let mut f = Fixture::standard().with_live(Live::Connecting).build();
    let title = format!("{} [git]", f.app.view_title(f.app.list().view()));
    let width =
        " ⚙ ".chars().count() + title.chars().count() + " ".len() + "○ connecting ".chars().count();
    let screen = render(&mut f.app, u16::try_from(width).unwrap(), 6);
    let header = screen.lines().next().unwrap();
    assert!(header.starts_with(&format!(" ⚙ {title}")), "{screen}");
    assert!(header.ends_with("○ connecting"), "{screen}");
    assert!(!screen.contains(nudo_core::VERSION), "{screen}");
}

#[test]
fn a_narrow_header_keeps_the_server_api() {
    let mut f = Fixture::standard()
        .with_live(Live::Connected)
        .with_server_api(999)
        .build();
    let screen = render(&mut f.app, 55, 6);
    let header = screen.lines().next().unwrap();
    assert!(header.ends_with("server newer"), "{screen}");
    assert!(!header.contains('·'), "{screen}");
}

#[test]
fn a_long_search_goes_below_the_view_and_leaves_the_server_api_beside_it() {
    let mut f = Fixture::standard()
        .with_live(Live::Connected)
        .with_server_api(999)
        .build();
    searched_for(&mut f, &"x".repeat(60));
    let screen = render(&mut f.app, 60, 8);
    let lines: Vec<&str> = screen.lines().collect();
    assert!(lines[0].starts_with(" ⚙ nudo [git]"), "{screen}");
    assert!(lines[0].ends_with("⚠ server newer"), "{screen}");
    assert!(lines[1].starts_with(" /xxxx"), "{screen}");
}

#[test]
fn the_header_warns_only_when_the_api_level_differs() {
    use nudo_core::api::API_VERSION;
    let mut f = fixture();
    f.app.set_server_api(Some(API_VERSION));
    assert!(!render(&mut f.app, 100, 6).contains("server newer"));
    f.app.set_server_api(Some(API_VERSION + 1));
    let screen = render(&mut f.app, 100, 6);
    assert!(screen.contains(" server newer ○ "), "{screen}");
    assert!(!screen.contains('·'), "{screen}");
    f.app.set_server_api(Some(0));
    let screen = render(&mut f.app, 100, 6);
    assert!(screen.contains(" server outdated ○ "), "{screen}");
}

#[test]
fn the_header_says_why_the_connection_is_offline() {
    let mut f = Fixture::standard()
        .with_live(Live::Offline(Offline::Unauthorized))
        .build();
    let screen = render(&mut f.app, 60, 6);
    let header = screen.lines().next().unwrap();
    assert!(header.ends_with("○ unauthorized"), "{screen}");
}

/// The rendered line of the row with this title, in a list without the sidebar.
fn row_of(app: &mut App, title: &str) -> String {
    render(app, 50, 16)
        .lines()
        .find(|line| line.contains(title))
        .unwrap_or_else(|| panic!("no row for {title}"))
        .to_string()
}

/// The rendered line right after the row with this title, `width` columns wide.
fn line_below(app: &mut App, title: &str, width: u16) -> String {
    let screen = render(app, width, 30);
    let mut lines = screen.lines().skip_while(|line| !line.contains(title));
    lines.next().unwrap_or_else(|| panic!("no row for {title}"));
    lines.next().unwrap_or_default().to_string()
}

/// Background and foreground of the first cell of `text` on the line below `title`.
fn style_below(app: &mut App, title: &str, text: &str) -> Style {
    let mut terminal = Terminal::new(TestBackend::new(50, 30)).unwrap();
    draw(&mut terminal, app);
    let buffer = terminal.backend().buffer();
    let line = |y: u16| -> String { (0..50).map(|x| buffer[(x, y)].symbol()).collect() };
    let y = (0..29).find(|&y| line(y).contains(title)).unwrap() + 1;
    let below = line(y);
    let x = below[..below.find(text).unwrap()].chars().count();
    buffer[(u16::try_from(x).unwrap(), y)].style()
}

/// Foreground and background of the first cell of `text` on the row with `title`.
fn style_on_row(app: &mut App, title: &str, text: &str) -> Style {
    let mut terminal = Terminal::new(TestBackend::new(50, 30)).unwrap();
    draw(&mut terminal, app);
    let buffer = terminal.backend().buffer();
    let line = |y: u16| -> String { (0..50).map(|x| buffer[(x, y)].symbol()).collect() };
    let y = (0..30).find(|&y| line(y).contains(title)).unwrap();
    let row = line(y);
    let x = row[..row.find(text).unwrap()].chars().count();
    buffer[(u16::try_from(x).unwrap(), y)].style()
}

#[test]
fn a_global_view_shows_the_project_before_the_title() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    assert_eq!(f.app.list().view(), View::All);

    let row = row_of(&mut f.app, "due today");
    assert!(row.contains("○ nudo › due today"), "{row}");
    assert!(!line_below(&mut f.app, "due today", 50).contains("nudo"));
    // Bare text in the dim colour, with no box.
    let dim = f.app.chrome().theme().dim_color();
    let style = style_on_row(&mut f.app, "due today", "nudo");
    assert_eq!(style.fg, Some(dim));
    assert_eq!(style_on_row(&mut f.app, "due today", "›").fg, Some(dim));
    assert_ne!(style.bg, Some(f.app.chrome().theme().quiet_pill(true).0));
}

#[test]
fn the_project_keeps_its_color_on_the_selected_row() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    select(&mut f.app, f.today);
    assert!(row_of(&mut f.app, "due today").starts_with("▐"));
    let dim = f.app.chrome().theme().dim_color();
    assert_eq!(style_on_row(&mut f.app, "due today", "nudo").fg, Some(dim));
}

#[test]
fn a_completed_task_shows_its_project_dim_too() {
    let mut f = fixture_with_recent_work();
    f.app.handle_key(key(KeyCode::Char('1')));
    let dim = f.app.chrome().theme().dim_color();
    for title in ["done here today", "due today"] {
        assert_eq!(
            style_on_row(&mut f.app, title, "nudo").fg,
            Some(dim),
            "{title}"
        );
    }
}

#[test]
fn with_icons_the_project_is_the_same_text() {
    let mut f = Fixture::standard().with_icons().build();
    f.app.handle_key(key(KeyCode::Char('3')));
    let row = row_of(&mut f.app, "due today");
    assert!(row.contains("nudo › due today"), "{row}");
}

#[test]
fn a_long_title_wraps_after_the_project_and_goes_on_under_it() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task(
        "a very long title that does not fit on one line",
        f.nudo,
        None,
        None,
    ));
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('3')));
    let screen = render(&mut f.app, 30, 30);
    let lines: Vec<&str> = screen.lines().collect();
    let first = lines
        .iter()
        .position(|l| l.contains("nudo › a very"))
        .unwrap_or_else(|| panic!("{screen}"));
    assert!(lines[first + 1].starts_with("     "), "{screen}");
    assert!(!lines.iter().any(|l| l.trim() == "nudo"), "{screen}");
}

#[test]
fn a_project_view_shows_no_project() {
    let mut f = fixture();
    assert!(!f.app.is_global());
    let row = row_of(&mut f.app, "late one");
    assert!(!row.contains("nudo"), "{row}");
}

#[test]
fn a_long_project_name_is_cut_to_half_the_row() {
    let mut f = fixture();
    let id = f.nudo;
    edit_projects(&mut f.app, |projects| {
        let nudo = projects.iter_mut().find(|p| p.project.id == id).unwrap();
        nudo.project.name = "a project with a really long name".into();
    });
    f.app.handle_key(key(KeyCode::Char('3')));
    let row = row_of(&mut f.app, "due today");
    // The list scrolls, so its rows leave a column before the scrollbar.
    assert!(row.contains("a project with a … › due today"), "{row}");
}

#[test]
fn in_a_global_view_the_date_goes_below_a_title_led_by_its_project() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    let screen = render_text(&mut f.app, 50, 30);
    let lines: Vec<&str> = screen
        .lines()
        .skip_while(|l| !l.contains("late one"))
        .collect();
    // The selected row: the bar takes the margin before the list.
    assert_eq!(lines[0], "▐  ○ nudo › late one", "{screen}");
    assert_eq!(lines[1], "▐    ◷ 15 Oct", "{screen}");
}

#[test]
fn a_subtask_under_its_parent_does_not_repeat_the_project() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    assert_eq!(f.app.list().view(), View::All);

    assert!(row_of(&mut f.app, "due today").contains("nudo › due today"));
    assert!(!row_of(&mut f.app, "a subtask").contains("nudo"));
    assert!(!line_below(&mut f.app, "a subtask", 50).contains("nudo"));
}

#[test]
fn a_subtask_without_its_parent_in_the_view_shows_the_project() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let child = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    child.due_date = Some(day(TODAY));
    let parent = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    parent.due_date = Some(day("2026-10-24"));
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('1')));

    let row = row_of(&mut f.app, "a subtask");
    assert!(row.contains("nudo › a subtask"), "{row}");
    // Apart from its parent it hangs from nothing.
    assert!(!row.contains(['├', '╰', '│']), "{row}");
}

#[test]
fn markers_in_a_title_do_not_count_as_width() {
    let bold = Style::new().bold();
    let marked = markdown_inline::inline("**milk** and more", Theme::default());
    let styled = view::task_row::task_row_layout(marked, top_level(), &[], 0, 14);
    let plain = row_layout("milk and more", top_level(), 0, 14);
    assert_eq!(rows(&styled), rows(&plain));
    assert_eq!(styled.title[0][0], Span::styled("milk", bold));
}

#[test]
fn a_wrapped_marked_title_keeps_its_style_on_every_row() {
    let bold = Style::new().bold();
    let title = markdown_inline::inline("buy **biscuits and doughnuts** now", Theme::default());
    let layout = view::task_row::task_row_layout(title, top_level(), &[], 0, 20);
    assert_eq!(rows(&layout), ["buy biscuits", "and doughnuts", "now"]);
    assert!(layout.title[0].contains(&Span::styled("biscuits", bold)));
    assert!(layout.title[1].iter().all(|span| span.style == bold));
    assert_eq!(layout.title[2], [Span::raw("now")]);
}

#[test]
fn marked_titles_show_without_their_markers_everywhere() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let parent = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    parent.title = "due **today**".into();
    let child = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    child.title = "a *sub* task".into();
    set_tasks(&mut f.app, tasks);
    let screen = render(&mut f.app, 140, 20);
    assert!(
        screen.contains("due today") && !screen.contains("**"),
        "{screen}"
    );

    // Opened: the header, the subtask and, from the subtask, the parent field.
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 140, 20);
    assert!(
        screen.contains("○ due today") && screen.contains("a sub task"),
        "{screen}"
    );
    assert!(
        !screen.contains("**") && !screen.contains("*sub*"),
        "{screen}"
    );
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 140, 20);
    assert!(
        screen.contains("a sub task") && screen.contains("due today"),
        "{screen}"
    );
    assert!(!screen.contains("**"), "{screen}");
}

/// The sidebar line of the home project (`nudo`) and the color of the cell holding `needle`.
fn nudo_line(app: &mut App, needle: &str) -> (String, Option<ratatui::style::Color>) {
    let mut terminal = Terminal::new(TestBackend::new(100, 16)).unwrap();
    draw(&mut terminal, app);
    let buffer = terminal.backend().buffer().clone();
    for y in 0..16 {
        let line: String = (1..view::SIDEBAR_WIDTH - 1)
            .map(|x| buffer[(x, y)].symbol())
            .collect();
        // Its marker is the bar while it is the current view.
        let name = line.strip_prefix("▸ ").or_else(|| line.strip_prefix("▌ "));
        if name.is_some_and(|name| name.starts_with("nudo")) {
            let color = line
                .find(needle)
                .map(|i| line[..i].chars().count())
                .map(|x| buffer[(u16::try_from(x).unwrap() + 1, y)].fg);
            return (line, color);
        }
    }
    panic!(
        "no nudo line
{}",
        render(app, 100, 16)
    );
}

#[test]
fn sidebar_shows_the_overdue_count_in_red_before_the_open_one() {
    let mut f = fixture();
    let (line, _) = nudo_line(&mut f.app, "9");
    assert!(!line.contains('9'), "{line}");
    edit_projects(&mut f.app, |projects| projects[0].overdue_tasks = 9);
    let (line, color) = nudo_line(&mut f.app, "9");
    assert!(line.trim_end().ends_with(" 9/5"), "{line}");
    assert_eq!(color, Some(ratatui::style::Color::Red));
}

#[test]
fn sidebar_without_overdue_tasks_looks_as_before() {
    let mut f = fixture();
    let (line, _) = nudo_line(&mut f.app, "5");
    assert!(line.trim_end().ends_with(" 5"), "{line}");
    assert!(!line.trim_end().ends_with("0 5"), "{line}");
}

#[test]
fn narrow_sidebar_drops_the_open_count_before_the_overdue_one() {
    let mut f = fixture();
    edit_projects(&mut f.app, |projects| {
        projects[0].overdue_tasks = 12_345_678_901_234_567;
    });
    let (line, _) = nudo_line(&mut f.app, "12345");
    assert!(line.contains("12345678901234567"), "{line}");
    assert!(!line.trim_end().ends_with(" 5"), "{line}");
    assert_eq!(line.chars().count(), view::SIDEBAR_WIDTH as usize - 2);
}

/// The fixture with its starting project at `path` on this machine.
fn at_path(path: &str) -> Fixture {
    let mut f = fixture();
    let project_id = f.nudo;
    f.app.set_live(Live::Connected);
    f.app.set_paths(vec![ProjectPath {
        project_id,
        path: path.into(),
    }]);
    f
}

#[test]
fn the_header_shows_the_path_of_a_project_next_to_its_name() {
    let mut f = at_path("/srv/code/nudo");
    let screen = render(&mut f.app, 100, 6);
    let header = screen.lines().next().unwrap();
    assert!(
        header.starts_with(" ⚙ nudo [git] (/srv/code/nudo) "),
        "{screen}"
    );
    assert!(!header.contains("host:7878"), "{screen}");
}

#[test]
fn a_path_that_does_not_fit_whole_moves_the_state_above() {
    let path = format!("/srv/{}/nudo", "long/".repeat(30));
    let mut f = at_path(&path);
    f.app.set_live(Live::Connecting);
    let width = 60;
    let screen = render(&mut f.app, width, 7);
    let lines: Vec<&str> = screen.lines().collect();
    assert_eq!(lines[0], " ○ connecting", "{screen}");
    assert!(
        lines[1].starts_with(" ⚙ nudo [git] (/srv/long/"),
        "{screen}"
    );
    // Cut to the end of the line, but for a gap and the last column.
    assert!(lines[1].ends_with("…)"), "cut: {screen:?}");
    assert_eq!(
        lines[1].chars().count(),
        usize::from(width) - 2,
        "{screen:?}"
    );

    // Just wide enough for all of it, it shares the line with the connection.
    let width =
        " ⚙ nudo [git] ()".chars().count() + path.len() + 2 + "○ connecting ".chars().count();
    let screen = render(&mut f.app, u16::try_from(width).unwrap(), 7);
    let header = screen.lines().next().unwrap();
    assert!(header.contains(&format!("({path})")), "{screen}");
    assert!(header.ends_with(" ○ connecting"), "{screen}");
    let screen = render(&mut f.app, u16::try_from(width).unwrap() - 1, 7);
    assert_eq!(screen.lines().next(), Some(" ○ connecting"), "{screen}");
}

#[test]
fn a_different_server_api_gives_way_to_the_whole_path() {
    let path = "/srv/code/nudo";
    let mut f = at_path(path);
    f.app.set_live(Live::Connecting);
    f.app.set_server_api(Some(999));
    let width =
        " ⚙ nudo [git] ()".chars().count() + path.len() + 2 + "○ connecting ".chars().count();
    let screen = render(&mut f.app, u16::try_from(width).unwrap(), 6);
    let header = screen.lines().next().unwrap();
    assert!(header.contains(&format!("({path})")), "{screen}");
    assert!(!header.contains("999"), "{screen}");
}

#[test]
fn a_header_with_no_room_leaves_the_path_out() {
    let mut f = at_path("/srv/code/nudo");
    let screen = render(&mut f.app, 20, 6);
    assert!(!screen.contains("/srv"), "{screen}");
}

#[test]
fn views_without_a_path_show_none() {
    let mut f = at_path("/srv/code/nudo");
    f.app.handle_key(key(KeyCode::Char('1')));
    let screen = render(&mut f.app, 100, 6);
    assert!(!screen.contains("/srv"), "{screen}");

    // A project with no path on this machine, as one made on another.
    f.app.handle_key(key(KeyCode::Tab));
    f.app.set_paths(Vec::new());
    assert!(!render(&mut f.app, 100, 6).contains('('));
}

#[test]
fn a_project_with_several_paths_shows_always_the_same() {
    let mut f = fixture();
    let project_id = f.nudo;
    let path = |path: &str| ProjectPath {
        project_id,
        path: path.into(),
    };
    f.app.set_paths(vec![path("/b"), path("/a"), path("/c")]);
    assert_eq!(f.app.view_path(f.app.list().view()), Some("/a"));
}

#[test]
fn the_git_tag_stays_when_the_path_is_hidden_or_unknown() {
    let mut f = at_path(&format!("/srv/{}/nudo", "long/".repeat(30)));
    let screen = render(&mut f.app, 20, 6);
    // Connected, nothing on the right: one line, with the path cut away.
    assert_eq!(screen.lines().next(), Some(" ⚙ nudo [git]"), "{screen}");
    assert!(!screen.contains("(/srv"), "{screen}");

    let mut f = Fixture::standard().with_live(Live::Connected).build();
    let screen = render(&mut f.app, 100, 6);
    assert!(
        screen.lines().next().unwrap().starts_with(" ⚙ nudo [git] "),
        "{screen}"
    );
}

#[test]
fn only_git_projects_have_the_tag() {
    let mut f = at_path("/srv/code/nudo");
    let id = f.nudo;
    edit_projects(&mut f.app, |projects| {
        let nudo = projects.iter_mut().find(|p| p.project.id == id).unwrap();
        nudo.project.kind = ProjectKind::Dir;
    });
    let screen = render(&mut f.app, 100, 6);
    assert!(
        screen
            .lines()
            .next()
            .unwrap()
            .starts_with(" ⚙ nudo (/srv/code/nudo) "),
        "{screen}"
    );

    f.app.handle_key(key(KeyCode::Char('1')));
    assert!(!render(&mut f.app, 100, 6).contains("[git]"));
}

/// Rows of a screen with room for the logo, the version, the server and its separator in the
/// sidebar.
fn tall(f: &Fixture) -> u16 {
    let views = f.app.views().len();
    // Logo, version, server, its separator, the views with their separators, plus borders,
    // the header, the blank row below it, the footer's row at 100 columns and the row
    // above and the one below it.
    u16::try_from(2 + 1 + 1 + 1 + views + 2 + 2 + 1 + 1 + 1 + 2).unwrap()
}

#[test]
fn going_back_to_the_first_view_shows_the_logo_above_it() {
    let mut f = at_path("/srv/code/nudo");
    // One row short of everything: with the focus in the sidebar, the footer takes one row.
    let height = tall(&f) - 2;
    let views = f.app.views().len();
    f.app.handle_key(key(KeyCode::Char('1')));
    f.focus(Focus::Sidebar);
    render(&mut f.app, 100, height);
    for _ in 0..views {
        f.app.handle_key(key(KeyCode::Down));
        render(&mut f.app, 100, height);
    }
    let screen = render(&mut f.app, 100, height);
    assert!(!screen.contains("╭╮ ╷╷"), "{screen}");

    for _ in 0..views {
        f.app.handle_key(key(KeyCode::Up));
        render(&mut f.app, 100, height);
    }
    let screen = render(&mut f.app, 100, height);
    assert!(screen.contains("╭╮ ╷╷"), "{screen}");
    assert!(screen.contains("▐  Today"), "{screen}");
}

#[test]
fn the_version_goes_below_the_logo_whenever_the_logo_shows() {
    let mut f = at_path("/srv/code/nudo");
    let height = tall(&f);
    let screen = render(&mut f.app, 100, height);
    let version = format!("v{}", nudo_core::VERSION);
    let lines: Vec<&str> = screen.lines().collect();
    assert!(!lines[0].contains("host:7878"), "{screen}");
    assert!(!lines[0].contains(&version), "{screen}");
    assert!(lines[4].contains("╰╯"), "{screen}");
    // The sidebar has no focus, so its frame is faint.
    assert!(lines[5].starts_with(&format!("│  {version}")), "{screen}");
    assert!(lines[6].starts_with("│  ● host:7878"), "{screen}");
    assert!(
        lines[7].starts_with(&format!(
            "│{} │",
            "─".repeat(view::SIDEBAR_WIDTH as usize - 3)
        )),
        "a separator below it: {screen}"
    );
    assert!(lines[8].contains("Today"), "{screen}");

    assert!(
        thumb_rows(&mut f.app, 100, height, view::SIDEBAR_WIDTH - 1).is_empty(),
        "everything fits: {screen}"
    );

    // One row less, they still go there: the last view needs scrolling, and the scrollbar
    // says so.
    let screen = render(&mut f.app, 100, height - 1);
    let lines: Vec<&str> = screen.lines().collect();
    assert!(!lines[0].contains(&version), "{screen}");
    assert!(lines[5].starts_with(&format!("│  {version}")), "{screen}");
    assert!(lines[6].starts_with("│  ● host:7878"), "{screen}");
    assert!(
        lines[7].starts_with(&format!(
            "│{}",
            "─".repeat(view::SIDEBAR_WIDTH as usize - 3)
        )),
        "a separator below it: {screen}"
    );
    assert!(lines[8].contains("Today"), "{screen}");
    assert!(!screen.contains("other"), "{screen}");
    assert!(
        !thumb_rows(&mut f.app, 100, height - 1, view::SIDEBAR_WIDTH - 1).is_empty(),
        "{screen}"
    );

    // With even less room it stays at the top and scrolls away to keep the current view in
    // sight, as another line does.
    let screen = render(&mut f.app, 100, height - 2);
    assert!(screen.contains(&version), "{screen}");
    assert!(screen.contains("host:7878"), "{screen}");
    assert!(screen.contains("▌ nudo"), "{screen}");

    // Without the sidebar, neither.
    f.app.handle_key(key(KeyCode::Char('b')));
    assert!(!f.app.chrome().sidebar());
    let screen = render(&mut f.app, 100, height);
    assert!(!screen.contains(&version), "{screen}");
}

#[test]
fn a_different_server_api_stays_in_the_header() {
    let mut f = Fixture::standard()
        .with_live(Live::Connected)
        .with_server_api(999)
        .build();
    let height = tall(&f);
    let screen = render(&mut f.app, 100, height);
    let header = screen.lines().next().unwrap();
    assert!(header.ends_with("server newer"), "{screen}");
    assert!(!header.contains('·'), "{screen}");
    assert!(
        screen.contains(&format!("v{}", nudo_core::VERSION)),
        "{screen}"
    );
}

/// The rows of column `x` that show a scrollbar's thumb.
fn thumb_rows(app: &mut App, width: u16, height: u16, x: u16) -> Vec<u16> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    draw(&mut terminal, app);
    let buffer = terminal.backend().buffer();
    (0..height)
        .filter(|y| {
            let cell = &buffer[(x, *y)];
            [view::panel::SCROLL_THUMB, view::panel::SCROLL_THUMB_THIN].contains(&cell.symbol())
                && cell.fg == ratatui::style::Color::Reset
        })
        .collect()
}

/// The fixture with `count` open tasks and nothing else in the starting project.
fn with_tasks(count: usize) -> Fixture {
    let mut f = fixture();
    let tasks = (0..count)
        .map(|i| task(&format!("task {i}"), f.nudo, None, None))
        .collect();
    set_tasks(&mut f.app, tasks);
    f
}

#[test]
fn the_list_has_a_scrollbar_on_its_frame_that_follows_the_selection() {
    let mut f = with_tasks(30);
    let screen = render(&mut f.app, 100, 15);
    let rows = thumb_rows(&mut f.app, 100, 15, 99);
    assert_eq!(rows.first(), Some(&3), "starts at the top: {screen}");
    assert!(rows.len() < 8, "{screen}");

    f.app.handle_key(key(KeyCode::End));
    let screen = render(&mut f.app, 100, 15);
    assert_eq!(
        thumb_rows(&mut f.app, 100, 15, 99).last(),
        Some(&10),
        "ends at the bottom: {screen}"
    );
}

#[test]
fn a_list_that_fits_has_no_scrollbar() {
    // Eight rows inside the frame: eight tasks of a lone section, with no header, and no
    // room for the blank line below them, which is not something to scroll to.
    let mut f = with_tasks(8);
    let screen = render(&mut f.app, 100, 15);
    assert!(screen.contains("task 7"), "{screen}");
    assert!(thumb_rows(&mut f.app, 100, 15, 99).is_empty(), "{screen}");

    let mut f = with_tasks(9);
    assert_ne!(thumb_rows(&mut f.app, 100, 15, 99), Vec::<u16>::new());
}

#[test]
fn a_panel_without_a_frame_has_its_scrollbar_in_the_blank_column() {
    let mut f = with_tasks(30);
    let screen = render(&mut f.app, 40, 12);
    assert!(!screen.contains('╭'), "{screen}");
    assert!(!thumb_rows(&mut f.app, 40, 12, 39).is_empty(), "{screen}");
    assert!(screen.contains("task 29"), "{screen}");
}

#[test]
fn the_sidebar_has_a_scrollbar_only_when_the_views_do_not_fit() {
    let mut f = fixture();
    let views = f.app.views().len();
    // The logo, the version, the connection and its separator, the views, their separators,
    // the frame, the header, the blank row below it, the footer's row and the one above
    // and the one below it.
    let fits = u16::try_from(2 + 1 + 1 + 1 + views + 2 + 2 + 1 + 1 + 1 + 2).unwrap();
    let screen = render(&mut f.app, 100, fits);
    assert!(
        thumb_rows(&mut f.app, 100, fits, view::SIDEBAR_WIDTH - 1).is_empty(),
        "{screen}"
    );
    let screen = render(&mut f.app, 100, fits - 1);
    assert!(
        !thumb_rows(&mut f.app, 100, fits - 1, view::SIDEBAR_WIDTH - 1).is_empty(),
        "{screen}"
    );
}

#[test]
fn the_open_task_has_a_scrollbar_only_when_it_does_not_fit() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 127, 40);
    assert!(thumb_rows(&mut f.app, 127, 40, 126).is_empty(), "{screen}");

    let mut tasks = f.app.data().tasks().to_vec();
    let notes: Vec<String> = (1..=30).map(|i| format!("line {i}")).collect();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n");
    set_tasks(&mut f.app, tasks);
    let screen = render(&mut f.app, 127, 24);
    assert_eq!(
        thumb_rows(&mut f.app, 127, 24, 126).first(),
        Some(&4),
        "{screen}"
    );

    f.app.handle_key(key(KeyCode::End));
    let screen = render(&mut f.app, 127, 24);
    assert_eq!(
        thumb_rows(&mut f.app, 127, 23, 126).last(),
        Some(&18),
        "{screen}"
    );
}

#[test]
fn a_lone_detail_leaves_a_blank_column_before_its_scrollbar() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let mut tasks = f.app.data().tasks().to_vec();
    let notes: Vec<String> = (1..=30).map(|_| "word ".repeat(20)).collect();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.join("\n");
    set_tasks(&mut f.app, tasks);

    let (width, height) = (SIDEBAR_MIN_WIDTH - 10, 17);
    f.app.set_sidebar_fits(false);
    // One page up from the end, where the thumb runs beside the lines of the notes (at the
    // very end it sits beside the comments' rule and the blank line under it).
    f.app.handle_key(key(KeyCode::End));
    render(&mut f.app, width, height);
    f.app.handle_key(key(KeyCode::PageUp));
    let rows = thumb_rows(&mut f.app, width, height, width - 1);
    assert!(!rows.is_empty(), "the scrollbar is in the last column");

    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buffer = terminal.backend().buffer();
    let (first, last) = (*rows.first().unwrap(), *rows.last().unwrap());
    let screen = render(&mut f.app, width, height);
    assert!(
        (first..=last).all(|y| buffer[(width - 2, y)].symbol() == " "),
        "a blank column before the scrollbar: {screen}"
    );
    assert!(
        (first..=last).any(|y| buffer[(width - 3, y)].symbol() != " "),
        "the text reaches the column before that one: {screen}"
    );
}

#[test]
fn only_the_focused_panel_has_the_thick_scrollbar() {
    let mut f = with_tasks(30);
    edit_projects(&mut f.app, |projects| {
        for i in 0..20 {
            projects.push(project(&format!("p{i:02}"), ProjectKind::Git));
        }
    });
    let thumb = |app: &mut App, x: u16| {
        let mut terminal = Terminal::new(TestBackend::new(100, 13)).unwrap();
        draw(&mut terminal, app);
        let row = thumb_rows(app, 100, 13, x)[0];
        terminal.backend().buffer()[(x, row)].symbol().to_string()
    };
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(thumb(&mut f.app, 99), view::panel::SCROLL_THUMB);
    assert_eq!(
        thumb(&mut f.app, view::SIDEBAR_WIDTH - 1),
        view::panel::SCROLL_THUMB_THIN
    );
    // Off the thin thumb, the column is the sidebar's faint frame.
    let rows = thumb_rows(&mut f.app, 100, 13, view::SIDEBAR_WIDTH - 1);
    let mut terminal = Terminal::new(TestBackend::new(100, 13)).unwrap();
    draw(&mut terminal, &mut f.app);
    // Above the frame's bottom edge and the footer's band.
    let column: Vec<&str> = (3..8)
        .filter(|y| !rows.contains(y))
        .map(|y| terminal.backend().buffer()[(view::SIDEBAR_WIDTH - 1, y)].symbol())
        .collect();
    assert!(column.iter().all(|cell| *cell == "│"), "{column:?}");

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    assert_eq!(thumb(&mut f.app, 99), view::panel::SCROLL_THUMB_THIN);
    assert_eq!(
        thumb(&mut f.app, view::SIDEBAR_WIDTH - 1),
        view::panel::SCROLL_THUMB
    );
}

#[test]
fn a_lone_panel_keeps_the_thick_scrollbar() {
    let (many, _) = with_many_projects();
    let mut f = many.focused(Focus::Sidebar).build();
    let rows = thumb_rows(&mut f.app, 40, 12, 39);
    let mut terminal = Terminal::new(TestBackend::new(40, 12)).unwrap();
    draw(&mut terminal, &mut f.app);
    assert_eq!(
        terminal.backend().buffer()[(39, rows[0])].symbol(),
        view::panel::SCROLL_THUMB
    );
}

#[test]
fn the_scrollbar_stands_out_from_the_frame_of_the_focused_panel() {
    use crate::tui::shared::theme::Theme;

    let mut f = with_tasks(30);
    let mut terminal = Terminal::new(TestBackend::new(100, 15)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(99, 2)].fg, Theme::default().accent(), "the frame");
    assert_eq!(buffer[(99, 3)].symbol(), view::panel::SCROLL_THUMB);
    assert_eq!(buffer[(99, 3)].fg, ratatui::style::Color::Reset);
    assert_eq!(buffer[(99, 2)].symbol(), "╮", "rounded corners");
    assert_eq!(
        buffer[(99, 10)].symbol(),
        "│",
        "a thin frame, like the others"
    );
    assert_eq!(buffer[(99, 10)].fg, Theme::default().accent());
    let sidebar = &buffer[(view::SIDEBAR_WIDTH - 1, 10)];
    assert_eq!(sidebar.symbol(), "│", "a faint frame without the focus");
    assert_eq!(sidebar.fg, Theme::default().separator());
}

#[test]
fn the_focused_frame_has_the_same_weight_as_its_corners() {
    use crate::tui::shared::theme::Theme;

    let mut f = with_tasks(3);
    let mut terminal = Terminal::new(TestBackend::new(100, 13)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buffer = terminal.backend().buffer();
    let (left, right) = (view::SIDEBAR_WIDTH, 99);
    let top = (0..13)
        .find(|&y| buffer[(right, y)].symbol() == "╮")
        .expect("the top corner");
    let bottom = (0..13)
        .rev()
        .find(|&y| buffer[(right, y)].symbol() == "╯")
        .expect("the bottom corner");
    let cells = [
        (left, top, "╭"),
        (right, top, "╮"),
        (left, bottom, "╰"),
        (right, bottom, "╯"),
        (left + 1, top, "─"),
        (right - 1, bottom, "─"),
        (left, top + 1, "│"),
        (right, bottom - 1, "│"),
    ];
    for (x, y, symbol) in cells {
        assert_eq!(buffer[(x, y)].symbol(), symbol, "({x}, {y})");
        assert_eq!(buffer[(x, y)].fg, Theme::default().accent(), "({x}, {y})");
    }
    let screen = render(&mut f.app, 100, 13);
    assert!(!screen.contains(['━', '┃']), "{screen}");
}

#[test]
fn left_or_b_show_the_sidebar_over_the_whole_width_of_a_narrow_window() {
    for code in [KeyCode::Left, KeyCode::Char('b')] {
        let mut f = Fixture::standard().with_size(40, 20).build();
        f.app.handle_key(key(code));
        let screen = f.screen();
        let lines: Vec<&str> = screen.lines().collect();
        assert!(screen.contains("Inbox"), "{screen}");
        assert!(!screen.contains("late one"), "no tasks: {screen}");
        // Without a frame: a blank row below the header (two lines: the completed filter
        // goes below the name), as above the list, and the views right at the start of the
        // line.
        assert!(!screen.contains('│'), "{screen}");
        assert_eq!(lines[2].trim(), "", "{screen}");
        assert!(!lines[3].starts_with('╭'), "{screen}");
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("  ") && line.contains("Inbox")),
            "{screen}"
        );

        // Right goes back to the list.
        f.app.handle_key(key(KeyCode::Right));
        let screen = render(&mut f.app, 40, 20);
        assert!(screen.contains("late one"), "{screen}");
        assert!(!screen.contains("Inbox"), "{screen}");
    }
}

#[test]
fn a_wide_window_keeps_the_sidebar_column() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Left));
    let screen = render(&mut f.app, 100, 17);
    let row = screen.lines().nth(2).unwrap();
    assert_eq!(
        row.find('╮').map(|at| row[..at].chars().count() + 1),
        Some(32)
    );
    assert_eq!(view::SIDEBAR_WIDTH, 32);
    assert!(screen.contains("late one"), "{screen}");
}

#[test]
fn the_nav_button_shows_only_while_the_sidebar_is_hidden() {
    let mut f = fixture();
    // Connected, the header and the label filter's button take one line.
    f.app.set_live(Live::Connected);
    // Narrow, on the row above the first section, below the blank row under the header.
    let screen = render(&mut f.app, 40, 15);
    let lines: Vec<&str> = screen.lines().collect();
    assert_eq!(lines[1], "", "{screen}");
    assert!(lines[2].starts_with(" «  "), "{screen}");
    assert!(lines[3].contains("⏷ Overdue"), "{screen}");

    // With the sidebar's column, none: the « there is the sidebar's, which hides it.
    render(&mut f.app, 100, 17);
    assert!(f.app.frame_map().nav.is_none());

    // Wide with the sidebar hidden, a lone list has no frame: the same row.
    f.app.handle_key(key(KeyCode::Char('b')));
    let screen = render(&mut f.app, 100, 17);
    let lines: Vec<&str> = screen.lines().collect();
    assert!(lines[2].starts_with(" «  ─"), "{screen}");
    assert!(lines[3].contains("⏷ Overdue"), "{screen}");

    // Beside the detail, the button crosses the top edge of the list's frame and the list
    // keeps all its rows.
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 120, 21);
    let lines: Vec<&str> = screen.lines().collect();
    // The detail has the focus, so the list's frame is faint.
    assert!(lines[2].starts_with("╭─ « "), "{screen}");
    assert!(lines[3].contains("⏷ Overdue"), "{screen}");
}

#[test]
fn a_lone_list_has_an_accent_line_above_it_with_its_buttons_centered() {
    use crate::tui::app::frame_map::HeaderButton;

    let mut f = fixture();
    f.app.set_live(Live::Connected);
    let mut terminal = Terminal::new(TestBackend::new(60, 15)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buffer = terminal.backend().buffer();
    let row: String = (0..60).map(|x| buffer[(x, 2)].symbol()).collect();
    // The button first, then the line, from the fifth column to the end.
    assert!(row.starts_with(" «  ─"), "{row}");
    assert!(row.ends_with("──────"), "{row}");
    assert_eq!(buffer[(4, 2)].fg, Theme::default().accent());
    assert_eq!(buffer[(59, 2)].fg, Theme::default().accent());
    // The list's buttons, each in a box, centered on the line.
    let buttons_text = " factory   completed   labels   search ";
    let at = row.find(buttons_text).expect(&row);
    let start = row[..at].chars().count();
    let end = start + buttons_text.chars().count();
    assert!(start.abs_diff(60 - end) <= 1, "{row}");
    assert_eq!(
        buffer[(u16::try_from(start).unwrap(), 2)].bg,
        Theme::default().selection_bg()
    );
    let buttons: Vec<HeaderButton> = f
        .app
        .frame_map()
        .header
        .iter()
        .filter(|(rect, _)| rect.y == 2)
        .map(|(_, b)| *b)
        .collect();
    assert_eq!(
        buttons,
        [
            HeaderButton::Factory,
            HeaderButton::CycleDone,
            HeaderButton::FilterLabels,
            HeaderButton::Search,
        ]
    );
    // A narrow list shows every button by its key.
    let screen = render(&mut f.app, 30, 15);
    let row = screen.lines().find(|l| l.starts_with(" «")).unwrap();
    assert!(row.contains(" f   c   l   s "), "{screen}");
    assert!(!row.contains("labels"), "{screen}");
}

#[test]
fn the_list_s_buttons_search_filter_and_cycle_the_completed_tasks() {
    use crate::tui::app::frame_map::HeaderButton;

    let mut f = fixture();
    render(&mut f.app, 60, 15);
    let at = |app: &App, which: HeaderButton| {
        let (rect, _) = app
            .frame_map()
            .header
            .iter()
            .find(|(_, b)| *b == which)
            .unwrap();
        (rect.x, rect.y)
    };
    assert_eq!(
        {
            let spot = at(&f.app, HeaderButton::CycleDone);
            click(&mut f.app, spot)
        },
        None
    );
    assert_eq!(f.app.list().done(), CompletedFilter::Recent);
    assert_eq!(
        {
            let spot = at(&f.app, HeaderButton::CycleDone);
            click(&mut f.app, spot)
        },
        Some(Effect::Reload),
        "all of them need the older ones"
    );
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    render(&mut f.app, 60, 15);
    assert_eq!(
        {
            let spot = at(&f.app, HeaderButton::Search);
            click(&mut f.app, spot)
        },
        None
    );
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Search));
    f.press(KeyCode::Esc);
    render(&mut f.app, 60, 15);
    assert_eq!(
        {
            let spot = at(&f.app, HeaderButton::FilterLabels);
            click(&mut f.app, spot)
        },
        None
    );
    assert!(matches!(f.app.modal(), Modal::Labels(_)));
}

#[test]
fn the_nav_button_shows_over_a_lone_detail() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 40, 20);
    let lines: Vec<&str> = screen.lines().collect();
    // Below the header's two lines and the blank row, on the top line.
    assert_eq!(lines[2], "", "{screen}");
    assert!(lines[3].starts_with(" «  ─"), "{screen}");
    assert!(!screen.contains('☰'), "{screen}");
    assert!(screen.contains("due today"), "{screen}");
}

#[test]
fn the_nav_button_crosses_the_frame_of_a_lone_detail_beside_the_sidebar() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    // The sidebar column fits, but there is no room for the detail beside the list.
    let screen = render(&mut f.app, 100, 20);
    let lines: Vec<&str> = screen.lines().collect();
    assert!(!screen.contains("late one"), "{screen}");
    assert!(screen.contains("due today"), "{screen}");
    let row: String = lines[2]
        .chars()
        .skip(view::SIDEBAR_WIDTH as usize)
        .collect();
    assert!(row.starts_with("╭─ « "), "{screen}");
    assert!(!screen.contains('☰'), "{screen}");

    f.app.set_icons(true);
    let screen = render(&mut f.app, 100, 20);
    let row: String = screen
        .lines()
        .nth(2)
        .unwrap()
        .chars()
        .skip(view::SIDEBAR_WIDTH as usize)
        .collect();
    assert!(row.starts_with("╭─ \u{f100} "), "{screen}");
}

#[test]
fn beside_the_list_the_title_sits_one_row_under_the_frames_top_edge() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let screen = render(&mut f.app, 127, 24);
    let x = usize::from(
        f.app
            .frame_map()
            .detail
            .as_ref()
            .expect("the detail drawn")
            .area
            .x,
    );
    let rows: Vec<String> = screen
        .lines()
        .map(|l| l.chars().skip(x).collect())
        .collect();
    assert!(rows[2].starts_with('╭'), "{screen}");
    let blank = rows[3].trim_start_matches('│').trim_end_matches(['│', '█']);
    assert!(
        rows[3].starts_with('│') && blank.trim().is_empty(),
        "a blank row under the top edge: {screen}"
    );
    assert!(rows[4].starts_with("│ ○ due today"), "{screen}");

    // Over the whole width the title keeps its place, with no frame.
    let screen = render(&mut f.app, 40, 20);
    let lines: Vec<&str> = screen.lines().collect();
    // The header takes two lines: the completed filter goes below the name.
    assert!(lines[3].starts_with(" «  ─"), "no frame: {screen}");
    assert_eq!(lines[4], "", "{screen}");
    assert!(lines[5].starts_with(" ○ due today"), "{screen}");
}

/// The footer of a screen: the rows below the half row that starts its band.
fn footer_rows(screen: &str) -> Vec<&str> {
    let lines = without_band_end(screen);
    let band = lines
        .iter()
        .rposition(|l| l.starts_with('▄'))
        .unwrap_or_else(|| panic!("{screen}"));
    lines[band + 1..].to_vec()
}

#[test]
fn the_footer_wraps_onto_a_second_row_and_never_a_third() {
    let mut f = with_tasks(1);
    // Without frames, a blank row sets the footer apart.
    f.app.handle_key(key(KeyCode::Char('b')));
    assert!(!f.app.chrome().sidebar());
    for width in [20, 30, 40, 60, 80, 100] {
        let screen = render_text(&mut f.app, width, 30);
        let footer = footer_rows(&screen);
        assert!(footer.len() <= 2, "{width}:\n{screen}");
        assert!(
            footer.last().unwrap().ends_with("? help"),
            "{width}:\n{screen}"
        );
        for row in &footer {
            assert!(row.chars().count() < width as usize, "{width}: {row:?}");
            // Two spaces between hints; only the help is set apart.
            let hints = row.trim_end_matches("? help").trim();
            assert!(!hints.contains("   "), "{width}: {row:?}");
        }
    }
    // Wide enough for every hint, one row.
    let screen = render_text(&mut f.app, 140, 30);
    let footer = footer_rows(&screen);
    assert_eq!(footer.len(), 1, "{screen}");
    assert!(footer[0].contains("del delete"), "{screen}");
    // Not quite, two: the help never stands alone.
    let screen = render_text(&mut f.app, 66, 30);
    let footer = footer_rows(&screen);
    assert_eq!(footer.len(), 2, "{screen}");
    assert!(footer[1].trim_start().starts_with("del delete"), "{screen}");
    // The hints go in order, two spaces apart.
    assert!(
        footer[0].starts_with("  ↑↓ ←→ navigate  a add  x done  d due  e edit  "),
        "{screen}"
    );
    // A short window keeps one row for it.
    let screen = render_text(&mut f.app, 40, 8);
    assert!(
        without_band_end(&screen)
            .last()
            .unwrap()
            .ends_with("? help"),
        "{screen}"
    );
    assert!(screen.contains("task 0"), "{screen}");
}

/// The style of every cell of each `title` drawn on the screen, `width` columns wide.
fn title_styles(app: &mut App, title: &str, width: u16) -> Vec<Style> {
    let mut terminal = Terminal::new(TestBackend::new(width, 30)).unwrap();
    draw(&mut terminal, app);
    let buffer = terminal.backend().buffer();
    let mut styles = Vec::new();
    for y in 0..30 {
        let text: String = (0..width).map(|x| buffer[(x, y)].symbol()).collect();
        for (at, _) in text.match_indices(title) {
            let x = u16::try_from(text[..at].chars().count()).unwrap();
            let len = u16::try_from(title.chars().count()).unwrap();
            styles.extend((x..x + len).map(|x| buffer[(x, y)].style()));
        }
    }
    assert!(!styles.is_empty(), "no {title} on screen");
    styles
}

#[test]
fn completed_tasks_are_gray_and_not_crossed_out() {
    use ratatui::style::Modifier;

    let mut f = fixture_with_recent_work();
    let mut tasks = f.app.data().tasks().to_vec();
    let child = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    child.completed_at = Some(local_noon(TODAY));
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('1')));

    // A completed row of the list.
    for style in title_styles(&mut f.app, "done here today", 100) {
        assert!(!style.add_modifier.contains(Modifier::CROSSED_OUT));
        assert_eq!(style.fg, Some(Color::DarkGray));
    }

    // A completed subtask among those of the open task.
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    for style in title_styles(&mut f.app, "a subtask", 140) {
        assert!(!style.add_modifier.contains(Modifier::CROSSED_OUT));
        assert_eq!(style.fg, Some(Color::DarkGray));
    }
}

/// The row of the sidebar line starting with the selection bar in column `x`, among the
/// rows of a buffer `height` cells high.
fn bar_row(buffer: &ratatui::buffer::Buffer, x: u16, height: u16) -> u16 {
    (0..height)
        .find(|&y| buffer[(x, y)].symbol() == "▌")
        .expect("a line with the selection bar")
}

#[test]
fn sidebar_marks_the_current_view_like_a_selected_task() {
    use crate::tui::shared::theme::Theme;
    use ratatui::style::Modifier;

    let mut f = fixture();
    let mut terminal = Terminal::new(TestBackend::new(100, 16)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buffer = terminal.backend().buffer();
    let bg = f.app.chrome().theme().selection_bg();
    let (first, last) = (1, view::SIDEBAR_WIDTH - 2);
    let y = bar_row(buffer, first, 16);
    assert_eq!(buffer[(first, y)].fg, Theme::default().accent());
    for x in first..=last {
        assert_eq!(buffer[(x, y)].bg, bg, "column {x}");
        assert!(
            buffer[(x, y)].modifier.contains(Modifier::BOLD),
            "column {x}"
        );
    }
    let name: String = (first + 2..first + 6)
        .map(|x| buffer[(x, y)].symbol())
        .collect();
    assert_eq!(name, "nudo");
    for x in first + 2..first + 6 {
        assert_eq!(buffer[(x, y)].fg, Color::Reset, "column {x}");
    }
    // The other views keep the terminal's background.
    let other = (0..16)
        .find(|&row| row != y && buffer[(first + 2, row)].symbol() == "I")
        .expect("the Inbox line");
    assert_ne!(buffer[(first, other)].bg, bg);
    assert_ne!(buffer[(last, other)].bg, bg);
}

#[test]
fn sidebar_current_counts_keep_their_colours() {
    let mut f = fixture();
    edit_projects(&mut f.app, |projects| projects[0].overdue_tasks = 9);
    let mut terminal = Terminal::new(TestBackend::new(100, 16)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buffer = terminal.backend().buffer();
    let y = bar_row(buffer, 1, 16);
    let x = (1..view::SIDEBAR_WIDTH - 1)
        .find(|&x| buffer[(x, y)].symbol() == "9")
        .expect("the overdue count");
    assert_eq!(buffer[(x, y)].fg, Color::Red);
    assert_eq!(buffer[(x, y)].bg, f.app.chrome().theme().selection_bg());
}

#[test]
fn unframed_sidebar_marks_the_current_view_like_a_selected_task() {
    let mut f = Fixture::standard().with_size(40, 20).build();
    f.app.handle_key(key(KeyCode::Char('b')));
    let mut terminal = Terminal::new(TestBackend::new(40, 20)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buffer = terminal.backend().buffer();
    let bg = f.app.chrome().theme().selection_bg();
    let y = bar_row(buffer, 0, 20);
    // Every column but the scrollbar's.
    for x in 0..39 {
        assert_eq!(buffer[(x, y)].bg, bg, "column {x}");
    }
}

#[test]
fn a_task_that_does_not_fit_is_cut_at_the_bottom_of_the_list() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    for i in 0..8 {
        let title = format!("long task {i} with a title that wraps over a few lines");
        tasks.push(task(&title, f.nudo, None, None));
    }
    set_tasks(&mut f.app, tasks);
    for _ in 0..8 {
        f.app.handle_key(key(KeyCode::Down));
    }
    for height in 14..22 {
        let s = render_text(&mut f.app, 30, height);
        let inner = f.app.frame_map().list.as_ref().unwrap().rows.inner;
        let last = s.lines().nth(usize::from(inner.bottom() - 1)).unwrap();
        assert!(!last.trim().is_empty(), "height {height}:\n{s}");
    }
}

#[test]
fn a_list_scrolled_with_the_wheel_does_not_go_back_to_the_selection_on_the_next_frame() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.extend((0..20).map(|i| task(&format!("filler {i:02}"), f.nudo, None, None)));
    set_tasks(&mut f.app, tasks);
    let first = render_text(&mut f.app, 60, 12);
    assert!(first.contains("late one"), "{first}");
    let inner = f.app.frame_map().list.as_ref().unwrap().rows.inner;
    let at = (inner.x + 4, inner.y + 1);
    for _ in 0..3 {
        let event = mouse(MouseEventKind::ScrollDown, at);
        f.app.handle_mouse(event, std::time::Instant::now());
    }
    let scrolled = render_text(&mut f.app, 60, 12);
    assert_eq!(f.app.scroll().list, 9);
    assert!(!scrolled.contains("late one"), "{scrolled}");
    assert_eq!(render_text(&mut f.app, 60, 12), scrolled, "it stays");
}

/// Every glyph `glyph` on a screen `width` wide must be followed by a written space with
/// the glyph's style: a cell nothing was drawn on may not count as a space to the terminal.
fn assert_glyph_followed_by_a_written_space(app: &mut App, width: u16, glyph: char) {
    let mut terminal = Terminal::new(TestBackend::new(width, 30)).unwrap();
    draw(&mut terminal, app);
    let buffer = terminal.backend().buffer();
    let mut seen = 0;
    for y in 0..30 {
        for x in 0..width - 1 {
            let cell = &buffer[(x, y)];
            if cell.symbol().starts_with(glyph) {
                seen += 1;
                let next = &buffer[(x + 1, y)];
                assert_eq!(
                    next.symbol(),
                    " ",
                    "width {width}:\n{}",
                    buffer_text(buffer)
                );
                assert_eq!(next.fg, cell.fg, "width {width}");
                assert_ne!(next.fg, Color::Reset, "width {width}");
            }
        }
    }
    assert!(seen > 0, "no {glyph:?} at width {width}");
}

#[test]
fn the_last_icon_keeps_a_written_space_before_the_scrollbar() {
    let mut f = Fixture::standard().with_icons().build();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks[1].notes_md = "notes".into();
    tasks[1].comments = vec![Comment {
        id: CommentId::from_uuid(Uuid::from_u128(7)),
        task_id: tasks[1].id,
        body_md: "seen".into(),
        author: String::new(),
        created_at: tasks[1].created_at,
        ..Comment::default()
    }];
    tasks[1].title = "a title that is long enough to fill the line and wrap".into();
    set_tasks(&mut f.app, tasks);
    f.app.handle_key(key(KeyCode::Char('b')));
    for width in 30..=70 {
        assert_glyph_followed_by_a_written_space(&mut f.app, width, '\u{eac7}');
        assert_glyph_followed_by_a_written_space(&mut f.app, width, '\u{eb26}');
    }
    // The selected row draws its marks the same way.
    f.app.handle_key(key(KeyCode::Down));
    for width in 30..=70 {
        assert_glyph_followed_by_a_written_space(&mut f.app, width, '\u{eac7}');
        assert_glyph_followed_by_a_written_space(&mut f.app, width, '\u{eb26}');
    }
}

#[test]
fn x_puts_the_open_task_over_the_whole_screen_and_back() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let beside = render(&mut f.app, 127, 24);
    assert!(
        beside.contains("Inbox") && beside.contains("⏷ Overdue"),
        "{beside}"
    );

    f.app.handle_key(key(KeyCode::Char('z')));
    assert!(f.app.detail_maximized());
    let screen = render(&mut f.app, 127, 24);
    assert!(
        screen.contains("due today") && screen.contains("SUBTASKS"),
        "{screen}"
    );
    assert!(!screen.contains("Inbox"), "no sidebar: {screen}");
    assert!(!screen.contains("⏷ Overdue"), "no list: {screen}");
    assert!(screen.contains('⤡'), "{screen}");

    f.app.handle_key(key(KeyCode::Char('z')));
    assert!(!f.app.detail_maximized());
    assert_eq!(render(&mut f.app, 127, 24), beside);
}

#[test]
fn x_puts_the_list_over_the_whole_screen_while_a_task_is_open() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::List);
    // `x` reads the last frame, which had the detail beside the list.
    render(&mut f.app, 127, 24);
    f.app.handle_key(key(KeyCode::Char('z')));
    assert!(f.app.list_maximized());
    let screen = render(&mut f.app, 127, 24);
    assert!(screen.contains("⏷ Overdue"), "{screen}");
    assert!(!screen.contains("Inbox"), "no sidebar: {screen}");
    assert!(!screen.contains("SUBTASKS"), "no detail: {screen}");
    assert!(screen.contains('⤡'), "{screen}");

    f.app.handle_key(key(KeyCode::Char('z')));
    assert!(!f.app.list_maximized());
    let screen = render(&mut f.app, 127, 24);
    assert!(
        screen.contains("Inbox") && screen.contains("SUBTASKS"),
        "{screen}"
    );
}

#[test]
fn the_maximize_buttons_toggle_the_panel_they_sit_on() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    render(&mut f.app, 127, 24);
    let buttons = f.app.frame_map().maximize.clone();
    assert_eq!(
        buttons.iter().map(|(_, focus)| *focus).collect::<Vec<_>>(),
        [Focus::List, Focus::Detail]
    );
    let screen = render(&mut f.app, 127, 24);
    assert_eq!(screen.matches('⤢').count(), 2, "{screen}");

    // The detail's button maximizes the detail, and the same one, now `⤡`, brings it back.
    let (area, _) = buttons[1];
    click(&mut f.app, (area.x, area.y));
    assert!(f.app.detail_maximized());
    let screen = render(&mut f.app, 127, 24);
    assert!(!screen.contains("⏷ Overdue"), "{screen}");
    let (area, focus) = f.app.frame_map().maximize[0];
    assert_eq!(focus, Focus::Detail);
    click(&mut f.app, (area.x, area.y));
    assert!(!f.app.detail_maximized());
    assert!(render(&mut f.app, 127, 24).contains("⏷ Overdue"));

    // The list's button maximizes the list.
    let (area, _) = f.app.frame_map().maximize[0];
    click(&mut f.app, (area.x, area.y));
    assert!(f.app.list_maximized());
}

#[test]
fn the_fold_button_hides_the_sidebar() {
    let mut f = at_path("/srv/code/nudo");
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains('«'), "{screen}");
    let fold = f.app.frame_map().fold.expect("the fold button");
    // It crosses the sidebar's top edge, the row of the list's frame under the header's gap.
    let top = screen.lines().nth(2).unwrap_or_default();
    assert!(top.contains('«') && top.contains('╭'), "{screen}");
    assert_eq!(fold.y, 2);
    click(&mut f.app, (fold.x, fold.y));
    assert!(!f.app.chrome().sidebar());
    let screen = render(&mut f.app, 100, 20);
    assert!(!screen.contains("Inbox"), "{screen}");
    assert!(f.app.frame_map().fold.is_none());
}

/// The list over the whole screen, with the task it hides open.
fn maximized_list() -> Fixture {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Left));
    render(&mut f.app, 127, 24);
    f.app.handle_key(key(KeyCode::Char('z')));
    assert!(f.app.list_maximized());
    f
}

#[test]
fn right_and_left_go_between_the_list_and_the_task_over_the_whole_screen() {
    let mut f = maximized_list();
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert!(f.app.detail_maximized());
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::List);
    assert!(f.app.list_maximized());
    f.app.handle_key(key(KeyCode::Enter));
    assert!(f.app.detail_maximized());
}

#[test]
fn a_double_click_on_a_task_of_a_maximized_list_opens_it_over_the_whole_screen() {
    let mut f = maximized_list();
    let screen = render(&mut f.app, 127, 24);
    double_click(&mut f.app, spot(&screen, "late one"));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.late));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert!(f.app.detail_maximized());
}

#[test]
fn the_button_back_over_a_maximized_task_goes_to_the_list_over_the_whole_screen() {
    let mut f = maximized_detail();
    render(&mut f.app, 127, 24);
    let (nav, _) = f.app.frame_map().nav.expect("the button back");
    click(&mut f.app, (nav.x, nav.y));
    assert_eq!(f.app.focus(), Focus::List);
    assert!(f.app.list_maximized());
}

#[test]
fn the_button_back_from_the_sidebars_drawer_over_a_maximized_subtask_opens_its_parent() {
    let mut f = maximized_detail();
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    f.app.handle_key(key(KeyCode::Char('b')));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    render(&mut f.app, 127, 24);
    let (nav, _) = f.app.frame_map().nav.expect("the button back");
    click(&mut f.app, (nav.x, nav.y));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert!(f.app.detail_maximized());
}

#[test]
fn left_in_a_maximized_subtask_goes_back_to_its_parent_over_the_whole_screen() {
    let mut f = maximized_detail();
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert!(f.app.detail_maximized());
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert!(f.app.detail_maximized());
    f.app.handle_key(key(KeyCode::Left));
    assert!(f.app.list_maximized());
}

#[test]
fn esc_over_a_maximized_list_closes_the_task_and_puts_the_list_back() {
    let mut f = maximized_list();
    f.app.handle_key(key(KeyCode::Esc));
    assert!(!f.app.detail_open());
    assert!(!f.app.list_maximized());
    let screen = render(&mut f.app, 127, 24);
    assert!(screen.contains("Inbox"), "the sidebar is back: {screen}");
}

#[test]
fn c_changes_a_maximized_list() {
    let mut f = maximized_list();
    assert!(f.app.cycle_done());
}

#[test]
fn x_does_nothing_on_a_panel_that_is_already_alone() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.set_sidebar(false);
    render(&mut f.app, 80, 24);
    f.app.handle_key(key(KeyCode::Char('z')));
    assert!(!f.app.detail_maximized());
}

fn maximized_detail() -> Fixture {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    render(&mut f.app, 127, 24);
    f.app.handle_key(key(KeyCode::Char('z')));
    assert!(f.app.detail_maximized());
    f
}

#[test]
fn b_over_a_maximized_list_opens_the_sidebar_as_a_drawer_and_back() {
    let mut f = maximized_list();
    let wanted = f.app.chrome().sidebar();
    f.app.handle_key(key(KeyCode::Char('b')));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    let screen = render(&mut f.app, 127, 24);
    assert!(screen.contains("Inbox"), "sidebar: {screen}");
    assert!(screen.contains("⏷ Overdue"), "list: {screen}");
    assert!(!screen.contains("SUBTASKS"), "no detail: {screen}");

    f.app.handle_key(key(KeyCode::Char('b')));
    assert_eq!(f.app.focus(), Focus::List);
    assert!(f.app.list_maximized());
    let screen = render(&mut f.app, 127, 24);
    assert!(!screen.contains("Inbox"), "{screen}");
    assert!(!screen.contains("SUBTASKS"), "{screen}");
    assert_eq!(f.app.chrome().sidebar(), wanted);
}

#[test]
fn b_over_a_maximized_detail_opens_the_sidebar_as_a_drawer_and_back() {
    let mut f = maximized_detail();
    f.app.handle_key(key(KeyCode::Char('b')));
    let screen = render(&mut f.app, 127, 24);
    assert!(screen.contains("Inbox"), "sidebar: {screen}");
    assert!(screen.contains("SUBTASKS"), "detail: {screen}");
    assert!(!screen.contains("⏷ Overdue"), "no list: {screen}");

    f.app.handle_key(key(KeyCode::Char('b')));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert!(f.app.detail_maximized());
    let screen = render(&mut f.app, 127, 24);
    assert!(!screen.contains("Inbox"), "{screen}");
}

#[test]
fn esc_and_right_leave_the_drawer_back_to_full_screen() {
    for code in [KeyCode::Esc, KeyCode::Right] {
        let mut f = maximized_detail();
        f.app.handle_key(key(KeyCode::Char('b')));
        f.app.handle_key(key(code));
        assert!(f.app.detail_maximized(), "{code:?}");
        assert_eq!(f.app.focus(), Focus::Detail);
    }
    let mut f = maximized_list();
    f.app.handle_key(key(KeyCode::Char('b')));
    f.app.handle_key(key(KeyCode::Esc));
    assert!(f.app.list_maximized());
}

#[test]
fn the_fold_button_leaves_the_drawer() {
    let mut f = maximized_list();
    f.app.handle_key(key(KeyCode::Char('b')));
    render(&mut f.app, 127, 24);
    let fold = f.app.frame_map().fold.expect("the fold button");
    click(&mut f.app, (fold.x, fold.y));
    assert!(f.app.list_maximized());
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn changing_view_from_the_drawer_ends_full_screen_and_keeps_the_sidebar() {
    let mut f = maximized_list();
    f.app.handle_key(key(KeyCode::Char('b')));
    f.app.handle_key(key(KeyCode::Down));
    assert!(!f.app.any_maximized());
    assert_eq!(f.app.focus(), Focus::Sidebar);
    let screen = render(&mut f.app, 127, 24);
    assert!(screen.contains("Inbox"), "{screen}");
}

#[test]
fn the_drawer_takes_the_whole_width_when_the_column_does_not_fit() {
    let mut f = maximized_list();
    render(&mut f.app, 80, 24);
    f.app.handle_key(key(KeyCode::Char('b')));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    let screen = render(&mut f.app, 80, 24);
    assert!(screen.contains("Inbox"), "{screen}");
    assert!(!screen.contains("⏷ Overdue"), "{screen}");
    f.app.handle_key(key(KeyCode::Char('b')));
    assert!(f.app.list_maximized());
}

/// Paints the app and gives back the buffer, to read the colors.
fn drawn_buffer(app: &mut App, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    draw(&mut terminal, app);
    terminal.backend().buffer().clone()
}

#[test]
fn the_footer_band_has_half_a_row_above_and_a_whole_row_below_the_text() {
    let mut f = fixture();
    let surface = f.app.chrome().theme().popup();
    let buffer = drawn_buffer(&mut f.app, 50, 24);
    let row = |y: u16| (0..50).map(|x| buffer[(x, y)].clone()).collect::<Vec<_>>();
    // Two rows of hints at this width: the band is the half row, them, and the whole row.
    assert!(row(20).iter().all(|c| c.symbol() == "▄" && c.fg == surface));
    assert!(row(23).iter().all(|c| c.symbol() == " " && c.bg == surface));
    assert!(row(21).iter().all(|c| c.bg == surface));
    assert!(row(22).iter().all(|c| c.bg == surface));
}

#[test]
fn a_short_screen_loses_the_bottom_padding_before_the_text() {
    let mut f = fixture();
    let screen = render(&mut f.app, 100, 3);
    let lines: Vec<&str> = screen.lines().collect();
    assert!(lines[1].starts_with('▄'), "{screen}");
    assert!(lines[2].ends_with("? help"), "{screen}");
    assert!(!screen.contains('▀'), "{screen}");
    assert!(lines.len() == 3, "{screen}");
}

#[test]
fn without_key_hints_there_is_no_band() {
    let mut f = fixture();
    f.app.set_key_hints(false);
    let screen = render(&mut f.app, 80, 24);
    assert!(!screen.contains('▄') && !screen.contains('▀'), "{screen}");
}

#[test]
fn a_question_or_an_input_in_the_footer_darkens_what_is_above_it_but_the_search_and_the_draft_do_not()
 {
    let mut f = fixture();
    let at = (40, 10);
    let side = (5, 10);
    let buffer = drawn_buffer(&mut f.app, 80, 24);
    let (plain, plain_side) = (buffer[at].clone(), buffer[side].clone());
    // An input in the footer holds the keys: the panels darken.
    f.app.handle_key(key(KeyCode::Char('d')));
    let buffer = drawn_buffer(&mut f.app, 80, 24);
    assert_ne!(buffer[at], plain);
    // The band of the footer keeps its surface.
    let surface = f.app.chrome().theme().popup();
    assert_eq!(buffer[(0, 22)].bg, surface);
    f.app.handle_key(key(KeyCode::Esc));
    // The draft of a new task is typed in the list: what is around it dims, less than for
    // an input in the footer (ADR 0145).
    f.app.handle_key(key(KeyCode::Char('a')));
    let buffer = drawn_buffer(&mut f.app, 80, 24);
    assert_ne!(buffer[side], plain_side);
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Char('d')));
    let held = drawn_buffer(&mut f.app, 80, 24)[side].clone();
    assert_ne!(buffer[side].fg, held.fg);
    f.app.handle_key(key(KeyCode::Esc));
    // So is a task being edited in its own row (ADR 0151).
    f.app.handle_key(key(KeyCode::Char('e')));
    assert_eq!(drawn_buffer(&mut f.app, 80, 24)[side].fg, buffer[side].fg);
    f.app.handle_key(key(KeyCode::Esc));
    // The search narrows the list, which stays as it is.
    f.app.handle_key(key(KeyCode::Char('s')));
    assert_eq!(drawn_buffer(&mut f.app, 80, 24)[at], plain);
}

#[test]
fn an_unframed_list_that_overflows_leaves_a_blank_column_before_the_scrollbar() {
    // 60 columns and no sidebar: the list has no frame and scrolls.
    let mut f = with_tasks(200);
    let screen = render(&mut f.app, 60, 12);
    assert!(!screen.contains('╭'), "{screen}");
    let thumb = thumb_rows(&mut f.app, 60, 12, 59);
    assert!(!thumb.is_empty(), "{screen}");
    // The column before the scrollbar is blank on every row of the list.
    let blank = screen
        .lines()
        .filter(|line| line.contains("task "))
        .all(|line| line.chars().nth(58).is_none_or(|c| c == ' '));
    assert!(blank, "{screen}");
}

#[test]
fn an_unframed_list_with_as_many_rows_as_lines_and_a_wrapped_title_keeps_its_scrollbar() {
    let mut f = fixture();
    let tasks = (0..5)
        .map(|i| {
            let title = if i == 0 {
                "wrapped ".repeat(12)
            } else {
                format!("task {i}")
            };
            task(title.trim(), f.nudo, None, None)
        })
        .collect();
    set_tasks(&mut f.app, tasks);
    // Find the height at which the five rows fill the list exactly.
    let heights: Vec<(u16, bool)> = (4..16)
        .map(|h| (h, !thumb_rows(&mut f.app, 40, h, 39).is_empty()))
        .collect();
    assert!(heights.iter().any(|(_, scrolls)| *scrolls), "{heights:?}");
    assert!(heights.iter().any(|(_, scrolls)| !*scrolls), "{heights:?}");
}
