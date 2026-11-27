# 0062. Exit codes tell usage errors and partial failures apart

- Status: Accepted
- Date: 2026-11-27

## Context

Every failure of `nudo` exited with 1, except the usage errors that clap reports itself (2). A script or an agent could not tell a failure that changed nothing, and can be retried, from one that failed after applying some changes, and must not be retried as is.

## Decision

- 0: success.
- 1: failure without changes.
- 2: usage error (clap's and the CLI's own `Usage` error).
- 3: failure after something was applied (`applied`, `deleted` or `detached` is not empty). It wins over 2.

The JSON on stderr does not change. Nothing else is reclassified: "nothing to change" and the errors of the server still exit with 1. The code comes from `Error::exit_code` in `crates/nudo-cli/src/error.rs`, which looks through a hint.

## Consequences

- A caller can retry on 1 and 2 after fixing the input, and must look at what was applied on 3.
- Since `comment rm` (0065) and `remote rm` (#784) check every reference first, 3 only follows a server failure midway (or a race).
- `nudod` exit codes are out of scope.
