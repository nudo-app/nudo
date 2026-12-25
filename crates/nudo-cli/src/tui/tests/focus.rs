use std::time::Instant;

use nudo_core::model::{StageDef, StageId};

use super::*;

fn press(f: &mut Fixture, code: KeyCode) {
    f.app.handle_key(key(code));
}

fn add_parent(app: &App) -> Option<TaskId> {
    match app.modal() {
        Modal::Input(input) => match input.kind {
            InputKind::Add { parent, .. } => parent,
            _ => panic!("not adding"),
        },
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn the_arrows_walk_the_panels_and_up_and_down_follow_the_focus() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    let selected = f.app.list().selected();

    press(&mut f, KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    press(&mut f, KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar, "nothing further left");
    assert_eq!(f.app.list().selected(), selected);

    press(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::List);
    assert!(!f.app.detail_open());

    press(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    press(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::Detail, "nothing further right");
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    press(&mut f, KeyCode::Down);
    assert_eq!(f.app.list().selected(), selected);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));

    press(&mut f, KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::List);
    press(&mut f, KeyCode::Up);
    assert_ne!(f.app.list().selected(), selected);
}

#[test]
fn left_shows_a_hidden_sidebar_and_hiding_it_gives_the_focus_back() {
    let mut f = fixture();
    press(&mut f, KeyCode::Char('b'));
    assert!(!f.app.chrome().sidebar());

    // On screen while it has the keys, still hidden as the choice.
    press(&mut f, KeyCode::Left);
    assert!(!f.app.chrome().sidebar());
    assert_eq!(f.app.focus(), Focus::Sidebar);

    // `b` keeps it, and again hides it and gives the keys back.
    press(&mut f, KeyCode::Char('b'));
    assert!(f.app.chrome().sidebar());
    assert_eq!(f.app.focus(), Focus::Sidebar);
    press(&mut f, KeyCode::Char('b'));
    assert!(!f.app.chrome().sidebar());
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn left_focuses_the_sidebar_when_it_does_not_fit_and_right_or_esc_go_back() {
    for back in [KeyCode::Right, KeyCode::Esc] {
        let mut f = Fixture::standard()
            .with_sidebar(false)
            .with_size(40, 20)
            .build();
        press(&mut f, KeyCode::Left);
        assert_eq!(f.app.focus(), Focus::Sidebar);
        assert!(!f.app.chrome().sidebar(), "the saved choice stays");
        // Its arrows still go through the views.
        press(&mut f, KeyCode::Down);
        assert_eq!(f.app.focus(), Focus::Sidebar);
        press(&mut f, back);
        assert_eq!(f.app.focus(), Focus::List);
        assert!(!f.app.chrome().sidebar());
    }
}

#[test]
fn b_shows_and_hides_the_sidebar_that_does_not_fit_without_saving_it() {
    let narrow = |sidebar| {
        Fixture::standard()
            .with_sidebar(sidebar)
            .with_size(40, 20)
            .build()
    };
    for sidebar in [true, false] {
        let mut f = narrow(sidebar);
        press(&mut f, KeyCode::Char('b'));
        assert_eq!(f.app.focus(), Focus::Sidebar);
        press(&mut f, KeyCode::Char('b'));
        assert_eq!(f.app.focus(), Focus::List);
        assert_eq!(f.app.chrome().sidebar(), sidebar);
    }
    // From the open task too.
    let mut f = narrow(false);
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::Detail);
    press(&mut f, KeyCode::Char('b'));
    assert_eq!(f.app.focus(), Focus::Sidebar);
}

#[test]
fn a_narrow_window_keeps_the_focus_in_the_sidebar() {
    let mut f = Fixture::standard().with_size(40, 20).build();
    press(&mut f, KeyCode::Left);
    let today = f.app.today();
    // The sidebar that takes the whole width is on screen.
    f.app.tick(Instant::now(), today, true);
    assert_eq!(f.app.focus(), Focus::Sidebar);
}

#[test]
fn a_sidebar_gone_from_the_screen_takes_the_focus_out_of_it() {
    let mut f = fixture();
    press(&mut f, KeyCode::Left);
    let today = f.app.today();
    assert!(f.app.tick(Instant::now(), today, false));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn up_and_down_in_the_sidebar_change_the_view_and_stop_at_the_ends() {
    let mut f = fixture();
    press(&mut f, KeyCode::Char('1'));
    press(&mut f, KeyCode::Left);

    press(&mut f, KeyCode::Up);
    assert_eq!(f.app.list().view(), View::Today, "stays on the first view");
    press(&mut f, KeyCode::Down);
    assert_eq!(f.app.list().view(), View::Upcoming);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    press(&mut f, KeyCode::Down);
    assert_eq!(f.app.list().view(), View::All);

    let views = f.app.views();
    for _ in 0..views.len() {
        press(&mut f, KeyCode::Down);
    }
    assert_eq!(Some(&f.app.list().view()), views.last());

    // Tab still wraps around.
    press(&mut f, KeyCode::Tab);
    assert_eq!(f.app.list().view(), View::Today);
}

#[test]
fn changing_view_closes_the_task_and_keeps_the_focus_in_the_sidebar() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Left);
    assert!(f.app.detail_open());
    assert_eq!(f.app.focus(), Focus::Sidebar);

    press(&mut f, KeyCode::Down);
    assert!(!f.app.detail_open());
    assert_eq!(f.app.focus(), Focus::Sidebar);
}

#[test]
fn right_and_esc_leave_the_sidebar_for_the_list() {
    for code in [KeyCode::Right, KeyCode::Esc] {
        let mut f = fixture();
        searched_for(&mut f, "due");
        press(&mut f, KeyCode::Left);
        press(&mut f, code);
        assert_eq!(f.app.focus(), Focus::List);
        assert!(!f.app.detail_open());
        assert_eq!(
            f.app.search().filter(),
            "due",
            "esc only leaves the sidebar"
        );
    }
}

#[test]
fn keys_for_a_task_do_nothing_in_the_sidebar() {
    let mut f = fixture();
    press(&mut f, KeyCode::Left);
    for code in [
        KeyCode::Char('x'),
        KeyCode::Char('d'),
        KeyCode::Char('t'),
        KeyCode::Char('+'),
        KeyCode::Char('n'),
        KeyCode::Char('N'),
    ] {
        assert_eq!(f.app.handle_key(key(code)), None);
        assert_eq!(*f.app.modal(), Modal::None, "{code:?}");
    }
}

#[test]
fn a_adds_a_task_or_a_subtask_depending_on_the_focus() {
    let mut f = fixture();
    select(&mut f.app, f.today);

    // List.
    press(&mut f, KeyCode::Char('a'));
    assert_eq!(add_parent(&f.app), None);
    press(&mut f, KeyCode::Esc);

    // Sidebar.
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Char('a'));
    assert_eq!(add_parent(&f.app), None);
    press(&mut f, KeyCode::Esc);
    press(&mut f, KeyCode::Right);

    // Open task.
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Char('a'));
    assert_eq!(add_parent(&f.app), Some(f.today));
    press(&mut f, KeyCode::Esc);

    // List, with the task still open.
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Char('a'));
    assert_eq!(add_parent(&f.app), None);
    press(&mut f, KeyCode::Esc);

    // A subtask's row in the list adds a sibling, with its parent.
    select(&mut f.app, f.child);
    press(&mut f, KeyCode::Char('a'));
    assert_eq!(add_parent(&f.app), Some(f.today));
}

#[test]
fn capital_a_adds_nothing() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Char('A'));
    assert_eq!(*f.app.modal(), Modal::None);
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Char('A'));
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn a_subtask_added_in_the_open_task_stays_there_highlighted() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);

    let added = task("new one", f.nudo, None, Some(f.today));
    let id = added.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(added);
    set_tasks(&mut f.app, tasks);
    f.app.select_added(id);

    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(id));
}

#[test]
fn the_open_task_follows_the_list_and_forgets_its_place() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Down);
    press(&mut f, KeyCode::Down);
    assert_eq!(f.app.detail_scroll(), Some(1));

    press(&mut f, KeyCode::Left);
    assert!(f.app.detail_open());
    assert_eq!(f.app.detail_scroll(), Some(1));

    press(&mut f, KeyCode::Down);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.detail_subtask(), None);
    assert_eq!(f.app.detail_scroll(), Some(0));

    // Back to the panel, where esc then closes it.
    press(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::Detail);
    press(&mut f, KeyCode::Esc);
    assert_eq!(f.app.focus(), Focus::List);
    assert!(!f.app.detail_open());
}

#[test]
fn a_section_header_keeps_the_last_task_open() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Up);
    assert!(f.app.selected_task().is_none(), "on the Today header");
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert!(render(&mut f.app, 127, 22).contains("SUBTASKS  1/1"));

    // The keys of the panel reach that task even with a header selected.
    press(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('x'))),
        Some(Effect::set_done(&f.app, f.today, true))
    );

    // Without the panel open, a header has nothing to open.
    press(&mut f, KeyCode::Esc);
    press(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::List);
    assert!(!f.app.detail_open());
}

#[test]
fn esc_in_the_list_closes_the_open_task_before_clearing_the_search() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    searched_for(&mut f, "due");
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Esc);
    assert!(!f.app.detail_open());
    assert_eq!(f.app.search().filter(), "due");
    press(&mut f, KeyCode::Esc);
    assert_eq!(f.app.search().filter(), "");
}

#[test]
fn the_open_task_closes_when_it_disappears_with_nothing_else_selected() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::Detail);
    set_tasks(&mut f.app, Vec::new());
    assert!(!f.app.detail_open());
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn without_room_for_both_only_the_focused_panel_shows() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    let screen = render(&mut f.app, 60, 40);
    assert!(screen.contains("SUBTASKS"), "{screen}");
    assert!(!screen.contains("⏷ Overdue"), "{screen}");

    press(&mut f, KeyCode::Left);
    let screen = render(&mut f.app, 60, 40);
    assert!(!screen.contains("SUBTASKS"), "{screen}");
    assert!(screen.contains("⏷ Overdue"), "{screen}");

    // Without the sidebar's column there is room for both at 100 columns.
    let mut f = Fixture::standard().with_sidebar(false).build();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    let screen = render(&mut f.app, 100, 23);
    assert!(
        screen.contains("SUBTASKS") && screen.contains("⏷ Overdue"),
        "{screen}"
    );
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    let screen = render(&mut f.app, 100, 21);
    assert!(!screen.contains("SUBTASKS"), "{screen}");
    assert!(screen.contains("⏷ Overdue"), "{screen}");
}

#[test]
fn the_footer_follows_the_focus() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    let footer = |app: &mut App| {
        let screen = render(app, 140, 10);
        without_band_end(&screen).last().unwrap().to_string()
    };

    let line = footer(&mut f.app);
    assert!(line.contains("↑↓ ←→ navigate"), "{line}");
    assert!(line.contains("del delete"), "{line}");
    press(&mut f, KeyCode::Right);
    let line = footer(&mut f.app);
    assert!(!line.contains("a add"), "{line}");
    assert!(line.contains("del delete"), "{line}");
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Left);
    let line = footer(&mut f.app);
    assert!(line.contains("↑↓ ←→ navigate"), "{line}");
    assert!(!line.contains("x done"), "{line}");
}

/// The footer's hints after the first, which is always the arrows.
fn hints(app: &App) -> Vec<String> {
    let mut all: Vec<String> = view::hints::footer_hints(app.hint_context())
        .into_iter()
        .map(|(key, what)| format!("{key} {what}"))
        .collect();
    assert_eq!(all.remove(0), "↑↓ ←→ navigate");
    all
}

/// The keys for a task in the list, which leaves the search to its button.
const TASK_HINTS: [&str; 6] = [
    "a add",
    "x done",
    "d due",
    "e edit",
    "n notes",
    "del delete",
];
const GLOBAL_HINTS: [&str; 1] = ["a add"];

/// A copy of `all` with one label replaced.
fn replacing(all: &[&str], old: &str, new: &str) -> Vec<String> {
    all.iter()
        .map(|h| if *h == old { new } else { *h }.to_string())
        .collect()
}

/// `first`, then `rest`.
fn after(first: &[&str], rest: &[&str]) -> Vec<String> {
    first.iter().chain(rest).map(ToString::to_string).collect()
}

#[test]
fn the_sidebar_offers_searching_the_projects_and_no_task_keys() {
    let mut f = fixture();
    press(&mut f, KeyCode::Char('1'));
    press(&mut f, KeyCode::Left);
    // In the sidebar, `s` searches the projects.
    let global = ["s search projects"];
    assert_eq!(hints(&f.app), global);

    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Char('4'));
    press(&mut f, KeyCode::Left);
    assert_eq!(hints(&f.app), global);
}

#[test]
fn a_project_in_the_sidebar_also_offers_renaming_and_deleting_it() {
    let mut f = fixture();
    press(&mut f, KeyCode::Left);
    let hints = hints(&f.app);
    assert_eq!(hints, ["e rename", "del delete", "s search projects"]);
}

#[test]
fn a_selected_task_offers_the_task_keys() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    assert_eq!(hints(&f.app), after(&TASK_HINTS, &["j k reorder"]));
}

#[test]
fn reordering_is_offered_only_where_the_task_can_move() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    assert!(!hints(&f.app).contains(&"j k reorder".into()), "overdue");
    select(&mut f.app, f.child);
    assert!(hints(&f.app).contains(&"j k reorder".into()), "a subtask");
    press(&mut f, KeyCode::Char('1'));
    select(&mut f.app, f.today);
    assert!(!hints(&f.app).contains(&"j k reorder".into()), "today");
}

#[test]
fn a_completed_task_offers_undone() {
    let mut f = fixture_with_recent_work();
    let done = f
        .app
        .data()
        .tasks()
        .iter()
        .find(|t| t.title == "done here today")
        .unwrap()
        .id;
    select(&mut f.app, done);
    assert_eq!(hints(&f.app), replacing(&TASK_HINTS, "x done", "x undone"));
}

#[test]
fn a_section_header_offers_folding_it() {
    let mut f = fixture();
    press(&mut f, KeyCode::Home);
    assert_eq!(hints(&f.app), ["a add", "space fold"]);
    press(&mut f, KeyCode::Char(' '));
    assert!(hints(&f.app).contains(&"space unfold".to_string()));
}

#[test]
fn an_empty_list_offers_only_the_global_keys() {
    let mut f = fixture();
    press(&mut f, KeyCode::Char('4'));
    assert_eq!(f.app.rows(), []);
    assert_eq!(hints(&f.app), GLOBAL_HINTS);
}

#[test]
fn a_list_of_hidden_completed_tasks_offers_no_task_key() {
    let mut f = fixture();
    let mut only = task("finished", f.nudo, None, None);
    only.completed_at = Some(local_noon(TODAY));
    set_tasks(&mut f.app, vec![only]);
    f.show_done(CompletedFilter::Hidden);

    let screen = render(&mut f.app, 140, 10);
    let line = without_band_end(&screen).last().unwrap().to_string();

    for hint in ["x", "d due", "e edit", "n notes", "del delete"] {
        assert!(!line.contains(hint), "{hint}: {line}");
    }
    assert!(line.contains("a add"), "{line}");
}

#[test]
fn an_active_search_offers_clearing_it_until_it_is_cleared() {
    let mut f = fixture();
    press(&mut f, KeyCode::Char('s'));
    type_text(&mut f.app, "late");
    press(&mut f, KeyCode::Enter);
    assert_eq!(hints(&f.app), after(&["esc clear"], &TASK_HINTS));

    press(&mut f, KeyCode::Esc);
    assert_eq!(hints(&f.app), TASK_HINTS);
}

#[test]
fn a_search_with_no_matches_still_shows_the_way_out() {
    let mut f = fixture();
    press(&mut f, KeyCode::Char('s'));
    type_text(&mut f.app, "zzz");
    press(&mut f, KeyCode::Enter);
    found(&mut f.app, &[]);
    assert_eq!(f.app.rows(), []);
    assert_eq!(hints(&f.app), after(&["esc clear"], &GLOBAL_HINTS));
}

#[test]
fn a_task_open_beside_the_list_offers_closing_it() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::List);
    let mut expected = after(&["esc close"], &TASK_HINTS);
    expected.push("j k reorder".into());
    assert_eq!(hints(&f.app), expected);

    // Esc closes the task first, so a search underneath does not change the label.
    searched_for(&mut f, "due");
    assert_eq!(hints(&f.app)[0], "esc close");
}

#[test]
fn a_section_header_with_a_task_open_still_goes_to_it() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Home);
    let hints = hints(&f.app);
    assert_eq!(hints[0], "esc close");
    assert!(!hints.contains(&"d due".to_string()), "{hints:?}");

    assert_eq!(f.app.handle_key(key(KeyCode::Right)), None);
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn the_open_task_offers_its_keys_but_closing_searching_and_adding() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    let mut expected = after(&TASK_HINTS[1..5], &["C comment"]);
    expected.push("del delete".into());
    assert_eq!(hints(&f.app), expected);
}

#[test]
fn the_footer_leaves_the_view_the_completed_filter_and_quitting_to_the_help() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    for focus in [KeyCode::Left, KeyCode::Right, KeyCode::Right] {
        press(&mut f, focus);
        let hints = hints(&f.app);
        for key in ["tab", "c", "q"] {
            assert!(
                hints.iter().all(|h| !h.starts_with(&format!("{key} "))),
                "{hints:?}"
            );
        }
    }
}

#[test]
fn the_open_task_offers_undone_for_the_completed_subtask_highlighted() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let child = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    child.completed_at = Some(local_noon(TODAY));
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    assert!(hints(&f.app).contains(&"x done".to_string()));

    press(&mut f, KeyCode::Down);
    assert!(hints(&f.app).contains(&"x undone".to_string()));
}

#[test]
fn the_task_keys_come_back_when_a_task_is_selected() {
    let mut f = fixture();
    press(&mut f, KeyCode::Home);
    assert!(!hints(&f.app).contains(&"del delete".to_string()));
    press(&mut f, KeyCode::Down);
    assert_eq!(hints(&f.app), TASK_HINTS);
}

/// The top-left corner of the frame at column `x`, below the header and the blank row, with
/// its color.
fn frame_corner(app: &mut App, x: u16) -> (String, ratatui::style::Color) {
    let mut terminal = Terminal::new(TestBackend::new(127, 21)).unwrap();
    draw(&mut terminal, app);
    let cell = &terminal.backend().buffer()[(x, 2)];
    (cell.symbol().to_string(), cell.fg)
}

#[test]
fn the_focused_panels_frame_is_in_the_accent_and_the_others_faint() {
    use crate::tui::shared::theme::Theme;

    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    let list = view::SIDEBAR_WIDTH;
    // The detail takes its least, 45 of the 95 columns after the sidebar, and the list
    // the rest.
    let detail = list + 50;
    let corners = |app: &mut App| {
        [
            frame_corner(app, 0),
            frame_corner(app, list),
            frame_corner(app, detail),
        ]
    };
    let shown = ("╭".to_string(), Theme::default().accent());
    let hidden = ("╭".to_string(), Theme::default().separator());

    assert_eq!(
        corners(&mut f.app),
        [hidden.clone(), hidden.clone(), shown.clone()]
    );
    press(&mut f, KeyCode::Left);
    assert_eq!(
        corners(&mut f.app),
        [hidden.clone(), shown.clone(), hidden.clone()]
    );
    press(&mut f, KeyCode::Left);
    assert_eq!(corners(&mut f.app), [shown, hidden.clone(), hidden]);
}

#[test]
fn moving_the_focus_does_not_rewrap_the_panels() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    // Everything but the footer, which follows the focus; frame lines count as blanks.
    let panels = |app: &mut App| {
        let screen = render(app, 127, 21);
        screen
            .lines()
            .take(19)
            .map(|line| {
                line.replace(['╭', '╮', '╰', '╯', '─', '│', '▐', '▌', '█'], " ")
                    .trim_end()
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let in_detail = panels(&mut f.app);
    press(&mut f, KeyCode::Left);
    assert_eq!(panels(&mut f.app), in_detail);
}

#[test]
fn a_lone_panel_has_no_frame() {
    let mut f = fixture();
    let screen = render(&mut f.app, 40, 12);
    assert!(!screen.contains('╭'), "{screen}");
    press(&mut f, KeyCode::Right);
    // The field table and the section headers have corners of their own, out in the margin; a
    // frame would add a side column at the edge and double them (`││`).
    let screen = render(&mut f.app, 40, 30);
    assert!(!screen.contains("││"), "{screen}");
    for text in ["late one", "None yet"] {
        let line = screen.lines().find(|l| l.contains(text)).unwrap();
        assert!(!line.starts_with(['╭', '│']), "{screen}");
    }
    // The sidebar over the whole width, too.
    press(&mut f, KeyCode::Esc);
    press(&mut f, KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    let screen = render(&mut f.app, 40, 16);
    assert!(screen.contains("Today"), "{screen}");
    // The logo has corners of its own, but no sides.
    assert!(!screen.contains('│'), "{screen}");

    // With another panel beside it, it gets one.
    assert!(f.app.chrome().sidebar());
    assert!(render(&mut f.app, 90, 13).contains('╭'));
}

#[test]
fn only_the_selected_row_has_the_selection_bar() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    let title = f.app.selected_task().unwrap().title.clone();
    let screen = render(&mut f.app, 127, 20);
    // The list's rows, right of the sidebar, which marks its current view the same way.
    let rows = screen.lines().map(|l| {
        l.chars()
            .skip(view::SIDEBAR_WIDTH as usize)
            .collect::<String>()
    });
    // The focused list draws its bar on the frame, in the first of those columns.
    let marked: Vec<String> = rows
        .filter(|l| l.starts_with('▐') || l.contains('▌'))
        .collect();
    assert_eq!(marked.len(), 1, "{screen}");
    assert!(marked[0].contains(&title), "{screen}");
}

#[test]
fn the_selection_bar_sits_on_the_frame_of_the_focused_panel() {
    use ratatui::{Terminal, backend::TestBackend};

    let mut f = fixture();
    select(&mut f.app, f.today);
    let title = f.app.selected_task().unwrap().title.clone();
    let selection = f.app.chrome().theme().selection_bg();
    let mut row = |focus: Focus| {
        f.focus(focus);
        let mut terminal = Terminal::new(TestBackend::new(127, 21)).unwrap();
        draw(&mut terminal, &mut f.app);
        let buffer = terminal.backend().buffer().clone();
        let y = (0..21)
            .find(|&y| {
                let line: String = (0..127).map(|x| buffer[(x, y)].symbol()).collect();
                line.contains(&title)
            })
            .unwrap();
        // The list's cells, from the column of its left frame on.
        (view::SIDEBAR_WIDTH..127)
            .map(|x| buffer[(x, y)].clone())
            .collect::<Vec<_>>()
    };
    // Focused, the bar sits on the frame's left line; the right one is left as it is.
    let focused = row(Focus::List);
    assert_eq!(focused[0].symbol(), "▐");
    assert_eq!(focused[1].symbol(), " ");
    let right = focused.last().unwrap();
    assert_eq!(right.symbol(), "│");
    assert_ne!(right.bg, selection);
    // Without the focus the bar stays in its own column, off the faint frame.
    let unfocused = row(Focus::Sidebar);
    assert_eq!(unfocused[0].symbol(), "│");
    assert_eq!(unfocused[1].symbol(), "▌");
    assert_ne!(unfocused.last().unwrap().bg, selection);
}

/// Gives `nudo` a factory and `other` only the mandatory stages.
fn factory_in_nudo_only(app: &mut App) {
    let mut with = StageDef::MANDATORY.to_vec();
    with.extend(StageDef::TEMPLATE);
    set_stages(
        app,
        &[("nudo", with), ("other", StageDef::MANDATORY.to_vec())],
    );
}

fn stage_task(app: &mut App, id: TaskId, stage: Option<StageId>) {
    let mut tasks = app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == id).unwrap().stage = stage;
    set_tasks(app, tasks);
}

fn offers(app: &App, hint: &str) -> bool {
    hints(app).contains(&hint.to_string())
}

fn offers_o(app: &App) -> bool {
    hints(app).iter().any(|h| h.starts_with("o "))
}

#[test]
fn a_task_with_no_stage_or_ready_offers_open_when_the_project_has_a_factory() {
    let mut f = fixture();
    factory_in_nudo_only(&mut f.app);
    select(&mut f.app, f.today);
    assert!(offers(&f.app, "o open"));
    // It comes right after `x done`.
    let all = hints(&f.app);
    let done = all.iter().position(|h| h == "x done").unwrap();
    assert_eq!(all[done + 1], "o open");

    stage_task(&mut f.app, f.today, Some(StageId::READY));
    assert!(offers(&f.app, "o open"));
}

#[test]
fn a_task_in_open_or_needs_input_offers_taking_it_back() {
    let mut f = fixture();
    factory_in_nudo_only(&mut f.app);
    for stage in [StageId::OPEN, StageId::NEEDS_INPUT] {
        stage_task(&mut f.app, f.today, Some(stage));
        select(&mut f.app, f.today);
        assert!(offers(&f.app, "o take back"), "{stage:?}");
        assert!(!offers(&f.app, "o open"), "{stage:?}");
    }
}

#[test]
fn a_task_under_way_offers_no_open_key() {
    let mut f = fixture();
    factory_in_nudo_only(&mut f.app);
    select(&mut f.app, f.today);
    stage_task(&mut f.app, f.today, Some(StageId::IN_PROGRESS));
    assert!(!offers_o(&f.app));
}

#[test]
fn a_completed_task_offers_no_open_key() {
    let mut f = fixture_with_recent_work();
    factory_in_nudo_only(&mut f.app);
    let done = (f.app.data().tasks().iter())
        .find(|t| t.title == "done here today")
        .unwrap()
        .id;
    select(&mut f.app, done);
    assert!(offers(&f.app, "x undone"));
    assert!(!offers_o(&f.app));
}

#[test]
fn a_section_header_offers_no_open_key() {
    let mut f = fixture();
    factory_in_nudo_only(&mut f.app);
    press(&mut f, KeyCode::Home);
    assert!(!offers_o(&f.app));
}

#[test]
fn a_project_without_a_factory_offers_no_open_key() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    assert!(!offers_o(&f.app), "no stages loaded");
    set_stages(&mut f.app, &[("nudo", StageDef::MANDATORY.to_vec())]);
    assert!(!offers_o(&f.app));
}

#[test]
fn the_open_task_offers_the_key_for_the_highlighted_subtask() {
    let mut f = fixture();
    factory_in_nudo_only(&mut f.app);
    stage_task(&mut f.app, f.today, Some(StageId::IN_PROGRESS));
    select(&mut f.app, f.today);
    press(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::Detail);
    // The task is under way: no hint until the subtask, which is not, is highlighted.
    assert!(!offers_o(&f.app), "{:?}", hints(&f.app));
    press(&mut f, KeyCode::Down);
    assert!(offers(&f.app, "o open"), "{:?}", hints(&f.app));
    stage_task(&mut f.app, f.child, Some(StageId::OPEN));
    assert!(offers(&f.app, "o take back"), "{:?}", hints(&f.app));
    stage_task(&mut f.app, f.child, Some(StageId::ON_REVIEW));
    assert!(!offers_o(&f.app), "{:?}", hints(&f.app));
}

#[test]
fn a_view_of_several_projects_decides_by_each_tasks_project() {
    let mut f = fixture();
    factory_in_nudo_only(&mut f.app);
    press(&mut f, KeyCode::Char('1'));
    let elsewhere = (f.app.data().tasks().iter())
        .find(|t| t.title == "other today")
        .unwrap()
        .id;
    select(&mut f.app, f.today);
    assert!(offers(&f.app, "o open"));
    select(&mut f.app, elsewhere);
    assert!(!offers_o(&f.app));
}

#[test]
fn a_narrow_footer_with_the_open_key_keeps_the_help() {
    let mut f = fixture();
    factory_in_nudo_only(&mut f.app);
    select(&mut f.app, f.today);
    let screen = render(&mut f.app, 80, 12);
    let hint_rows: Vec<&str> = without_band_end(&screen)
        .into_iter()
        .rev()
        .take(3)
        .collect();
    assert!(hint_rows.iter().any(|l| l.contains("? help")), "{screen}");
}
