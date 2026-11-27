//! `nudod` refuses to start with a `NUDO_TOKEN` shorter than 32 characters (ADR 0066).

use std::process::Command;

#[test]
fn it_refuses_a_short_token_and_names_the_variable() {
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_nudod"))
        .env_remove("NUDO_TOKEN")
        .env_remove("NUDO_DB")
        .env_remove("NUDO_BACKUP")
        .env("NUDO_CONFIG", dir.path().join("config.toml"))
        .args(["--listen", "127.0.0.1:0", "--token", "short", "--db"])
        .arg(dir.path().join("nudo.db"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("NUDO_TOKEN"), "{stderr}");
    assert!(!dir.path().join("nudo.db").exists());
}
