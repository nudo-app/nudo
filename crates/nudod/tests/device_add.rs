//! `nudod device add`, run as the binary (ADR 0048).

use std::path::Path;
use std::process::{Command, Output};

use chrono::Utc;
use nudo_core::Store;

fn device_add(db: &Path, token: Option<&str>, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_nudod"));
    command
        .env_remove("NUDO_TOKEN")
        .env_remove("NUDO_DB")
        .arg("--db")
        .arg(db)
        .args(["device", "add"])
        .args(args);
    if let Some(token) = token {
        command.env("NUDO_TOKEN", token);
    }
    command.output().unwrap()
}

/// A database file as the server leaves it, with its migrations applied.
fn fresh_db(dir: &tempfile::TempDir) -> std::path::PathBuf {
    let db = dir.path().join("nudo.db");
    drop(Store::open(&db).unwrap());
    db
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The code on the line after the header, which is the only one indented.
fn printed_code(text: &str) -> String {
    text.lines()
        .find(|line| line.starts_with("    ") && line.trim().len() == 9)
        .expect("a line with the code")
        .trim()
        .to_string()
}

#[test]
fn it_prints_a_code_that_pairs_a_device_and_never_a_token() {
    let dir = tempfile::tempdir().unwrap();
    let db = fresh_db(&dir);
    let out = device_add(
        &db,
        Some("secret"),
        &["phone", "--url", "https://nudo.example"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = stdout(&out);
    let code = printed_code(&text);
    assert!(
        text.contains(&format!("nudo login https://nudo.example {code}")),
        "{text}"
    );
    assert!(!text.contains("nudo_"), "no token is printed: {text}");
    // The QR code holds the link with the server and the code.
    let link = nudo_core::api::PairLink::new("https://nudo.example", &code).to_uri();
    let qr = qrcode::QrCode::new(link.as_bytes())
        .unwrap()
        .render::<qrcode::render::unicode::Dense1x2>()
        .dark_color(qrcode::render::unicode::Dense1x2::Light)
        .light_color(qrcode::render::unicode::Dense1x2::Dark)
        .quiet_zone(true)
        .build();
    assert!(text.contains(&qr), "{text}");

    let mut store = Store::open(&db).unwrap();
    let paired = store.redeem_pairing(&code, Utc::now()).unwrap().unwrap();
    assert_eq!(paired.session.device_name, "phone");
}

#[test]
fn without_a_url_it_leaves_a_placeholder_for_the_server() {
    let dir = tempfile::tempdir().unwrap();
    let out = device_add(&fresh_db(&dir), Some("secret"), &[" tablet "]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("\"tablet\""), "{text}");
    assert!(text.contains("nudo login <server-url> "), "{text}");
    assert!(!text.contains("QR code"), "{text}");
    assert!(!text.contains(['█', '▀', '▄']), "{text}");
}

#[test]
fn a_database_that_does_not_exist_is_not_created() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("typo.db");
    let out = device_add(&db, Some("secret"), &["phone"]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("there is no database at"), "{err}");
    assert!(!db.exists(), "nothing was created");
}

#[test]
fn an_open_server_has_nothing_to_pair() {
    let dir = tempfile::tempdir().unwrap();
    let db = fresh_db(&dir);
    let out = device_add(&db, None, &["phone"]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("requires no session"), "{err}");
}

#[test]
fn a_server_with_sessions_but_no_token_still_accepts_it() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("nudo.db");
    drop(nudod::AppState::new(
        Store::open(&db).unwrap(),
        Some("secret".into()),
    ));
    let out = device_add(&db, None, &["phone"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_bad_name_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let out = device_add(&fresh_db(&dir), Some("secret"), &["  "]);
    assert!(!out.status.success());
}

#[test]
fn a_url_that_nudo_login_would_refuse_is_refused_before_a_code_is_made() {
    let dir = tempfile::tempdir().unwrap();
    let db = fresh_db(&dir);
    for url in [
        "",
        "/",
        "nudo.example",
        "ftp://nudo.example",
        "https://",
        "https:///x",
        "https://nudo.example/?x=1",
        "https://nudo.example/#top",
    ] {
        let out = device_add(&db, Some("secret"), &["phone", "--url", url]);
        assert!(!out.status.success(), "{url:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("--url must be"), "{url:?}: {err}");
        assert!(stdout(&out).is_empty(), "{url:?}");
    }
    // A trailing slash is fine, and is not part of the link.
    let out = device_add(
        &db,
        Some("secret"),
        &["phone", "--url", "https://nudo.example/"],
    );
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("nudo login https://nudo.example "), "{text}");
}

fn history_rows(db: &Path) -> i64 {
    rusqlite::Connection::open(db)
        .unwrap()
        .query_row("SELECT count(*) FROM refinery_schema_history", [], |r| {
            r.get(0)
        })
        .unwrap()
}

#[test]
fn it_refuses_a_database_with_pending_migrations() {
    let dir = tempfile::tempdir().unwrap();
    let db = fresh_db(&dir);
    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.execute(
        "DELETE FROM refinery_schema_history WHERE version = (SELECT max(version) FROM refinery_schema_history)",
        [],
    )
    .unwrap();
    let before = history_rows(&db);
    let out = device_add(&db, Some("secret"), &["phone"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("migrates the database"), "{stderr}");
    assert_eq!(history_rows(&db), before);
}

#[test]
fn it_refuses_a_database_newer_than_itself() {
    let dir = tempfile::tempdir().unwrap();
    let db = fresh_db(&dir);
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute(
            "INSERT INTO refinery_schema_history VALUES (9999, 'future', '2026-01-01T00:00:00Z', '1')",
            [],
        )
        .unwrap();
    let out = device_add(&db, Some("secret"), &["phone"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("server's version"), "{stderr}");
}

fn user_add(db: &Path, token: Option<&str>, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_nudod"));
    command
        .env_remove("NUDO_TOKEN")
        .env_remove("NUDO_DB")
        .arg("--db")
        .arg(db)
        .args(["user", "add"])
        .args(args);
    if let Some(token) = token {
        command.env("NUDO_TOKEN", token);
    }
    command.output().unwrap()
}

#[test]
fn user_add_prints_an_invitation_that_creates_the_user_when_redeemed() {
    let dir = tempfile::tempdir().unwrap();
    let db = fresh_db(&dir);
    let out = user_add(
        &db,
        Some("secret"),
        &["ana", "--url", "https://nudo.example"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = stdout(&out);
    assert!(text.contains("valid once for 24 hours"), "{text}");
    let code = printed_code(&text);
    assert!(
        text.contains(&format!("nudo login https://nudo.example {code}")),
        "{text}"
    );
    assert!(text.contains("QR code"), "{text}");

    let mut store = Store::open(&db).unwrap();
    assert_eq!(
        store.users().unwrap().len(),
        1,
        "nobody exists until it is redeemed"
    );
    let paired = store.redeem_pairing(&code, Utc::now()).unwrap().unwrap();
    assert!(paired.invited);
    assert_eq!(paired.session.device_name, "ana");
    let names: Vec<_> = store.users().unwrap().into_iter().map(|u| u.name).collect();
    assert_eq!(names, ["admin", "ana"]);
}

#[test]
fn user_add_refuses_a_taken_name_and_an_open_server() {
    let dir = tempfile::tempdir().unwrap();
    let db = fresh_db(&dir);
    let out = user_add(&db, None, &["ana"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("requires no session"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = user_add(&db, Some("secret"), &["Admin"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("already exists"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn user_rm(db: &Path, name: &str) -> Output {
    // Nothing listens on port 1.
    user_rm_on(db, name, "127.0.0.1:1")
}

fn user_rm_on(db: &Path, name: &str, listen: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nudod"))
        .env_remove("NUDO_TOKEN")
        .env_remove("NUDO_DB")
        .env_remove("NUDO_LISTEN")
        .arg("--db")
        .arg(db)
        .args(["--listen", listen])
        .args(["user", "rm", name])
        .output()
        .unwrap()
}

#[test]
fn user_rm_removes_the_user_and_frees_the_name() {
    let dir = tempfile::tempdir().unwrap();
    let db = fresh_db(&dir);
    let mut store = Store::open(&db).unwrap();
    let invitation = store.create_invitation("ana", Utc::now()).unwrap();
    let paired = store
        .redeem_pairing(&invitation.code, Utc::now())
        .unwrap()
        .unwrap();
    let inbox = store.inbox_for(paired.session.user_id).unwrap();
    drop(store);

    let out = user_rm(&db, " ANA ");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = stdout(&out);
    assert!(text.contains("1 sessions revoked"), "{text}");
    assert!(text.contains("1 private ones"), "{text}");

    let store = Store::open(&db).unwrap();
    let names: Vec<_> = store.users().unwrap().into_iter().map(|u| u.name).collect();
    assert_eq!(names, ["admin"]);
    assert_eq!(
        store
            .active_sessions_of(paired.session.user_id)
            .unwrap()
            .len(),
        0
    );
    // The inbox waits for the purge, with no members.
    assert!(store.project(inbox.id).is_ok());
    assert_eq!(
        store
            .accessible_projects(paired.session.user_id)
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn user_rm_refuses_the_admin_a_stranger_and_a_missing_database() {
    let dir = tempfile::tempdir().unwrap();
    let db = fresh_db(&dir);
    for (name, wanted) in [
        ("admin", "can't remove themself"),
        ("nobody", "no user called"),
    ] {
        let out = user_rm(&db, name);
        assert!(!out.status.success());
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains(wanted), "{stderr}");
    }
    let out = user_rm(&dir.path().join("missing.db"), "ana");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no database"));
}

#[test]
fn user_rm_refuses_while_a_server_answers_and_removes_nothing() {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 256];
        let _ = stream.read(&mut request);
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
            .unwrap();
    });

    let dir = tempfile::tempdir().unwrap();
    let db = fresh_db(&dir);
    let mut store = Store::open(&db).unwrap();
    let invitation = store.create_invitation("ana", Utc::now()).unwrap();
    store
        .redeem_pairing(&invitation.code, Utc::now())
        .unwrap()
        .unwrap();
    drop(store);

    let out = user_rm_on(&db, "ana", &addr);
    server.join().unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("a server is running") && stderr.contains("nudo user rm"),
        "{stderr}"
    );
    let store = Store::open(&db).unwrap();
    assert_eq!(store.users().unwrap().len(), 2, "nobody was removed");
}
