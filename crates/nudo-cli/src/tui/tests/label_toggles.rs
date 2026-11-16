//! The toggles of the project's labels below the new-task input: they come from the server
//! when the input opens, most used first, and a task is created with the ones checked.

use nudo_core::model::{NewTask, Rgb};
use ratatui::layout::Rect;

use super::*;
use crate::client::tests::nudod;
use crate::error::Error;
use crate::tui::app::{AddDraft, Chip};
use crate::tui::runtime::effect::{EffectResult, ProjectLabels};
use crate::tui::runtime::write;

const SIZE: (u16, u16) = (100, 30);

fn color() -> Rgb {
    "#d93f0b".parse().unwrap()
}

/// Hands the app the labels of `project`, as the worker answers the effect that asks for them.
fn offer(app: &mut App, project: Option<ProjectId>, labels: &[(&str, u64)]) {
    let effect = Effect::AskProjectLabels { project };
    assert!(!effect.writes());
    let pending = write::begin(app, &effect);
    let result = EffectResult {
        project_labels: Some(ProjectLabels {
            project,
            labels: labels
                .iter()
                .map(|(name, open)| ((*name).to_string(), color(), *open))
                .collect(),
        }),
        ..Default::default()
    };
    assert!(write::finish(app, &pending, Ok(result), false).is_none());
}

/// The new-task input open with `labels` offered, and drawn.
fn adding(labels: &[(&str, u64)]) -> Fixture {
    let mut f = fixture();
    let effect = f.app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(
        effect,
        Some(Effect::AskProjectLabels {
            project: Some(f.nudo)
        })
    );
    offer(&mut f.app, Some(f.nudo), labels);
    render(&mut f.app, SIZE.0, SIZE.1);
    f
}

fn draft(f: &Fixture) -> AddDraft {
    match f.app.modal() {
        Modal::Input(input) => input.draft().cloned().expect("the add input"),
        other => panic!("unexpected {other:?}"),
    }
}

/// The names of the label toggles of the last frame, in the order of their rows.
fn toggles(f: &Fixture) -> Vec<String> {
    (f.app.frame_map().add_chips.iter())
        .filter_map(|(_, chip)| match chip {
            Chip::Label(name) => Some(name.clone()),
            _ => None,
        })
        .collect()
}

fn press(f: &mut Fixture, code: KeyCode) -> Option<Effect> {
    let effect = f.app.handle_key(key(code));
    render(&mut f.app, SIZE.0, SIZE.1);
    effect
}

/// `tab` to the date row and `down` to the first toggle.
fn to_first_toggle(f: &mut Fixture) {
    press(f, KeyCode::Tab);
    press(f, KeyCode::Down);
}

fn labels_of(effect: Option<Effect>) -> Vec<String> {
    match effect {
        Some(Effect::Add { labels, .. }) => labels,
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn the_toggles_go_most_used_first_by_name_on_ties_and_keep_that_order_when_toggled() {
    let mut f = adding(&[("beta", 2), ("Alpha", 2), ("zeta", 5), ("none", 0)]);
    let order = ["zeta", "Alpha", "beta", "none"];
    assert_eq!(toggles(&f), order);
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    assert!(screen.contains("· zeta"), "{screen}");

    to_first_toggle(&mut f);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(toggles(&f), order);
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    assert!(screen.contains("✓ zeta"), "{screen}");
}

#[test]
fn there_is_no_row_of_labels_until_they_arrive_or_when_there_are_none() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    render(&mut f.app, SIZE.0, SIZE.1);
    assert_eq!(f.app.frame_map().add_chips.len(), 4, "only the dates");
    assert_eq!(draft(&f).labels, None);

    offer(&mut f.app, Some(f.nudo), &[]);
    render(&mut f.app, SIZE.0, SIZE.1);
    assert_eq!(f.app.frame_map().add_chips.len(), 4);
    assert_eq!(draft(&f).labels, Some(Vec::new()));
}

#[test]
fn an_answer_for_another_project_or_with_no_input_open_is_ignored() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    offer(&mut f.app, Some(ProjectId::now_v7()), &[("bug", 1)]);
    assert_eq!(draft(&f).labels, None);

    f.app.handle_key(key(KeyCode::Esc));
    assert_eq!(*f.app.modal(), Modal::None);
    offer(&mut f.app, Some(f.nudo), &[("bug", 1)]);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn space_and_a_click_toggle_a_label_and_leave_the_focus() {
    let mut f = adding(&[("bug", 3), ("docs", 1)]);
    to_first_toggle(&mut f);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(draft(&f).chosen, ["bug"]);
    assert_eq!(draft(&f).focus, Some(Chip::Label("bug".into())));
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(draft(&f).chosen, Vec::<String>::new());

    let (area, _) = (f.app.frame_map().add_chips.iter())
        .find(|(_, chip)| *chip == Chip::Label("docs".into()))
        .cloned()
        .unwrap();
    let Rect { x, y, width, .. } = area;
    click(&mut f.app, (x + width / 2, y));
    assert_eq!(draft(&f).chosen, ["docs"]);
    assert_eq!(draft(&f).focus, Some(Chip::Label("bug".into())));
}

#[test]
fn up_from_the_first_toggle_goes_back_to_the_date_row() {
    let mut f = adding(&[("bug", 3)]);
    to_first_toggle(&mut f);
    assert_eq!(draft(&f).focus, Some(Chip::Label("bug".into())));
    press(&mut f, KeyCode::Up);
    assert!(matches!(
        draft(&f).focus,
        Some(Chip::Today | Chip::Tomorrow | Chip::Plus2d | Chip::Monday)
    ));
}

#[test]
fn the_task_is_created_with_the_labels_checked() {
    let mut f = adding(&[("bug", 3), ("docs", 1)]);
    type_text(&mut f.app, "fix it");
    to_first_toggle(&mut f);
    press(&mut f, KeyCode::Char(' '));
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(
        labels_of(press(&mut f, KeyCode::Enter)),
        ["bug", "docs"].map(String::from)
    );
}

#[test]
fn a_task_with_no_label_checked_is_created_with_none() {
    let mut f = adding(&[("bug", 3)]);
    type_text(&mut f.app, "fix it");
    assert_eq!(
        labels_of(press(&mut f, KeyCode::Enter)),
        Vec::<String>::new()
    );
}

#[test]
fn the_labels_are_cleared_when_the_task_goes_out_and_come_back_if_it_fails() {
    let mut f = adding(&[("bug", 3), ("docs", 1)]);
    type_text(&mut f.app, "fix it");
    to_first_toggle(&mut f);
    press(&mut f, KeyCode::Char(' '));
    let effect = press(&mut f, KeyCode::Enter).unwrap();
    let pending = write::begin(&mut f.app, &effect);
    // The new-task input closes as its task goes out.
    assert_eq!(*f.app.modal(), Modal::None);

    let failed = Err(Error::Invalid("no".into()));
    assert!(write::finish(&mut f.app, &pending, failed, true).is_none());
    assert_eq!(draft(&f).chosen, ["bug"]);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "fix it"));
}

#[test]
fn a_failure_brings_the_labels_back_into_an_empty_input_that_was_opened_since() {
    let mut f = adding(&[("bug", 3)]);
    type_text(&mut f.app, "fix it");
    to_first_toggle(&mut f);
    press(&mut f, KeyCode::Char(' '));
    let effect = press(&mut f, KeyCode::Enter).unwrap();
    let pending = write::begin(&mut f.app, &effect);
    f.app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(draft(&f).chosen, Vec::<String>::new());

    let failed = Err(Error::Invalid("no".into()));
    write::finish(&mut f.app, &pending, failed, true);
    assert_eq!(draft(&f).chosen, ["bug"]);
}

#[test]
fn the_subtask_input_stays_open_empty_with_no_label_checked() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.focus(Focus::Detail);
    let effect = f.app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(
        effect,
        Some(Effect::AskProjectLabels {
            project: Some(f.nudo)
        })
    );
    offer(&mut f.app, Some(f.nudo), &[("bug", 3)]);
    render(&mut f.app, SIZE.0, SIZE.1);
    type_text(&mut f.app, "part");
    to_first_toggle(&mut f);
    press(&mut f, KeyCode::Char(' '));
    let effect = press(&mut f, KeyCode::Enter).unwrap();
    assert_eq!(labels_of(Some(effect.clone())), ["bug"]);

    write::begin(&mut f.app, &effect);
    assert_eq!(draft(&f).chosen, Vec::<String>::new());
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text().is_empty()));
    // The labels on offer are still there for the next one.
    assert_eq!(draft(&f).labels.map(|l| l.len()), Some(1));
}

/// The number of rows the toggles take at `height`, with many labels on offer.
fn toggle_rows(height: u16) -> usize {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    let many: Vec<(String, u64)> = (0..40).map(|n| (format!("label-{n:02}"), 40 - n)).collect();
    let many: Vec<(&str, u64)> = many.iter().map(|(n, o)| (n.as_str(), *o)).collect();
    offer(&mut f.app, Some(f.nudo), &many);
    render(&mut f.app, 100, height);
    let mut rows: Vec<u16> = (f.app.frame_map().add_chips.iter())
        .filter(|(_, chip)| matches!(chip, Chip::Label(_)))
        .map(|(area, _)| area.y)
        .collect();
    rows.dedup();
    rows.len()
}

#[test]
fn the_toggles_take_the_rows_the_footer_has_left_and_the_rest_are_not_shown() {
    assert_eq!(toggle_rows(6), 0);
    assert_eq!(toggle_rows(10), 1);
    assert_eq!(toggle_rows(16), 3);
    assert_eq!(toggle_rows(30), 3);
}

#[test]
fn a_toggle_that_stops_being_drawn_gives_the_focus_back_to_the_text() {
    let many: Vec<(String, u64)> = (0..40).map(|n| (format!("label-{n:02}"), 40 - n)).collect();
    let many: Vec<(&str, u64)> = many.iter().map(|(n, o)| (n.as_str(), *o)).collect();
    let mut f = adding(&many);
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::End);
    let Some(Chip::Label(last)) = draft(&f).focus else {
        panic!("the last toggle has the focus");
    };
    // The terminal shrinks: that one is no longer there.
    render(&mut f.app, 100, 10);
    assert!(!toggles(&f).contains(&last));
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(draft(&f).focus, None);
}

#[test]
fn over_a_server_the_labels_on_offer_are_the_project_s_and_the_task_gets_the_ones_checked() {
    let client = nudod();
    let project = client.inbox().unwrap().id;
    for (title, labels) in [("one", vec!["docs"]), ("two", vec!["bug", "docs"])] {
        client
            .add_task(&NewTask {
                project_id: project,
                parent_id: None,
                title: title.into(),
                notes_md: String::new(),
                due_date: None,
                labels: labels.into_iter().map(String::from).collect(),
            })
            .unwrap();
    }
    let mut app = App::new(None, day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();

    let ask = app.handle_key(key(KeyCode::Char('a'))).unwrap();
    crate::tui::apply(&client, &mut app, ask, |_, _| Ok(None));
    let names = |app: &App| match app.modal() {
        Modal::Input(input) => (input.draft().and_then(|d| d.labels.clone()).unwrap())
            .into_iter()
            .map(|(name, _)| name)
            .collect::<Vec<_>>(),
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(names(&app), ["docs", "bug"]);

    type_text(&mut app, "three");
    render(&mut app, SIZE.0, SIZE.1);
    for code in [
        KeyCode::Tab,
        KeyCode::Down,
        KeyCode::Right,
        KeyCode::Char(' '),
    ] {
        app.handle_key(key(code));
        render(&mut app, SIZE.0, SIZE.1);
    }
    let effect = app.handle_key(key(KeyCode::Enter)).unwrap();
    assert_eq!(labels_of(Some(effect.clone())), ["bug"]);
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    let task = app.data().tasks().iter().find(|t| t.title == "three");
    let has: Vec<&str> = task
        .unwrap()
        .labels
        .iter()
        .map(|l| l.name.as_str())
        .collect();
    assert_eq!(has, ["bug"]);
}

/// The explanation of the input, as the last frame shows it, narrowed to its tail.
fn hint_shown(f: &mut Fixture, height: u16) -> (bool, bool) {
    let screen = render(&mut f.app, 100, height);
    (
        screen.contains(&fl!("tui-prompt-add-labels-hint")),
        screen.contains(&fl!("tui-prompt-add-dates-hint")),
    )
}

#[test]
fn the_explanation_names_the_labels_only_when_a_toggle_is_drawn() {
    // With toggles on screen.
    let mut f = adding(&[("bug", 3)]);
    assert_eq!(hint_shown(&mut f, 30), (true, false));

    // Before the labels arrive, and with none to offer.
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(hint_shown(&mut f, 30), (false, true));
    offer(&mut f.app, Some(f.nudo), &[]);
    assert_eq!(hint_shown(&mut f, 30), (false, true));

    // With labels, but no row left for them.
    let mut f = adding(&[("bug", 3)]);
    assert_eq!(hint_shown(&mut f, 6), (false, true));
    assert_eq!(toggles(&f), Vec::<String>::new());
}

#[test]
fn the_subtask_explanation_names_the_labels_too() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.focus(Focus::Detail);
    f.app.handle_key(key(KeyCode::Char('a')));
    offer(&mut f.app, Some(f.nudo), &[("bug", 3)]);
    let screen = render(&mut f.app, 160, 30);
    assert!(
        screen.contains(&fl!("tui-prompt-add-subtask-labels-hint")),
        "{screen}"
    );
}
