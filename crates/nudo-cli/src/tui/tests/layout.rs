use super::*;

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
    assert_eq!(text::wrap("one two three", 7), ["one two", "three"]);
    assert_eq!(text::wrap("abcdefghij", 4), ["abcd", "efgh", "ij"]);
    assert_eq!(text::wrap("", 5), [""]);
}

#[test]
fn a_short_title_keeps_the_right_side_beside_it() {
    let layout = ui::task_row_layout("milk", 5, 0, 8, 30);
    assert_eq!(
        layout,
        ui::TaskRowLayout {
            title: vec!["milk".into()],
            below: false,
            // 30 columns minus the left, the title, the right side and its free column.
            pad: 12,
            notes_on_first: true,
        }
    );
}

#[test]
fn a_title_too_long_to_sit_beside_the_right_side_wraps_over_the_row() {
    let layout = ui::task_row_layout("buy biscuits and doughnuts", 5, 0, 8, 30);
    assert!(layout.below);
    assert_eq!(layout.title, ["buy biscuits and", "doughnuts"]);
    assert_eq!(layout.pad, 0);
}

#[test]
fn without_a_right_side_a_long_title_wraps_beside() {
    let layout = ui::task_row_layout("buy biscuits and doughnuts", 5, 0, 0, 20);
    assert!(!layout.below);
    assert_eq!(layout.title, ["buy biscuits", "and doughnuts"]);
}

#[test]
fn the_notes_marker_follows_the_last_title_line() {
    let one = ui::task_row_layout("milk", 5, 2, 8, 30);
    assert!(one.notes_on_first);
    assert_eq!(one.pad, 10);

    let wrapped = ui::task_row_layout("buy biscuits and doughnuts", 5, 2, 0, 20);
    assert!(!wrapped.notes_on_first);
    // The marker's columns go to the padding of the first line instead.
    assert_eq!(wrapped.title, ["buy biscuits", "and", "doughnuts"]);
    assert_eq!(wrapped.pad, 2);
}

#[test]
fn a_row_narrower_than_its_parts_still_lays_out() {
    let layout = ui::task_row_layout("milk", 5, 2, 8, 6);
    assert!(layout.below);
    assert_eq!(layout.title, ["m", "i", "l", "k"]);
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
fn the_header_spells_out_the_connection_only_when_not_live() {
    let mut f = fixture();
    f.app.live = Live::Connected;
    let screen = render(&f.app, 60, 6);
    let header = screen.lines().next().unwrap();
    assert!(header.ends_with("● host:7878"), "{screen}");
    assert!(!header.contains("live"), "{screen}");
    f.app.live = Live::Offline(Offline::Dropped);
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

#[test]
fn the_header_says_why_the_connection_is_offline() {
    let mut f = fixture();
    f.app.live = Live::Offline(Offline::Unauthorized);
    let screen = render(&f.app, 60, 6);
    let header = screen.lines().next().unwrap();
    assert!(header.ends_with("○ unauthorized  host:7878"), "{screen}");
}
