//! Several details beside the list: one more for each step down the tree, while they fit.

use std::collections::HashMap;

use super::nesting::{TREE, edit, nested, with_tree};
use super::screens::{assert_screen, standard};
use super::*;
use crate::tui::app::frame_map::{DetailButton, Maximize, ScrollPanel};
use crate::tui::app::{AddPlace, DetailItem, Modal};
use crate::tui::shared::theme::Theme;
use nudo_core::config::{Background, Density};
use ratatui::crossterm::event::{KeyEvent, KeyModifiers};
use ratatui::style::Color;

pub(super) type Ids = HashMap<&'static str, TaskId>;

/// `release` open with the keys on it, in a terminal `width` columns wide without the
/// sidebar.
pub(super) fn open_release(width: u16) -> (Fixture, Ids) {
    let (mut f, ids) = nested(TREE);
    f.app.set_sidebar(false);
    f.resize(width, 40);
    select(&mut f.app, ids["release"]);
    press(&mut f, KeyCode::Right);
    (f, ids)
}

/// A key and the frame after it, as the event loop does.
pub(super) fn press(f: &mut Fixture, code: KeyCode) {
    f.press(code);
    f.screen();
}

/// Highlights `title` in the open task, as the arrows would, and opens it.
pub(super) fn down_to(f: &mut Fixture, ids: &Ids, title: &str) {
    f.app.choose_item(Some(DetailItem::Subtask(ids[title])));
    press(f, KeyCode::Right);
    assert_eq!(open(f), Some(title));
}

pub(super) fn open(f: &Fixture) -> Option<&str> {
    f.app.open_task().map(|t| t.title.as_str())
}

pub(super) fn highlighted(f: &Fixture) -> Option<&str> {
    f.app.detail_subtask().map(|t| t.title.as_str())
}

/// The tasks of the panels of the last frame, left to right.
pub(super) fn drawn(f: &Fixture) -> Vec<&str> {
    let details = f.app.frame_map().details.iter();
    details
        .map(|drawn| f.app.task(drawn.task).unwrap().title.as_str())
        .collect()
}

/// The tasks of the panels, on screen or not.
fn panels(f: &Fixture) -> Vec<&str> {
    let path = f.app.detail().path();
    path.map(|id| f.app.task(id).map_or("gone", |t| t.title.as_str()))
        .collect()
}

#[test]
fn going_down_four_levels_with_room_for_three_columns_shows_the_last_three() {
    let (mut f, ids) = open_release(140);
    assert_eq!(drawn(&f), ["release"]);
    let way = ["release", "docs", "guide", "chapter", "section"];
    for at in 1..way.len() {
        down_to(&mut f, &ids, way[at]);
        assert_eq!(drawn(&f), way[at.saturating_sub(2)..=at]);
        assert_eq!(f.app.frame_map().list.is_some(), at < 2, "{at}");
    }
    for at in (1..way.len()).rev() {
        press(&mut f, KeyCode::Left);
        let above = at - 1;
        assert_eq!(
            (open(&f), highlighted(&f)),
            (Some(way[above]), Some(way[at]))
        );
        assert_eq!(drawn(&f), way[above.saturating_sub(2)..=above]);
        assert_eq!(f.app.focus(), Focus::Detail);
    }
    press(&mut f, KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(drawn(&f), ["release"]);
}

#[test]
fn right_on_the_task_open_beside_only_moves_the_keys_to_it() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    f.app.set_detail_scroll(3);
    f.app.focus_panel(ids["docs"]);
    assert_eq!(panels(&f), ["release", "docs", "guide"]);

    // With its subtask highlighted.
    f.app.highlight_subtask(Some(ids["guide"]));
    press(&mut f, KeyCode::Right);
    assert_eq!(open(&f), Some("guide"));
    assert_eq!(drawn(&f), ["release", "docs", "guide"]);
    assert_eq!(selected_title(&f.app).as_deref(), Some("guide"));

    // And with nothing highlighted.
    f.app.focus_panel(ids["release"]);
    f.app.highlight_subtask(None);
    press(&mut f, KeyCode::Right);
    assert_eq!(open(&f), Some("docs"));
    assert_eq!(panels(&f), ["release", "docs", "guide"]);
}

#[test]
fn left_from_a_panel_in_the_middle_closes_it_and_those_on_its_right() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    f.app.focus_panel(ids["docs"]);
    f.screen();
    press(&mut f, KeyCode::Left);
    assert_eq!(panels(&f), ["release"]);
    assert_eq!((open(&f), highlighted(&f)), (Some("release"), Some("docs")));
}

#[test]
fn highlighting_another_subtask_closes_the_panels_on_the_right() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    f.app.focus_panel(ids["release"]);
    f.screen();
    f.app.highlight_subtask(None);
    // ↓ from nothing lands on `docs`, which is what is open beside it.
    press(&mut f, KeyCode::Down);
    assert_eq!(highlighted(&f), Some("docs"));
    assert_eq!(panels(&f), ["release", "docs", "guide"]);
    press(&mut f, KeyCode::Down);
    assert_eq!(highlighted(&f), Some("guide"));
    assert_eq!(panels(&f), ["release"]);
}

#[test]
fn moving_in_the_list_leaves_one_panel() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    f.app.focus_panel(ids["release"]);
    f.app.set_focus(Focus::List);
    f.screen();
    assert_eq!(panels(&f), ["release", "docs"]);
    // Onto a task that is on the way: it is opened alone all the same.
    press(&mut f, KeyCode::Down);
    assert_eq!(selected_title(&f.app).as_deref(), Some("docs"));
    assert_eq!(panels(&f), ["docs"]);
}

#[test]
fn a_reload_that_changes_nothing_keeps_every_panel() {
    let (mut f, ids) = open_release(185);
    // `chapter` and `section` are too deep for a row: they are open alone.
    down_to(&mut f, &ids, "guide");
    down_to(&mut f, &ids, "chapter");
    down_to(&mut f, &ids, "section");
    let reload = |f: &mut Fixture| {
        let tasks = f.app.data().tasks().to_vec();
        set_tasks(&mut f.app, tasks);
        f.screen();
    };
    reload(&mut f);
    assert_eq!(panels(&f), ["release", "guide", "chapter", "section"]);
    assert_eq!(open(&f), Some("section"));
    f.app.focus_panel(ids["chapter"]);
    reload(&mut f);
    assert_eq!(panels(&f), ["release", "guide", "chapter", "section"]);
    assert_eq!(open(&f), Some("chapter"));
}

#[test]
fn narrowing_the_terminal_keeps_the_panel_with_the_keys_and_widening_brings_the_rest() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    f.app.focus_panel(ids["docs"]);
    for (width, shown) in [
        (185, &["release", "docs", "guide"][..]),
        (140, &["release", "docs", "guide"]),
        (100, &["docs", "guide"]),
        (60, &["docs"]),
        (185, &["release", "docs", "guide"]),
    ] {
        f.resize(width, 40);
        f.screen();
        assert_eq!(drawn(&f), shown, "{width}");
    }
    assert_eq!(open(&f), Some("docs"));
}

#[test]
fn coming_from_the_list_keeps_the_whole_way() {
    let (mut f, ids) = open_release(140);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    f.app.set_focus(Focus::List);
    press(&mut f, KeyCode::Right);
    assert_eq!(panels(&f), ["release", "docs", "guide"]);
}

#[test]
fn the_draft_of_a_subtask_is_only_in_the_panel_with_the_keys() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    press(&mut f, KeyCode::Char('a'));
    type_text(&mut f.app, "brand new");
    let screen = f.screen();
    assert_eq!(screen.matches("brand new").count(), 1, "{screen}");
}

#[test]
fn two_and_three_details_beside_the_list() {
    let (mut f, ids) = with_tree(standard(140, 30), TREE);
    f.app.set_sidebar(false);
    select(&mut f.app, ids["release"]);
    press(&mut f, KeyCode::Right);
    down_to(&mut f, &ids, "docs");
    assert_screen(
        "panels_two",
        "two details, the subtask open on the right drawn as selected in the one without the keys",
        &mut f,
    );
    f.resize(185, 30);
    f.screen();
    down_to(&mut f, &ids, "guide");
    assert_screen("panels_three", "three details", &mut f);
}

/// The cell of the row of `title` in the detail of `panel`.
fn row_in(f: &Fixture, panel: TaskId, title: TaskId) -> (u16, u16) {
    let drawn = f.app.frame_map().detail_of(panel).expect("on screen");
    let items = drawn.items.as_ref().unwrap();
    let line = (items.lines.iter())
        .position(|item| *item == Some(DetailItem::Subtask(title)))
        .expect("a row");
    (
        items.inner.x + 4,
        items.inner.y + u16::try_from(line).unwrap(),
    )
}

/// A cell of the title of the detail of `panel`.
fn title_of(f: &Fixture, panel: TaskId) -> (u16, u16) {
    let text = f.app.frame_map().text_of(panel).expect("on screen");
    (text.inner.x + 4, text.inner.y)
}

fn click_on(f: &mut Fixture, at: (u16, u16)) -> Option<Effect> {
    let effect = click(&mut f.app, at);
    f.screen();
    effect
}

/// `release`, `docs` and `guide`, each in its panel.
fn three() -> (Fixture, Ids) {
    let (mut f, ids) = open_release(185);
    // Tall enough for the notes and the comments under the subtasks.
    f.resize(185, 80);
    f.screen();
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    (f, ids)
}

const ALL: [&str; 3] = ["release", "docs", "guide"];

#[test]
fn a_click_on_another_panel_moves_the_keys_to_it_and_closes_nothing() {
    let (mut f, ids) = three();
    let at = title_of(&f, ids["release"]);
    click_on(&mut f, at);
    assert_eq!(open(&f), Some("release"));
    assert_eq!(selected_title(&f.app).as_deref(), Some("release"));
    assert_eq!(drawn(&f), ALL);
}

#[test]
fn a_click_on_another_subtask_closes_the_panels_on_the_right_and_a_comment_does_not() {
    let (mut f, ids) = three();
    let release = ids["release"];
    edit(&mut f.app, release, |t| {
        t.comments = vec![comment(t.id, "a remark", local_noon(TODAY))];
    });
    f.screen();
    let at = spot(&f.screen(), "a remark");
    click_on(&mut f, at);
    assert!(f.app.detail().comment().is_some());
    assert_eq!(drawn(&f), ALL);
    // The one open beside it.
    let at = row_in(&f, release, ids["docs"]);
    click_on(&mut f, at);
    assert_eq!(drawn(&f), ALL);
    let at = row_in(&f, release, ids["code"]);
    click_on(&mut f, at);
    assert_eq!(
        (drawn(&f), highlighted(&f)),
        (vec!["release"], Some("code"))
    );
}

#[test]
fn a_double_click_opens_the_subtask_of_the_first_click_though_the_panels_move() {
    let (mut f, ids) = three();
    let at = row_in(&f, ids["release"], ids["code"]);
    let now = Instant::now();
    click_at(&mut f.app, at, now);
    f.screen();
    // Alone, the detail no longer reaches the cell.
    let drawn_at = f.app.frame_map().details[0].area;
    assert!(!drawn_at.contains(at.into()), "{drawn_at:?} {at:?}");
    click_at(&mut f.app, at, now + Duration::from_millis(100));
    f.screen();
    assert_eq!(open(&f), Some("code"));
    assert_eq!(panels(&f), ["release", "code"]);
}

#[test]
fn the_wheel_scrolls_the_panel_under_it_without_the_keys() {
    let (mut f, ids) = three();
    let release = ids["release"];
    edit(&mut f.app, release, |t| t.notes_md = "word\n\n".repeat(90));
    f.screen();
    let at = title_of(&f, release);
    f.app
        .handle_mouse(mouse(MouseEventKind::ScrollDown, at), Instant::now());
    f.screen();
    assert_eq!(f.app.detail_scroll_of(release), Some(3));
    assert_eq!((open(&f), drawn(&f)), (Some("guide"), ALL.to_vec()));
}

#[test]
fn the_scrollbar_of_another_panel_is_dragged() {
    let (mut f, ids) = three();
    let release = ids["release"];
    edit(&mut f.app, release, |t| t.notes_md = "word\n\n".repeat(90));
    f.screen();
    let bar = f.app.frame_map().scrollbar(ScrollPanel::Detail(release));
    let track = bar.expect("a scrollbar").track;
    button_down(&mut f.app, (track.x, track.bottom() - 1));
    f.screen();
    assert_eq!(open(&f), Some("release"));
    assert!(f.app.detail_scroll_of(release) > Some(0));
    assert_eq!(drawn(&f), ALL);
    let kind = MouseEventKind::Drag(MouseButton::Left);
    f.app
        .handle_mouse(mouse(kind, (track.x, track.y)), Instant::now());
    f.screen();
    assert_eq!(f.app.detail_scroll_of(release), Some(0));
}

#[test]
fn text_of_another_panel_is_selected_without_closing_any() {
    let (mut f, ids) = three();
    let release = ids["release"];
    edit(&mut f.app, release, |t| t.notes_md = "copy this".into());
    f.screen();
    let (x, y) = spot(&f.screen(), "copy this");
    button_down(&mut f.app, (x, y));
    f.screen();
    for (kind, at) in [
        (MouseEventKind::Drag(MouseButton::Left), (x + 3, y)),
        (MouseEventKind::Up(MouseButton::Left), (x + 3, y)),
    ] {
        f.app.handle_mouse(mouse(kind, at), Instant::now());
        f.screen();
    }
    assert!(f.app.detail_selection(release).is_some());
    assert_eq!(f.app.take_clipboard().as_deref(), Some("copy"));
    assert_eq!(drawn(&f), ALL);
}

#[test]
fn a_pill_and_a_button_of_another_panel_act_on_its_task() {
    let (mut f, ids) = three();
    let (release, nudo) = (ids["release"], f.nudo);
    edit(&mut f.app, release, |t| {
        t.labels = vec![label("urgent", "#ff0000", nudo)];
        t.comments = vec![comment(t.id, "a remark", local_noon(TODAY))];
    });
    f.screen();
    let (pill, _) = f.app.frame_map().detail_of(release).unwrap().labels[0].clone();
    let press = mouse(MouseEventKind::Down(MouseButton::Left), (pill.x, pill.y));
    assert!(f.app.mouse_may_write(press));
    assert!(click_on(&mut f, (pill.x, pill.y)).is_some());
    assert_eq!(open(&f), Some("release"));

    f.app.focus_panel(ids["guide"]);
    f.screen();
    let buttons = &f.app.frame_map().detail_of(release).unwrap().buttons;
    let (add, _) = (buttons.iter())
        .find(|(_, b)| *b == DetailButton::Add)
        .copied()
        .expect("the button");
    click_on(&mut f, (add.x, add.y));
    assert!(
        matches!(f.app.modal(), Modal::Input(_)),
        "{:?}",
        f.app.modal()
    );
    assert_eq!(open(&f), Some("release"));
    assert_eq!(panels(&f), ALL);
}

#[test]
fn a_panel_in_the_middle_is_maximized_navigated_and_restored() {
    let (mut f, ids) = three();
    let docs = ids["docs"];
    let (area, _) = *(f.app.frame_map().maximize.iter())
        .find(|(_, button)| *button == Maximize::Detail(docs))
        .expect("its button");
    click_on(&mut f, (area.x, area.y));
    assert!(f.app.detail_maximized());
    assert_eq!((open(&f), drawn(&f)), (Some("docs"), vec!["docs"]));
    press(&mut f, KeyCode::Right);
    assert_eq!(drawn(&f), ["guide"]);
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Left);
    assert!(f.app.detail_maximized());
    assert_eq!(drawn(&f), ["release"]);
    down_to(&mut f, &ids, "docs");
    let (area, _) = f.app.frame_map().maximize[0];
    click_on(&mut f, (area.x, area.y));
    assert!(!f.app.detail_maximized());
    assert_eq!(drawn(&f), ["release", "docs"]);
}

/// Reloads without `titles`, as another client's delete leaves it.
pub(super) fn delete(f: &mut Fixture, ids: &Ids, titles: &[&str]) {
    let gone: Vec<TaskId> = titles.iter().map(|title| ids[title]).collect();
    let tasks = f
        .app
        .data()
        .tasks()
        .iter()
        .filter(|t| !gone.contains(&t.id));
    let tasks = tasks.cloned().collect();
    set_tasks(&mut f.app, tasks);
    f.screen();
}

/// Reloads with `title` moved under `parent`, as another client's move leaves it.
pub(super) fn move_under(f: &mut Fixture, ids: &Ids, title: &str, parent: &str) {
    let parent = ids[parent];
    edit(&mut f.app, ids[title], |t| t.parent_id = Some(parent));
    f.screen();
}

#[test]
fn a_panel_left_of_the_keys_goes_when_it_is_no_longer_above() {
    let (mut f, ids) = three();
    move_under(&mut f, &ids, "guide", "release");
    assert_eq!(panels(&f), ["release", "guide"]);
    assert_eq!(open(&f), Some("guide"));
}

#[test]
fn a_panel_right_of_the_keys_goes_when_deleted_or_moved_away() {
    let (mut f, ids) = three();
    f.app.focus_panel(ids["docs"]);
    delete(
        &mut f,
        &ids,
        &["guide", "chapter", "section", "sentence", "figures"],
    );
    assert_eq!(panels(&f), ["release", "docs"]);
    assert_eq!(open(&f), Some("docs"));

    let (mut f, ids) = three();
    f.app.focus_panel(ids["release"]);
    move_under(&mut f, &ids, "guide", "code");
    assert_eq!(panels(&f), ["release", "docs"]);
    assert_eq!(open(&f), Some("release"));
}

#[test]
fn the_panel_with_the_keys_deleted_gives_way_to_the_one_on_its_left() {
    let (mut f, ids) = three();
    f.app.focus_panel(ids["docs"]);
    let under = [
        "docs", "guide", "chapter", "section", "sentence", "figures", "index",
    ];
    delete(&mut f, &ids, &under);
    assert_eq!((panels(&f), open(&f)), (vec!["release"], Some("release")));
    assert_eq!(f.app.focus(), Focus::Detail);

    // The one on the left has no row in the list, and is on screen all the same.
    let (mut f, ids) = three();
    down_to(&mut f, &ids, "chapter");
    down_to(&mut f, &ids, "section");
    delete(&mut f, &ids, &["section", "sentence"]);
    assert_eq!(open(&f), Some("chapter"));
    assert_eq!(panels(&f), ["release", "docs", "guide", "chapter"]);
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn a_draft_is_dropped_with_its_panel_and_kept_with_another() {
    let (mut f, ids) = three();
    f.app.focus_panel(ids["docs"]);
    press(&mut f, KeyCode::Char('a'));
    type_text(&mut f.app, "brand new");
    delete(
        &mut f,
        &ids,
        &["guide", "chapter", "section", "sentence", "figures"],
    );
    assert!(
        matches!(f.app.modal(), Modal::Input(_)),
        "{:?}",
        f.app.modal()
    );
    assert_eq!(panels(&f), ["release", "docs"]);

    delete(&mut f, &ids, &["docs", "index"]);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(panels(&f), ["release"]);
}

#[test]
fn the_panels_ask_for_their_subtasks_one_at_a_time_the_one_with_the_keys_first() {
    let (mut f, ids) = three();
    let nudo = f.nudo;
    f.app.focus_panel(ids["docs"]);
    // Older completed tasks left on the server: any of them may be under an open task.
    set_older(&mut f.app, older(2, &[(nudo, 2)]));
    let came = |f: &mut Fixture, id: TaskId| {
        let tree = f.app.detail_tree(id).rows;
        let tasks = tree.into_iter().map(|row| row.task.clone()).collect();
        f.app.subtasks_ended(id, Ok(tasks));
    };
    assert_eq!(f.app.subtasks_wanted(), Some(ids["docs"]));
    came(&mut f, ids["docs"]);
    assert_eq!(f.app.subtasks_wanted(), Some(ids["release"]));
    // A failure is not asked again, and does not hold the others back.
    let down = crate::error::Error::Transport("down".into());
    f.app.subtasks_ended(ids["release"], Err(down));
    assert_eq!(f.app.subtasks_wanted(), Some(ids["guide"]));
    came(&mut f, ids["guide"]);
    assert_eq!(f.app.subtasks_wanted(), None);
}

#[test]
fn the_draft_of_a_sibling_is_only_in_the_panel_with_the_keys() {
    let (mut f, ids) = three();
    for (panel, parent) in [("docs", "docs"), ("guide", "guide")] {
        f.app.focus_panel(ids[panel]);
        let row = if panel == "docs" { "guide" } else { "chapter" };
        f.app.highlight_subtask(Some(ids[row]));
        press(&mut f, KeyCode::Char('a'));
        type_text(&mut f.app, "brand new");
        assert!(matches!(
            f.app.modal(),
            Modal::Input(input) if matches!(
                input.kind,
                InputKind::Add { parent: p, place: AddPlace::Detail(open), .. }
                    if p == Some(ids[parent]) && open == ids[panel]
            )
        ));
        let screen = f.screen();
        assert_eq!(screen.matches("brand new").count(), 1, "{screen}");
        press(&mut f, KeyCode::Esc);
    }
}

#[test]
fn a_subtask_added_from_a_panel_closes_those_on_its_right() {
    let (mut f, ids) = three();
    f.app.focus_panel(ids["docs"]);
    let added = task("brand new", f.nudo, None, Some(ids["docs"]));
    let id = added.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(added);
    set_tasks(&mut f.app, tasks);
    f.app.select_added(id);
    assert_eq!(panels(&f), ["release", "docs"]);
}

#[test]
fn a_moved_row_closes_the_panels_on_the_right_of_another_one() {
    let (mut f, ids) = three();
    f.app.focus_panel(ids["release"]);
    // The row open to the right keeps its panel.
    f.app.select_moved(ids["docs"]);
    assert_eq!(panels(&f), ALL);
    f.app.select_moved(ids["code"]);
    assert_eq!(panels(&f), ["release"]);
}

/// The titles-and-pills rows that have the selection's band in the panel of `task`, with
/// their text; each must have the bar, in the accent colour, just before the panel.
fn banded(f: &mut Fixture, task: TaskId) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(185, 80)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buf = terminal.backend().buffer();
    let theme = f.app.chrome().theme();
    let map = f.app.frame_map();
    let inner = (map.details.iter())
        .find(|drawn| drawn.task == task)
        .expect("a panel")
        .items
        .as_ref()
        .expect("its lines")
        .inner;
    (inner.top()..inner.bottom())
        .filter(|&y| buf[(inner.left(), y)].bg == theme.selection_bg())
        .map(|y| {
            let bar = &buf[(inner.left() - 1, y)];
            assert_eq!((bar.symbol(), bar.fg), ("▐", theme.accent()), "row {y}");
            (inner.left()..inner.right())
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
        })
        .collect()
}

fn latte() -> Theme {
    let loaded = crate::theme::load(None, crate::theme::Source::Name("catppuccin-latte")).unwrap();
    Theme::for_terminal(Theme::new(true, true), &loaded, Background::Terminal)
}

#[test]
fn a_panel_without_the_keys_bands_the_subtask_open_on_its_right() {
    for theme in [None, Some(latte())] {
        for density in [Density::Compact, Density::Comfortable] {
            let (mut f, ids) = three();
            if let Some(theme) = theme {
                f.app.set_theme(theme);
                assert_ne!(theme.selection_bg(), Color::Reset);
            }
            f.app.set_density(density);
            // A mark of the panel with the keys, on a row the first one shows too.
            f.app.highlight_subtask(Some(ids["chapter"]));
            f.update(Msg::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT)));
            assert_eq!(f.app.marked().len(), 2);
            let rows = banded(&mut f, ids["release"]);
            assert!(rows[0].contains("○ docs"), "{density:?}: {rows:#?}");
            assert!(!rows.iter().any(|r| r.contains("chapter")), "{rows:#?}");
        }
    }
}

#[test]
fn a_panel_bands_every_line_of_a_wrapped_title_of_the_third_level() {
    for density in [Density::Compact, Density::Comfortable] {
        let (mut f, ids) = open_release(185);
        f.resize(185, 80);
        let title = "chapter with a title long enough to need a second line in a panel that is \
                     narrow beside the list and the next one";
        edit(&mut f.app, ids["chapter"], |t| t.title = title.into());
        f.app.set_density(density);
        f.screen();
        f.app.highlight_subtask(Some(ids["chapter"]));
        press(&mut f, KeyCode::Right);
        let rows = banded(&mut f, ids["release"]);
        assert!(rows[0].contains("○ chapter with"), "{density:?}: {rows:#?}");
        assert!(rows.concat().contains("next one"), "{density:?}: {rows:#?}");
    }
}

#[test]
fn the_last_panel_with_the_keys_bands_the_subtask_open_on_its_right_from_the_list() {
    for marking in [false, true] {
        let (mut f, ids) = three();
        if marking {
            f.app.highlight_subtask(Some(ids["chapter"]));
            f.update(Msg::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT)));
        }
        f.screen();
        let area = f.app.frame_map().details[0].area;
        let screen = f.screen();
        let (y, x) = (screen.lines().enumerate())
            .find_map(|(y, line)| {
                let right: String = line.chars().skip(area.x.into()).collect();
                let at = right.find("release")?;
                Some((y, usize::from(area.x) + right[..at].chars().count()))
            })
            .expect("the title");
        let title = (u16::try_from(x).unwrap(), u16::try_from(y).unwrap());
        click(&mut f.app, title);
        assert_eq!(f.app.focus(), Focus::Detail);
        click(&mut f.app, (20, 60));
        assert_eq!(f.app.focus(), Focus::List);
        assert_eq!(drawn(&f), ALL);

        let rows = banded(&mut f, ids["release"]);
        assert!(
            rows.first().is_some_and(|r| r.contains("○ docs")),
            "{rows:#?}"
        );
        assert!(!rows.iter().any(|r| r.contains("chapter")), "{rows:#?}");
    }
}
