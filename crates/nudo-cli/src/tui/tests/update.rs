//! `update`, one message at a time on a `Fixture`, without a terminal: a key acts on what is
//! open over the panels or else on the panel with the focus, pasted text only goes into an
//! input, clicks wait for what is open to close and act on the panel of the last frame
//! under them, and the detail follows the selection.

use ratatui::crossterm::event::KeyEvent;

use super::*;
use crate::tui::shared::msg::Msg;

fn key_msg(key: KeyEvent) -> Msg {
    Msg::Key(key)
}

fn click_msg(at: (u16, u16)) -> Msg {
    mouse_msg(MouseEventKind::Down(MouseButton::Left), at, Instant::now())
}

fn mouse_msg(kind: MouseEventKind, at: (u16, u16), now: Instant) -> Msg {
    Msg::Mouse(mouse(kind, at), now)
}

/// The text of the open input.
fn input_text(f: &Fixture) -> String {
    match f.app.modal() {
        Modal::Input(input) => input.field.text().to_string(),
        other => panic!("no input open: {other:?}"),
    }
}

#[test]
fn down_moves_the_selection_in_the_list() {
    let mut f = fixture();
    let first = f.app.list().selected();
    assert_eq!(f.update(key_msg(key(KeyCode::Down))), None);
    assert_eq!(f.app.list().selected(), first + 1);
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn down_moves_to_the_next_view_in_the_sidebar() {
    let mut f = fixture();
    f.focus(Focus::Sidebar);
    let views = f.app.views();
    let at = views
        .iter()
        .position(|v| *v == View::Project(f.nudo))
        .unwrap();
    assert_eq!(f.update(key_msg(key(KeyCode::Down))), None);
    assert_eq!(f.app.list().view(), views[at + 1]);
    assert_eq!(f.app.focus(), Focus::Sidebar);
}

#[test]
fn down_highlights_the_first_subtask_in_the_open_task() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.focus(Focus::Detail);
    assert_eq!(f.update(key_msg(key(KeyCode::Down))), None);
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
}

#[test]
fn the_arrows_move_the_focus_between_the_panels() {
    let mut f = fixture();
    for (code, focus) in [
        (KeyCode::Right, Focus::Detail),
        (KeyCode::Left, Focus::List),
        (KeyCode::Left, Focus::Sidebar),
        (KeyCode::Right, Focus::List),
    ] {
        f.update(key_msg(key(code)));
        assert_eq!(f.app.focus(), focus, "after {code:?}");
    }
}

#[test]
fn an_open_input_takes_the_keys_until_esc_closes_it() {
    let mut f = fixture();
    f.update(key_msg(key(KeyCode::Char('a'))));
    assert_eq!(f.update(key_msg(key(KeyCode::Char('q')))), None);
    assert!(!f.app.session().quitting());
    assert_eq!(input_text(&f), "q");

    assert_eq!(f.update(key_msg(key(KeyCode::Esc))), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert!(!f.app.session().quitting());
}

#[test]
fn ctrl_c_quits_whatever_is_open() {
    // Nothing, the add input, the help, the move picker and the search.
    for keys in ["", "a", "?", "m", "s"] {
        let mut f = fixture();
        for c in keys.chars() {
            f.press(KeyCode::Char(c));
        }
        assert_eq!(*f.app.modal() == Modal::None, keys.is_empty(), "{keys:?}");
        assert_eq!(f.update(key_msg(ctrl('c'))), None);
        assert!(f.app.session().quitting(), "{keys:?}");
    }
    // A question.
    let mut f = fixture();
    f.app.ask(asking_task(f.today, "due today", 1, 0));
    assert_eq!(f.update(key_msg(ctrl('c'))), None);
    assert!(f.app.session().quitting());
}

#[test]
fn pasted_text_goes_into_the_open_input_and_nowhere_else() {
    let mut f = fixture();
    let screen = f.screen();
    assert_eq!(f.update(Msg::Paste("hello".into())), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.screen(), screen);

    f.press(KeyCode::Char('?'));
    assert_eq!(f.update(Msg::Paste("hello".into())), None);
    assert!(matches!(f.app.modal(), Modal::Help(_)));

    f.press(KeyCode::Esc);
    f.press(KeyCode::Char('a'));
    assert_eq!(f.update(Msg::Paste("hello".into())), None);
    assert_eq!(input_text(&f), "hello");
    // Only the search box searches.
    assert_eq!(f.app.search().filter(), "");
}

#[test]
fn pasted_text_in_the_search_searches_for_it() {
    let mut f = fixture();
    f.press(KeyCode::Char('s'));
    assert_eq!(f.update(Msg::Paste("late".into())), None);
    assert_eq!(input_text(&f), "late");
    assert_eq!(f.app.search().filter(), "late");
    f.app.make_search_due();
    assert_eq!(
        f.app.search_due(Instant::now()),
        Some(Search::new("late", View::Project(f.nudo)))
    );
}

#[test]
fn a_click_over_a_popup_closes_it_and_only_the_next_one_reaches_the_panels() {
    let mut f = fixture();
    let at = spot(&f.screen(), "next week");
    let selected = f.app.list().selected();
    f.press(KeyCode::Char('?'));
    assert_eq!(f.update(click_msg(at)), None);
    assert_eq!(f.app.list().selected(), selected);
    assert_eq!(*f.app.modal(), Modal::None);

    assert_eq!(f.update(click_msg(at)), None);
    assert_eq!(selected_title(&f.app).as_deref(), Some("next week"));
}

#[test]
fn a_key_ends_the_text_selected_in_the_detail() {
    let mut f = Fixture::standard().with_size(127, 30).build();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = "alpha bravo".into();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    let screen = f.screen();
    let (from, to) = (spot(&screen, "alpha"), spot(&screen, "bravo"));
    let now = Instant::now();
    for (kind, at) in [
        (MouseEventKind::Down(MouseButton::Left), from),
        (MouseEventKind::Drag(MouseButton::Left), to),
        (MouseEventKind::Up(MouseButton::Left), to),
    ] {
        f.update(Msg::Mouse(mouse(kind, at), now));
    }
    assert!(f.app.detail_selection(f.today).is_some());

    // A key bound to nothing.
    assert_eq!(f.update(key_msg(key(KeyCode::F(12)))), None);
    assert_eq!(f.app.detail_selection(f.today), None);
}

#[test]
fn the_open_task_follows_the_selection_after_a_key_and_a_click() {
    let open = |f: &Fixture| f.app.open_task().map(|t| t.id);
    let mut f = Fixture::standard().with_size(127, 30).build();
    f.press(KeyCode::Right);
    f.press(KeyCode::Left);
    assert_eq!(open(&f), Some(f.late));

    // Down to the next task, past the header of its section.
    while f.app.selected_task().is_none_or(|t| t.id == f.late) {
        f.update(key_msg(key(KeyCode::Down)));
    }
    assert_eq!(open(&f), f.app.selected_task().map(|t| t.id));
    assert_ne!(open(&f), Some(f.late));

    let at = spot(&f.screen(), "next week");
    f.update(click_msg(at));
    assert_eq!(open(&f), Some(f.later));
}

#[test]
fn in_the_open_task_up_goes_back_through_its_subtasks_and_the_page_keys_scroll_it() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task("another subtask", f.nudo, None, Some(f.today)));
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.focus(Focus::Detail);
    let subtasks: Vec<TaskId> = f.app.subtasks(f.today).iter().map(|t| t.id).collect();
    assert_eq!(subtasks.len(), 2);
    let highlighted = |f: &Fixture| f.app.detail_subtask().map(|t| t.id);

    f.press(KeyCode::Down);
    f.press(KeyCode::Down);
    assert_eq!(highlighted(&f), Some(subtasks[1]));
    f.press(KeyCode::Up);
    assert_eq!(highlighted(&f), Some(subtasks[0]));
    f.press(KeyCode::Up);
    assert_eq!(highlighted(&f), None);
    f.press(KeyCode::Up);
    assert_eq!(highlighted(&f), None);
    assert_eq!(f.app.detail_scroll(), Some(0));

    // The next frame caps them at the last screenful.
    f.press(KeyCode::PageDown);
    assert_eq!(f.app.detail_scroll(), Some(10));
    f.press(KeyCode::PageUp);
    assert_eq!(f.app.detail_scroll(), Some(0));
}

#[test]
fn in_an_open_task_without_subtasks_down_scrolls_it() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    assert_eq!(f.app.subtasks(f.late), Vec::<&Task>::new());
    f.focus(Focus::Detail);

    f.press(KeyCode::Down);
    assert_eq!(f.app.detail_subtask(), None);
    assert_eq!(f.app.detail_scroll(), Some(1));
}

#[test]
fn an_empty_due_date_clears_it_and_one_that_does_not_read_says_why() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.press(KeyCode::Char('d'));
    f.update(key_msg(ctrl('u')));
    let cleared = Effect::set_due_at(&f.app, f.late, None, None);
    assert_eq!(f.update(key_msg(key(KeyCode::Enter))), Some(cleared));

    f.press(KeyCode::Char('d'));
    f.update(key_msg(ctrl('u')));
    type_text(&mut f.app, "zzz");
    assert_eq!(f.update(key_msg(key(KeyCode::Enter))), None);
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn notes_go_to_the_server_only_when_they_changed() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.late).unwrap().notes_md = "as it was".into();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.late);

    f.press(KeyCode::Char('n'));
    assert_eq!(input_text(&f), "as it was");
    assert_eq!(f.update(key_msg(key(KeyCode::Enter))), None);
    assert_eq!(*f.app.modal(), Modal::None);

    f.press(KeyCode::Char('n'));
    type_text(&mut f.app, "!");
    assert_eq!(
        f.update(key_msg(key(KeyCode::Enter))),
        Some(notes_effect(f.late, "as it was!", "as it was"))
    );
}

#[test]
fn the_page_keys_move_through_the_list_ten_rows_at_a_time() {
    let mut f = fixture();
    let last = f.app.rows().len() - 1;
    assert!(last > 0);
    f.press(KeyCode::Home);
    assert_eq!(f.app.list().selected(), 0);

    f.press(KeyCode::PageDown);
    assert_eq!(f.app.list().selected(), last.min(10));
    f.press(KeyCode::PageUp);
    assert_eq!(f.app.list().selected(), 0);
}

#[test]
fn the_page_keys_move_through_the_results_and_keep_the_search_open() {
    let mut f = fixture();
    f.press(KeyCode::Char('s'));
    f.update(key_msg(key(KeyCode::PageDown)));
    assert_eq!(f.app.list().selected(), f.app.rows().len() - 1);
    f.update(key_msg(key(KeyCode::PageUp)));
    assert_eq!(f.app.list().selected(), 0);
    assert_eq!(input_text(&f), "");
}

#[test]
fn the_wheel_over_the_open_task_scrolls_it_and_leaves_the_focus_in_the_list() {
    let mut f = Fixture::standard().with_size(127, 30).build();
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.press(KeyCode::Left);
    f.screen();
    let detail = f
        .app
        .frame_map()
        .detail
        .as_ref()
        .expect("the open task, beside the list")
        .area;
    let at = (detail.x + 2, detail.y + 2);
    let now = Instant::now();

    assert_eq!(
        f.update(mouse_msg(MouseEventKind::ScrollDown, at, now)),
        None
    );
    assert_eq!(f.app.detail_scroll(), Some(3), "three lines a notch");
    assert_eq!(f.app.detail_subtask(), None, "the highlight stays");
    assert_eq!(f.app.focus(), Focus::List);
    f.update(mouse_msg(MouseEventKind::ScrollUp, at, now));
    assert_eq!(f.app.detail_scroll(), Some(0));
    assert_eq!(f.app.detail_subtask(), None);
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));

    // Over no panel, it does nothing.
    let selected = f.app.list().selected();
    assert_eq!(
        f.update(mouse_msg(MouseEventKind::ScrollDown, (40, 0), now)),
        None
    );
    assert_eq!(f.app.list().selected(), selected);
}

#[test]
fn a_click_elsewhere_between_two_on_a_header_is_not_a_double_click() {
    let mut f = fixture();
    let header = spot(&f.screen(), "⏷ Upcoming");
    let now = Instant::now();
    let down = MouseEventKind::Down(MouseButton::Left);
    let mut click = |at, ms| f.update(mouse_msg(down, at, now + Duration::from_millis(ms)));
    click(header, 0);
    // Outside the panels.
    click((40, 0), 50);
    click(header, 100);
    assert!(f.app.list().collapsed().is_empty());

    // The click on the header just before counts.
    f.update(mouse_msg(down, header, now + Duration::from_millis(150)));
    assert!(!f.app.list().collapsed().is_empty());
}

#[test]
fn dragging_over_the_open_task_copies_its_text_and_asks_for_nothing() {
    let mut f = Fixture::standard().with_size(127, 30).build();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = "alpha bravo".into();
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.press(KeyCode::Left);
    let screen = f.screen();
    let (from, to) = (spot(&screen, "alpha"), spot(&screen, "bravo"));
    let now = Instant::now();
    for (kind, at) in [
        (MouseEventKind::Down(MouseButton::Left), from),
        (MouseEventKind::Drag(MouseButton::Left), to),
        (MouseEventKind::Up(MouseButton::Left), to),
    ] {
        assert_eq!(f.update(mouse_msg(kind, at, now)), None, "{kind:?}");
    }
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.take_clipboard().as_deref(), Some("alpha b"));
    assert_eq!(
        f.app.chrome().status().map(|s| s.text.as_str()),
        Some("Copied")
    );
}

#[test]
fn a_click_on_a_row_gone_since_the_last_frame_selects_nothing() {
    let mut f = fixture();
    f.screen();
    let list = f.app.frame_map().list.clone().expect("the list");
    let tasks = f.app.data().tasks().to_vec();
    set_tasks(
        &mut f.app,
        tasks.into_iter().filter(|t| t.id != f.later).collect(),
    );
    // The first row past the end of the list as it is now.
    let len = f.app.rows().len();
    let line = list
        .rows
        .lines
        .iter()
        .position(|l| *l == Some(len))
        .unwrap();
    let at = (
        list.rows.inner.x + 2,
        list.rows.inner.y + u16::try_from(line).unwrap(),
    );
    let selected = f.app.list().selected();

    assert_eq!(f.update(click_msg(at)), None);
    assert_eq!(f.app.list().selected(), selected);
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn a_click_where_the_open_task_was_does_nothing_once_it_closed() {
    let mut f = Fixture::standard().with_size(127, 30).build();
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.screen();
    let detail = f
        .app
        .frame_map()
        .detail
        .as_ref()
        .expect("the open task, beside the list")
        .area;
    let at = (detail.x + 2, detail.y + 2);
    f.press(KeyCode::Esc);
    assert!(!f.app.detail_open());
    assert_eq!(f.app.focus(), Focus::List);

    // The last frame still has it.
    assert_eq!(f.update(click_msg(at)), None);
    assert_eq!(f.app.focus(), Focus::List);
    assert!(!f.app.detail_open());
}
