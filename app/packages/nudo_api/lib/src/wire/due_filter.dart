// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:json_annotation/json_annotation.dart';

enum DueFilter {
  @JsonValue('today')
  today('today'),
  @JsonValue('overdue')
  overdue('overdue'),
  @JsonValue('upcoming')
  upcoming('upcoming'),
  @JsonValue('no_date')
  noDate('no_date');

  const DueFilter(this.value);

  /// The text on the wire.
  final String value;
}
