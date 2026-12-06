// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:json_annotation/json_annotation.dart';

/// Where a task is in its working life. A task has one stage at a time, or none; it is
/// independent of the `blocked` that dependencies derive (ADR 0059).
enum Stage {
  @JsonValue('refinement')
  refinement('refinement'),
  @JsonValue('ready')
  ready('ready'),
  @JsonValue('wip')
  wip('wip'),
  @JsonValue('on-review')
  onReview('on-review'),
  @JsonValue('ci')
  ci('ci'),
  @JsonValue('needs-input')
  needsInput('needs-input'),
  @JsonValue('open')
  open('open'),
  @JsonValue('unknown')
  unknown('unknown');

  const Stage(this.value);

  /// The text on the wire.
  final String value;
}
