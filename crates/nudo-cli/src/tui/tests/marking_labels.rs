//! The labels and the stage of a range of marked tasks: `L` chooses their labels together
//! and `o` hands them to agents or takes them back, as `m` and `del` act on the whole range.

#![allow(
    clippy::many_single_char_names,
    reason = "the tasks of a list are told by their first letters"
)]

use nudo_core::model::{Rgb, StageId};

use super::labels::give_labels;
use super::marking::{flat, shift_down};
use super::undo::server;
use super::*;
use crate::tui::runtime::effect::{EffectResult, Feedback, LabelChoices};
use crate::tui::runtime::write::{self, PendingWrite};
use crate::tui::shared::undo::Undo;

const GREEN: &str = "#00aa00";

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_string()).collect()
}

fn rows(app: &App) -> Vec<String> {
    match app.modal() {
        Modal::Labels(picker) => picker.shown(),
        other => panic!("no label picker open: {other:?}"),
    }
}

/// Answers the effect `L` asked for with the labels `all`, `bug`, `none` and `ui`.
fn answer(app: &mut App, effect: &Effect) {
    let Effect::AskLabels { ids, .. } = effect else {
        panic!("{effect:?}");
    };
    let pending: PendingWrite = write::begin(app, effect);
    let choices = LabelChoices {
        tasks: ids.clone(),
        labels: ["all", "bug", "none", "ui"]
            .map(|name| (name.to_string(), GREEN.parse::<Rgb>().unwrap()))
            .to_vec(),
    };
    let result = EffectResult {
        pick_labels: Some(choices),
        ..Default::default()
    };
    assert!(write::finish(app, &pending, Ok(result), false).is_none());
}

/// Four tasks, `alpha` to `delta`; the first three marked, with `all` on each, `bug` on the
/// first two and `ui` on the first alone, and the picker open over them.
fn picker_over_a_range() -> (Fixture, [TaskId; 4]) {
    let (mut f, ids) = flat();
    let [a, b, c, _] = ids;
    give_labels(
        &mut f.app,
        a,
        &[("all", GREEN), ("bug", GREEN), ("ui", GREEN)],
    );
    give_labels(&mut f.app, b, &[("all", GREEN), ("bug", GREEN)]);
    give_labels(&mut f.app, c, &[("all", GREEN)]);
    select(&mut f.app, a);
    shift_down(&mut f.app);
    shift_down(&mut f.app);
    let effect = f.app.handle_key(key(KeyCode::Char('L'))).unwrap();
    assert_eq!(
        effect,
        Effect::AskLabels {
            ids: vec![a, b, c],
            project: f.nudo
        }
    );
    // The range lives while the picker is asked for.
    assert_eq!(f.app.marked().len(), 3);
    answer(&mut f.app, &effect);
    (f, ids)
}

#[test]
fn the_picker_of_a_range_shows_what_all_some_or_none_of_the_tasks_have() {
    let (f, _) = picker_over_a_range();
    assert_eq!(rows(&f.app), ["[x] all", "[-] bug", "[ ] none", "[-] ui"]);
}

#[test]
fn removing_a_label_from_a_range_sends_it_for_every_task_and_clears_the_range() {
    let (mut f, [a, b, c, _]) = picker_over_a_range();
    let before: Vec<_> = [a, b, c].map(|id| (id, f.app.task(id).cloned())).to_vec();
    // `all` is the first row: down to it, then `space` unchecks it.
    f.press(KeyCode::Down);
    f.press(KeyCode::Char(' '));
    assert_eq!(rows(&f.app)[0], "[ ] all");
    let effect = f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(
        effect,
        Some(Effect::SetLabelsMany {
            tasks: before,
            add: Vec::new(),
            remove: names(&["all"]),
        })
    );
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.marked(), []);
}

#[test]
fn a_partial_label_goes_round_to_checked_and_unchecked_and_back() {
    let (mut f, _) = picker_over_a_range();
    f.press(KeyCode::Down);
    f.press(KeyCode::Down);
    assert_eq!(rows(&f.app)[1], "[-] bug");
    f.press(KeyCode::Char(' '));
    assert_eq!(rows(&f.app)[1], "[x] bug");
    f.press(KeyCode::Char(' '));
    assert_eq!(rows(&f.app)[1], "[ ] bug");
    f.press(KeyCode::Char(' '));
    assert_eq!(rows(&f.app)[1], "[-] bug");

    // Checked, it goes onto the tasks that lack it only; the server skips the others.
    f.press(KeyCode::Char(' '));
    let Some(Effect::SetLabelsMany { add, remove, .. }) = f.app.handle_key(key(KeyCode::Enter))
    else {
        panic!("no write");
    };
    assert_eq!((add, remove), (names(&["bug"]), Vec::new()));
}

#[test]
fn leaving_the_partial_labels_alone_sends_nothing_and_keeps_the_range() {
    let (mut f, _) = picker_over_a_range();
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.marked().len(), 3);
}

#[test]
fn esc_in_the_picker_keeps_the_range() {
    let (mut f, _) = picker_over_a_range();
    f.press(KeyCode::Down);
    f.press(KeyCode::Char(' '));
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.marked().len(), 3);
}

#[test]
fn labels_put_on_a_range_leave_the_other_labels_of_each_task() {
    let s = server();
    let (t0, t1, t2) = (s.add("t0"), s.add("t1"), s.add("t2"));
    let put = |task: &Task, names: &[&str]| {
        Effect::SetLabels {
            id: task.id,
            add: names.iter().map(ToString::to_string).collect(),
            remove: Vec::new(),
            before: Some(task.clone()),
        }
        .run(&s.client)
        .unwrap();
    };
    put(&t0, &["x", "y"]);
    put(&t1, &["x"]);
    let all = [&t0, &t1, &t2].map(|t| (t.id, Some(s.task(t.id))));

    let result = Effect::SetLabelsMany {
        tasks: all.to_vec(),
        add: names(&["z"]),
        remove: names(&["x"]),
    }
    .run(&s.client)
    .unwrap();
    assert_eq!(result.feedback, Some(Feedback::LabelsSavedMany(3)));
    let labels = |id| {
        let mut names: Vec<String> = s.task(id).labels.into_iter().map(|l| l.name).collect();
        names.sort();
        names
    };
    assert_eq!(labels(t0.id), ["y", "z"]);
    assert_eq!(labels(t1.id), ["z"]);
    assert_eq!(labels(t2.id), ["z"]);
    let Some(Undo::Many(undos)) = result.undo else {
        panic!("{:?}", result.undo);
    };
    assert_eq!(undos.len(), 3);

    // A task the change would not touch is not written: nothing to say.
    let again = Effect::SetLabelsMany {
        tasks: [&t0, &t1, &t2].map(|t| (t.id, Some(s.task(t.id)))).to_vec(),
        add: names(&["z"]),
        remove: names(&["x"]),
    }
    .run(&s.client)
    .unwrap();
    assert_eq!(again.feedback, None);
    assert_eq!(again.undo, None);
}

#[test]
fn a_failure_halfway_keeps_the_undo_of_the_labels_already_put() {
    let s = server();
    let (t0, t2) = (s.add("t0"), s.add("t2"));
    let gone = TaskId::now_v7();
    let effect = Effect::SetLabelsMany {
        tasks: vec![
            (t0.id, Some(t0.clone())),
            (gone, None),
            (t2.id, Some(t2.clone())),
        ],
        add: names(&["x"]),
        remove: Vec::new(),
    };
    let result = effect.clone().run(&s.client).unwrap();
    assert_eq!(result.failed.as_ref().unwrap().code(), "not_found");
    assert!(matches!(result.undo, Some(Undo::Labels { .. })));
    assert_eq!(s.task(t0.id).labels.len(), 1);
    assert_eq!(s.task(t2.id).labels, []);

    // The app keeps the undo and says why it stopped.
    let mut f = fixture();
    let pending = write::begin(&mut f.app, &effect);
    assert!(write::finish(&mut f.app, &pending, Ok(result), true).is_some());
    assert_eq!(f.app.session().undo().len(), 1);
    assert!(f.app.chrome().status().unwrap().error);

    // With nothing saved yet, it fails as a single change would.
    let first = Effect::SetLabelsMany {
        tasks: vec![(gone, None)],
        add: names(&["x"]),
        remove: Vec::new(),
    };
    assert_eq!(first.run(&s.client).unwrap_err().code(), "not_found");
}

/// Four tasks, with these stages, `alpha` to `delta`, the first three marked.
fn staged(stages: [Option<StageId>; 4]) -> (Fixture, [TaskId; 4]) {
    let (mut f, ids) = flat();
    let mut tasks = f.app.data().tasks().to_vec();
    for (id, stage) in ids.iter().zip(stages) {
        tasks.iter_mut().find(|t| t.id == *id).unwrap().stage = stage;
    }
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, ids[0]);
    shift_down(&mut f.app);
    shift_down(&mut f.app);
    (f, ids)
}

#[test]
fn o_on_a_mixed_range_hands_only_the_tasks_with_no_stage_to_agents() {
    let (mut f, [a, b, c, _]) = staged([None, Some(StageId::OPEN), None, None]);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('o'))),
        Some(Effect::SetStageMany {
            tasks: vec![(a, Some(StageId::OPEN)), (c, Some(StageId::OPEN))],
            skipped: 1,
        })
    );
    assert_eq!(f.app.marked(), []);
    let _ = b;
}

#[test]
fn o_on_a_range_all_with_a_stage_takes_each_as_it_would_alone() {
    let (mut f, [a, b, c, _]) = staged([
        Some(StageId::OPEN),
        Some(StageId::NEEDS_INPUT),
        Some(StageId::READY),
        None,
    ]);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('o'))),
        Some(Effect::SetStageMany {
            tasks: vec![(a, None), (b, None), (c, Some(StageId::OPEN))],
            skipped: 0,
        })
    );
}

#[test]
fn o_on_a_range_that_can_not_move_says_why_and_keeps_the_range() {
    let (mut f, _) = staged([Some(StageId::ON_REVIEW); 4]);
    f.app.handle_key(key(KeyCode::Char('o')));
    let status = f.app.chrome().status().unwrap();
    assert!(status.error);
    assert_eq!(f.app.marked().len(), 3);
}

#[test]
fn a_range_given_a_stage_is_told_with_its_counts_and_stops_at_a_failure() {
    let s = server();
    let (t0, t1) = (s.add("t0"), s.add("t1"));
    let result = Effect::SetStageMany {
        tasks: vec![(t0.id, Some(StageId::OPEN)), (t1.id, Some(StageId::OPEN))],
        skipped: 2,
    }
    .run(&s.client)
    .unwrap();
    let feedback = result.feedback.unwrap();
    assert_eq!(
        feedback,
        Feedback::StageSetMany {
            opened: 2,
            held: 0,
            cleared: 0,
            skipped: 2
        }
    );
    assert_eq!(s.task(t0.id).stage, Some(StageId::OPEN));
    assert_eq!(s.task(t1.id).stage, Some(StageId::OPEN));
    let text = write::feedback_text(&feedback);
    assert!(text.contains('2'), "{text}");

    // Taking them back, and one that fails halfway.
    let gone = TaskId::now_v7();
    let result = Effect::SetStageMany {
        tasks: vec![(t0.id, None), (gone, None), (t1.id, None)],
        skipped: 0,
    }
    .run(&s.client)
    .unwrap();
    assert_eq!(result.failed.unwrap().code(), "not_found");
    assert_eq!(s.task(t0.id).stage, None);
    assert_eq!(s.task(t1.id).stage, Some(StageId::OPEN));
    let first = Effect::SetStageMany {
        tasks: vec![(gone, None)],
        skipped: 0,
    };
    assert_eq!(first.run(&s.client).unwrap_err().code(), "not_found");
}
