//! Updating from the versions dialog (ADR 0167): `u` asks, the question says what the
//! relaunch costs, a yes hands the terminal to the update, and the TUI that replaces this one
//! opens where it was.

use nudo_core::model::TaskId;

use super::fake_io::*;
use super::screens::standard;
use super::*;
use crate::install_channel::Channel;
use crate::tui::app::LoadState;
use crate::tui::app::drafts::DraftKey;
use crate::tui::shared::resume::{Resume, ResumeView};
use crate::tui::shared::update::Update;

fn knowing(latest: &str) -> Update {
    Update::new(latest.into(), 1_800_000_000, Some(Channel::Homebrew)).with_nudod(true)
}

/// Asks to update from the dialog, as the user does, and returns the screen.
fn asked(f: &mut Fixture) -> String {
    f.app.set_update(knowing("99.0.0"));
    f.press(KeyCode::Char('v'));
    f.press(KeyCode::Char('u'));
    f.screen()
}

#[test]
fn u_asks_and_y_updates_while_n_goes_back() {
    let mut f = standard(100, 30);
    let screen = asked(&mut f);
    assert!(matches!(f.app.modal(), Modal::Confirm(_)), "{screen}");
    assert!(
        screen.contains("Update nudo and nudod now? y/n"),
        "{screen}"
    );
    assert!(!screen.contains("unsaved"), "{screen}");
    f.press(KeyCode::Char('n'));
    assert_eq!(*f.app.modal(), Modal::None);

    asked(&mut f);
    assert_eq!(f.press(KeyCode::Char('y')), Some(Effect::Upgrade));
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn nothing_to_update_means_no_question() {
    let mut f = standard(100, 30);
    f.press(KeyCode::Char('v'));
    f.press(KeyCode::Char('u'));
    assert!(matches!(f.app.modal(), Modal::Versions(_)));
}

#[test]
fn the_question_counts_the_drafts_that_will_be_lost() {
    let mut f = standard(100, 30);
    f.app.store_draft(DraftKey::Notes(f.later), "one".into());
    let screen = asked(&mut f);
    assert!(
        screen.contains("1 unsaved draft will be lost. y/n"),
        "{screen}"
    );
    f.press(KeyCode::Esc);
    f.app.store_draft(DraftKey::Notes(f.today), "two".into());
    f.app
        .store_draft(DraftKey::Comment(f.today), "three".into());
    let screen = asked(&mut f);
    assert!(
        screen.contains("3 unsaved drafts will be lost. y/n"),
        "{screen}"
    );
}

#[test]
fn the_new_nudo_opens_the_view_and_the_task_of_this_one() {
    let mut f = standard(100, 30);
    f.app.open_view(View::Project(f.other));
    let id = f.app.selected_task().map(|t| t.id).unwrap();
    let at = f.app.resume_point();
    assert_eq!(
        at,
        Resume::new(ResumeView::Project { id: f.other }, Some(id))
    );

    f.app.open_view(View::Today);
    f.app.set_resume(at);
    assert!(f.app.open_resumed().0);
    assert_eq!(f.app.list().view(), View::Project(f.other));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(id));
    // Once.
    assert_eq!(f.app.open_resumed(), (false, None));
}

#[test]
fn every_global_view_comes_back() {
    for (view, expected) in [
        (ResumeView::Today, View::Today),
        (ResumeView::Upcoming, View::Upcoming),
        (ResumeView::All, View::All),
    ] {
        let mut f = standard(100, 30);
        f.app.set_resume(Resume::new(view, None));
        f.app.open_resumed();
        assert_eq!(f.app.list().view(), expected);
    }
}

#[test]
fn a_project_that_is_gone_leaves_the_view_alone() {
    let mut f = standard(100, 30);
    let before = f.app.list().view();
    let gone = nudo_core::model::ProjectId::from_uuid(uuid::Uuid::from_u128(99));
    f.app
        .set_resume(Resume::new(ResumeView::Project { id: gone }, None));
    assert_eq!(f.app.open_resumed(), (false, None));
    assert_eq!(f.app.list().view(), before);
}

#[test]
fn a_task_that_is_not_in_the_view_is_not_selected() {
    let mut f = standard(100, 30);
    let unknown = TaskId::from_uuid(uuid::Uuid::from_u128(98));
    f.app
        .set_resume(Resume::new(ResumeView::All, Some(unknown)));
    f.app.open_resumed();
    assert_eq!(f.app.list().view(), View::All);
    assert_ne!(f.app.selected_task().map(|t| t.id), Some(unknown));
}

#[test]
fn it_waits_for_the_data_and_for_what_is_being_typed() {
    let mut f = standard(100, 30);
    f.app.set_resume(Resume::new(ResumeView::All, None));
    f.app.set_load_state(LoadState::Loading);
    assert_eq!(f.app.open_resumed(), (false, None));
    f.app.set_load_state(LoadState::Ready);
    f.press(KeyCode::Char('a'));
    assert!(matches!(f.app.modal(), Modal::Input(_)));
    assert_eq!(f.app.open_resumed(), (false, None));
    f.press(KeyCode::Esc);
    assert!(f.app.open_resumed().0);
    assert_eq!(f.app.list().view(), View::All);
}

#[test]
fn the_resume_holds_no_draft() {
    let mut f = standard(100, 30);
    f.app
        .store_draft(DraftKey::Notes(f.later), "secret words".into());
    let json = f.app.resume_point().to_json();
    assert!(!json.contains("secret"), "{json}");
}

/// A session with a draft and the dialog asking to update, as a script does it.
fn updating() -> Session {
    let mut s = session(&["buy milk"]);
    s.app.set_update(knowing("99.0.0"));
    s
}

#[test]
fn a_confirmed_update_hands_over_the_place_and_saves_what_is_remembered() {
    let s = updating();
    let inbox = s.inbox;
    let ran = s.run(vec![
        shows("buy milk"),
        press('v'),
        press('u'),
        shows("Update nudo and nudod now?"),
        press('y'),
        until("the update", |io| !io.upgraded.is_empty()),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.upgraded.len(), 1);
    assert_eq!(ran.io.upgraded[0].view, ResumeView::Project { id: inbox });
    assert!(
        ran.io.mouse_changes.ends_with(&[false, true]),
        "{:?}",
        ran.io.mouse_changes
    );
}

#[test]
fn a_failed_update_leaves_the_session_as_it_was_and_says_so() {
    let mut s = updating();
    let task = TaskId::from_uuid(uuid::Uuid::from_u128(5));
    s.app.store_draft(DraftKey::Comment(task), "kept".into());
    let ran = s.run(vec![
        shows("buy milk"),
        act(|io| io.upgrade_error = Some("the update failed".into())),
        press('v'),
        press('u'),
        press('y'),
        shows("the update failed"),
        press('1'),
        shows("buy milk"),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.upgraded.len(), 1);
    assert_eq!(ran.app.session().drafts().count(), 1, "drafts kept");
    assert_eq!(ran.app.list().view(), View::Today);
}

/// Tells the app that the binary on disk is already `version`, as the watch of the binary
/// does once it was replaced.
fn replaced(f: &mut Fixture, version: &str) {
    f.app.set_update(knowing("99.0.0"));
    f.app.set_installed(Some(version.into()));
}

#[test]
fn an_installed_version_shows_in_the_header_with_the_arrow_that_goes_round() {
    let mut f = standard(100, 30);
    f.app.set_update(knowing("99.0.0"));
    assert!(f.screen().contains("↑ v99.0.0"), "{}", f.screen());
    replaced(&mut f, "0.9.0");
    let screen = f.screen();
    assert!(screen.contains("↻ v0.9.0"), "{screen}");
    assert!(!screen.contains("↑ v99.0.0"), "{screen}");
    f.app.set_installed(None);
    assert!(f.screen().contains("↑ v99.0.0"), "back to the release");
}

#[test]
fn the_dialog_of_an_installed_version_offers_r_and_no_update() {
    let mut f = standard(100, 30);
    replaced(&mut f, "0.9.0");
    f.press(KeyCode::Char('v'));
    let screen = f.screen();
    assert!(screen.contains("↻ v0.9.0"), "{screen}");
    assert!(screen.contains("already installed on disk"), "{screen}");
    assert!(screen.contains("r relaunch   esc close"), "{screen}");
    assert!(!screen.contains("To update, run"), "{screen}");
    assert!(!screen.contains("u update"), "{screen}");
    f.press(KeyCode::Char('u'));
    assert!(
        matches!(f.app.modal(), Modal::Versions(_)),
        "no update to ask"
    );
}

#[test]
fn a_newer_server_beside_an_installed_version_offers_r_and_mentions_no_command() {
    let mut f = standard(100, 30);
    f.app.set_server_api(Some(nudo_core::api::API_VERSION + 1));
    f.app.set_server_version(Some(nudo_core::SEMVER));
    replaced(&mut f, "0.9.0");
    f.press(KeyCode::Char('v'));
    let screen = f.screen();
    assert!(screen.contains("newer API level ("), "{screen}");
    assert!(screen.contains("already installed on disk"), "{screen}");
    assert!(screen.contains("r relaunch"), "{screen}");
    assert!(!screen.contains("command below"), "{screen}");
}

#[test]
fn r_asks_and_y_relaunches_without_updating() {
    let mut f = standard(100, 30);
    replaced(&mut f, "0.9.0");
    f.press(KeyCode::Char('v'));
    f.press(KeyCode::Char('r'));
    let screen = f.screen();
    assert!(screen.contains("Relaunch nudo now? y/n"), "{screen}");
    assert!(!screen.contains("unsaved"), "{screen}");
    f.press(KeyCode::Char('n'));
    assert_eq!(*f.app.modal(), Modal::None);

    f.press(KeyCode::Char('v'));
    f.press(KeyCode::Char('r'));
    assert_eq!(f.press(KeyCode::Char('y')), Some(Effect::Relaunch));
}

#[test]
fn the_relaunch_counts_the_drafts_that_will_be_lost() {
    let mut f = standard(100, 30);
    f.app.store_draft(DraftKey::Notes(f.later), "one".into());
    replaced(&mut f, "0.9.0");
    f.press(KeyCode::Char('v'));
    f.press(KeyCode::Char('r'));
    let screen = f.screen();
    assert!(
        screen.contains("1 unsaved draft will be lost. y/n"),
        "{screen}"
    );
}

#[test]
fn r_does_nothing_when_the_binary_was_not_replaced() {
    let mut f = standard(100, 30);
    f.app.set_update(knowing("99.0.0"));
    f.press(KeyCode::Char('v'));
    f.press(KeyCode::Char('r'));
    assert!(matches!(f.app.modal(), Modal::Versions(_)));
}

#[test]
fn a_confirmed_relaunch_hands_over_the_place_without_running_the_update() {
    let mut s = updating();
    s.app.set_installed(Some("0.9.0".into()));
    let inbox = s.inbox;
    let ran = s.run(vec![
        shows("buy milk"),
        press('v'),
        press('r'),
        shows("Relaunch nudo now?"),
        press('y'),
        until("the relaunch", |io| !io.relaunched.is_empty()),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.relaunched.len(), 1);
    assert_eq!(ran.io.relaunched[0].view, ResumeView::Project { id: inbox });
    assert!(ran.io.upgraded.is_empty(), "nothing was updated");
}

#[test]
fn a_relaunch_that_does_not_start_leaves_the_session_as_it_was() {
    let mut s = updating();
    s.app.set_installed(Some("0.9.0".into()));
    let task = TaskId::from_uuid(uuid::Uuid::from_u128(5));
    s.app.store_draft(DraftKey::Comment(task), "kept".into());
    let ran = s.run(vec![
        shows("buy milk"),
        act(|io| io.upgrade_error = Some("cannot start nudo".into())),
        press('v'),
        press('r'),
        press('y'),
        shows("cannot start nudo"),
        interrupt(),
    ]);
    assert!(ran.result.is_ok(), "{:?}", ran.result);
    assert_eq!(ran.io.relaunched.len(), 1);
    assert_eq!(ran.app.session().drafts().count(), 1, "drafts kept");
}
