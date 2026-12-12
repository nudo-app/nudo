use ratatui::crossterm::event::MouseEventKind;

use super::*;
use crate::tui::app::DetailItem;
use crate::tui::app::frame_map::ScrollPanel;

/// Room for the sidebar, and for the detail beside the list (32 + 50 + 45).
const WIDE: (u16, u16) = (127, 40);
const NARROW: (u16, u16) = (50, 20);

fn screen(app: &mut App, (width, height): (u16, u16)) -> String {
    render(app, width, height)
}

#[test]
fn clicking_a_view_switches_to_it_and_focuses_the_sidebar() {
    let mut f = Fixture::standard().with_done(CompletedFilter::All).build();
    let s = screen(&mut f.app, WIDE);
    assert_eq!(
        click(&mut f.app, spot(&s, "Upcoming")),
        Some(Effect::Reload)
    );
    assert_eq!(f.app.list().view(), View::Upcoming);
    assert_eq!(f.app.focus(), Focus::Sidebar);

    // The view it is on already asks for nothing.
    let s = screen(&mut f.app, WIDE);
    assert_eq!(click(&mut f.app, spot(&s, "Upcoming")), None);
    assert_eq!(f.app.list().view(), View::Upcoming);
}

#[test]
fn clicking_a_view_without_every_completed_task_loads_nothing() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    assert_eq!(click(&mut f.app, spot(&s, "other")), None);
    assert_eq!(f.app.list().view(), View::Project(f.other));
}

#[test]
fn clicking_the_logo_or_a_separator_only_moves_the_focus() {
    let mut f = fixture();
    let view = f.app.list().view();
    let s = screen(&mut f.app, WIDE);
    assert_eq!(click(&mut f.app, spot(&s, "╵╵")), None);
    assert_eq!((f.app.list().view(), f.app.focus()), (view, Focus::Sidebar));

    f.focus(Focus::List);
    let (_, row) = spot(&s, "Inbox");
    assert_eq!(click(&mut f.app, (3, row - 1)), None);
    assert_eq!((f.app.list().view(), f.app.focus()), (view, Focus::Sidebar));
}

#[test]
fn a_click_in_a_scrolled_sidebar_finds_the_view_under_it() {
    let extra: Vec<_> = (0..12)
        .map(|i| project(&format!("p{i:02}"), ProjectKind::Git))
        .collect();
    let ids: Vec<ProjectId> = extra.iter().map(|p| p.project.id).collect();
    let mut f = Fixture::standard().with_projects(extra).build();
    f.app.open_view(View::Project(ids[11]));
    let s = render(&mut f.app, 100, 9);
    assert!(f.app.scroll().sidebar > 0, "{s}");
    click(&mut f.app, spot(&s, "p10"));
    assert_eq!(f.app.list().view(), View::Project(ids[10]));
}

#[test]
fn clicking_a_task_selects_it_and_opens_it_beside_the_list() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    assert_eq!(click(&mut f.app, spot(&s, "next week")), None);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.later));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.later));
    // With room for both, j/k keep going through the tasks.
    assert_eq!(f.app.focus(), Focus::List);

    // Another task opens in its place.
    let s = screen(&mut f.app, WIDE);
    click(&mut f.app, spot(&s, "late one"));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.late));
}

#[test]
fn clicking_the_date_below_a_task_selects_that_task() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    select(&mut f.app, f.today);
    let s = screen(&mut f.app, NARROW);
    let (_, row) = spot(&s, "late one");
    assert!(
        s.lines().nth(row as usize + 1).unwrap().contains("15 Oct"),
        "{s}"
    );
    click(&mut f.app, (7, row + 1));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.late));
}

#[test]
fn clicking_the_project_before_a_title_selects_that_task() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('3')));
    let s = screen(&mut f.app, NARROW);
    let (_, row) = spot(&s, "next week");
    let line = s.lines().nth(row as usize).unwrap();
    let at = line[..line.find("nudo ›").unwrap_or_else(|| panic!("{s}"))]
        .chars()
        .count();
    click(&mut f.app, (u16::try_from(at).unwrap(), row));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.later));
}

#[test]
fn clicking_a_task_without_room_beside_only_selects_it() {
    let mut f = fixture();
    let s = screen(&mut f.app, NARROW);
    click(&mut f.app, spot(&s, "next week"));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.later));
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.open_task().map(|t| t.id), None);
    let s = screen(&mut f.app, NARROW);
    assert!(s.contains("late one"), "{s}");
}

#[test]
fn double_clicking_a_task_without_room_beside_opens_it() {
    let mut f = narrow();
    let s = screen(&mut f.app, NARROW);
    double_click(&mut f.app, spot(&s, "next week"));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.later));
    assert_eq!(f.app.focus(), Focus::Detail);
    let s = screen(&mut f.app, NARROW);
    assert!(s.contains('«'), "{s}");
    assert!(!s.contains("late one"), "{s}");
}

#[test]
fn double_clicking_the_date_below_a_task_opens_that_task() {
    let mut f = narrow();
    f.app.handle_key(key(KeyCode::Char('3')));
    select(&mut f.app, f.today);
    let s = screen(&mut f.app, NARROW);
    let (_, row) = spot(&s, "late one");
    assert!(
        s.lines().nth(row as usize + 1).unwrap().contains("15 Oct"),
        "{s}"
    );
    double_click(&mut f.app, (7, row + 1));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.late));
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn two_slow_clicks_without_room_beside_do_not_open_the_task() {
    let mut f = narrow();
    let s = screen(&mut f.app, NARROW);
    let at = spot(&s, "next week");
    let now = Instant::now();
    click_at(&mut f.app, at, now);
    click_at(&mut f.app, at, now + Duration::from_millis(500));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.later));
    assert_eq!(f.app.open_task().map(|t| t.id), None);
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn clicks_on_two_tasks_are_not_a_double_click() {
    let mut f = narrow();
    let s = screen(&mut f.app, NARROW);
    let now = Instant::now();
    click_at(&mut f.app, spot(&s, "next week"), now);
    click_at(
        &mut f.app,
        spot(&s, "late one"),
        now + Duration::from_millis(100),
    );
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.late));
    assert_eq!(f.app.open_task().map(|t| t.id), None);
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn a_double_click_with_room_beside_keeps_the_focus_in_the_list() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    double_click(&mut f.app, spot(&s, "next week"));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.later));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn clicking_a_section_selects_it_and_a_gap_selects_nothing() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    click(&mut f.app, spot(&s, "⏷ Upcoming"));
    assert!(matches!(
        f.app.rows()[f.app.list().selected()],
        Row::Section {
            key: SectionKey::Upcoming,
            ..
        }
    ));
    assert!(!f.app.detail_open());

    let selected = f.app.list().selected();
    f.focus(Focus::Sidebar);
    let (column, row) = spot(&s, "⏷ Today");
    assert_eq!(click(&mut f.app, (column, row - 1)), None);
    assert_eq!(f.app.list().selected(), selected);
    assert_eq!(f.app.focus(), Focus::List);
}

fn upcoming_folded(app: &App) -> bool {
    app.list()
        .collapsed()
        .contains(&(app.list().view(), SectionKey::Upcoming))
}

fn selected_is_upcoming(app: &App) -> bool {
    matches!(
        app.rows()[app.list().selected()],
        Row::Section {
            key: SectionKey::Upcoming,
            ..
        }
    )
}

#[test]
fn a_click_on_a_section_folds_it_and_another_unfolds_it() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    let at = spot(&s, "⏷ Upcoming");
    assert!(s.contains("next week"), "{s}");
    assert_eq!(click(&mut f.app, at), None);
    assert!(upcoming_folded(&f.app));
    assert!(selected_is_upcoming(&f.app));
    assert!(matches!(
        f.app.rows()[f.app.list().selected()],
        Row::Section {
            collapsed: true,
            ..
        }
    ));
    let s = screen(&mut f.app, WIDE);
    assert_eq!(spot(&s, "⏵ Upcoming"), at, "{s}");
    assert!(!s.contains("next week"), "{s}");

    click(&mut f.app, at);
    assert!(!upcoming_folded(&f.app));
    assert!(selected_is_upcoming(&f.app));
    let s = screen(&mut f.app, WIDE);
    assert!(s.contains("⏷ Upcoming"), "{s}");
    assert!(s.contains("next week"), "{s}");
}

#[test]
fn a_click_on_a_section_without_room_beside_folds_it() {
    let mut f = narrow();
    let s = screen(&mut f.app, NARROW);
    click(&mut f.app, spot(&s, "⏷ Upcoming"));
    assert!(upcoming_folded(&f.app));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn every_click_on_a_section_folds_or_unfolds_it_however_quick() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    let at = spot(&s, "⏷ Upcoming");
    let now = Instant::now();
    let click_after = |app: &mut App, ms: u64| click_at(app, at, now + Duration::from_millis(ms));
    // No double click: two quick ones fold it and unfold it, as two slow ones do.
    for (first, second) in [(0, 100), (1000, 1500)] {
        click_after(&mut f.app, first);
        click_after(&mut f.app, second);
        assert!(selected_is_upcoming(&f.app));
        assert!(
            f.app.list().collapsed().is_empty(),
            "{first} and {second} ms"
        );
    }
    for ms in [3000, 3100, 3200] {
        click_after(&mut f.app, ms);
    }
    assert!(upcoming_folded(&f.app), "a third click folds it again");
}

#[test]
fn a_click_on_a_section_right_after_one_on_a_task_folds_it() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    let now = Instant::now();
    click_at(&mut f.app, spot(&s, "next week"), now);
    click_at(
        &mut f.app,
        spot(&s, "⏷ Upcoming"),
        now + Duration::from_millis(100),
    );
    assert!(selected_is_upcoming(&f.app));
    assert!(upcoming_folded(&f.app));
}

#[test]
fn a_click_in_a_scrolled_list_finds_the_row_under_it() {
    let mut f = fixture();
    for _ in 0..6 {
        f.app.handle_key(key(KeyCode::Down));
    }
    let s = render(&mut f.app, 100, 12);
    assert!(f.app.scroll().list > 0, "{s}");
    click(&mut f.app, spot(&s, "next week"));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.later), "{s}");
}

#[test]
fn clicking_the_detail_moves_the_focus_to_it() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    click(&mut f.app, spot(&s, "due today"));
    screen(&mut f.app, WIDE);
    let detail = f
        .app
        .frame_map()
        .detail
        .as_ref()
        .expect("the detail is drawn")
        .area;
    click(&mut f.app, (detail.x + 2, detail.y + 2));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

#[test]
fn clicks_outside_the_panels_do_nothing() {
    let mut f = fixture();
    let (view, selected) = (f.app.list().view(), f.app.list().selected());
    screen(&mut f.app, WIDE);
    assert_eq!(click(&mut f.app, (40, 0)), None);
    assert_eq!(click(&mut f.app, (40, WIDE.1 - 1)), None);
    assert_eq!(
        (f.app.list().view(), f.app.list().selected()),
        (view, selected)
    );
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn the_wheel_over_the_list_scrolls_it_and_keeps_the_selection() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    let (selected, title) = (f.app.list().selected(), selected_title(&f.app));
    let at = spot(&s, "someday");
    for kind in [
        MouseEventKind::ScrollDown,
        MouseEventKind::ScrollDown,
        MouseEventKind::ScrollUp,
    ] {
        f.app.handle_mouse(mouse(kind, at), Instant::now());
    }
    assert_eq!(f.app.list().selected(), selected);
    assert_eq!(selected_title(&f.app), title);
    assert!(
        f.app.scroll().list_free,
        "the list stays where the wheel left it"
    );
}

#[test]
fn the_wheel_over_the_list_leaves_the_focus_in_the_sidebar() {
    let mut f = Fixture::standard().focused(Focus::Sidebar).build();
    let (view, selected) = (f.app.list().view(), f.app.list().selected());
    let s = screen(&mut f.app, WIDE);
    f.app.handle_mouse(
        mouse(MouseEventKind::ScrollDown, spot(&s, "someday")),
        Instant::now(),
    );
    assert_eq!(f.app.list().view(), view);
    assert_eq!(f.app.list().selected(), selected);
    assert_eq!(f.app.focus(), Focus::Sidebar);
}

#[test]
fn a_click_outside_a_popup_closes_it_and_does_nothing_else() {
    let mut f = fixture();
    let view = f.app.list().view();
    let s = screen(&mut f.app, WIDE);
    f.app.handle_key(key(KeyCode::Char('?')));
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    screen(&mut f.app, WIDE);
    let popup = f
        .app
        .frame_map()
        .popup
        .as_ref()
        .expect("the popup is drawn")
        .area;
    let other = spot(&s, "other");
    assert!(!popup.contains(ratatui::layout::Position::new(other.0, other.1)));
    // As `esc` does: the popup closes, and the click goes no further.
    assert_eq!(click(&mut f.app, other), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.list().view(), view);

    // A click inside it leaves it open.
    f.app.handle_key(key(KeyCode::Char('?')));
    screen(&mut f.app, WIDE);
    let popup = f
        .app
        .frame_map()
        .popup
        .as_ref()
        .expect("the popup is drawn")
        .area;
    assert_eq!(click(&mut f.app, (popup.x + 2, popup.y + 2)), None);
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    f.app.handle_key(key(KeyCode::Esc));
}

#[test]
fn the_wheel_moves_through_a_popup() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    screen(&mut f.app, (127, 16));
    let scroll = f.app.frame_map().help_scroll().expect("the help is drawn");
    assert_eq!(scroll.offset, 0);
    assert!(scroll.last > 0, "the help does not fit");
    let popup = f.app.frame_map().popup.as_ref().unwrap().area;
    let inside = (popup.x + 2, popup.y + 2);
    for _ in 0..3 {
        f.app
            .handle_mouse(mouse(MouseEventKind::ScrollDown, inside), Instant::now());
    }
    screen(&mut f.app, (127, 16));
    let down = f.app.frame_map().help_scroll().unwrap().offset;
    assert!(down > 0);
    f.app
        .handle_mouse(mouse(MouseEventKind::ScrollUp, inside), Instant::now());
    screen(&mut f.app, (127, 16));
    assert!(f.app.frame_map().help_scroll().unwrap().offset < down);
    assert!(matches!(f.app.modal(), Modal::Help(_)));
}

#[test]
fn the_wheel_leaves_a_help_that_fits_open() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    screen(&mut f.app, (120, 60));
    let scroll = f.app.frame_map().help_scroll().expect("the help is drawn");
    assert_eq!(scroll.last, 0, "the help fits");
    let popup = f.app.frame_map().popup.as_ref().unwrap().area;
    let inside = (popup.x + 2, popup.y + 2);
    for kind in [MouseEventKind::ScrollDown, MouseEventKind::ScrollUp] {
        f.app.handle_mouse(mouse(kind, inside), Instant::now());
        assert!(matches!(f.app.modal(), Modal::Help(_)), "{kind:?}");
    }
}

#[test]
fn the_wheel_at_the_ends_of_the_help_keeps_it_open() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('?')));
    screen(&mut f.app, (127, 16));
    let popup = f.app.frame_map().popup.as_ref().unwrap().area;
    let inside = (popup.x + 2, popup.y + 2);
    // At the top, one notch up.
    f.app
        .handle_mouse(mouse(MouseEventKind::ScrollUp, inside), Instant::now());
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    // At the bottom, one notch down.
    f.app.handle_key(key(KeyCode::End));
    screen(&mut f.app, (127, 16));
    let last = f.app.frame_map().help_scroll().unwrap();
    assert_eq!(last.offset, last.last);
    f.app
        .handle_mouse(mouse(MouseEventKind::ScrollDown, inside), Instant::now());
    screen(&mut f.app, (127, 16));
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    assert_eq!(f.app.frame_map().help_scroll().unwrap().offset, last.last);
}

#[test]
fn a_click_on_a_row_of_the_label_filter_checks_it() {
    let mut f = fixture();
    super::labels::give_labels(&mut f.app, f.late, &[("bug", "d93f0b"), ("ui", "fbca04")]);
    f.app.handle_key(key(KeyCode::Char('l')));
    let s = screen(&mut f.app, WIDE);
    let rows = f
        .app
        .frame_map()
        .popup
        .as_ref()
        .unwrap()
        .rows
        .expect("the rows are drawn");
    // The second row of the popup, the one of `ui`.
    let line = s.lines().nth(usize::from(rows.y + 1)).unwrap();
    assert!(line.contains(" ui "), "{s}");
    let ui = (rows.x + 6, rows.y + 1);
    assert_eq!(click(&mut f.app, ui), None);
    let Modal::Labels(picker) = f.app.modal() else {
        panic!("{:?}", f.app.modal());
    };
    assert_eq!(picker.shown(), ["[ ] bug", "[x] ui"]);
    // A click elsewhere in the popup checks nothing.
    let popup = f.app.frame_map().popup.as_ref().unwrap().area;
    assert_eq!(click(&mut f.app, (popup.x + 1, popup.y)), None);
    let Modal::Labels(picker) = f.app.modal() else {
        panic!("{:?}", f.app.modal());
    };
    assert_eq!(picker.shown(), ["[ ] bug", "[x] ui"]);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(f.app.label_filter().names(), ["ui"]);
}

#[test]
fn the_mouse_does_nothing_over_an_input() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(matches!(f.app.modal(), Modal::Input(_)));
    let selected = f.app.list().selected();
    click(&mut f.app, spot(&s, "someday"));
    f.app.handle_mouse(
        mouse(MouseEventKind::ScrollDown, spot(&s, "someday")),
        Instant::now(),
    );
    assert_eq!(f.app.list().selected(), selected);
    assert!(matches!(f.app.modal(), Modal::Input(_)));
}

/// The fixture in a window too narrow for the sidebar's column.
fn narrow() -> Fixture {
    Fixture::standard().with_size(NARROW.0, NARROW.1).build()
}

#[test]
fn clicking_the_nav_button_shows_the_sidebar_over_the_whole_width() {
    let mut f = narrow();
    let s = screen(&mut f.app, NARROW);
    assert_eq!(click(&mut f.app, spot(&s, "«")), None);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    let s = screen(&mut f.app, NARROW);
    assert!(s.contains("Inbox"), "{s}");
    assert!(!s.contains("late one"), "{s}");
    assert!(!s.contains('«'), "{s}");
}

#[test]
fn clicking_the_nav_button_of_a_wide_window_shows_the_sidebar_column() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('b')));
    let s = screen(&mut f.app, WIDE);
    assert_eq!(click(&mut f.app, spot(&s, "«")), None);
    assert!(f.app.chrome().sidebar());
    assert!(screen(&mut f.app, WIDE).contains("Inbox"));
}

#[test]
fn clicking_a_view_in_the_whole_width_sidebar_shows_its_tasks() {
    let mut f = narrow();
    f.app.handle_key(key(KeyCode::Char('b')));
    let s = screen(&mut f.app, NARROW);
    click(&mut f.app, spot(&s, "  other"));
    assert_eq!(f.app.list().view(), View::Project(f.other));
    assert_eq!(f.app.focus(), Focus::List);
    let s = screen(&mut f.app, NARROW);
    assert!(s.contains("other today"), "{s}");

    // The view it is on already, too.
    f.app.handle_key(key(KeyCode::Char('b')));
    let s = screen(&mut f.app, NARROW);
    assert_eq!(click(&mut f.app, spot(&s, "▌ other")), None);
    assert_eq!(f.app.list().view(), View::Project(f.other));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn clicking_the_nav_button_over_a_lone_detail_goes_back_to_the_list() {
    let mut f = narrow();
    let s = screen(&mut f.app, NARROW);
    double_click(&mut f.app, spot(&s, "due today"));
    assert_eq!(f.app.focus(), Focus::Detail);
    let s = screen(&mut f.app, NARROW);
    assert!(s.contains('«'), "{s}");
    click(&mut f.app, spot(&s, "«"));
    assert_eq!(f.app.focus(), Focus::List);
    assert!(screen(&mut f.app, NARROW).contains("late one"));
}

#[test]
fn clicking_the_nav_button_over_a_lone_detail_beside_the_sidebar_goes_back_to_the_list() {
    // The sidebar column fits, but there is no room for the detail beside the list.
    const SIZE: (u16, u16) = (100, 20);
    let mut f = fixture();
    let s = screen(&mut f.app, SIZE);
    double_click(&mut f.app, spot(&s, "due today"));
    assert_eq!(f.app.focus(), Focus::Detail);
    let s = screen(&mut f.app, SIZE);
    assert!(!s.contains("late one"), "{s}");
    // The first « on screen is the sidebar's, which hides it.
    let (nav, _) = f.app.frame_map().nav.expect("the button back");
    click(&mut f.app, (nav.x, nav.y));
    assert_eq!(f.app.focus(), Focus::List);
    assert!(screen(&mut f.app, SIZE).contains("late one"));
}

/// Where the first `text` inside the detail is, as (column, row): the list may show the
/// same text, as it does a subtask's title.
fn in_detail(app: &App, screen: &str, text: &str) -> (u16, u16) {
    let left = usize::from(
        app.frame_map()
            .detail
            .as_ref()
            .expect("the detail is drawn")
            .area
            .x,
    );
    let wanted: Vec<char> = text.chars().collect();
    screen
        .lines()
        .enumerate()
        .find_map(|(row, line)| {
            let chars: Vec<char> = line.chars().collect();
            let col = (left..chars.len()).find(|&c| chars[c..].starts_with(&wanted))?;
            Some((u16::try_from(col).unwrap(), u16::try_from(row).unwrap()))
        })
        .unwrap_or_else(|| panic!("no {text} in the detail of:\n{screen}"))
}

/// The fixture with `due today` open beside the list, as a click opens it, and the screen.
fn today_open_beside() -> (Fixture, String) {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    click(&mut f.app, spot(&s, "due today"));
    let s = screen(&mut f.app, WIDE);
    (f, s)
}

#[test]
fn clicking_a_subtask_in_the_detail_highlights_it() {
    let (mut f, s) = today_open_beside();
    let at = in_detail(&f.app, &s, "a subtask");
    assert_eq!(click(&mut f.app, at), None);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    let s = screen(&mut f.app, WIDE);
    let left = usize::from(f.app.frame_map().detail.as_ref().unwrap().area.x);
    let line: String = s
        .lines()
        .nth(usize::from(at.1))
        .unwrap()
        .chars()
        .skip(left)
        .collect();
    assert!(line.contains('▐'), "the selection bar on it: {s}");
}

/// `due today` open beside the list with two subtasks and some notes, and the screen.
fn today_with_two_subtasks() -> (Fixture, TaskId, String) {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = "some notes here".into();
    let second = task("second subtask", f.nudo, None, Some(f.today));
    let second_id = second.id;
    tasks.push(second);
    set_tasks(&mut f.app, tasks);
    let s = screen(&mut f.app, WIDE);
    click(&mut f.app, spot(&s, "due today"));
    let s = screen(&mut f.app, WIDE);
    (f, second_id, s)
}

#[test]
fn a_click_outside_the_highlighted_subtask_takes_the_highlight_off() {
    let (mut f, _, s) = today_with_two_subtasks();
    let subtask = in_detail(&f.app, &s, "a subtask");

    // On the notes.
    click(&mut f.app, subtask);
    assert_eq!(f.app.detail().item(), Some(DetailItem::Subtask(f.child)));
    let s = screen(&mut f.app, WIDE);
    let at = in_detail(&f.app, &s, "some notes here");
    click(&mut f.app, at);
    assert_eq!(f.app.detail().item(), None);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));

    // On an empty spot of the list, below its rows.
    let s = screen(&mut f.app, WIDE);
    let at = in_detail(&f.app, &s, "a subtask");
    click(&mut f.app, at);
    assert!(f.app.detail_subtask().is_some());
    screen(&mut f.app, WIDE);
    click(&mut f.app, (40, 18));
    assert_eq!(f.app.detail().item(), None);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));

    // On an empty spot of the sidebar.
    let s = screen(&mut f.app, WIDE);
    let at = in_detail(&f.app, &s, "a subtask");
    click(&mut f.app, at);
    assert!(f.app.detail_subtask().is_some());
    screen(&mut f.app, WIDE);
    click(&mut f.app, (5, 18));
    assert_eq!(f.app.detail().item(), None);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

#[test]
fn a_click_on_another_subtask_or_on_the_same_one_moves_or_keeps_the_highlight() {
    let (mut f, second, s) = today_with_two_subtasks();
    let at = in_detail(&f.app, &s, "a subtask");
    click(&mut f.app, at);
    assert_eq!(f.app.detail().item(), Some(DetailItem::Subtask(f.child)));

    let s = screen(&mut f.app, WIDE);
    let at = in_detail(&f.app, &s, "second subtask");
    click(&mut f.app, at);
    assert_eq!(f.app.detail().item(), Some(DetailItem::Subtask(second)));

    let s = screen(&mut f.app, WIDE);
    let at = in_detail(&f.app, &s, "second subtask");
    // Slow enough not to be a double click, which would open it.
    click_at(&mut f.app, at, Instant::now() + Duration::from_secs(5));
    assert_eq!(f.app.detail().item(), Some(DetailItem::Subtask(second)));
}

#[test]
fn a_click_on_the_detail_scrollbar_keeps_the_highlighted_subtask() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = (0..40)
        .map(|n| format!("notes line {n}"))
        .collect::<Vec<_>>()
        .join("\n\n");
    set_tasks(&mut f.app, tasks);
    let s = screen(&mut f.app, WIDE);
    click(&mut f.app, spot(&s, "due today"));
    let s = screen(&mut f.app, WIDE);
    let at = in_detail(&f.app, &s, "a subtask");
    click(&mut f.app, at);
    assert_eq!(f.app.detail().item(), Some(DetailItem::Subtask(f.child)));

    let track = f
        .app
        .frame_map()
        .scrollbar(ScrollPanel::Detail)
        .expect("the long detail has a scrollbar")
        .track;
    click(&mut f.app, (track.x, track.y + 1));
    assert_eq!(f.app.detail().item(), Some(DetailItem::Subtask(f.child)));
}

/// A whole click: the button goes down and up at `at`, at `now`.
fn click_through(app: &mut App, at: (u16, u16), now: Instant) {
    app.handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), at), now);
    app.handle_mouse(mouse(MouseEventKind::Up(MouseButton::Left), at), now);
}

#[test]
fn a_whole_click_on_a_subtask_highlights_it_and_a_whole_click_on_another_moves_it() {
    let (mut f, second, s) = today_with_two_subtasks();
    let at = in_detail(&f.app, &s, "a subtask");
    click_through(&mut f.app, at, Instant::now());
    assert_eq!(f.app.detail().item(), Some(DetailItem::Subtask(f.child)));

    let s = screen(&mut f.app, WIDE);
    let at = in_detail(&f.app, &s, "second subtask");
    click_through(&mut f.app, at, Instant::now());
    assert_eq!(f.app.detail().item(), Some(DetailItem::Subtask(second)));

    // On the same one, slow enough not to be a double click.
    let s = screen(&mut f.app, WIDE);
    let at = in_detail(&f.app, &s, "second subtask");
    click_through(&mut f.app, at, Instant::now() + Duration::from_secs(5));
    assert_eq!(f.app.detail().item(), Some(DetailItem::Subtask(second)));
}

#[test]
fn double_clicking_a_subtask_opens_it() {
    let (mut f, s) = today_open_beside();
    let at = in_detail(&f.app, &s, "a subtask");
    double_click(&mut f.app, at);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn left_after_double_clicking_a_subtask_in_the_detail_goes_back_to_the_parent() {
    let (mut f, s) = today_open_beside();
    let at = in_detail(&f.app, &s, "a subtask");
    double_click(&mut f.app, at);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn left_after_clicking_back_into_the_detail_goes_to_the_list() {
    let (mut f, s) = today_open_beside();
    let at = in_detail(&f.app, &s, "a subtask");
    double_click(&mut f.app, at);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    // An empty spot of the list: the focus goes there and the open task stays.
    click(&mut f.app, (32, 17));
    assert_eq!(f.app.focus(), Focus::List);
    let s = screen(&mut f.app, WIDE);
    let at = in_detail(&f.app, &s, "due");
    click(&mut f.app, at);
    assert_eq!(f.app.focus(), Focus::Detail);

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn left_after_double_clicking_a_subtask_in_the_list_goes_to_the_list() {
    let mut f = narrow();
    let s = screen(&mut f.app, NARROW);
    double_click(&mut f.app, spot(&s, "a subtask"));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));

    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
}

#[test]
fn two_slow_clicks_on_a_subtask_do_not_open_it() {
    let (mut f, s) = today_open_beside();
    let at = in_detail(&f.app, &s, "a subtask");
    let now = Instant::now();
    click_at(&mut f.app, at, now);
    click_at(&mut f.app, at, now + Duration::from_millis(500));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
}

#[test]
fn a_click_on_the_list_then_on_a_subtask_is_not_a_double_click() {
    let (mut f, s) = today_open_beside();
    let now = Instant::now();
    // The child row in the list, which opens it...
    let row = spot(&s, "a subtask");
    assert!(row.0 < in_detail(&f.app, &s, "a subtask").0, "{s}");
    click_at(&mut f.app, row, now);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    // ... then, back on its parent with the keys, which keep that click, the same task
    // as a subtask in the detail.
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let s = screen(&mut f.app, WIDE);
    let sub = in_detail(&f.app, &s, "a subtask");
    click_at(&mut f.app, sub, now + Duration::from_millis(100));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
}

#[test]
fn double_clicking_a_subtask_over_the_whole_width_opens_it() {
    // Tall enough for the header's table above the subtasks.
    let size = (NARROW.0, 40);
    let mut f = Fixture::standard().with_size(size.0, size.1).build();
    let s = screen(&mut f.app, size);
    double_click(&mut f.app, spot(&s, "due today"));
    let s = screen(&mut f.app, size);
    assert!(!s.contains("late one"), "the detail alone: {s}");
    let at = in_detail(&f.app, &s, "a subtask");
    double_click(&mut f.app, at);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn double_clicking_a_subtask_the_view_does_not_list_opens_it_and_leaves_the_list() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.child).unwrap().due_date = Some(day("2026-10-24"));
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let s = screen(&mut f.app, WIDE);
    let at = in_detail(&f.app, &s, "a subtask");
    double_click(&mut f.app, at);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
    assert!(f.app.chrome().status().is_none());
}

#[test]
fn dragging_from_a_subtask_still_selects_text() {
    let (mut f, s) = today_open_beside();
    let from = in_detail(&f.app, &s, "a subtask");
    let to = (from.0 + 4, from.1);
    let now = Instant::now();
    for (kind, at) in [
        (MouseEventKind::Down(MouseButton::Left), from),
        (MouseEventKind::Drag(MouseButton::Left), to),
        (MouseEventKind::Up(MouseButton::Left), to),
    ] {
        f.app.handle_mouse(mouse(kind, at), now);
    }
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.take_clipboard().as_deref(), Some("a sub"));
    assert_eq!(
        f.app.chrome().status().map(|s| s.text.as_str()),
        Some("Copied")
    );
}

#[test]
fn every_header_button_with_a_key_does_what_its_key_does() {
    use crate::tui::app::frame_map::HeaderButton;

    let pairs = [
        (HeaderButton::Dashboard, 'p'),
        (HeaderButton::FilterLabels, 'l'),
        (HeaderButton::Search, 's'),
        (HeaderButton::Factory, 'f'),
        (HeaderButton::CycleDone, 'c'),
    ];
    for (button, c) in pairs {
        let mut by_key = fixture();
        let mut by_click = fixture();
        // Twice, so the second round also compares the way back (or the next filter).
        for _ in 0..2 {
            render(&mut by_click.app, 100, 20);
            let (rect, _) = (by_click.app.frame_map().header.iter())
                .find(|(_, b)| *b == button)
                .unwrap_or_else(|| panic!("no {button:?} button"));
            let at = (rect.x, rect.y);
            let pressed = by_key.press(KeyCode::Char(c));
            let clicked = click(&mut by_click.app, at);
            assert_eq!(clicked, pressed, "{button:?}");
            assert_eq!(by_click.app.modal(), by_key.app.modal(), "{button:?}");
            assert_eq!(by_click.app.list().done(), by_key.app.list().done());
            assert_eq!(by_click.app.list().factory(), by_key.app.list().factory());
            assert_eq!(
                by_click.app.dashboard().is_open(),
                by_key.app.dashboard().is_open(),
                "{button:?}"
            );
            // Close what opened, in both, to press the button again.
            by_key.press(KeyCode::Esc);
            by_click.press(KeyCode::Esc);
        }
    }
}
