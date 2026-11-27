//! Users and sessions in the store (ADR 0048).

use chrono::{TimeDelta, Utc};
use nudo_core::store::{
    ENV_TOKEN_DEVICE, MAX_DEVICE_NAME_CHARS, TOKEN_PREFIX, generate_token, hash_token,
};
use nudo_core::{Error, Store, TextField};
use uuid::Uuid;

#[test]
fn tokens_are_prefixed_random_and_hashed() {
    let token = generate_token();
    let body = token.strip_prefix(TOKEN_PREFIX).unwrap();
    assert_eq!(body.len(), 43, "32 bytes in unpadded base64url");
    assert!(
        body.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    );
    assert_ne!(token, generate_token());
    assert_eq!(hash_token(&token), hash_token(&token));
    assert_ne!(hash_token(&token), hash_token(&generate_token()));
}

#[test]
fn the_admin_is_created_once() {
    let mut store = Store::open_in_memory().unwrap();
    let admin = store.ensure_admin().unwrap();
    assert_eq!(store.ensure_admin().unwrap(), admin);
}

#[test]
fn a_session_is_found_by_hash_and_revoked_once() {
    let mut store = Store::open_in_memory().unwrap();
    assert_eq!(store.session_count().unwrap(), 0);
    let hash = hash_token(&generate_token());
    assert_eq!(store.session_by_hash(&hash).unwrap(), None);

    let session = store.add_session("  laptop ", &hash, false).unwrap();
    assert_eq!(session.device_name, "laptop");
    assert_eq!(session.user_id, store.ensure_admin().unwrap());
    assert_eq!(store.session_count().unwrap(), 1);
    assert_eq!(store.session_by_hash(&hash).unwrap(), Some(session.clone()));
    assert_eq!(store.active_sessions().unwrap(), vec![session.clone()]);

    assert!(store.revoke_session(session.id).unwrap());
    assert!(!store.revoke_session(session.id).unwrap());
    assert!(store.session_by_hash(&hash).unwrap().unwrap().is_revoked());
    assert_eq!(store.active_sessions().unwrap().len(), 0);
    assert_eq!(
        store.session_count().unwrap(),
        1,
        "revoked ones still count"
    );
}

#[test]
fn a_token_belongs_to_one_session() {
    let mut store = Store::open_in_memory().unwrap();
    let hash = hash_token("t");
    store.add_session("a", &hash, false).unwrap();
    assert!(matches!(
        store.add_session("b", &hash, false),
        Err(Error::Db(_))
    ));
}

#[test]
fn a_device_name_is_one_line_and_not_empty_or_long() {
    let mut store = Store::open_in_memory().unwrap();
    let hash = hash_token("t");
    assert!(matches!(
        store.add_session("  ", &hash, false),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        store.add_session(&"x".repeat(MAX_DEVICE_NAME_CHARS + 1), &hash, false),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        store.add_session("lap\ntop", &hash, false),
        Err(Error::ControlCharacter {
            field: TextField::DeviceName,
            ..
        })
    ));
    assert_eq!(store.session_count().unwrap(), 0);
    store
        .add_session(&"x".repeat(MAX_DEVICE_NAME_CHARS), &hash, false)
        .unwrap();
}

#[test]
fn last_use_only_moves_forward() {
    let mut store = Store::open_in_memory().unwrap();
    let hash = hash_token("t");
    let session = store.add_session("a", &hash, false).unwrap();
    let now = Utc::now();
    let used = |store: &Store| store.session_by_hash(&hash).unwrap().unwrap().last_used_at;

    store.record_session_use(&[(session.id, now)]).unwrap();
    assert_eq!(used(&store), Some(now));
    store
        .record_session_use(&[(session.id, now - TimeDelta::hours(1))])
        .unwrap();
    assert_eq!(used(&store), Some(now), "an older time does not win");
    let later = now + TimeDelta::minutes(1);
    store.record_session_use(&[(session.id, later)]).unwrap();
    assert_eq!(used(&store), Some(later));
    store.record_session_use(&[(Uuid::now_v7(), now)]).unwrap();
}

#[test]
fn nudo_token_is_imported_once_by_hash() {
    let mut store = Store::open_in_memory().unwrap();
    assert_eq!(store.active_env_session().unwrap(), None);
    let first = store.import_env_token("secret").unwrap();
    assert!(first.from_env);
    assert_eq!(first.device_name, ENV_TOKEN_DEVICE);
    assert_eq!(store.import_env_token("secret").unwrap(), first);
    assert_eq!(store.session_count().unwrap(), 1);
    assert_eq!(store.active_env_session().unwrap(), Some(first));
}

#[test]
fn rotating_nudo_token_revokes_the_previous_session_only() {
    let mut store = Store::open_in_memory().unwrap();
    let device = store
        .add_session("phone", &hash_token("phone"), false)
        .unwrap();
    let old = store.import_env_token("old").unwrap();
    let new = store.import_env_token("new").unwrap();

    let by = |store: &Store, t: &str| store.session_by_hash(&hash_token(t)).unwrap().unwrap();
    assert!(by(&store, "old").is_revoked());
    assert!(!by(&store, "new").is_revoked());
    assert!(!by(&store, "phone").is_revoked());
    assert_eq!(store.active_env_session().unwrap(), Some(new));

    // Going back to the old token revives nothing.
    let again = store.import_env_token("old").unwrap();
    assert_eq!(again.id, old.id);
    assert!(again.is_revoked());
    assert!(
        by(&store, "new").is_revoked(),
        "going back revokes the other one too"
    );
    assert_eq!(store.active_env_session().unwrap(), None);
    assert_eq!(store.session_count().unwrap(), 3);
    assert!(store.active_sessions().unwrap().contains(&device));
}

#[test]
fn a_session_is_found_by_its_id_or_a_fragment_of_it() {
    let mut store = Store::open_in_memory().unwrap();
    let session = store
        .add_session("laptop", &hash_token(&generate_token()), false)
        .unwrap();
    let id = session.id.to_string();
    assert_eq!(store.find_session(&id).unwrap(), session);
    assert_eq!(store.find_session(&id.to_uppercase()).unwrap(), session);
    assert_eq!(store.find_session(&id[..8]).unwrap(), session);
    assert_eq!(store.find_session(&id[id.len() - 6..]).unwrap(), session);
    // Revoked ones are found too, so that revoking twice is not an error.
    store.revoke_session(session.id).unwrap();
    assert_eq!(store.find_session(&id[..8]).unwrap().id, session.id);

    assert!(matches!(
        store.find_session(&Uuid::now_v7().to_string()),
        Err(Error::NotFound { .. })
    ));
    assert!(matches!(
        store.find_session("zzzzzz"),
        Err(Error::Rejected(_))
    ));
    assert!(matches!(store.find_session("ab"), Err(Error::Rejected(_))));
}

#[test]
fn a_fragment_of_several_sessions_is_ambiguous() {
    let mut store = Store::open_in_memory().unwrap();
    // Version 7 ids made in the same millisecond share their start.
    let first = store
        .add_session("a", &hash_token(&generate_token()), false)
        .unwrap();
    let second = store
        .add_session("b", &hash_token(&generate_token()), false)
        .unwrap();
    let common: String = first
        .id
        .to_string()
        .chars()
        .zip(second.id.to_string().chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a)
        .collect();
    assert!(common.len() >= 4, "the two ids start alike: {common}");
    assert!(matches!(
        store.find_session(&common),
        Err(Error::Ambiguous { .. })
    ));
}

#[test]
fn session_by_id_returns_none_for_an_unknown_id() {
    let store = Store::open_in_memory().unwrap();
    assert_eq!(store.session(Uuid::now_v7()).unwrap(), None);
}

#[test]
fn session_by_id_returns_the_revoked_session() {
    let mut store = Store::open_in_memory().unwrap();
    let session = store
        .add_session("laptop", &hash_token(&generate_token()), false)
        .unwrap();
    assert_eq!(store.session(session.id).unwrap(), Some(session.clone()));
    store.revoke_session(session.id).unwrap();
    assert!(store.session(session.id).unwrap().unwrap().is_revoked());
}
