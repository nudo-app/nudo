// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:json_annotation/json_annotation.dart';

/// The remote's state of a linked item, as the last sync heard it (ADR 0038, point 6).
/// `Unknown`, written `""`, is the state of a link added by hand, and the one that a state
/// this build does not know reads as.
enum LinkState {
  @JsonValue('open')
  open('open'),
  @JsonValue('closed')
  closed('closed'),
  @JsonValue('merged')
  merged('merged'),
  @JsonValue('deleted')
  deleted('deleted'),
  @JsonValue('')
  unknown('');

  const LinkState(this.value);

  /// The text on the wire.
  final String value;
}
