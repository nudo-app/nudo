//! `nudod` started with a config file that has keys it does not know.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

#[test]
fn it_starts_and_logs_the_unknown_keys_it_ignores() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(
        &config,
        "future_key = 1\n[backup]\nenabled = false\nnew = 2\n",
    )
    .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_nudod"))
        .env("NUDO_CONFIG", &config)
        .env_remove("NUDO_TOKEN")
        .env_remove("NUDO_DB")
        .env_remove("NUDO_BACKUP")
        .args(["--listen", "127.0.0.1:0", "--db"])
        .arg(dir.path().join("nudo.db"))
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let lines: Vec<String> = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
        .take_while(|line| !line.contains("nudod listening on"))
        .collect();
    let _ = child.kill();
    let _ = child.wait();
    let log = lines.join("\n");
    assert!(log.contains("unknown config key ignored"), "{log}");
    assert!(log.contains("future_key"), "{log}");
    assert!(log.contains("backup.new"), "{log}");
}

#[test]
fn it_starts_with_a_bad_client_value() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(
        &config,
        "[tui]\ndensity = \"dense\"\n[backup]\nenabled = false\n",
    )
    .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_nudod"))
        .env("NUDO_CONFIG", &config)
        .env_remove("NUDO_TOKEN")
        .env_remove("NUDO_DB")
        .env_remove("NUDO_BACKUP")
        .args(["--listen", "127.0.0.1:0", "--db"])
        .arg(dir.path().join("nudo.db"))
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let started = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
        .any(|line| line.contains("nudod listening on"));
    let _ = child.kill();
    let _ = child.wait();
    assert!(started, "nudod did not start");
}
