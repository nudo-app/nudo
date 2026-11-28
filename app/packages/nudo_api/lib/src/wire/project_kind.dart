// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:json_annotation/json_annotation.dart';

enum ProjectKind {
  @JsonValue('git')
  git('git'),
  @JsonValue('dir')
  dir('dir'),
  @JsonValue('inbox')
  inbox('inbox'),
  @JsonValue('unknown')
  unknown('unknown');

  const ProjectKind(this.value);

  /// The text on the wire.
  final String value;
}
