//! The tree under the open task in the detail, going down it to any depth and `←` back.

use std::collections::HashMap;

use nudo_core::config::Density;
use nudo_core::model::{Completion, NewTask};

use super::nesting::{TREE, edit, nested, with_tree};
use super::screens::{assert_screen, standard};
use super::*;
use crate::tui::shared::factory_layout::FactoryLayout;
use crate::tui::update::delete_question;

type Ids = HashMap<&'static str, TaskId>;

/// `release` open with the keys on it.
fn open_release() -> (Fixture, Ids) {
    let (mut f, ids) = nested(TREE);
    select(&mut f.app, ids["release"]);
    f.press(KeyCode::Right);
    (f, ids)
}

/// Highlights `title` in the open task and opens it.
fn down_to(f: &mut Fixture, ids: &Ids, title: &str) {
    f.app.highlight_subtask(Some(ids[title]));
    assert_eq!(highlighted(f), Some(title), "{title} is no row");
    f.press(KeyCode::Right);
    assert_eq!(open(f), Some(title));
}

fn open(f: &Fixture) -> Option<&str> {
    f.app.open_task().map(|t| t.title.as_str())
}

fn highlighted(f: &Fixture) -> Option<&str> {
    f.app.detail_subtask().map(|t| t.title.as_str())
}

/// The rows the arrows go through, from the first.
fn walked(f: &mut Fixture) -> Vec<String> {
    let mut rows = Vec::new();
    loop {
        f.press(KeyCode::Down);
        let Some(title) = highlighted(f).map(String::from) else {
            break;
        };
        if rows.last() == Some(&title) {
            break;
        }
        rows.push(title);
    }
    rows
}

fn delete(f: &mut Fixture, ids: &[TaskId]) {
    let tasks = f.app.data().tasks().iter().filter(|t| !ids.contains(&t.id));
    let tasks = tasks.cloned().collect();
    set_tasks(&mut f.app, tasks);
}

#[test]
fn the_tree_under_the_open_task_in_both_densities() {
    let (mut f, ids) = with_tree(standard(127, 40), TREE);
    select(&mut f.app, ids["release"]);
    f.press(KeyCode::Right);
    assert_screen(
        "detail_tree",
        "three levels under the open task, the third counting what is under it",
        &mut f,
    );
    f.app.set_density(Density::Comfortable);
    f.app.highlight_subtask(Some(ids["guide"]));
    assert_screen(
        "detail_tree_comfortable",
        "the same in the comfortable density, with a row of the second level highlighted",
        &mut f,
    );
}

#[test]
fn the_arrows_go_through_the_rows_of_three_levels() {
    let (mut f, _) = open_release();
    f.screen();
    assert_eq!(
        walked(&mut f),
        [
            "docs", "guide", "chapter", "figures", "index", "code", "parser", "tokens"
        ]
    );
}

#[test]
fn going_down_five_levels_and_back_leaves_each_as_it_was() {
    let (mut f, ids) = open_release();
    let way = ["release", "docs", "guide", "chapter", "section", "sentence"];
    for (at, title) in way.iter().enumerate().skip(1) {
        f.app.set_detail_scroll(at);
        down_to(&mut f, &ids, title);
        assert_eq!(f.app.focus(), Focus::Detail);
    }
    for (at, title) in way.iter().enumerate().rev().skip(1) {
        f.press(KeyCode::Left);
        assert_eq!(open(&f), Some(*title));
        assert_eq!(highlighted(&f), Some(way[at + 1]));
        assert_eq!(f.app.detail_scroll(), Some(at + 1));
        assert_eq!(f.app.focus(), Focus::Detail);
    }
    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn left_after_a_jump_of_two_levels_goes_back_the_jump() {
    let (mut f, ids) = open_release();
    down_to(&mut f, &ids, "chapter");
    f.press(KeyCode::Left);
    assert_eq!(
        (open(&f), highlighted(&f)),
        (Some("release"), Some("chapter"))
    );
}

#[test]
fn a_task_too_deep_for_a_row_is_opened_and_gone_back_to_alone() {
    let (mut f, ids) = open_release();
    down_to(&mut f, &ids, "guide");
    // Under `guide`, a row of the third level, so these two have none in the list.
    down_to(&mut f, &ids, "chapter");
    assert_eq!(selected_title(&f.app).as_deref(), Some("guide"));
    down_to(&mut f, &ids, "section");
    f.press(KeyCode::Left);
    assert_eq!(open(&f), Some("chapter"));
    assert_eq!(selected_title(&f.app).as_deref(), Some("guide"));
}

#[test]
fn left_skips_an_origin_that_is_no_longer_above() {
    let (mut f, ids) = open_release();
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    // `guide` moves from under `docs` to under `release`.
    let release = ids["release"];
    edit(&mut f.app, ids["guide"], |t| t.parent_id = Some(release));
    assert_eq!(open(&f), Some("guide"));
    f.press(KeyCode::Left);
    assert_eq!(open(&f), Some("release"));
}

/// What leaves `release` as the only one of its tree with a row, or none, and opens it.
type Alone = fn(&mut Fixture, &Ids);

/// The only task of the Today view.
fn alone_in_today(f: &mut Fixture, ids: &Ids) {
    for id in TREE.iter().map(|spec| ids[spec.0]) {
        let due = (id == ids["release"]).then(|| day(TODAY));
        edit(&mut f.app, id, |t| t.due_date = due);
    }
    f.app.set_view(View::Today);
    select(&mut f.app, ids["release"]);
    f.press(KeyCode::Right);
}

/// Followed from the view of another project.
fn alone_by_link(f: &mut Fixture, ids: &Ids) {
    f.app.set_view(View::Project(f.other));
    f.app.follow_link(ids["release"]);
}

#[test]
fn left_undoes_every_step_down_whatever_the_list_shows() {
    let search: Alone = |f, ids| {
        f.app.set_filter("release".into());
        found(&mut f.app, &["release"]);
        select(&mut f.app, ids["release"]);
        f.press(KeyCode::Right);
    };
    let factory: Alone = |f, ids| {
        for id in TREE.iter().skip(1).map(|spec| ids[spec.0]) {
            edit(&mut f.app, id, |t| t.stage = None);
        }
        f.app.set_factory_layout(FactoryLayout::List);
        f.press(KeyCode::Char('f'));
        assert!(f.app.list().factory());
        select(&mut f.app, ids["release"]);
        f.press(KeyCode::Right);
    };
    let filter: Alone = |f, ids| {
        let nudo = f.nudo;
        edit(&mut f.app, ids["release"], |t| {
            t.labels = vec![label("kept", "#00ff00", nudo)];
        });
        f.app.set_label_filter(&["kept".into()]);
        select(&mut f.app, ids["release"]);
        f.press(KeyCode::Right);
    };
    let cases = [
        ("today", alone_in_today as Alone),
        ("search", search),
        ("link", alone_by_link),
        ("factory", factory),
        ("label filter", filter),
    ];
    // One panel, and several.
    for width in [100, 185] {
        for (case, alone) in cases {
            let (mut f, ids) = nested(TREE);
            f.resize(width, 80);
            f.screen();
            alone(&mut f, &ids);
            f.screen();
            assert_eq!(open(&f), Some("release"), "{case} {width}");
            let way = ["release", "docs", "guide", "chapter", "section"];
            for title in &way[1..] {
                down_to(&mut f, &ids, title);
                f.screen();
            }
            for title in way[..4].iter().rev() {
                f.press(KeyCode::Left);
                f.screen();
                assert_eq!(f.app.focus(), Focus::Detail, "{case} {width}: {title}");
                assert_eq!(open(&f), Some(*title), "{case} {width}");
            }
            f.press(KeyCode::Left);
            assert_eq!(f.app.focus(), Focus::List, "{case} {width}");
        }
    }
}

#[test]
fn a_in_a_task_of_the_fifth_level_adds_a_subtask_to_it() {
    let (mut f, ids) = open_release();
    for title in ["guide", "chapter", "section", "sentence"] {
        down_to(&mut f, &ids, title);
    }
    f.press(KeyCode::Char('a'));
    let Modal::Input(input) = f.app.modal() else {
        panic!("no input: {:?}", f.app.modal());
    };
    let parent = Some(ids["sentence"]);
    assert!(matches!(input.kind, InputKind::Add { parent: p, .. } if p == parent));
}

#[test]
fn the_draft_goes_after_what_is_under_the_last_open_subtask() {
    let (mut f, _) = open_release();
    f.resize(127, 40);
    f.press(KeyCode::Char('a'));
    type_text(&mut f.app, "brand new");
    let screen = f.screen();
    let line = |text: &str| {
        let detail = |l: &str| l.chars().skip(60).collect::<String>().contains(text);
        screen
            .lines()
            .position(detail)
            .unwrap_or_else(|| panic!("no {text}:\n{screen}"))
    };
    assert!(line("tokens") < line("brand new"), "{screen}");
}

#[test]
fn a_task_deleted_elsewhere_gives_way_to_the_nearest_one_above_it() {
    let (mut f, ids) = open_release();
    for title in ["docs", "guide", "chapter", "section"] {
        down_to(&mut f, &ids, title);
    }
    // The open one goes with its parent: back to `guide`, as it was left.
    delete(&mut f, &[ids["chapter"], ids["section"], ids["sentence"]]);
    assert_eq!(open(&f), Some("guide"));
    assert_eq!(f.app.focus(), Focus::Detail);
    f.press(KeyCode::Left);
    assert_eq!(open(&f), Some("docs"));

    // One on the way goes: ← skips it.
    down_to(&mut f, &ids, "guide");
    let release = ids["release"];
    edit(&mut f.app, ids["guide"], |t| t.parent_id = Some(release));
    delete(&mut f, &[ids["docs"]]);
    f.press(KeyCode::Left);
    assert_eq!(open(&f), Some("release"));
}

#[test]
fn the_keys_act_among_the_siblings_of_a_row_of_the_third_level() {
    let (mut f, ids) = open_release();
    f.screen();
    f.app.highlight_subtask(Some(ids["chapter"]));
    f.update(Msg::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT)));
    assert_eq!(f.app.marked(), [ids["chapter"], ids["figures"]]);
    f.press(KeyCode::Esc);

    f.app.highlight_subtask(Some(ids["chapter"]));
    f.press(KeyCode::Char('j'));
    assert_eq!(highlighted(&f), Some("chapter"));
    assert_eq!(walked_from_top(&mut f)[2..4], ["figures", "chapter"]);
}

fn walked_from_top(f: &mut Fixture) -> Vec<String> {
    f.app.highlight_subtask(None);
    f.app.set_detail_scroll(0);
    f.screen();
    walked(f)
}

#[test]
fn completed_tasks_at_any_depth_come_with_the_subtree_and_go_with_it() {
    let (mut f, ids) = open_release();
    set_older(&mut f.app, older(1, &[(f.nudo, 1)]));
    assert_eq!(f.app.subtasks_wanted(), Some(ids["release"]));

    let loaded = |title| f.app.task(ids[title]).unwrap().clone();
    let (docs, guide) = (loaded("docs"), loaded("guide"));
    let mut old = task("done long ago", f.nudo, None, Some(ids["sentence"]));
    old.completed_at = Some(local_noon("2026-10-01"));
    let total = TREE.len() - 2;
    f.app
        .subtasks_ended(ids["release"], Ok(vec![docs.clone(), guide, old.clone()]));
    assert_eq!(f.app.detail_tree(ids["release"]).total, total + 1);
    assert_eq!(f.app.subtasks_wanted(), None);

    // A later answer replaces the whole subtree. A server without `descendants` gives
    // only the direct subtasks.
    f.app.subtasks_ended(ids["release"], Ok(vec![docs]));
    assert_eq!(f.app.detail_tree(ids["release"]).total, total);
    assert!(f.app.task(old.id).is_none());
}

#[test]
fn data_with_a_cycle_does_not_hang_the_detail() {
    let (mut f, ids) = open_release();
    let tokens = ids["tokens"];
    edit(&mut f.app, ids["release"], |t| t.parent_id = Some(tokens));
    f.app.open_unlisted(ids["release"]);
    assert_eq!(f.app.detail_tree(ids["release"]).total, TREE.len() - 2);
    f.screen();
    f.press(KeyCode::Left);
}

#[test]
fn a_double_click_opens_a_row_of_the_third_level_and_left_comes_back() {
    let (mut f, _) = open_release();
    f.resize(127, 40);
    let screen = f.screen();
    // In the detail, past the list, which has the same titles.
    let at = (screen.lines().enumerate()).find_map(|(row, line)| {
        let detail: String = line.chars().skip(60).collect();
        let column = detail[..detail.find("figures")?].chars().count();
        Some((
            u16::try_from(column + 60).unwrap(),
            u16::try_from(row).unwrap(),
        ))
    });
    let at = at.expect("the row of figures");
    let now = Instant::now();
    click_at(&mut f.app, at, now);
    click_at(&mut f.app, at, now);
    assert_eq!(open(&f), Some("figures"));
    f.press(KeyCode::Left);
    assert_eq!(
        (open(&f), highlighted(&f)),
        (Some("release"), Some("figures"))
    );
}

/// Against a real server, as two levels would not tell the whole subtree from the direct
/// subtasks.
#[test]
fn the_detail_and_the_delete_count_ask_for_the_whole_subtree() {
    let s = super::undo::server();
    let a = s.add("a");
    let mut above = a.id;
    let [_, c, _, e] = ["b", "c", "d", "e"].map(|title| {
        let task = NewTask {
            project_id: s.project.id,
            parent_id: Some(above),
            title: title.into(),
            ..Default::default()
        };
        above = s.client.add_task(&task).unwrap().id;
        above
    });
    // Completed long ago, so only the request for the subtasks brings it.
    let long_ago = Completion {
        completed_at: Some("2020-01-01T00:00:00Z".parse().unwrap()),
    };
    s.client.complete(c, Some(&long_ago)).unwrap();

    let mut app = super::undo::session(&s);
    app.handle_key(key(KeyCode::Char('3')));
    app.select_task(a.id);
    app.handle_key(key(KeyCode::Right));
    assert_eq!(app.subtasks_wanted(), Some(a.id));
    let subtasks = crate::tui::runtime::load::subtasks(&s.client, a.id).unwrap();
    assert_eq!(subtasks.len(), 4);
    app.subtasks_ended(a.id, Ok(subtasks));
    assert!(app.task(c).is_some() && app.task(e).is_some());

    let effect = app.handle_key(key(KeyCode::Delete)).expect("counted first");
    super::undo::run(&s, &mut app, |_| effect);
    assert_eq!(
        *app.modal(),
        Modal::Confirm(delete_question::task(a.id, "a".into(), 3, 1))
    );
}

/// The parent of the task being typed.
fn drafted_under(f: &Fixture) -> Option<TaskId> {
    match f.app.modal() {
        Modal::Input(input) => match input.kind {
            InputKind::Add { parent, .. } => parent,
            _ => panic!("not a new task: {:?}", input.kind),
        },
        other => panic!("no input: {other:?}"),
    }
}

/// `release` open, `title` highlighted and `brand new` typed after `a`.
fn typing_beside(title: &str) -> (Fixture, Ids) {
    let (mut f, ids) = open_release();
    f.resize(127, 40);
    f.app.highlight_subtask(Some(ids[title]));
    f.press(KeyCode::Char('a'));
    type_text(&mut f.app, "brand new");
    (f, ids)
}

/// The titles of `wanted` in the order the detail shows them.
fn shown_in_detail<'a>(f: &mut Fixture, wanted: &[&'a str]) -> Vec<&'a str> {
    let screen = f.screen();
    let detail: Vec<String> = (screen.lines())
        .map(|line| line.chars().skip(60).collect())
        .collect();
    let mut shown: Vec<(usize, &str)> = (wanted.iter())
        .map(|title| {
            let line = detail.iter().position(|l| l.contains(title));
            (
                line.unwrap_or_else(|| panic!("no {title}:\n{screen}")),
                *title,
            )
        })
        .collect();
    shown.sort_unstable();
    shown.into_iter().map(|(_, title)| title).collect()
}

#[test]
fn a_on_a_highlighted_row_adds_a_sibling_of_it_at_every_level() {
    for (highlighted, parent) in [("docs", "release"), ("guide", "docs"), ("chapter", "guide")] {
        let (f, ids) = typing_beside(highlighted);
        assert_eq!(drafted_under(&f), Some(ids[parent]), "{highlighted}");
    }
    let (mut f, ids) = open_release();
    f.press(KeyCode::Char('a'));
    assert_eq!(drafted_under(&f), Some(ids["release"]));
}

#[test]
fn the_draft_of_a_sibling_goes_after_the_last_open_one_and_what_is_under_it() {
    let (mut f, _) = typing_beside("chapter");
    let wanted = ["chapter", "figures", "brand new", "index"];
    assert_eq!(shown_in_detail(&mut f, &wanted), wanted);

    let (mut f, _) = typing_beside("docs");
    let wanted = ["tokens", "brand new"];
    assert_eq!(shown_in_detail(&mut f, &wanted), wanted);
}

#[test]
fn the_draft_of_a_sibling_goes_before_the_completed_ones() {
    let (mut f, ids) = open_release();
    f.resize(127, 40);
    edit(&mut f.app, ids["figures"], |task| {
        task.completed_at = Some(local_noon("2026-10-18"));
    });
    f.app.highlight_subtask(Some(ids["figures"]));
    f.press(KeyCode::Char('a'));
    type_text(&mut f.app, "brand new");
    let wanted = ["chapter", "brand new", "figures"];
    assert_eq!(shown_in_detail(&mut f, &wanted), wanted);
}

#[test]
fn the_draft_of_a_sibling_of_the_third_level_in_both_densities() {
    let (mut f, ids) = typing_beside("chapter");
    assert_screen(
        "detail_tree_draft",
        "a new sibling typed at the third level of the open task",
        &mut f,
    );
    f.app.set_density(Density::Comfortable);
    assert_screen(
        "detail_tree_draft_comfortable",
        "the same in the comfortable density",
        &mut f,
    );
    assert_eq!(drafted_under(&f), Some(ids["guide"]));
}

#[test]
fn a_click_on_a_deep_draft_moves_its_cursor() {
    let (mut f, _) = typing_beside("chapter");
    let screen = f.screen();
    let (y, x) = (screen.lines().enumerate())
        .find_map(|(y, l)| l.find("brand").map(|b| (y, l[..b].chars().count())))
        .unwrap();
    let at = (u16::try_from(x + 2).unwrap(), u16::try_from(y).unwrap());
    click(&mut f.app, at);
    let Modal::Input(input) = f.app.modal() else {
        panic!("no input: {:?}", f.app.modal());
    };
    assert_eq!(input.field.cursor(), 2);
}

#[test]
fn an_added_sibling_is_highlighted_and_the_next_one_goes_beside_it() {
    let (mut f, ids) = typing_beside("chapter");
    let effect = f.press(KeyCode::Enter);
    assert!(
        matches!(&effect, Some(Effect::Add { parent, .. }) if *parent == Some(ids["guide"])),
        "{effect:?}"
    );
    f.app.take_added().unwrap();
    let added = task("brand new", f.nudo, None, Some(ids["guide"]));
    let id = added.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(added);
    set_tasks(&mut f.app, tasks);
    f.app.select_added(id);
    assert_eq!(highlighted(&f), Some("brand new"));
    f.press(KeyCode::Char('a'));
    assert_eq!(drafted_under(&f), Some(ids["guide"]));
}

#[test]
fn a_failed_sibling_write_reopens_its_draft() {
    let (mut f, ids) = typing_beside("chapter");
    let effect = f.press(KeyCode::Enter).unwrap();
    let pending = crate::tui::runtime::write::begin(&mut f.app, &effect);
    let failed = Err(crate::error::Error::Invalid("no".into()));
    crate::tui::runtime::write::finish(&mut f.app, &pending, failed, true);
    assert_eq!(drafted_under(&f), Some(ids["guide"]));
    let wanted = ["figures", "brand new", "index"];
    assert_eq!(shown_in_detail(&mut f, &wanted), wanted);
}

#[test]
fn a_cancelled_sibling_leaves_the_highlight_and_no_text() {
    let (mut f, _) = typing_beside("chapter");
    f.press(KeyCode::Esc);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(highlighted(&f), Some("chapter"));
    f.press(KeyCode::Char('a'));
    let Modal::Input(input) = f.app.modal() else {
        panic!("no input: {:?}", f.app.modal());
    };
    assert_eq!(input.field.text(), "");
}

#[test]
fn a_reload_that_loses_the_highlighted_row_keeps_the_draft_beside_its_siblings() {
    // The highlighted row is deleted, or moved elsewhere: the parent is the same.
    let (mut f, ids) = typing_beside("chapter");
    delete(&mut f, &[ids["chapter"], ids["section"], ids["sentence"]]);
    assert_eq!(drafted_under(&f), Some(ids["guide"]));
    let wanted = ["figures", "brand new", "index"];
    assert_eq!(shown_in_detail(&mut f, &wanted), wanted);

    let (mut f, ids) = typing_beside("chapter");
    edit(&mut f.app, ids["chapter"], |t| {
        t.parent_id = Some(ids["code"]);
    });
    assert_eq!(drafted_under(&f), Some(ids["guide"]));
    let wanted = ["figures", "brand new", "index"];
    assert_eq!(shown_in_detail(&mut f, &wanted), wanted);
}

#[test]
fn a_parent_moved_too_deep_for_the_draft_has_it_among_the_direct_subtasks() {
    let (mut f, ids) = typing_beside("chapter");
    edit(&mut f.app, ids["guide"], |t| {
        t.parent_id = Some(ids["tokens"]);
    });
    assert_eq!(drafted_under(&f), Some(ids["guide"]));
    let wanted = ["tokens", "brand new"];
    assert_eq!(shown_in_detail(&mut f, &wanted), wanted);
}

#[test]
fn a_draft_whose_parent_leaves_the_open_task_is_dropped() {
    for gone in [true, false] {
        let (mut f, ids) = typing_beside("chapter");
        if gone {
            let under = ["guide", "chapter", "section", "sentence", "figures"];
            delete(&mut f, &under.map(|title| ids[title]));
        } else {
            edit(&mut f.app, ids["guide"], |t| {
                t.parent_id = Some(ids["other root"]);
            });
        }
        assert_eq!(*f.app.modal(), Modal::None, "deleted: {gone}");
        assert!(f.app.chrome().status().is_some_and(|s| s.error));
    }
}

/// `release` open with `docs` and `guide` completed long ago, so that only its subtree
/// brings them.
fn open_release_with_old_subtasks() -> (Fixture, Ids) {
    let (mut f, ids) = open_release();
    let loaded = |title| f.app.task(ids[title]).unwrap().clone();
    let (mut docs, mut guide) = (loaded("docs"), loaded("guide"));
    docs.completed_at = Some(local_noon("2026-06-01"));
    guide.completed_at = docs.completed_at;
    let under = ["docs", "guide", "chapter", "section", "sentence", "figures"];
    delete(&mut f, &under.map(|title| ids[title]));
    set_older(&mut f.app, older(2, &[(f.nudo, 2)]));
    f.app.subtasks_ended(ids["release"], Ok(vec![docs, guide]));
    (f, ids)
}

/// `a` beside `guide`, which the next subtree no longer brings.
fn lose_the_parent_of_a_draft(f: &mut Fixture, ids: &Ids) {
    f.app.highlight_subtask(Some(ids["guide"]));
    f.press(KeyCode::Char('a'));
    type_text(&mut f.app, "brand new");
    assert_eq!(drafted_under(f), Some(ids["docs"]));
    f.app.subtasks_ended(ids["release"], Ok(vec![]));
    assert_eq!(*f.app.modal(), Modal::None);
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn a_subtree_that_takes_the_parent_of_a_draft_drops_it() {
    let (mut f, ids) = open_release_with_old_subtasks();
    lose_the_parent_of_a_draft(&mut f, &ids);
    assert_eq!(open(&f), Some("release"));
}

#[test]
fn a_subtree_that_takes_the_task_a_draft_was_typed_in_drops_it() {
    let (mut f, ids) = open_release_with_old_subtasks();
    down_to(&mut f, &ids, "docs");
    lose_the_parent_of_a_draft(&mut f, &ids);
    assert_eq!(open(&f), Some("release"));
}

#[test]
fn a_deleted_open_task_gives_way_where_left_would_go_at_any_width() {
    let cases = [("today", alone_in_today as Alone), ("link", alone_by_link)];
    for width in [100, 185] {
        for (case, alone) in cases {
            let (mut f, ids) = nested(TREE);
            f.resize(width, 80);
            f.screen();
            alone(&mut f, &ids);
            for title in ["docs", "guide", "chapter"] {
                f.screen();
                down_to(&mut f, &ids, title);
            }
            f.screen();
            delete(&mut f, &["chapter", "section", "sentence"].map(|t| ids[t]));
            assert_eq!(open(&f), Some("guide"), "{case} {width}");
            assert_eq!(f.app.focus(), Focus::Detail, "{case} {width}");
        }
    }
}
