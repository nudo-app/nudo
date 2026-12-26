//! The factory view drawn as a board: when it is one, and how the keys and the mouse move
//! through its columns.

use std::collections::HashMap;

use nudo_core::model::StageId;
use ratatui::crossterm::event::KeyModifiers;

use super::nesting::{Spec, edit, with_tree};
use super::*;
use crate::tui::app::frame_map::{BoardDrawn, ScrollPanel};
use crate::tui::app::{SectionKey, board_columns};
use crate::tui::shared::factory_layout::FactoryLayout;

/// Three tasks open, two ready (one of them a subtask of a task in progress), two in
/// progress and one on review: four columns, and the one of the completed tasks.
const BOARD: &[Spec] = &[
    ("alpha", 0, None, Some(StageId::OPEN)),
    ("beta", 0, None, Some(StageId::OPEN)),
    ("gamma", 0, None, Some(StageId::OPEN)),
    ("delta", 0, None, Some(StageId::READY)),
    ("epsilon", 0, None, Some(StageId::IN_PROGRESS)),
    ("child", 1, None, Some(StageId::READY)),
    ("zeta", 0, None, Some(StageId::IN_PROGRESS)),
    ("eta", 0, None, Some(StageId::ON_REVIEW)),
];

type Ids = HashMap<&'static str, TaskId>;

/// The factory view of `spec` in a terminal of that size, as `layout` draws it.
fn factory_of(spec: &[Spec], (width, height): (u16, u16), layout: FactoryLayout) -> (Fixture, Ids) {
    let f = Fixture::standard().with_size(width, height).build();
    let (mut f, ids) = with_tree(f, spec);
    f.app.set_factory_layout(layout);
    f.app.set_factory(true);
    f.screen();
    (f, ids)
}

fn kanban(width: u16, height: u16) -> (Fixture, Ids) {
    factory_of(BOARD, (width, height), FactoryLayout::Kanban)
}

fn board(f: &Fixture) -> &BoardDrawn {
    f.app.frame_map().board.as_ref().expect("a board")
}

fn is_board(f: &mut Fixture) -> bool {
    f.screen();
    f.app.frame_map().board.is_some()
}

/// Presses `code` and draws the frame that follows.
fn step(f: &mut Fixture, code: KeyCode) {
    f.press(code);
    f.screen();
}

/// The title of the selected task, or `-` on a header.
fn selected(f: &Fixture) -> String {
    f.app
        .selected_task()
        .map_or_else(|| "-".to_owned(), |t| t.title.clone())
}

/// Where the title of `id` is on screen.
fn at(f: &Fixture, id: TaskId) -> (u16, u16) {
    let text = (f.app.frame_map().list_text().iter())
        .find(|t| t.text.task == id)
        .expect("the task is on screen");
    (text.text.inner.x, text.text.inner.y)
}

/// The index of the column on screen that shows the title of `id`.
fn column_of(f: &Fixture, id: TaskId) -> usize {
    let (x, y) = at(f, id);
    (board(f).columns.iter())
        .position(|c| c.rows.area.contains((x, y).into()))
        .expect("in a column")
}

fn wheel(f: &mut Fixture, at: (u16, u16)) {
    let event = mouse(MouseEventKind::ScrollDown, at);
    f.app.handle_mouse(event, Instant::now());
    f.screen();
}

/// Enough tasks in two columns to scroll them.
fn long() -> Vec<Spec> {
    let names = [
        "a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9", "b0", "b1", "b2", "b3", "b4",
        "b5", "b6", "b7", "b8", "b9",
    ];
    (names.iter())
        .map(|&name| {
            let stage = if name.starts_with('a') {
                StageId::OPEN
            } else {
                StageId::READY
            };
            (name, 0, None, Some(stage))
        })
        .collect()
}

#[test]
fn auto_is_a_board_from_120_columns_with_the_sidebar() {
    let (mut f, ids) = factory_of(BOARD, (119, 30), FactoryLayout::Auto);
    assert!(!is_board(&mut f));
    f.resize(120, 30);
    assert!(is_board(&mut f));

    f.resize(130, 30);
    f.screen();
    select(&mut f.app, ids["alpha"]);
    step(&mut f, KeyCode::Enter);
    assert!(f.app.detail().task().is_some());
    assert!(is_board(&mut f), "the open task is not counted");
    assert!(board(&f).width < 86);

    step(&mut f, KeyCode::Esc);
    f.app.set_sidebar(false);
    f.app.set_focus(Focus::Sidebar);
    f.resize(100, 30);
    assert!(
        is_board(&mut f),
        "a sidebar shown by the keys is not counted"
    );
    assert!(f.app.frame_map().sidebar.is_some(), "it is on screen");
}

#[test]
fn auto_is_a_board_from_87_columns_without_the_sidebar() {
    let (mut f, _) = factory_of(BOARD, (86, 30), FactoryLayout::Auto);
    f.app.set_sidebar(false);
    assert!(!is_board(&mut f));
    f.resize(87, 30);
    assert!(is_board(&mut f));
    assert_eq!(board(&f).columns.len(), 3);
}

#[test]
fn the_chosen_layout_holds_at_any_width() {
    let (mut f, _) = factory_of(BOARD, (200, 30), FactoryLayout::List);
    assert!(!is_board(&mut f));
    let (mut f, _) = factory_of(BOARD, (40, 30), FactoryLayout::Kanban);
    assert!(is_board(&mut f));
    assert_eq!(board(&f).columns.len(), 1);
    f.app.set_factory(false);
    assert!(!is_board(&mut f), "only the factory view has a board");
}

#[test]
fn the_arrows_move_inside_a_column_and_from_one_to_the_next() {
    let (mut f, ids) = kanban(160, 30);
    select(&mut f.app, ids["beta"]);
    f.screen();
    for (code, title) in [
        (KeyCode::Down, "gamma"),
        (KeyCode::Down, "gamma"),
        (KeyCode::Home, "-"),
        (KeyCode::End, "gamma"),
        (KeyCode::PageUp, "-"),
        (KeyCode::PageDown, "gamma"),
        (KeyCode::Up, "beta"),
        (KeyCode::Right, "child"),
        (KeyCode::Right, "zeta"),
        (KeyCode::Right, "eta"),
        (KeyCode::Left, "epsilon"),
    ] {
        step(&mut f, code);
        assert_eq!(selected(&f), title, "{code:?}");
        assert_eq!(f.app.focus(), Focus::List, "{code:?}");
    }
}

#[test]
fn left_and_right_past_the_board_go_where_they_do_without_one() {
    let (mut f, ids) = kanban(160, 30);
    select(&mut f.app, ids["alpha"]);
    step(&mut f, KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    step(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::List);
    for _ in 0..4 {
        step(&mut f, KeyCode::Right);
    }
    assert_eq!(f.app.focus(), Focus::List, "the column of completed tasks");
    step(&mut f, KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::List, "a header opens nothing");
    step(&mut f, KeyCode::Left);
    step(&mut f, KeyCode::Down);
    step(&mut f, KeyCode::Enter);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(ids["eta"]));
}

#[test]
fn a_click_selects_and_opens_in_any_column() {
    let (mut f, ids) = kanban(160, 30);
    assert_eq!(column_of(&f, ids["zeta"]), 2);
    let cell = at(&f, ids["zeta"]);
    click(&mut f.app, cell);
    f.screen();
    assert_eq!(selected(&f), "zeta");
    assert_eq!(f.app.open_task().map(|t| t.id), Some(ids["zeta"]));
}

#[test]
fn without_room_for_the_detail_a_double_click_opens_the_task() {
    let (mut f, ids) = kanban(90, 30);
    f.app.set_sidebar(false);
    f.screen();
    let cell = at(&f, ids["delta"]);
    let now = Instant::now();
    click_at(&mut f.app, cell, now);
    f.screen();
    assert_eq!(selected(&f), "delta");
    assert_eq!(f.app.focus(), Focus::List);
    click_at(&mut f.app, cell, now);
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn a_click_on_a_header_folds_its_column() {
    let (mut f, ids) = kanban(160, 30);
    let area = board(&f).columns[1].rows.area;
    click(&mut f.app, (area.x + 3, area.y));
    f.screen();
    assert!(
        !f.app
            .frame_map()
            .list_text()
            .iter()
            .any(|t| t.text.task == ids["delta"])
    );
    assert_eq!(board(&f).columns[1].rows.lines.len(), 1, "only the header");
    step(&mut f, KeyCode::Char(' '));
    assert!(
        f.app
            .frame_map()
            .list_text()
            .iter()
            .any(|t| t.text.task == ids["delta"])
    );
}

#[test]
fn the_wheel_and_the_scrollbar_move_only_their_column() {
    let spec = long();
    let (mut f, ids) = factory_of(&spec, (130, 16), FactoryLayout::Kanban);
    let first = at(&f, ids["a0"]);
    let second = board(&f).columns[1].rows.area;
    wheel(&mut f, (second.x + 3, second.y + 2));
    assert_eq!(at(&f, ids["a0"]), first, "the first column stays");
    assert!(
        !f.app
            .frame_map()
            .list_text()
            .iter()
            .any(|t| t.text.task == ids["b0"])
    );
    assert_eq!(selected(&f), "a0", "the selection stays");

    let key = board(&f).columns[1].key;
    let bar = (f.app.frame_map().scrollbar(ScrollPanel::Column(key))).expect("a bar");
    click(&mut f.app, (bar.track.x, bar.track.bottom() - 1));
    f.screen();
    assert!(
        f.app
            .frame_map()
            .list_text()
            .iter()
            .any(|t| t.text.task == ids["b9"])
    );
    assert_eq!(at(&f, ids["a0"]), first);
}

#[test]
fn the_column_with_the_selection_follows_it_again_after_a_key() {
    let spec = long();
    let (mut f, ids) = factory_of(&spec, (130, 16), FactoryLayout::Kanban);
    let column = board(&f).columns[0].rows.area;
    for _ in 0..4 {
        wheel(&mut f, (column.x + 3, column.y + 2));
    }
    assert!(
        !f.app
            .frame_map()
            .list_text()
            .iter()
            .any(|t| t.text.task == ids["a0"])
    );
    step(&mut f, KeyCode::Down);
    assert_eq!(selected(&f), "a1");
    at(&f, ids["a1"]);
}

#[test]
fn a_narrow_board_shows_a_window_with_arrows_that_lead_out_of_it() {
    let (mut f, _) = kanban(90, 30);
    f.app.set_sidebar(false);
    f.screen();
    assert_eq!(board(&f).columns.len(), 3);
    let [(right, _)] = board(&f).arrows[..] else {
        panic!("only the arrow to the right: {:?}", board(&f).arrows);
    };
    assert!(f.screen().contains('›'));
    click(&mut f.app, (right.x + 1, right.y));
    f.screen();
    assert_eq!(selected(&f), "eta", "the first task of the hidden column");
    assert_eq!(board(&f).scroll.first, 1);
    let left = board(&f).arrows[0].0;
    assert!(f.screen().contains('‹'));
    click(&mut f.app, (left.x, left.y));
    f.screen();
    assert_eq!(selected(&f), "alpha");
    assert_eq!(board(&f).scroll.first, 0);
}

#[test]
fn a_board_narrowed_by_the_open_task_keeps_its_column_in_sight() {
    let (mut f, ids) = kanban(160, 30);
    let cell = at(&f, ids["eta"]);
    click(&mut f.app, cell);
    f.screen();
    assert_eq!(f.app.open_task().map(|t| t.id), Some(ids["eta"]));
    assert!(board(&f).columns.len() < 4);
    at(&f, ids["eta"]);
}

#[test]
fn a_marked_range_stays_in_its_column() {
    let (mut f, ids) = kanban(160, 30);
    select(&mut f.app, ids["beta"]);
    let shift = |code| Msg::Key(KeyEvent::new(code, KeyModifiers::SHIFT));
    for _ in 0..4 {
        f.update(shift(KeyCode::Down));
    }
    assert_eq!(f.app.marked().len(), 2);
    f.screen();
    let mut far = mouse(MouseEventKind::Down(MouseButton::Left), at(&f, ids["zeta"]));
    far.modifiers = KeyModifiers::SHIFT;
    f.app.handle_mouse(far, Instant::now());
    assert_eq!(
        f.app.marked().len(),
        2,
        "a task of another column does not fit"
    );
}

#[test]
fn a_title_is_edited_in_its_card_at_the_least_width() {
    let (mut f, ids) = kanban(58, 30);
    f.app.set_sidebar(false);
    select(&mut f.app, ids["delta"]);
    f.screen();
    assert_eq!(board(&f).columns[0].rows.area.width, 28);
    step(&mut f, KeyCode::Char('e'));
    for c in " and more".chars() {
        f.press(KeyCode::Char(c));
    }
    let screen = f.screen();
    let cursor = f.app.frame_map().text_cursor.expect("a cursor");
    let column = (board(&f).columns.iter())
        .find(|c| c.rows.area.contains(cursor))
        .expect("the cursor is in a column");
    assert!(matches!(column.key, SectionKey::Stage(_, StageId::READY)));
    assert!(screen.contains("delta and more"), "{screen}");
}

#[test]
fn the_selection_goes_with_a_task_that_changes_stage() {
    let (mut f, ids) = kanban(90, 30);
    f.app.set_sidebar(false);
    select(&mut f.app, ids["alpha"]);
    f.screen();
    edit(&mut f.app, ids["alpha"], |t| {
        t.stage = Some(StageId::ON_REVIEW);
    });
    f.screen();
    assert_eq!(selected(&f), "alpha");
    at(&f, ids["alpha"]);
    assert_eq!(board(&f).scroll.first, 1);
}

#[test]
fn a_subtask_in_another_stage_than_its_parent_is_a_card_of_its_own() {
    let (f, ids) = kanban(160, 30);
    assert_eq!(column_of(&f, ids["child"]), 1);
    assert_eq!(column_of(&f, ids["epsilon"]), 2);
    assert_eq!(
        at(&f, ids["child"]).0 - board(&f).columns[1].rows.area.x,
        at(&f, ids["delta"]).0 - board(&f).columns[1].rows.area.x,
        "not indented"
    );
}

#[test]
fn the_label_filter_takes_away_the_columns_it_empties() {
    let (mut f, ids) = kanban(160, 30);
    let nudo = f.nudo;
    edit(&mut f.app, ids["delta"], |t| {
        t.labels = vec![label("kept", "#00ff00", nudo)];
    });
    f.app.set_label_filter(&["kept".into()]);
    f.screen();
    let sections = board_columns(f.app.rows()).len();
    assert_eq!(
        sections, 2,
        "the column of delta and the one of completed tasks"
    );
    assert_eq!(board(&f).columns.len(), sections);
}

#[test]
fn another_view_starts_the_board_from_its_first_column_and_line() {
    let spec = long();
    let (mut f, _) = factory_of(&spec, (130, 16), FactoryLayout::Kanban);
    let column = board(&f).columns[1].rows.area;
    wheel(&mut f, (column.x + 3, column.y + 2));
    assert!(board(&f).scroll.tops.values().any(|top| *top > 0));
    let (nudo, other) = (f.nudo, f.other);
    f.app.set_view(View::Project(other));
    f.app.set_view(View::Project(nudo));
    f.screen();
    assert!(board(&f).scroll.tops.values().all(|top| *top == 0));
}

/// Whether a line runs down the right of the last column, the frame apart.
fn closed(f: &mut Fixture) -> bool {
    let screen = f.screen();
    let drawn = board(f);
    let (first, last) = (&drawn.columns[0], drawn.columns.last().expect("a column"));
    let area = last.rows.area;
    if area.right() >= first.rows.area.x + drawn.width {
        return false;
    }
    let lines: Vec<&str> = screen.lines().collect();
    let line_at = |y: u16| lines[usize::from(y)].chars().nth(usize::from(area.right()));
    let rows = (area.top()..area.bottom()).filter(|&y| line_at(y) == Some('│'));
    let count = rows.count();
    assert!(
        count == 0 || count == usize::from(area.height),
        "a whole line or none: {screen}"
    );
    count > 0
}

fn scrolls(f: &Fixture, column: usize) -> bool {
    let key = board(f).columns[column].key;
    (f.app.frame_map().scrollbar(ScrollPanel::Column(key))).is_some()
}

/// Resizes to each width and says whether the line is there as `cases` expects.
fn assert_closed(f: &mut Fixture, height: u16, cases: &[(u16, bool)], what: &str) {
    for &(width, expected) in cases {
        f.resize(width, height);
        assert_eq!(closed(f), expected, "{what} at {width}");
    }
}

/// Checks a board of an open column and the completed one, where the tasks of `spec`
/// named `b…` go, with and without the sidebar and with the detail open beside it.
fn assert_two_columns_close(spec: &[Spec], height: u16, scrolling: bool) {
    let (mut f, ids) = factory_of(spec, (123, height), FactoryLayout::Kanban);
    f.show_done(CompletedFilter::Today);
    for (name, id) in &ids {
        if name.starts_with('b') {
            edit(&mut f.app, *id, |t| {
                t.completed_at = Some(local_noon(TODAY));
                t.completed_from = Some(StageId::IN_PROGRESS);
            });
        }
    }
    f.screen();
    assert_eq!(board(&f).columns.len(), 2);
    assert_eq!((scrolls(&f, 0), scrolls(&f, 1)), (scrolling, scrolling));

    let cases = [(123, false), (124, false), (125, true), (160, true)];
    assert_closed(&mut f, height, &cases, "with the sidebar");

    f.resize(198, height);
    f.screen();
    select(&mut f.app, ids[spec[0].0]);
    step(&mut f, KeyCode::Enter);
    assert!(f.app.detail().task().is_some());
    let cases = [(198, false), (200, true)];
    assert_closed(&mut f, height, &cases, "with the detail");
    step(&mut f, KeyCode::Esc);

    f.app.set_sidebar(false);
    f.app.set_focus(Focus::List);
    let cases = [(90, false), (91, false), (92, true), (160, true)];
    assert_closed(&mut f, height, &cases, "without the sidebar");
}

#[test]
fn a_line_closes_the_last_column_when_room_is_left_beside_it() {
    let two: &[Spec] = &[
        ("alpha", 0, None, Some(StageId::OPEN)),
        ("beta", 0, None, Some(StageId::READY)),
    ];
    assert_two_columns_close(two, 30, false);
    // Ten tasks in each column: both have a scrollbar.
    assert_two_columns_close(&long(), 12, true);

    let (mut f, _) = factory_of(&two[..1], (46, 30), FactoryLayout::Kanban);
    f.show_done(CompletedFilter::Hidden);
    f.app.set_sidebar(false);
    let cases = [(46, false), (47, true)];
    assert_closed(&mut f, 30, &cases, "a single column");
    assert_eq!(board(&f).columns.len(), 1);
}
