// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:json_annotation/json_annotation.dart';

/// What a comment is: a note, or a question that waits for an answer (ADR 0103).
enum CommentKind {
  @JsonValue('note')
  note('note'),
  @JsonValue('question')
  question('question'),
  @JsonValue('unknown')
  unknown('unknown');

  const CommentKind(this.value);

  /// The text on the wire.
  final String value;
}
