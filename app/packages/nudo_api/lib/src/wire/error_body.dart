// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'error_body.freezed.dart';
part 'error_body.g.dart';

/// Body of every error response.
@freezed
abstract class ErrorBody with _$ErrorBody {
  const factory ErrorBody({
    /// For people.
    required String error,

    /// For programs: it doesn't change when the wording does.
    required String code,

    /// The values the wording of `reason` needs, by name. Empty without a `reason`.
    @Default(<String, String>{}) Map<String, String> args,

    /// What a `not_found` or `ambiguous` error was about (`task`, `comment`, `link`, ...), so
    /// that a client words the error itself. A text, not an enum: a client that does not
    /// know an entity keeps working. Absent in other errors and in older servers.
    @JsonKey(includeIfNull: false) String? entity,

    /// Why an `invalid` error was refused, when the reason has a name (`title_empty`,
    /// `id_too_short`, ...), so that a client words it itself. A text, not an enum: a
    /// client that does not know a reason falls back to `error`. Absent in other errors and
    /// in older servers.
    @JsonKey(includeIfNull: false) String? reason,

    /// What the lookup named: the ID or fragment, the label name or the URL. Goes with `entity`.
    @JsonKey(includeIfNull: false) String? reference,
  }) = _ErrorBody;

  factory ErrorBody.fromJson(Map<String, dynamic> json) => _$ErrorBodyFromJson(json);
}
