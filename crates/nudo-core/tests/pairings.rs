//! Pairing codes in the store (ADR 0048).

use chrono::{TimeDelta, Utc};
use nudo_core::api::{
    PAIRING_ALPHABET, PAIRING_CODE_MINUTES, display_pairing_code, normalize_pairing_code,
};
use nudo_core::store::hash_token;
use nudo_core::{Error, Store};

#[test]
fn a_code_is_normalised_and_displayed_in_two_groups() {
    assert_eq!(normalize_pairing_code(" abcd-ef gh\n"), "ABCDEFGH");
    assert_eq!(display_pairing_code("ABCDEFGH"), "ABCD-EFGH");
    assert_eq!(display_pairing_code("ABC"), "ABC");
    assert_eq!(display_pairing_code(""), "");
}

#[test]
fn a_new_code_has_eight_crockford_characters_and_lasts_ten_minutes() {
    let mut store = Store::open_in_memory().unwrap();
    let now = Utc::now();
    let pairing = store.create_pairing("phone", now).unwrap();
    assert_eq!(
        pairing.expires_at,
        now + TimeDelta::minutes(PAIRING_CODE_MINUTES)
    );
    assert_eq!(PAIRING_CODE_MINUTES, 10);
    assert_eq!(pairing.code.len(), 9);
    assert_eq!(pairing.code.as_bytes()[4], b'-');
    let plain = normalize_pairing_code(&pairing.code);
    assert!(
        plain.bytes().all(|b| PAIRING_ALPHABET.contains(&b)),
        "{plain}"
    );
    assert_ne!(
        pairing.code,
        store.create_pairing("phone", now).unwrap().code
    );
}

#[test]
fn a_code_is_redeemed_once_for_a_session_with_the_name_it_was_given() {
    let mut store = Store::open_in_memory().unwrap();
    let now = Utc::now();
    let pairing = store.create_pairing("  phone ", now).unwrap();

    // As typed by a person: lowercase and with a space instead of the hyphen.
    let typed = pairing.code.to_lowercase().replace('-', " ");
    let paired = store.redeem_pairing(&typed, now).unwrap().unwrap();
    assert_eq!(paired.session.device_name, "phone");
    assert!(!paired.session.from_env);
    let found = store
        .session_by_hash(&hash_token(&paired.token))
        .unwrap()
        .unwrap();
    assert_eq!(found, paired.session);

    assert_eq!(store.redeem_pairing(&pairing.code, now).unwrap(), None);
    assert_eq!(store.session_count().unwrap(), 1);
}

#[test]
fn a_wrong_or_expired_code_redeems_nothing() {
    let mut store = Store::open_in_memory().unwrap();
    let now = Utc::now();
    let pairing = store.create_pairing("phone", now).unwrap();

    for wrong in ["", "0000-0000", "ABCD", "not a code"] {
        assert_eq!(store.redeem_pairing(wrong, now).unwrap(), None, "{wrong:?}");
    }
    let expiry = pairing.expires_at;
    assert_eq!(store.redeem_pairing(&pairing.code, expiry).unwrap(), None);
    assert_eq!(store.session_count().unwrap(), 0);
    // An expired code was not used up: it is just late, and it stays late.
    let before = expiry - TimeDelta::seconds(1);
    assert!(
        store
            .redeem_pairing(&pairing.code, before)
            .unwrap()
            .is_some()
    );
}

#[test]
fn creating_a_code_deletes_the_expired_and_used_ones() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("nudo.db");
    let mut store = Store::open(&db).unwrap();
    let count = || -> i64 {
        rusqlite::Connection::open(&db)
            .unwrap()
            .query_row("SELECT COUNT(*) FROM pairings", [], |r| r.get(0))
            .unwrap()
    };
    let now = Utc::now();
    let used = store.create_pairing("one", now).unwrap();
    store.create_pairing("two", now).unwrap();
    store.redeem_pairing(&used.code, now).unwrap().unwrap();
    let kept = store
        .create_pairing("three", now + TimeDelta::minutes(5))
        .unwrap();
    assert_eq!(
        count(),
        2,
        "the used one is gone, the unused ones are there"
    );

    // At the expiry of the first code, it goes; `kept` is still valid.
    let later = now + TimeDelta::minutes(PAIRING_CODE_MINUTES);
    let fresh = store.create_pairing("four", later).unwrap();
    assert_eq!(count(), 2, "only `kept` and `fresh` are left");
    assert!(store.redeem_pairing(&kept.code, later).unwrap().is_some());
    assert!(store.redeem_pairing(&fresh.code, later).unwrap().is_some());
}

#[test]
fn a_bad_device_name_is_refused() {
    let mut store = Store::open_in_memory().unwrap();
    for name in ["", "   ", "two\nlines"] {
        assert!(
            matches!(
                store.create_pairing(name, Utc::now()),
                Err(Error::Invalid(_) | Error::ControlCharacter { .. })
            ),
            "{name:?}"
        );
    }
}
