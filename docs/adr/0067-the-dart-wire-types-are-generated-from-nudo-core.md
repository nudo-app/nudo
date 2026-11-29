# 0067. The Dart wire types are generated from `nudo_core`

- Status: Accepted; amends [0020](0020-flutter-for-desktop-and-mobile.md)
- Date: 2026-11-28

## Context

[0020](0020-flutter-for-desktop-and-mobile.md) left open how the `nudo_core::api` types reach the Dart app, preferring to generate them from Rust so they are not maintained by hand. Writing them by hand does not hold: in an earlier Flutter project of the maintainer, the hand-written DTOs piled up 31 documented divergences from the server.

The wire types use these serde features (counted in `api.rs` and `model.rs`): `rename_all` (6), `tag = "type"` (1, `Event`), `flatten` (5), `transparent` (5, the ids). There is no `untagged`, no `deserialize_with` and no `try_from` in a wire type. Three facts make a plain `derive` insufficient:

- `Rgb`, `Task`, `Comment` and `TaskLink` implement `Serialize` by hand. `short_id` and `blocked` exist only when writing, so a derived schema would describe them wrongly.
- `TaskPatch` uses `Option<Option<T>>` in `due_date`, `due_time` and `parent_id` to tell "keep", "clear" and "set" apart.
- `Event` has no `Unknown` variant: the TUI treats what it does not understand as a change (`live.rs`), and Dart must do the same.

Also, `TaskFilter` and the `*Query` types travel in the query string, not in JSON, and chrono serializes with nanoseconds while Dart's `DateTime` only has microseconds.

## Decision

**The Dart types are generated from the Rust ones and committed.** This resolves the "Open" item of 0020.

1. **Tool.** `schemars` 1.x in `nudo-core`, behind a `json-schema` feature (`cfg_attr(feature = "json-schema", derive(JsonSchema))`). Neither `nudod` nor `nudo` compiles it.
   - The four hand-serialized types get a hand-written `impl JsonSchema`. For `Task`, `Comment` and `TaskLink` it delegates to their `*Wire` struct, which moves to module level. `Rgb` is a `string` with a pattern.
   - Each `Option<Option<T>>` of `TaskPatch` carries `#[schemars(extend("x-nudo-patch" = true))]`.
2. **Generator.** Our own, in a `nudo-core` integration test. It emits `freezed` 4 and `json_serializable` sources into `app/packages/nudo_api/lib/src/wire/`, each with a "GENERATED: do not edit" header.
3. **serde to Dart mapping.**

   | serde | Dart |
   |---|---|
   | struct | `@freezed` class with `fromJson` / `toJson` |
   | `tag = "type"` | union with `unionKey: 'type'` and `fallbackUnion` (an unknown event is a reload) |
   | `#[serde(other)]` | `unknownEnumValue` |
   | `transparent` id | `extension type TaskId(String)` with a converter |
   | `NaiveDate` / `NaiveTime` | own `LocalDate` / `LocalTime`, never `DateTime` ([0054](0054-a-due-date-with-a-time-is-a-local-wall-clock-time.md)) |
   | `DateTime<Utc>` | `DateTime` in UTC; the loss below a microsecond is accepted and the fixtures are normalized to microseconds |
   | struct `flatten` | flattened fields |
   | `EventEnvelope` | `fromJson` written by the generator: reads `session_id` and passes the map to `Event.fromJson` |
   | `x-nudo-patch` | `sealed class Patch<T>` (keep / clear / set) whose `toJson` omits the key on keep |
   | `*Query` and `TaskFilter` | `toQueryParameters()` instead of `toJson` |

4. **Scope.** The types reachable from the app's list of roots. Left out: backup types, `ResolveRequest` / `ProjectIdentity` (the app does not resolve projects) and `PairLink`, which is a URL and is parsed by hand.
5. **Generated code is committed.** Both the `.dart` that Rust emits and the `.freezed.dart` / `.g.dart` that `build_runner` produces from them, so the package compiles after a `pub get`.
6. **Contract.** The same Rust test writes `app/packages/nudo_api/test/fixtures/wire/*.json` with every variant, the unknown ones, and each `TaskPatch` field absent, null and with a value. A Dart test does `fromJson` then `toJson` and compares with the original, so it catches any field Dart loses.
7. **Drift.** Rust: the test compares the generated output with the repo (`UPDATE_DART_TYPES=1` rewrites it). Dart: `build_runner build` followed by `git diff --exit-code`.

The generator itself is a separate task from this record.

## Consequences

- A change to a wire type in `nudo_core` fails CI until the generated Dart and the fixtures are regenerated and committed.
- `nudo-core` gains an optional `schemars` dependency, off by default.
- The four hand-serialized types must keep their `impl JsonSchema` in step with their `Serialize`; the fixtures round-trip catches a mismatch.
- [0018](0018-shared-api-types-no-client-crate.md) is unchanged.

## Alternatives considered

- **flutter_rust_bridge.** It solves FFI, not the JSON contract, and ignores serde attributes.
- **quicktype.** It generates from sample JSON, so it cannot see variants or fields the samples lack, nor the patch semantics.
- **OpenAPI with utoipa.** A second description of the API to keep in step with serde, and a large dependency in `nudod`.
- **Hand-written DTOs.** An earlier project shows the cost: 31 divergences.
