# Development

## Build from source

Install Rust and the two binaries as the [README](../README.md#install) says. To build and run the working copy:

```sh
cargo build               # binaries in target/debug/{nudo,nudod}
cargo test                # run the test suite
cargo run -p nudo-cli -- ls   # run the working copy without installing it
```

These checks run on every pull request (`cargo deny` also runs once a week); run them before pushing to get the same result:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo llvm-cov --workspace --all-features --fail-under-lines 90   # the tests, with at least 90 % line coverage (see below)
cargo deny --locked check advisories licenses bans sources        # dependencies, against deny.toml
NUDO_TOKEN=ci docker compose --env-file deploy/vps/.env.example -f deploy/vps/compose.yaml config --quiet   # the VPS compose file
NUDO_TOKEN=ci docker compose --env-file .env.example -f compose.yaml config --quiet                         # the root compose file
```

The 90 % counts the inline `#[cfg(test)]` modules too (`cargo llvm-cov` only leaves out `tests/` directories and `*_tests.rs` files), and they are almost as many lines as the production code, so it is about 80 % of the production code.

`cargo llvm-cov` needs `cargo install cargo-llvm-cov` and `rustup component add llvm-tools-preview` once; `cargo test` runs the same tests without measuring coverage. `cargo deny` needs `cargo install --locked cargo-deny` once. The compose checks need Docker Compose v2 (no daemon is used). `cargo test` (and `cargo llvm-cov`) needs `rust-code-analysis-cli` on the `PATH`, which the cognitive complexity test runs: `cargo install rust-code-analysis-cli --locked` once. On macOS it only builds with `CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo install rust-code-analysis-cli --locked`.

The installed `nudo` in `~/.cargo/bin` is a fixed copy: it does not pick up changes in the repo until you run `cargo install --path crates/nudo-cli` again. A TUI that is already open keeps running the old code; quit and reopen it. Changes to `nudod` only take effect where the server runs: reinstall it for local mode, or redeploy it (e.g. rebuild the Docker image) when `nudo` talks to a remote server.

`nudo --version` and `nudod --version` print the workspace version, set in the root `Cargo.toml`, plus the commit they were built from, like `0.1.0+8eb107d`.

