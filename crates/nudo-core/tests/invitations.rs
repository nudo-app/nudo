//! Invitations in the store: a code that creates a user when it is redeemed.

use chrono::{TimeDelta, Utc};
use nudo_core::api::INVITATION_CODE_HOURS;
use nudo_core::{Error, Store, TextField};

#[test]
fn an_invitation_lasts_twenty_four_hours_and_creates_nobody_until_it_is_redeemed() {
    let mut store = Store::open_in_memory().unwrap();
    let now = Utc::now();
    let invitation = store.create_invitation("ana", now).unwrap();
    assert_eq!(INVITATION_CODE_HOURS, 24);
    assert_eq!(invitation.expires_at, now + TimeDelta::hours(24));
    assert_eq!(store.users().unwrap().len(), 1, "only the admin");
}

#[test]
fn redeeming_creates_the_user_and_a_session_of_theirs_once() {
    let mut store = Store::open_in_memory().unwrap();
    let now = Utc::now();
    let code = store.create_invitation("ana", now).unwrap().code;

    let paired = store.redeem_pairing(&code, now).unwrap().unwrap();
    assert!(paired.invited);
    assert_eq!(paired.session.device_name, "ana");
    let ana = store.user(paired.session.user_id).unwrap().unwrap();
    assert_eq!((ana.name.as_str(), ana.is_admin), ("ana", false));
    assert_ne!(ana.id, store.ensure_admin().unwrap());
    assert_eq!(store.active_sessions_of(ana.id).unwrap().len(), 1);

    assert!(store.redeem_pairing(&code, now).unwrap().is_none());
    assert_eq!(store.users().unwrap().len(), 2);
}

#[test]
fn an_invitation_expires_after_24_hours() {
    let mut store = Store::open_in_memory().unwrap();
    let now = Utc::now();
    let code = store.create_invitation("ana", now).unwrap().code;
    let late = now + TimeDelta::hours(24) + TimeDelta::seconds(1);
    assert!(store.redeem_pairing(&code, late).unwrap().is_none());
    assert_eq!(store.users().unwrap().len(), 1);
    // The last moment it works.
    let code = store.create_invitation("ana", now).unwrap().code;
    let edge = now + TimeDelta::hours(24) - TimeDelta::seconds(1);
    assert!(store.redeem_pairing(&code, edge).unwrap().is_some());
}

#[test]
fn a_new_invitation_for_the_same_name_replaces_the_pending_one() {
    let mut store = Store::open_in_memory().unwrap();
    let now = Utc::now();
    let first = store.create_invitation("ana", now).unwrap().code;
    // The same name in another case is the same name.
    let second = store.create_invitation("ANA", now).unwrap().code;
    let other = store.create_invitation("bob", now).unwrap().code;
    assert!(store.redeem_pairing(&first, now).unwrap().is_none());
    assert!(store.redeem_pairing(&second, now).unwrap().is_some());
    assert!(store.redeem_pairing(&other, now).unwrap().is_some());
    let err = store.create_invitation("Ana", now).unwrap_err();
    assert!(matches!(err, Error::UserNameTaken { .. }), "{err:?}");
}

#[test]
fn a_name_must_be_a_name() {
    let mut store = Store::open_in_memory().unwrap();
    let now = Utc::now();
    for bad in ["", "   ", &"x".repeat(101)] {
        let err = store.create_invitation(bad, now).unwrap_err();
        assert!(matches!(err, Error::Invalid(_)), "{bad:?}: {err:?}");
    }
    let err = store.create_invitation("a\nb", now).unwrap_err();
    assert!(matches!(err, Error::ControlCharacter { .. }), "{err:?}");
    let err = store.create_invitation("ADMIN", now).unwrap_err();
    assert!(matches!(err, Error::UserNameTaken { .. }), "{err:?}");
}

#[test]
fn the_device_name_of_a_redeem_is_for_invitations_only() {
    let mut store = Store::open_in_memory().unwrap();
    let now = Utc::now();
    let code = store.create_invitation("ana", now).unwrap().code;
    let paired = store
        .redeem_pairing_as(&code, Some("  Ana's phone "), now)
        .unwrap()
        .unwrap();
    assert_eq!(paired.session.device_name, "Ana's phone");

    let code = store.create_pairing("laptop", now).unwrap().code;
    let paired = store
        .redeem_pairing_as(&code, Some("other"), now)
        .unwrap()
        .unwrap();
    assert!(!paired.invited);
    assert_eq!(paired.session.device_name, "laptop");
}

#[test]
fn a_user_name_follows_the_rule_of_other_names() {
    let mut store = Store::open_in_memory().unwrap();
    let now = Utc::now();
    let err = store.create_invitation("an\u{202e}a", now).unwrap_err();
    assert!(
        matches!(
            err,
            Error::ControlCharacter {
                field: TextField::UserName,
                found: '\u{202e}'
            }
        ),
        "{err:?}"
    );
    store.create_invitation("an\u{200f}a", now).unwrap();
}
