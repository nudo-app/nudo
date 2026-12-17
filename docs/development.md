# Development

## Build from source

Install Rust and the two binaries as [Install](install.md#cargo-install) says. To build and run the working copy:

```sh
cargo build               # binaries in target/debug/{nudo,nudod}
cargo test                # run the test suite
cargo run -p nudo -- ls   # run the working copy without installing it
```

These checks run on every pull request (`cargo deny` also runs once a week); run them before pushing to get the same result:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo llvm-cov --workspace --all-features --fail-under-lines 90   # the tests, with at least 90 % line coverage (see below)
cargo deny --locked check advisories licenses bans sources        # dependencies, against deny.toml
sh scripts/pr-text-test.sh                                        # the script that rejects agent attribution in pull request text
NUDO_TOKEN=ci docker compose --env-file deploy/vps/.env.example -f deploy/vps/compose.yaml config --quiet   # the VPS compose file
NUDO_TOKEN=ci docker compose --env-file .env.example -f compose.yaml config --quiet                         # the root compose file
NUDO_TOKEN=ci docker compose --env-file .env.example -f compose.yaml -f compose.build.yaml config --quiet   # the root compose file, building from the checkout
```

The `pr-text` job runs `scripts/pr-text.sh` on the title and body of every pull request and, in the merge queue, on the message of the commit that will land on `main`. The script also reads an optional list of private patterns (one extended regular expression per line) from the repository secret `PR_TEXT_EXTRA_PATTERNS`, and reports a match only as `line N: extra`. A maintainer sets it from a file outside the repo, never with `--body` (that leaves the value in the shell history): `gh secret set PR_TEXT_EXTRA_PATTERNS -R <owner>/nudo < file`. The list is not written in the repo, issues or pull requests. Pull requests from forks and Dependabot do not receive secrets, so there only the public patterns run; the merge queue has the secret and is the definitive control. Anyone who can push a branch can read the secret by editing the workflow, which is acceptable for a word list.

The 90 % counts the inline `#[cfg(test)]` modules too (`cargo llvm-cov` only leaves out `tests/` directories and `*_tests.rs` files), and they are almost as many lines as the production code, so it is about 80 % of the production code.

`cargo llvm-cov` needs `cargo install cargo-llvm-cov` and `rustup component add llvm-tools-preview` once; `cargo test` runs the same tests without measuring coverage. `cargo deny` needs `cargo install --locked cargo-deny` once. The compose checks need Docker Compose v2 (no daemon is used). `cargo test` (and `cargo llvm-cov`) needs `rust-code-analysis-cli` on the `PATH`, which the cognitive complexity test runs: `cargo install rust-code-analysis-cli --locked` once. On macOS it only builds with `CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" cargo install rust-code-analysis-cli --locked`.

The installed `nudo` in `~/.cargo/bin` is a fixed copy: it does not pick up changes in the repo until you run `cargo install --path crates/nudo-cli` again. A TUI that is already open keeps running the old code; quit and reopen it. Changes to `nudod` only take effect where the server runs: reinstall it for local mode, or redeploy it (e.g. rebuild the Docker image) when `nudo` talks to a remote server.

`nudo --version` and `nudod --version` print the workspace version, set in the root `Cargo.toml`, plus the commit they were built from, like `0.1.0+8eb107d`.

