// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:json_annotation/json_annotation.dart';

/// What a user is on a project. An `Editor` reads and writes its tasks, comments, labels,
/// links and dependencies; an `Owner` also renames, rekeys, changes the stages of, deletes
/// and shares it.
enum Role {
  @JsonValue('editor')
  editor('editor'),
  @JsonValue('owner')
  owner('owner');

  const Role(this.value);

  /// The text on the wire.
  final String value;
}
