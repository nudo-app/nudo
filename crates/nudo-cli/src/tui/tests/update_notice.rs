//! The notice of a newer version in the header (ADR 0161): shown when GitHub's latest
//! release is newer than the running one, with the command of how nudo was installed, and
//! nothing when it is not, when checking is off or when the channel is unknown.

use super::screens::{assert_screen, standard};
use crate::install_channel::Channel;
use crate::tui::runtime::msg::{Background, BgMsg};
use crate::tui::runtime::update_check::Checked;
use crate::tui::shared::update::Update;

fn knowing(latest: &str, channel: Option<Channel>) -> Update {
    Update::new(latest.into(), 1_800_000_000, channel)
}

fn header(f: &mut super::Fixture) -> String {
    f.screen().lines().next().unwrap().to_owned()
}

#[test]
fn a_newer_version_shows_as_an_arrow_and_the_version_alone() {
    let mut f = standard(100, 8);
    f.app
        .set_update(knowing("v99.0.0", Some(Channel::Homebrew)));
    let header = header(&mut f);
    assert!(header.contains("↑ v99.0.0"), "{header}");
    assert!(
        !header.contains("available") && !header.contains("brew"),
        "{header}"
    );
    assert_screen(
        "update_notice",
        "the notice of a newer version, the version alone, in a wide header",
        &mut f,
    );
}

#[test]
fn on_a_narrow_header_it_keeps_the_version() {
    let mut f = standard(44, 8);
    f.app.set_update(knowing("99.0.0", Some(Channel::Crates)));
    let header = header(&mut f);
    assert!(header.contains("↑ v99.0.0"), "{header}");
    assert_screen(
        "update_notice_narrow",
        "the notice of a newer version in a narrow header",
        &mut f,
    );
}

#[test]
fn nothing_shows_when_the_latest_is_not_newer_or_checking_is_off() {
    let mut f = standard(100, 8);
    for update in [
        knowing(nudo_core::VERSION, Some(Channel::Homebrew)),
        knowing("0.0.1", Some(Channel::Homebrew)),
        knowing("99.0.0", None),
        knowing("99.0.0", Some(Channel::Unknown)),
        knowing("", Some(Channel::Homebrew)),
    ] {
        f.app.set_update(update);
        let header = header(&mut f);
        assert!(!header.contains("↑ v"), "{header}");
    }
}

#[test]
fn an_answer_of_the_check_is_kept_and_shown() {
    let mut f = standard(100, 8);
    f.app.set_update(knowing("", Some(Channel::Homebrew)));
    let background = Background::channel();
    background
        .sender()
        .send(
            Checked {
                latest: Some("99.1.0".into()),
                at: 1_900_000_000,
            }
            .into(),
        )
        .unwrap();
    let Some(BgMsg::Update(checked)) = background.try_recv() else {
        panic!("the answer comes as an update");
    };
    f.app.record_update(checked.latest, checked.at);
    assert_eq!(f.app.update().checked_at(), 1_900_000_000);
    assert!(header(&mut f).contains("↑ v99.1.0"));
}

#[test]
fn a_failed_check_keeps_the_notice_of_what_was_known() {
    let mut f = standard(100, 8);
    f.app.set_update(knowing("99.0.0", Some(Channel::Homebrew)));
    f.app.record_update(None, 1_900_000_000);
    assert!(header(&mut f).contains("↑ v99.0.0"));
    assert_eq!(f.app.update().checked_at(), 1_900_000_000);
}
