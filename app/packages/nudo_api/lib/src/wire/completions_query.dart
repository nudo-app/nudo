// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';

part 'completions_query.freezed.dart';

/// Query of `GET /projects/{id}/completions`: only the completions at or after `since`; the
/// whole history without it (ADR 0088).
@freezed
abstract class CompletionsQuery with _$CompletionsQuery {
  const CompletionsQuery._();

  const factory CompletionsQuery({DateTime? since}) = _CompletionsQuery;

  /// The query string parameters; a field that is not set is left out.
  Map<String, String> toQueryParameters() => {
    if (since case final value?) 'since': formatUtc(value),
  };
}
