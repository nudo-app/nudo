# 0063. Invalid input carries a stable reason

- Status: Accepted
- Date: 2026-11-27

## Context

An `invalid` error had a stable `code` but only an English text, so the CLI could not word it in the user's language. It recognised two of them (a short or invalid ID) by markers in the text (`ID_TOO_SHORT_MARK`, `INVALID_ID_PREFIX`), which breaks as soon as the wording changes.

## Decision

- `nudo_core::Rejection` names the invalid inputs a user meets without any check of the CLI's own: `id_too_short` {id, min}, `invalid_id` {id}, `title_empty`, `title_too_long` {max, chars}, `parent_in_other_project`, `subtask_too_deep`, `own_parent`, `parent_has_subtasks`, `comment_empty`, `label_added_and_removed`, `unrecognized_date` {input} and `unrecognized_time` {input}. Its `Display` is the English text the errors had, `reason()` its name and `args()` its values.
- `Error::Rejected(Rejection)` has the code `invalid` and the status 400, like `Error::Invalid(String)`, which stays for every other invalid input (URLs, device names, the inbox...).
- `ErrorBody` gains `reason` and `args`, both optional and skipped when empty. `API_VERSION` does not change: a client without `reason` uses the text, and a server without it sends none.
- The CLI keeps them in `Error::Api { reason }` and in the `Reason` it builds from a `Rejection`, and words an `invalid` error by its reason first and by the old markers after, for older servers. A reason it does not know, or one without the values its wording needs, shows the server's text.
- The catalogs have one message per reason, in the 8 languages.

## Consequences

- A new reason is a variant of `Rejection` and a message in each catalog; the text of an existing one may change without breaking a client.
- `--json` is not translated and does not report `reason`.
- The other `invalid` errors still show their English text in another language.
