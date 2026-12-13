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
pub(super) fn offer(app: &mut App, project: Option<ProjectId>, labels: &[(&str, u64)]) {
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
    assert!(screen.contains("zeta") && !screen.contains("✓"), "{screen}");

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
    // The button that opens the popup is there: it is how a first label is created.
    let chips = &f.app.frame_map().add_chips;
    assert_eq!(chips.len(), 5);
    assert_eq!(chips[4].1, Chip::More);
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
fn the_subtask_input_closes_once_sent_with_its_label() {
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
    // The input closes with the task.
    assert_eq!(*f.app.modal(), Modal::None);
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
    assert_eq!(toggle_rows(16), 2);
    assert_eq!(toggle_rows(30), 2);
}

#[test]
fn a_toggle_that_stops_being_drawn_gives_the_focus_back_to_the_text() {
    let many: Vec<(String, u64)> = (0..40).map(|n| (format!("label-{n:02}"), 40 - n)).collect();
    let many: Vec<(&str, u64)> = many.iter().map(|(n, o)| (n.as_str(), *o)).collect();
    let mut f = adding(&many);
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::End);
    press(&mut f, KeyCode::Left);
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
                stage: None,
                id: None,
                project_id: project,
                parent_id: None,
                title: title.into(),
                notes_md: String::new(),
                due_date: None,
                due_time: None,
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
    assert_eq!(hint_shown(&mut f, 9), (false, true));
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
        screen.contains(&fl!("tui-prompt-add-labels-hint")),
        "{screen}"
    );
}

/// The chips of the last frame with their rows.
fn chips(f: &Fixture) -> Vec<(u16, Chip)> {
    (f.app.frame_map().add_chips.iter())
        .map(|(area, chip)| (area.y, chip.clone()))
        .collect()
}

fn more_area(f: &Fixture) -> Rect {
    (f.app.frame_map().add_chips.iter())
        .find(|(_, chip)| *chip == Chip::More)
        .map(|(area, _)| *area)
        .expect("a more button")
}

/// Focuses the «more…» button, which ends the row.
fn to_more(f: &mut Fixture) {
    if draft(f).focus.is_none() {
        press(f, KeyCode::Tab);
    }
    press(f, KeyCode::End);
    assert_eq!(draft(f).focus, Some(Chip::More));
}

fn type_and_draw(f: &mut Fixture, text: &str) {
    type_text(&mut f.app, text);
    render(&mut f.app, SIZE.0, SIZE.1);
}

/// The new-task input at `height` with `n` labels on offer, drawn.
fn offered_many(height: u16, n: u64) -> Fixture {
    let many: Vec<(String, u64)> = (0..n).map(|i| (format!("label-{i:02}"), n - i)).collect();
    let many: Vec<(&str, u64)> = many.iter().map(|(n, o)| (n.as_str(), *o)).collect();
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    offer(&mut f.app, Some(f.nudo), &many);
    render(&mut f.app, SIZE.0, height);
    f
}

#[test]
fn the_more_button_ends_the_last_row_and_counts_the_labels_that_are_missing() {
    let mut f = adding(&[("bug", 3), ("docs", 1)]);
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    assert!(screen.contains("more…"), "{screen}");
    assert!(!screen.contains("+0 more"), "{screen}");
    assert_eq!(chips(&f).last().map(|(_, c)| c.clone()), Some(Chip::More));

    let mut f = offered_many(16, 40);
    let shown = toggles(&f).len();
    assert!(shown < 40);
    let screen = render(&mut f.app, SIZE.0, 16);
    assert!(
        screen.contains(&format!("+{} more…", 40 - shown)),
        "{screen}"
    );
    let all = chips(&f);
    let (last_row, last) = all.last().unwrap();
    assert_eq!(*last, Chip::More);
    // The button shares the last row with labels: it does not take one of its own.
    assert!(
        all.iter()
            .any(|(y, c)| y == last_row && matches!(c, Chip::Label(_)))
    );
}

#[test]
fn without_a_row_of_labels_the_button_goes_after_the_dates() {
    // The draft has room for the dates but not for a row of labels.
    let mut f = offered_many(9, 3);
    let all = chips(&f);
    assert!(toggles(&f).is_empty(), "{all:?}");
    assert_eq!(all.len(), 5, "{all:?}");
    assert_eq!(all[4].1, Chip::More);
    assert_eq!(all[4].0, all[3].0, "the dates' last row: {all:?}");
    let screen = render(&mut f.app, SIZE.0, 9);
    assert!(screen.contains("+3 more…"), "{screen}");
    // Not there before the labels arrive.
    let mut g = fixture();
    g.app.handle_key(key(KeyCode::Char('a')));
    render(&mut g.app, SIZE.0, 9);
    assert_eq!(g.app.frame_map().add_chips.len(), 4);
}

#[test]
fn space_and_a_click_open_the_popup_with_the_text_kept_and_esc_brings_it_back_as_it_was() {
    let mut f = adding(&[("bug", 3), ("docs", 1)]);
    type_and_draw(&mut f, "buy milk");
    to_first_toggle(&mut f);
    press(&mut f, KeyCode::Char(' '));
    to_more(&mut f);
    assert_eq!(press(&mut f, KeyCode::Char(' ')), None);
    let Modal::AddLabels { input, picker } = f.app.modal() else {
        panic!("unexpected {:?}", f.app.modal());
    };
    assert_eq!(input.field.text(), "buy milk");
    assert_eq!(picker.checked(), ["bug"]);
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    assert!(screen.contains("✓  bug"), "{screen}");
    assert!(screen.contains("enter done"), "{screen}");
    // A popup takes the mouse, so that a click outside it closes it.
    assert!(crate::tui::runtime::event_loop::wants_mouse(&f.app));
    assert!(!f.app.key_may_write(key(KeyCode::Enter)));

    press(&mut f, KeyCode::Down);
    press(&mut f, KeyCode::Char(' '));
    press(&mut f, KeyCode::Esc);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "buy milk"));
    assert_eq!(draft(&f).chosen, ["bug"]);
    assert_eq!(draft(&f).focus, Some(Chip::More));

    // A click does the same.
    let area = more_area(&f);
    assert_eq!(click(&mut f.app, (area.x + 1, area.y)), None);
    assert!(matches!(f.app.modal(), Modal::AddLabels { .. }));
}

#[test]
fn enter_hands_the_checked_labels_back_and_they_go_with_the_task() {
    let mut f = adding(&[("bug", 3), ("docs", 1)]);
    type_and_draw(&mut f, "buy milk");
    to_more(&mut f);
    press(&mut f, KeyCode::Char(' '));
    // Down to `docs` (the first arrow selects `bug`) and check it, then `enter` only saves.
    press(&mut f, KeyCode::Down);
    press(&mut f, KeyCode::Down);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(press(&mut f, KeyCode::Enter), None);
    assert_eq!(draft(&f).chosen, ["docs"]);
    assert_eq!(draft(&f).focus, Some(Chip::More));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "buy milk"));
    assert_eq!(toggles(&f), ["bug", "docs"], "usage order");
    // The popup wrote nothing: the task goes out with `enter` in the input.
    press(&mut f, KeyCode::Tab);
    let effect = press(&mut f, KeyCode::Enter);
    assert_eq!(labels_of(effect), ["docs"]);
}

#[test]
fn a_label_created_in_the_popup_is_shown_chosen_and_only_exists_once_the_task_is_added() {
    let mut f = adding(&[("bug", 3)]);
    type_and_draw(&mut f, "ship it");
    to_more(&mut f);
    press(&mut f, KeyCode::Char(' '));
    type_and_draw(&mut f, "fresh");
    assert_eq!(press(&mut f, KeyCode::Enter), None);
    assert_eq!(draft(&f).chosen, ["fresh"]);
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    assert!(screen.contains("✓ fresh"), "{screen}");
    assert!(toggles(&f).contains(&"fresh".to_string()));
    // Opening it again lists it, checked.
    press(&mut f, KeyCode::Char(' '));
    assert!(
        matches!(f.app.modal(), Modal::AddLabels { picker, .. } if picker.checked() == ["fresh"])
    );
    press(&mut f, KeyCode::Esc);
    let effect = press(&mut f, KeyCode::Enter);
    assert_eq!(labels_of(effect), ["fresh"]);

    // Cancelling the add leaves nothing to create.
    let mut f = adding(&[("bug", 3)]);
    to_more(&mut f);
    press(&mut f, KeyCode::Char(' '));
    type_and_draw(&mut f, "fresh");
    assert_eq!(press(&mut f, KeyCode::Enter), None);
    assert_eq!(draft(&f).chosen, ["fresh"]);
    // The first `esc` takes the focus back to the text, the second closes the input.
    assert_eq!(press(&mut f, KeyCode::Esc), None);
    assert_eq!(press(&mut f, KeyCode::Esc), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn chosen_labels_stay_visible_in_usage_order_and_only_move_after_the_popup() {
    let mut f = offered_many(10, 40);
    let before = toggles(&f);
    assert!(!before.contains(&"label-39".to_string()));
    to_more(&mut f);
    press(&mut f, KeyCode::Char(' '));
    type_and_draw(&mut f, "label-39");
    press(&mut f, KeyCode::Tab);
    press(&mut f, KeyCode::Enter);
    let after = toggles(&f);
    assert!(after.contains(&"label-39".to_string()), "{after:?}");
    let mut sorted = after.clone();
    sorted.sort();
    assert_eq!(after, sorted, "usage order");
    // Toggling in the row afterwards moves nothing.
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(toggles(&f), after);
}

#[test]
fn a_terminal_that_shrinks_takes_the_focus_off_a_button_that_is_gone() {
    let mut f = offered_many(30, 40);
    to_more(&mut f);
    // Too small for any row: nothing holds the focus.
    render(&mut f.app, SIZE.0, 2);
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(draft(&f).focus, None);
}

#[test]
fn a_failed_add_brings_its_text_back_into_the_input_parked_behind_the_popup() {
    let mut f = adding(&[("bug", 3)]);
    let viewpoint = f.app.viewpoint();
    type_and_draw(&mut f, "keep me");
    let taken = f.app.take_added().unwrap();
    assert_eq!(*f.app.modal(), Modal::None);
    // The prompt opened again before the answer came, and the popup is open over it.
    f.app.handle_key(key(KeyCode::Char('a')));
    offer(&mut f.app, Some(f.nudo), &[("bug", 3)]);
    render(&mut f.app, SIZE.0, SIZE.1);
    to_more(&mut f);
    press(&mut f, KeyCode::Char(' '));
    assert!(matches!(f.app.modal(), Modal::AddLabels { .. }));
    assert!(f.app.restore_added(&taken, &viewpoint));
    press(&mut f, KeyCode::Esc);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "keep me"));
}

#[test]
fn a_click_outside_the_popup_closes_it_and_keeps_the_draft() {
    let mut f = adding(&[("bug", 3)]);
    type_and_draw(&mut f, "keep me");
    to_more(&mut f);
    press(&mut f, KeyCode::Char(' '));
    assert!(matches!(f.app.modal(), Modal::AddLabels { .. }));
    // The draft stays drawn under the popup.
    assert!(f.app.frame_map().input_area.is_some());
    click(&mut f.app, (0, 0));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "keep me"));
}

#[test]
fn a_created_label_can_be_unchecked_and_checked_again_in_the_row() {
    let mut f = adding(&[("bug", 3)]);
    to_more(&mut f);
    press(&mut f, KeyCode::Char(' '));
    type_and_draw(&mut f, "fresh");
    press(&mut f, KeyCode::Enter);
    press(&mut f, KeyCode::Left);
    assert_eq!(draft(&f).focus, Some(Chip::Label("fresh".into())));
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(draft(&f).chosen, Vec::<String>::new());
    // The button stays under the focus, so the next `space` toggles it again.
    assert_eq!(draft(&f).focus, Some(Chip::Label("fresh".into())));
    assert!(toggles(&f).contains(&"fresh".to_string()));
    press(&mut f, KeyCode::Char(' '));
    assert_eq!(draft(&f).chosen, ["fresh"]);
}

#[test]
fn enter_in_a_popup_over_a_restored_input_keeps_the_restored_labels() {
    let mut f = adding(&[("bug", 3), ("docs", 1)]);
    let viewpoint = f.app.viewpoint();
    to_first_toggle(&mut f);
    press(&mut f, KeyCode::Char(' '));
    type_and_draw(&mut f, "keep me");
    let taken = f.app.take_added().unwrap();
    f.app.handle_key(key(KeyCode::Char('a')));
    offer(&mut f.app, Some(f.nudo), &[("bug", 3), ("docs", 1)]);
    render(&mut f.app, SIZE.0, SIZE.1);
    to_more(&mut f);
    press(&mut f, KeyCode::Char(' '));
    assert!(f.app.restore_added(&taken, &viewpoint));
    press(&mut f, KeyCode::Enter);
    assert_eq!(draft(&f).chosen, ["bug"]);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "keep me"));
}

/// The popup of labels open over the new-task input, as the «more…» button opens it.
fn add_labels_shown(f: &Fixture) -> Vec<String> {
    match f.app.modal() {
        Modal::AddLabels { picker, .. } => picker.shown(),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn a_click_outside_the_popup_over_the_input_goes_back_to_the_input_and_one_on_a_row_checks_it() {
    let mut f = adding(&[("bug", 3), ("docs", 1)]);
    type_and_draw(&mut f, "buy milk");
    to_more(&mut f);
    press(&mut f, KeyCode::Char(' '));
    render(&mut f.app, SIZE.0, SIZE.1);
    let rows = f
        .app
        .frame_map()
        .popup
        .as_ref()
        .unwrap()
        .rows
        .expect("the rows are drawn");
    // A click on the second row checks `docs`.
    assert_eq!(click(&mut f.app, (rows.x + 6, rows.y + 1)), None);
    assert_eq!(add_labels_shown(&f), ["[ ] bug", "[x] docs"]);
    // A click outside does what `esc` does: back to the input, which stays open with its
    // text, and the popup's checks are dropped.
    render(&mut f.app, SIZE.0, SIZE.1);
    let popup = f
        .app
        .frame_map()
        .popup
        .as_ref()
        .expect("the popup is drawn")
        .area;
    assert!(popup.x > 0);
    assert_eq!(click(&mut f.app, (0, popup.y)), None);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "buy milk"));
    assert_eq!(draft(&f).chosen, Vec::<String>::new());
}

#[test]
fn a_click_on_a_row_of_a_scrolled_popup_checks_the_row_under_it() {
    let mut f = offered_many(16, 40);
    to_more(&mut f);
    f.app.handle_key(key(KeyCode::Char(' ')));
    // Down past the rows in view, so that the popup scrolls.
    for _ in 0..20 {
        f.app.handle_key(key(KeyCode::Down));
        render(&mut f.app, SIZE.0, 16);
    }
    let scroll = f
        .app
        .frame_map()
        .picker_scroll()
        .expect("the popup is drawn");
    assert!(scroll > 0, "the popup scrolled");
    let rows = f
        .app
        .frame_map()
        .popup
        .as_ref()
        .unwrap()
        .rows
        .expect("the rows are drawn");
    let screen = render(&mut f.app, SIZE.0, 16);
    let line = screen.lines().nth(usize::from(rows.y)).unwrap();
    let name = format!("label-{scroll:02}");
    assert!(line.contains(&name), "{name}: {screen}");
    assert_eq!(click(&mut f.app, (rows.x + 6, rows.y)), None);
    let checked = match f.app.modal() {
        Modal::AddLabels { picker, .. } => picker.checked(),
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(checked, [name]);
}

#[test]
fn a_click_on_the_row_that_creates_a_label_creates_it_checked() {
    let mut f = adding(&[("bug", 3)]);
    to_more(&mut f);
    press(&mut f, KeyCode::Char(' '));
    type_and_draw(&mut f, "fresh");
    let rows = f
        .app
        .frame_map()
        .popup
        .as_ref()
        .unwrap()
        .rows
        .expect("the rows are drawn");
    assert_eq!(add_labels_shown(&f), ["+ fresh"]);
    assert_eq!(click(&mut f.app, (rows.x + 4, rows.y)), None);
    assert_eq!(add_labels_shown(&f), ["[ ] bug", "[x] fresh"]);
    assert_eq!(press(&mut f, KeyCode::Enter), None);
    assert_eq!(draft(&f).chosen, ["fresh"]);
}

#[test]
fn only_the_five_most_used_labels_are_shown_and_the_rest_are_counted() {
    let names: Vec<(String, u64)> = (0..8).map(|n| (format!("l{n}"), 8 - n)).collect();
    let names: Vec<(&str, u64)> = names.iter().map(|(n, o)| (n.as_str(), *o)).collect();
    let mut f = adding(&names);
    assert_eq!(toggles(&f), ["l0", "l1", "l2", "l3", "l4"]);
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    assert!(screen.contains(&fl!("tui-add-more", count = 3)), "{screen}");
}

#[test]
fn a_pinned_label_outside_the_five_takes_the_fifth_place() {
    let names: Vec<(String, u64)> = (0..8).map(|n| (format!("l{n}"), 8 - n)).collect();
    let names: Vec<(&str, u64)> = names.iter().map(|(n, o)| (n.as_str(), *o)).collect();
    let mut f = adding(&names);
    let Modal::Input(mut input) = f.app.take_modal() else {
        panic!("the input is open");
    };
    input
        .draft_mut()
        .expect("the draft")
        .pinned
        .push("l7".into());
    f.app.open(Modal::Input(input));
    render(&mut f.app, SIZE.0, SIZE.1);
    assert_eq!(toggles(&f), ["l0", "l1", "l2", "l3", "l7"]);
}

#[test]
fn a_label_looks_like_a_label_of_a_task_and_checking_it_adds_a_tick_in_the_room_it_has() {
    let mut f = adding(&[("bug", 3), ("docs", 2)]);
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    assert!(!screen.contains('·'), "{screen}");
    let rect = |f: &Fixture, name: &str| {
        (f.app.frame_map().add_chips.iter())
            .find(|(_, chip)| *chip == Chip::Label(name.into()))
            .map(|(rect, _)| *rect)
            .expect("drawn")
    };
    let (bug, docs) = (rect(&f, "bug"), rect(&f, "docs"));
    // A box with a space on each side, in the label's own color, checked or not.
    assert_eq!(bug.width, 5);
    assert_eq!(docs.x, bug.right() + 1);
    to_first_toggle(&mut f);
    press(&mut f, KeyCode::Char(' '));
    let screen = render(&mut f.app, SIZE.0, SIZE.1);
    assert!(screen.contains("✓ bug"), "{screen}");
    let (checked, next) = (rect(&f, "bug"), rect(&f, "docs"));
    assert_eq!(checked.width, 7);
    assert_eq!(next.x, checked.right() + 1);
    assert_eq!(next.y, bug.y);
}
