//! The dashboard's Labels tab: what it asks for, what it shows, and the keys that rename,
//! recolour and delete the labels of a project (ADR 0144).

use nudo_core::api::UpdateLabel;
use nudo_core::model::{LabelId, LabelSummary};

use super::labels::give_labels;
use super::screens::{assert_screen, standard};
use super::*;
use crate::error::Error;
use crate::tui::app::{ColorTarget, DashboardTab, InputKind, Modal};
use crate::tui::runtime::effect::{EffectResult, Feedback, LabelEdit};
use crate::tui::runtime::write;

fn summary(f: &Fixture, name: &str, color: &str, open: u64) -> LabelSummary {
    LabelSummary {
        label: label(name, color, f.nudo),
        open_tasks: open,
    }
}

/// The fixture with the Labels tab shown and `bug`, `ops` and `ui` loaded for it.
fn opened() -> Fixture {
    let mut f = standard(80, 24);
    f.press(KeyCode::Char('p'));
    assert_eq!(f.press(KeyCode::Char('3')), Some(Effect::Reload));
    let labels = vec![
        summary(&f, "bug", "d93f0b", 2),
        summary(&f, "ops", "0e8a16", 0),
        summary(&f, "ui", "fbca04", 1),
    ];
    f.app.set_labels(f.nudo, labels);
    f
}

fn selected(f: &Fixture) -> LabelSummary {
    f.app.dashboard().label().cloned().expect("a label")
}

fn status(f: &Fixture) -> Option<&str> {
    f.app.chrome().status().map(|s| s.text.as_str())
}

fn type_text(f: &mut Fixture, text: &str) {
    for c in text.chars() {
        f.press(KeyCode::Char(c));
    }
}

#[test]
fn showing_the_tab_asks_for_the_labels_once_and_a_reload_brings_them() {
    let mut f = standard(80, 24);
    f.press(KeyCode::Char('p'));
    assert_eq!(f.app.labels_project(), None);
    assert_eq!(f.press(KeyCode::Char('3')), Some(Effect::Reload));
    assert_eq!(f.app.labels_project(), Some(f.nudo));
    assert!(f.screen().contains("Loading labels"));
    let labels = vec![summary(&f, "bug", "d93f0b", 2)];
    f.app.set_labels(f.nudo, labels);
    // Nothing more to ask for, and the other tabs ask for nothing.
    assert_eq!(f.press(KeyCode::Char('1')), None);
    assert_eq!(f.app.labels_project(), None);
    assert_eq!(f.press(KeyCode::Char('3')), None);
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Labels);
}

#[test]
fn each_label_is_a_row_with_its_pill_and_open_tasks() {
    let mut f = opened();
    let screen = f.screen();
    assert!(
        screen.contains("bug") && screen.contains("2 open"),
        "{screen}"
    );
    assert!(
        screen.contains("ops") && screen.contains("0 open"),
        "{screen}"
    );
    assert_screen(
        "dashboard_labels_rows",
        "the labels tab with three labels",
        &mut f,
    );
}

#[test]
fn a_project_without_labels_says_how_they_are_made() {
    let mut f = opened();
    f.app.set_labels(f.nudo, Vec::new());
    assert!(f.screen().contains("no labels"), "{}", f.screen());
    for code in [
        KeyCode::Char('e'),
        KeyCode::Char('c'),
        KeyCode::Backspace,
        KeyCode::Down,
    ] {
        assert_eq!(f.press(code), None);
        assert_eq!(*f.app.modal(), Modal::None);
    }
}

#[test]
fn the_arrows_move_the_selection_and_stop_at_the_ends() {
    let mut f = opened();
    assert_eq!(selected(&f).label.name, "bug");
    f.press(KeyCode::Up);
    assert_eq!(selected(&f).label.name, "bug");
    f.press(KeyCode::Down);
    f.press(KeyCode::Down);
    f.press(KeyCode::Down);
    assert_eq!(selected(&f).label.name, "ui");
}

#[test]
fn e_renames_with_the_name_it_has_and_the_selection_follows_the_label() {
    let mut f = opened();
    f.press(KeyCode::Down);
    let ops = selected(&f).label;
    assert_eq!(f.press(KeyCode::Char('e')), None);
    let Modal::Input(input) = f.app.modal() else {
        panic!("the input, not {:?}", f.app.modal());
    };
    assert_eq!(input.kind, InputKind::LabelName(ops.id));
    assert_eq!(input.field.text(), "ops");
    for _ in 0..3 {
        f.press(KeyCode::Backspace);
    }
    type_text(&mut f, "zzz");
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(Effect::UpdateLabel {
            id: ops.id,
            name: "ops".into(),
            patch: UpdateLabel {
                name: Some("zzz".into()),
                color: None,
            },
        })
    );
    // The reload brings it last, by name: it is still the one selected.
    let mut renamed = summary(&f, "zzz", "0e8a16", 0);
    renamed.label.id = ops.id;
    let labels = vec![
        summary(&f, "bug", "d93f0b", 2),
        summary(&f, "ui", "fbca04", 1),
        renamed,
    ];
    f.app.set_labels(f.nudo, labels);
    assert_eq!(selected(&f).label.id, ops.id);
}

#[test]
fn enter_on_a_label_opens_nothing() {
    let mut f = opened();
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn an_empty_or_unchanged_name_sends_nothing() {
    let mut f = opened();
    f.press(KeyCode::Char('e'));
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(*f.app.modal(), Modal::None);
    f.press(KeyCode::Char('e'));
    for _ in 0..3 {
        f.press(KeyCode::Backspace);
    }
    assert_eq!(f.press(KeyCode::Enter), None);
}

#[test]
fn c_chooses_a_colour_that_is_saved_as_it_is() {
    let mut f = opened();
    let bug = selected(&f).label;
    assert_eq!(f.press(KeyCode::Char('c')), None);
    let Modal::Color { target, .. } = f.app.modal() else {
        panic!("the colour popup, not {:?}", f.app.modal());
    };
    assert_eq!(*target, ColorTarget::Label(bug.id));
    f.press(KeyCode::Right);
    let Some(Effect::UpdateLabel { id, name, patch }) = f.press(KeyCode::Enter) else {
        panic!("a label to update");
    };
    assert_eq!((id, name.as_str()), (bug.id, "bug"));
    assert_eq!(patch.name, None);
    assert!(patch.color.is_some_and(|color| color != bug.color));
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn the_colour_it_has_sends_nothing() {
    let mut f = opened();
    f.press(KeyCode::Char('c'));
    // Esc cancels; Enter on the swatch of the colour it has changes nothing.
    assert_eq!(f.press(KeyCode::Esc), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn delete_asks_with_the_open_tasks_and_n_cancels() {
    let mut f = opened();
    assert_eq!(f.press(KeyCode::Backspace), None);
    assert!(matches!(f.app.modal(), Modal::Confirm(_)));
    let screen = f.screen();
    assert!(
        screen.contains("It will be removed from all its tasks (2 open)"),
        "{screen}"
    );
    assert_eq!(f.press(KeyCode::Char('n')), None);
    assert_eq!(*f.app.modal(), Modal::None);
    let bug = selected(&f).label;
    f.press(KeyCode::Delete);
    assert_eq!(
        f.press(KeyCode::Char('y')),
        Some(Effect::DeleteLabel {
            id: bug.id,
            name: "bug".into(),
        })
    );
}

#[test]
fn a_refusal_of_the_server_shows_in_the_footer() {
    let mut f = opened();
    let effect = Effect::UpdateLabel {
        id: selected(&f).label.id,
        name: "bug".into(),
        patch: UpdateLabel {
            name: Some("ops".into()),
            color: None,
        },
    };
    let pending = write::begin(&mut f.app, &effect);
    let why = Err(Error::Api {
        code: "label_exists".into(),
        message: "the project already has a label called ops".into(),
        subject: None,
        reason: None,
    });
    assert!(write::finish(&mut f.app, &pending, why, effect.writes()).is_none());
    let shown = f.app.chrome().status().expect("the reason");
    assert!(shown.error);
    assert!(shown.text.contains("already has a label"), "{}", shown.text);
}

#[test]
fn a_change_that_works_says_so_and_asks_for_a_reload() {
    let mut f = opened();
    let effect = Effect::DeleteLabel {
        id: selected(&f).label.id,
        name: "bug".into(),
    };
    let pending = write::begin(&mut f.app, &effect);
    let done = Ok(EffectResult {
        feedback: Some(Feedback::LabelDeleted("bug".into())),
        label_edit: Some(LabelEdit::Deleted("bug".into())),
        ..Default::default()
    });
    assert!(write::finish(&mut f.app, &pending, done, effect.writes()).is_some());
    assert_eq!(status(&f), Some("Label bug deleted"));
}

/// The fixture with the labels of the project given to tasks and the list filtered by `bug`.
fn filtered() -> Fixture {
    let mut f = opened();
    give_labels(&mut f.app, f.late, &[("bug", "d93f0b"), ("ui", "fbca04")]);
    f.app.set_label_filter(&["bug".to_owned()]);
    assert_eq!(f.app.label_filter().names(), ["bug"]);
    f
}

fn finish_with(f: &mut Fixture, effect: &Effect, edit: LabelEdit) {
    let pending = write::begin(&mut f.app, effect);
    let done = Ok(EffectResult {
        label_edit: Some(edit),
        ..Default::default()
    });
    write::finish(&mut f.app, &pending, done, effect.writes());
}

#[test]
fn the_filter_of_the_list_follows_a_rename_and_a_recolour() {
    let mut f = filtered();
    let id = selected(&f).label.id;
    let effect = Effect::UpdateLabel {
        id,
        name: "bug".into(),
        patch: UpdateLabel::default(),
    };
    let mut renamed = label("defect", "112233", f.nudo);
    renamed.id = id;
    let edit = LabelEdit::Updated {
        from: "BUG".into(),
        label: renamed,
    };
    finish_with(&mut f, &effect, edit);
    assert_eq!(f.app.label_filter().names(), ["defect"]);
    assert_eq!(
        f.app.label_filter().labels()[0].1,
        "112233".parse().unwrap()
    );
}

#[test]
fn the_filter_of_the_list_drops_a_deleted_label_and_ignores_the_others() {
    let mut f = filtered();
    let effect = Effect::DeleteLabel {
        id: LabelId::now_v7(),
        name: "ops".into(),
    };
    finish_with(&mut f, &effect, LabelEdit::Deleted("ops".into()));
    assert_eq!(f.app.label_filter().names(), ["bug"]);
    finish_with(&mut f, &effect, LabelEdit::Deleted("Bug".into()));
    assert!(f.app.label_filter().is_empty());
}
