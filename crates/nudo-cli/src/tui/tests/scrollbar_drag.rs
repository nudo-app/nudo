//! Dragging a scrollbar scrolls the panel it is on, as the wheel does: it moves neither the
//! selection nor the highlight, and the press moves the focus to its panel.

use ratatui::crossterm::event::MouseEventKind;

use super::*;
use crate::tui::app::DetailItem;
use crate::tui::app::frame_map::{PanelScroll, ScrollPanel};

/// Room for the sidebar and the detail beside the list.
const WIDE: (u16, u16) = (127, 24);
/// Room for the list alone.
const NARROW: (u16, u16) = (50, 24);

/// The standard fixture plus thirty tasks with no date in `nudo`, so that the list scrolls.
fn long_list(size: (u16, u16)) -> Fixture {
    let mut f = Fixture::standard().with_size(size.0, size.1).build();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.extend((0..30).map(|n| task(&format!("filler {n:02}"), f.nudo, None, None)));
    set_tasks(&mut f.app, tasks);
    f.screen();
    f
}

/// The scrollbar the last frame drew for `panel`.
pub(super) fn bar(app: &App, panel: ScrollPanel) -> PanelScroll {
    app.frame_map()
        .scrollbar(panel)
        .unwrap_or_else(|| panic!("no scrollbar on {panel:?}"))
}

/// Row `row` of the track of `bar`, on screen.
pub(super) fn on_track(bar: PanelScroll, row: usize) -> (u16, u16) {
    (bar.track.x, bar.track.y + u16::try_from(row).unwrap())
}

fn left(app: &mut App, kind: fn(MouseButton) -> MouseEventKind, at: (u16, u16)) -> Option<Effect> {
    app.handle_mouse(mouse(kind(MouseButton::Left), at), Instant::now())
}

pub(super) fn down(app: &mut App, at: (u16, u16)) -> Option<Effect> {
    left(app, MouseEventKind::Down, at)
}

pub(super) fn drag(app: &mut App, at: (u16, u16)) -> Option<Effect> {
    left(app, MouseEventKind::Drag, at)
}

pub(super) fn up(app: &mut App, at: (u16, u16)) -> Option<Effect> {
    left(app, MouseEventKind::Up, at)
}

/// The rows the list showed in the last frame, top to bottom.
fn rows_shown(app: &App) -> Vec<usize> {
    let lines = &app.frame_map().list.as_ref().expect("a list").rows.lines;
    lines.iter().flatten().copied().collect()
}

#[test]
fn dragging_the_list_thumb_scrolls_it_freely_and_keeps_the_selection_and_the_open_task() {
    let mut f = long_list(WIDE);
    f.press(KeyCode::Right);
    f.press(KeyCode::Left);
    f.screen();
    let (selected, open) = (f.app.list().selected(), f.app.detail().task());
    assert!(open.is_some());
    let list = bar(&f.app, ScrollPanel::List);
    assert_eq!(list.thumb_start(), 0);
    let grab = list.thumb_len() - 1;

    assert_eq!(down(&mut f.app, on_track(list, grab)), None);
    assert_eq!(
        f.app.scroll().list,
        0,
        "a press on the thumb does not move it"
    );
    drag(&mut f.app, on_track(list, grab + 3));
    f.screen();
    assert_eq!(f.app.scroll().list, list.top_for(3));
    assert!(f.app.scroll().list_free);
    assert_eq!(bar(&f.app, ScrollPanel::List).thumb_start(), 3);
    assert_eq!(f.app.list().selected(), selected);
    assert_eq!(f.app.detail().task(), open);
    assert_eq!(f.app.focus(), Focus::List);

    // The thumb at the bottom shows the end.
    let below = usize::from(list.track.height) + 5;
    drag(&mut f.app, on_track(list, below));
    f.screen();
    assert_eq!(f.app.scroll().list, list.last());
    assert_eq!(rows_shown(&f.app).last(), Some(&(f.app.rows().len() - 1)));
    up(&mut f.app, on_track(list, below));
    assert_eq!(f.app.dragging(), None);
}

#[test]
fn a_press_off_the_thumb_jumps_there_centred() {
    let mut f = long_list(NARROW);
    let list = bar(&f.app, ScrollPanel::List);
    let (len, end) = (
        list.thumb_len(),
        usize::from(list.track.height) - list.thumb_len(),
    );
    assert!(len >= 2 && end > len, "a thumb to centre: {list:?}");
    let row = len + (end - len) / 2;
    down(&mut f.app, on_track(list, row));
    f.screen();
    let jumped = bar(&f.app, ScrollPanel::List);
    assert_eq!(
        jumped.thumb_start(),
        row - len / 2,
        "centred under the pointer"
    );
    // Held by its middle, dragging one row moves it one row.
    drag(&mut f.app, on_track(list, row + 1));
    f.screen();
    assert_eq!(
        bar(&f.app, ScrollPanel::List).thumb_start(),
        row + 1 - len / 2
    );
}

#[test]
fn dragging_the_sidebar_scrollbar_scrolls_its_views_keeps_the_view_and_takes_the_focus() {
    let extra: Vec<_> = (0..12)
        .map(|i| project(&format!("p{i:02}"), ProjectKind::Git))
        .collect();
    let mut f = Fixture::standard()
        .with_projects(extra)
        .with_size(100, 20)
        .build();
    f.screen();
    let view = f.app.list().view();
    let sidebar = bar(&f.app, ScrollPanel::Sidebar);
    assert_eq!(sidebar.top, 0);
    down(&mut f.app, on_track(sidebar, 0));
    drag(&mut f.app, on_track(sidebar, 20));
    f.screen();
    assert_eq!(f.app.scroll().sidebar, sidebar.last());
    assert_eq!(f.app.list().view(), view);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    // A press on the list's scrollbar takes the focus back to the list.
    let list = bar(&f.app, ScrollPanel::List);
    down(&mut f.app, on_track(list, 0));
    assert_eq!(f.app.focus(), Focus::List);
}

/// `due today` open beside the list, with five more subtasks and long notes below them, the
/// focus on the list.
fn long_task() -> Fixture {
    let mut f = Fixture::standard().with_size(127, 24).build();
    let mut tasks = f.app.data().tasks().to_vec();
    let open = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    open.notes_md = (0..20)
        .map(|n| format!("line {n}"))
        .collect::<Vec<_>>()
        .join("\n\n");
    tasks.extend((0..5).map(|n| task(&format!("step {n}"), f.nudo, None, Some(f.today))));
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.press(KeyCode::Down);
    f.press(KeyCode::Left);
    f.screen();
    f
}

#[test]
fn dragging_the_thin_scrollbar_of_the_open_task_scrolls_it_keeps_the_highlight_and_takes_the_focus()
{
    let mut f = long_task();
    let highlighted = f.app.detail().item();
    assert!(matches!(highlighted, Some(DetailItem::Subtask(_))));
    assert_eq!(f.app.focus(), Focus::List);
    let detail = bar(&f.app, ScrollPanel::Detail(f.app.detail().task().unwrap()));
    down(&mut f.app, on_track(detail, 0));
    drag(&mut f.app, on_track(detail, 4));
    f.screen();
    assert_eq!(f.app.detail_scroll(), Some(detail.top_for(4)));
    assert_eq!(f.app.detail().item(), highlighted);
    assert_eq!(f.app.focus(), Focus::Detail);
    f.screen();
    assert_eq!(f.app.detail_scroll(), Some(detail.top_for(4)), "no reveal");
}

#[test]
fn a_press_on_the_open_task_s_scrollbar_from_the_list_forgets_where_it_was_opened_from() {
    // A subtask with long notes, opened by going down from its parent's detail.
    let mut f = Fixture::standard().with_size(127, 24).build();
    let mut tasks = f.app.data().tasks().to_vec();
    let step = tasks.iter_mut().find(|t| t.id == f.child).unwrap();
    step.notes_md = (0..20)
        .map(|n| format!("line {n}"))
        .collect::<Vec<_>>()
        .join("\n\n");
    let step_id = f.child;
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.press(KeyCode::Down);
    f.press(KeyCode::Right);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(step_id));
    // Over to the list, then back by the scrollbar: ← goes to the list, not the parent.
    f.app.set_focus(Focus::List);
    f.screen();
    let detail = bar(&f.app, ScrollPanel::Detail(f.app.detail().task().unwrap()));
    down(&mut f.app, on_track(detail, 0));
    assert_eq!(f.app.focus(), Focus::Detail);
    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(step_id));
}

#[test]
fn letting_go_of_the_scrollbar_neither_copies_nor_selects() {
    let mut f = long_task();
    let detail = bar(&f.app, ScrollPanel::Detail(f.app.detail().task().unwrap()));
    down(&mut f.app, on_track(detail, 0));
    drag(&mut f.app, on_track(detail, 3));
    assert_eq!(f.app.text_selection(), None);
    assert_eq!(up(&mut f.app, on_track(detail, 3)), None);
    assert_eq!(f.app.text_selection(), None);
    assert!(f.app.chrome().status().is_none(), "nothing copied");
    assert_eq!(f.app.dragging(), None);
}

#[test]
fn a_drag_that_starts_off_the_track_still_selects_text() {
    let mut f = long_task();
    let text = f.app.frame_map().detail_text().expect("the text");
    let (x, y) = (text.inner.x + 1, text.inner.y);
    down(&mut f.app, (x, y));
    drag(&mut f.app, (x + 5, y));
    assert_eq!(f.app.dragging(), None);
    assert!(f.app.text_selection().is_some_and(|s| s.dragged));
}

#[test]
fn a_pointer_move_without_the_button_lets_go_of_the_scrollbar() {
    let mut f = long_list(WIDE);
    let list = bar(&f.app, ScrollPanel::List);
    down(&mut f.app, on_track(list, 0));
    let moved = mouse(MouseEventKind::Moved, on_track(list, 9));
    f.app.handle_mouse(moved, Instant::now());
    assert_eq!(f.app.dragging(), None);
    drag(&mut f.app, on_track(list, 6));
    assert_eq!(f.app.scroll().list, 0);
}

#[test]
fn with_something_open_over_the_panels_a_drag_lets_go_and_scrolls_nothing() {
    let mut f = long_list(WIDE);
    let list = bar(&f.app, ScrollPanel::List);
    down(&mut f.app, on_track(list, 0));
    f.press(KeyCode::Char('?'));
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    drag(&mut f.app, on_track(list, 6));
    assert_eq!(f.app.dragging(), None);
    assert_eq!(f.app.scroll().list, 0);
}

#[test]
fn with_the_new_task_input_open_a_drag_lets_go_and_scrolls_nothing() {
    let mut f = long_list(WIDE);
    let list = bar(&f.app, ScrollPanel::List);
    down(&mut f.app, on_track(list, 0));
    assert!(f.app.dragging().is_some());
    f.press(KeyCode::Char('a'));
    assert!(f.app.modal().is_add_input());
    drag(&mut f.app, on_track(list, 6));
    assert_eq!(f.app.dragging(), None);
    assert_eq!(f.app.scroll().list, 0);
}

#[test]
fn the_drag_ends_when_the_scrollbar_goes_away() {
    let mut f = long_list(WIDE);
    let list = bar(&f.app, ScrollPanel::List);
    down(&mut f.app, on_track(list, 0));
    let few: Vec<Task> = f.app.data().tasks().iter().take(2).cloned().collect();
    set_tasks(&mut f.app, few);
    f.screen();
    assert!(f.app.frame_map().scrollbar(ScrollPanel::List).is_none());
    drag(&mut f.app, on_track(list, 6));
    assert_eq!(f.app.dragging(), None);
    assert_eq!(f.app.scroll().list, 0);
}

#[test]
fn a_press_on_the_track_does_not_count_for_a_double_click() {
    let mut f = long_list(NARROW);
    let list = bar(&f.app, ScrollPanel::List);
    let inner = f.app.frame_map().list.as_ref().expect("a list").rows.inner;
    let row = (inner.x + 6, inner.y + 1);
    let now = Instant::now();
    click_at(&mut f.app, row, now);
    click_at(
        &mut f.app,
        on_track(list, 0),
        now + Duration::from_millis(50),
    );
    up(&mut f.app, on_track(list, 0));
    click_at(&mut f.app, row, now + Duration::from_millis(100));
    assert_eq!(
        f.app.focus(),
        Focus::List,
        "no double click opened the task"
    );
}

#[test]
fn without_a_scrollbar_the_last_column_still_moves_the_focus() {
    let mut f = Fixture::standard().with_size(WIDE.0, WIDE.1).build();
    f.screen();
    assert!(f.app.frame_map().scrollbar(ScrollPanel::List).is_none());
    f.focus(Focus::Sidebar);
    let area = f.app.frame_map().list.as_ref().expect("a list").rows.area;
    click(&mut f.app, (area.right() - 1, area.y + 2));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn dragging_the_list_near_the_end_asks_for_the_next_page() {
    let mut f = Fixture::standard()
        .with_size(WIDE.0, WIDE.1)
        .with_done(CompletedFilter::All)
        .build();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.extend((0..30).map(|n| task(&format!("filler {n:02}"), f.nudo, None, None)));
    set_tasks(&mut f.app, tasks);
    set_older(&mut f.app, older(40, &[(f.nudo, 40)]));
    f.press(KeyCode::Home);
    f.screen();
    let list = bar(&f.app, ScrollPanel::List);
    down(&mut f.app, on_track(list, 0));
    let mut asked = false;
    for _ in 0..3 {
        if drag(&mut f.app, on_track(list, 40)) == Some(Effect::Reload) {
            asked = true;
            break;
        }
        f.screen();
    }
    assert!(asked, "the rows on screen got near the end");
    assert_eq!(f.app.list().selected(), 0);
}

/// The help open in a window too short for it.
fn open_help(size: (u16, u16)) -> Fixture {
    let mut f = Fixture::standard().with_size(size.0, size.1).build();
    f.press(KeyCode::Char('?'));
    f.screen();
    f
}

fn help_offset(app: &App) -> usize {
    app.frame_map()
        .help_scroll()
        .expect("the help is drawn")
        .offset
}

#[test]
fn dragging_the_help_scrollbar_scrolls_it_and_keeps_it_open() {
    let mut f = open_help((100, 16));
    let help = bar(&f.app, ScrollPanel::Popup);
    let popup = f.app.frame_map().popup.as_ref().expect("a popup").area;
    assert_eq!(help.track.x, popup.right() - 1, "the popup's last column");
    assert_eq!(help_offset(&f.app), 0);
    let grab = help.thumb_len() - 1;

    assert_eq!(down(&mut f.app, on_track(help, grab)), None);
    assert!(f.app.dragging().is_some());
    assert_eq!(
        help_offset(&f.app),
        0,
        "a press on the thumb does not move it"
    );
    drag(&mut f.app, on_track(help, grab + 3));
    f.screen();
    assert_eq!(help_offset(&f.app), help.top_for(3));
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    up(&mut f.app, on_track(help, grab + 3));
    assert_eq!(f.app.dragging(), None);
    assert!(matches!(f.app.modal(), Modal::Help(_)));
}

#[test]
fn a_press_on_the_help_track_off_the_thumb_jumps_there() {
    let mut f = open_help((100, 16));
    let help = bar(&f.app, ScrollPanel::Popup);
    let row = usize::from(help.track.height) - 1;
    down(&mut f.app, on_track(help, row));
    f.screen();
    assert!(help_offset(&f.app) > 0);
    assert_eq!(
        help_offset(&f.app),
        f.app.frame_map().help_scroll().unwrap().last,
        "the bottom of the track is the end"
    );
    assert!(matches!(f.app.modal(), Modal::Help(_)));
}

#[test]
fn a_help_that_fits_has_no_scrollbar() {
    let f = open_help((120, 60));
    assert!(f.app.frame_map().scrollbar(ScrollPanel::Popup).is_none());
}

#[test]
fn a_press_in_the_help_that_is_not_on_the_track_still_does_nothing() {
    let mut f = open_help((100, 16));
    let popup = f.app.frame_map().popup.as_ref().expect("a popup").area;
    down(&mut f.app, (popup.x + 2, popup.y + 2));
    assert_eq!(f.app.dragging(), None);
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    down(&mut f.app, (popup.x.saturating_sub(1), popup.y));
    assert!(matches!(f.app.modal(), Modal::None));
}

#[test]
fn a_pointer_move_lets_go_of_the_help_scrollbar() {
    let mut f = open_help((100, 16));
    let help = bar(&f.app, ScrollPanel::Popup);
    down(&mut f.app, on_track(help, 0));
    f.app.handle_mouse(
        mouse(MouseEventKind::Moved, on_track(help, 5)),
        Instant::now(),
    );
    assert_eq!(f.app.dragging(), None);
    drag(&mut f.app, on_track(help, 5));
    assert_eq!(help_offset(&f.app), 0);
}
