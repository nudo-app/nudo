//! Subtasks at any depth in the list: three levels of rows, and what is deeper counted on
//! the marker of the third.

use std::collections::HashMap;

use nudo_core::config::Density;
use nudo_core::model::StageId;
use uuid::Uuid;

use super::screens::{assert_screen, standard};
use super::*;
use crate::tui::app::Subtasks;

/// A task of the tree: its title, its depth, its due date and its stage.
pub(super) type Spec = (&'static str, usize, Option<&'static str>, Option<StageId>);

const OVERDUE: Option<&str> = Some("2026-10-10");

/// Six levels, a second branch and a second root.
pub(super) const TREE: &[Spec] = &[
    ("release", 0, None, Some(StageId::OPEN)),
    ("docs", 1, None, Some(StageId::OPEN)),
    ("guide", 2, None, Some(StageId::OPEN)),
    ("chapter", 3, OVERDUE, Some(StageId::OPEN)),
    ("section", 4, Some(TODAY), Some(StageId::NEEDS_INPUT)),
    ("sentence", 5, Some("2026-10-30"), Some(StageId::OPEN)),
    ("figures", 3, None, Some(StageId::OPEN)),
    ("index", 2, Some(TODAY), None),
    ("code", 1, None, None),
    ("parser", 2, None, None),
    ("tokens", 3, None, None),
    ("other root", 0, Some("2026-10-24"), Some(StageId::OPEN)),
];

/// The tasks of `spec`, in `project`, each under the last one above it.
fn tree(project: ProjectId, spec: &[Spec]) -> Vec<Task> {
    let mut path: Vec<TaskId> = Vec::new();
    spec.iter()
        .enumerate()
        .map(|(i, &(title, depth, due, stage))| {
            path.truncate(depth);
            let mut new = task(title, project, due, path.last().copied());
            // Pinned: the detail shows it.
            new.id = TaskId::from_uuid(Uuid::from_u128(0x100 + i as u128));
            new.stage = stage;
            new.position = f64::from(u32::try_from(i).unwrap());
            path.push(new.id);
            new
        })
        .collect()
}

/// The fixture with `spec` as the tasks of `nudo`, shown alone, and their ids by title.
pub(super) fn nested(spec: &[Spec]) -> (Fixture, HashMap<&'static str, TaskId>) {
    with_tree(fixture(), spec)
}

pub(super) fn with_tree(mut f: Fixture, spec: &[Spec]) -> (Fixture, HashMap<&'static str, TaskId>) {
    let mut tasks = tree(f.nudo, spec);
    // The detail shows the creation date, which must not be the day the tests run.
    for task in &mut tasks {
        task.created_at = super::fixture::local_noon("2026-12-24");
        task.updated_at = task.created_at;
    }
    let ids = (spec.iter().zip(&tasks))
        .map(|(spec, task)| (spec.0, task.id))
        .collect();
    set_tasks(&mut f.app, tasks);
    (f, ids)
}

pub(super) fn edit(app: &mut App, id: TaskId, edit: impl FnOnce(&mut Task)) {
    let mut tasks = app.data().tasks().to_vec();
    edit(tasks.iter_mut().find(|t| t.id == id).unwrap());
    set_tasks(app, tasks);
}

/// The task rows as text: the title indented by depth, with the marker of its subtasks.
fn shown(app: &App) -> Vec<String> {
    app.rows()
        .iter()
        .filter_map(|row| match row {
            Row::Task {
                id,
                depth,
                subtasks,
            } => {
                let marker = match subtasks {
                    Subtasks::None => String::new(),
                    Subtasks::Shown => " ⏶".into(),
                    Subtasks::Folded => " ⏷".into(),
                    Subtasks::Below {
                        open,
                        overdue,
                        waiting,
                    } => format!(
                        " +{open}{}{}",
                        if *waiting { "⁇" } else { "" },
                        if *overdue { "!" } else { "" }
                    ),
                };
                let indent = "  ".repeat((*depth).into());
                Some(format!("{indent}{}{marker}", app.task(*id).unwrap().title))
            }
            Row::Section { .. } => None,
        })
        .collect()
}

#[test]
fn three_levels_show_and_the_third_counts_what_is_under_it() {
    let (f, _) = nested(TREE);
    assert_eq!(
        shown(&f.app),
        [
            "other root",
            "release ⏶",
            "  docs ⏶",
            "    guide +4⁇!",
            "    index",
            "  code ⏶",
            "    parser +1",
        ]
    );
}

/// Whether every task of `expected` is a row, under a folded row or stood for by a row, the
/// markers count the open ones stood for, and the sections count them all.
fn assert_nothing_is_lost(app: &App, expected: &[TaskId]) {
    let row_of = |id: TaskId| {
        app.rows().iter().find_map(|row| match row {
            Row::Task {
                id: t, subtasks, ..
            } if *t == id => Some(*subtasks),
            _ => None,
        })
    };
    let under_a_folded_row = |id: TaskId| {
        std::iter::successors(app.task(id).unwrap().parent_id, |p| {
            app.task(*p).unwrap().parent_id
        })
        .any(|p| row_of(p) == Some(Subtasks::Folded))
    };
    let mut counted: HashMap<TaskId, usize> = HashMap::new();
    for &id in expected {
        let title = &app.task(id).unwrap().title;
        if row_of(id).is_some() || under_a_folded_row(id) {
            continue;
        }
        let row = app.list().below(id);
        let row = row.unwrap_or_else(|| panic!("{title} is lost: {:?}", shown(app)));
        assert!(row_of(row).is_some(), "{title} is stood for by no row");
        if !app.task(id).unwrap().is_completed() {
            *counted.entry(row).or_default() += 1;
        }
    }
    for row in app.rows() {
        if let Row::Task {
            id,
            subtasks: Subtasks::Below { open, .. },
            ..
        } = row
        {
            assert_eq!(counted.remove(id), Some(*open), "{:?}", shown(app));
        }
    }
    assert!(counted.is_empty(), "rows with no marker: {counted:?}");
    let listed: usize = sections(app).iter().map(|(_, count)| count).sum();
    if !sections(app).is_empty() {
        assert_eq!(listed, expected.len(), "the sections count every task");
    }
}

#[test]
fn every_task_a_view_shows_is_a_row_folded_away_or_counted() {
    let (mut f, ids) = nested(TREE);
    let all: Vec<TaskId> = ids.values().copied().collect();
    let due = |app: &App, pick: fn(NaiveDate) -> bool| {
        let due = |id: &TaskId| app.task(*id).unwrap().due_date.is_some_and(pick);
        all.iter().copied().filter(due).collect::<Vec<_>>()
    };

    for view in [View::Project(f.nudo), View::All] {
        f.app.open_view(view);
        assert_nothing_is_lost(&f.app, &all);
    }

    // Overdue and due today, whatever their parents are.
    f.app.open_view(View::Today);
    let today = due(&f.app, |d| d <= day(TODAY));
    assert_eq!(today.len(), 3);
    assert_nothing_is_lost(&f.app, &today);
    assert!(shown(&f.app).contains(&"chapter ⏶".to_string()));

    f.app.open_view(View::Upcoming);
    let upcoming = due(&f.app, |d| d > day(TODAY));
    assert_eq!(upcoming.len(), 2);
    assert_nothing_is_lost(&f.app, &upcoming);

    // The factory: only those with a stage, and one in another stage stands apart.
    f.app.open_view(View::Project(f.nudo));
    f.press(KeyCode::Char('f'));
    assert!(f.app.list().factory());
    let staged: Vec<TaskId> = (all.iter().copied())
        .filter(|id| f.app.task(*id).unwrap().stage.is_some())
        .collect();
    assert_nothing_is_lost(&f.app, &staged);
    assert!(
        shown(&f.app).contains(&"section".to_string()),
        "{:?}",
        shown(&f.app)
    );
    f.press(KeyCode::Char('f'));

    // Folded rows hide their tree, and the sections still count it.
    for folded in ["release", "docs"] {
        f.app.toggle_subtasks(ids[folded]);
        assert_nothing_is_lost(&f.app, &all);
    }
}

#[test]
fn a_label_filter_keeps_the_whole_tree_of_a_task_that_matches() {
    let (mut f, ids) = nested(TREE);
    let nudo = f.nudo;
    // A tag only a task of the fifth level has, and one only a second level task has.
    edit(&mut f.app, ids["section"], |t| {
        t.labels = vec![label("deep", "#ff0000", nudo)];
    });
    edit(&mut f.app, ids["docs"], |t| {
        t.labels = vec![label("writing", "#00ff00", nudo)];
    });

    f.app.set_label_filter(&["writing".into()]);
    let docs = [
        "docs", "guide", "chapter", "section", "sentence", "figures", "index",
    ];
    assert_nothing_is_lost(&f.app, &docs.map(|title| ids[title]));
    assert_eq!(
        shown(&f.app),
        [
            "docs ⏶",
            "  guide ⏶",
            "    chapter +2⁇",
            "    figures",
            "  index"
        ]
    );

    f.app.set_label_filter(&["deep".into()]);
    assert_nothing_is_lost(&f.app, &[ids["section"], ids["sentence"]]);
    assert_eq!(shown(&f.app), ["section ⏶", "  sentence"]);
}

#[test]
fn only_open_tasks_are_counted_on_a_marker() {
    let (mut f, ids) = nested(TREE);
    f.show_done(CompletedFilter::Today);
    for title in ["tokens", "chapter"] {
        edit(&mut f.app, ids[title], |t| {
            t.completed_at = Some(local_noon(TODAY));
        });
    }
    let rows = shown(&f.app);
    // A completed one is not counted, and with only completed ones there is no marker. The
    // completed overdue one no longer turns it red.
    assert!(rows.contains(&"    guide +3⁇".to_string()), "{rows:?}");
    assert!(rows.contains(&"    parser".to_string()), "{rows:?}");
    assert_eq!(f.app.list().below(ids["tokens"]), Some(ids["parser"]));
}

#[test]
fn data_with_a_cycle_does_not_hang_the_list() {
    let (mut f, ids) = nested(TREE);
    let sentence = ids["sentence"];
    edit(&mut f.app, ids["guide"], |t| t.parent_id = Some(sentence));
    assert!(
        shown(&f.app).contains(&"  docs ⏶".to_string()),
        "{:?}",
        shown(&f.app)
    );
    f.app.set_label_filter(&["none has it".into()]);
    f.app.select_task(sentence);
}

#[test]
fn selecting_a_deep_task_selects_the_row_that_stands_for_it() {
    let (mut f, ids) = nested(TREE);
    f.app.select_task(ids["sentence"]);
    assert_eq!(selected_title(&f.app).as_deref(), Some("guide"));

    // What hides it unfolds first, from the outside in.
    f.app.toggle_subtasks(ids["docs"]);
    f.app.toggle_subtasks(ids["release"]);
    select(&mut f.app, ids["other root"]);
    f.app.select_task(ids["sentence"]);
    assert_eq!(selected_title(&f.app).as_deref(), Some("guide"));
    assert!(f.app.list().folded().is_empty());
}

#[test]
fn a_task_moved_too_deep_hands_the_selection_to_the_row_standing_for_it() {
    let (mut f, ids) = nested(TREE);
    select(&mut f.app, ids["other root"]);
    let chapter = ids["chapter"];
    edit(&mut f.app, ids["other root"], |t| {
        t.parent_id = Some(chapter);
    });
    assert_eq!(selected_title(&f.app).as_deref(), Some("guide"));
}

#[test]
fn folding_takes_the_selection_from_any_depth_and_keeps_the_folds_below() {
    let (mut f, ids) = nested(TREE);
    f.app.toggle_subtasks(ids["docs"]);
    select(&mut f.app, ids["parser"]);
    f.app.toggle_subtasks(ids["release"]);
    assert_eq!(selected_title(&f.app).as_deref(), Some("release"));
    f.app.toggle_subtasks(ids["release"]);
    let rows = shown(&f.app);
    assert_eq!(rows[1..4], ["release ⏶", "  docs ⏷", "  code ⏶"]);
    // A third level has nothing to fold.
    select(&mut f.app, ids["parser"]);
    f.press(KeyCode::Char(' '));
    assert_eq!(shown(&f.app), rows);
}

#[test]
fn an_open_task_that_goes_too_deep_stays_open_while_the_keys_are_on_it() {
    let (mut f, ids) = nested(TREE);
    select(&mut f.app, ids["other root"]);
    f.press(KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::Detail);
    let chapter = ids["chapter"];
    edit(&mut f.app, ids["other root"], |t| {
        t.parent_id = Some(chapter);
    });
    assert_eq!(selected_title(&f.app).as_deref(), Some("guide"));
    let open = f.app.open_task().map(|t| t.title.as_str());
    assert_eq!(open, Some("other root"));

    // Back in the list, the detail follows the selection.
    f.press(KeyCode::Left);
    assert_eq!(f.app.open_task().map(|t| t.title.as_str()), Some("guide"));
}

#[test]
fn a_sibling_of_a_third_level_task_is_typed_after_the_tree_above_it() {
    let (mut f, ids) = nested(TREE);
    f.show_done(CompletedFilter::Today);
    select(&mut f.app, ids["guide"]);
    f.press(KeyCode::Char('a'));
    let screen = f.screen();

    let line = |text: &str| screen.lines().position(|l| l.contains(text)).unwrap();
    // After `index`, the last open one among its siblings (its row has two lines), and
    // before `code`.
    assert_eq!(line("@today") - 1, line("○ index") + 2, "{screen}");
    assert!(line("○ code") > line("@today"), "{screen}");
    assert!(
        screen
            .lines()
            .nth(line("@today") - 1)
            .unwrap()
            .contains("│  ╰──○"),
        "{screen}"
    );
}

#[test]
fn m_offers_the_tasks_in_tree_order_with_the_path_behind() {
    let (mut f, ids) = nested(TREE);
    select(&mut f.app, ids["docs"]);
    f.press(KeyCode::Char('m'));
    let Modal::Pick(picker) = f.app.modal() else {
        panic!("not choosing: {:?}", f.app.modal());
    };
    let offered: Vec<String> = picker.matches().into_iter().map(|(_, name)| name).collect();
    // Not itself, its parent nor anything under it.
    assert_eq!(
        offered[..5],
        [
            "No parent task",
            "Under: code · release",
            "Under: parser · release › code",
            "Under: tokens · release › code › parser",
            "Under: other root",
        ]
        .map(String::from)
    );
}

#[test]
fn the_keys_of_the_list_act_among_the_siblings_of_a_third_level_task() {
    let (mut f, ids) = nested(TREE);
    select(&mut f.app, ids["guide"]);
    f.update(Msg::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT)));
    assert_eq!(f.app.marked(), [ids["guide"], ids["index"]]);
    f.press(KeyCode::Esc);
    select(&mut f.app, ids["guide"]);
    f.press(KeyCode::Char('j'));
    assert_eq!(shown(&f.app)[3..5], ["    index", "    guide +4⁇!"]);
}

#[test]
fn a_click_on_a_count_selects_the_row_and_folds_nothing() {
    let (mut f, ids) = nested(TREE);
    f.resize(160, 30);
    let screen = f.screen();
    let (row, line) = (screen.lines().enumerate())
        .find(|(_, l)| l.contains("○ guide"))
        .unwrap();
    let column = line.chars().position(|c| c == '+').unwrap();
    let at = (u16::try_from(column).unwrap(), u16::try_from(row).unwrap());
    click(&mut f.app, at);
    assert_eq!(selected_title(&f.app).as_deref(), Some("guide"));
    assert!(f.app.list().folded().is_empty());
    assert_eq!(f.app.open_task().map(|t| t.id), Some(ids["guide"]));
}

#[test]
fn the_tree_and_its_counts_in_both_densities_and_a_narrow_window() {
    let (mut f, _) = with_tree(standard(100, 24), TREE);
    assert_screen(
        "nested_tree",
        "three levels of subtasks, and the counts of what is deeper",
        &mut f,
    );
    f.app.set_density(Density::Comfortable);
    assert_screen(
        "nested_tree_comfortable",
        "the same in the comfortable density, with the lines of the tree through the gaps",
        &mut f,
    );
    f.resize(44, 24);
    assert_screen(
        "nested_tree_narrow",
        "the same in a narrow window: the counts keep their columns",
        &mut f,
    );
}

#[test]
fn a_folded_section_counts_its_deep_tasks_and_stands_no_row_for_them() {
    let (mut f, ids) = nested(TREE);
    f.app.fold_section(SectionKey::NoDate);
    assert_eq!(shown(&f.app), ["other root"]);
    // All but the other root, the four levels under `guide` among them.
    let counted = sections(&f.app);
    assert!(
        counted.contains(&(SectionKey::NoDate, TREE.len() - 1)),
        "{counted:?}"
    );
    for (title, id) in ids {
        assert_eq!(f.app.list().below(id), None, "{title}");
    }
}
