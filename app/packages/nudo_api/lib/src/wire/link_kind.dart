// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:json_annotation/json_annotation.dart';

/// What a linked remote item is. GitHub and Forgejo number issues and pull requests in one
/// sequence, Bitbucket does not, so the same number can be two items (ADR 0038).
enum LinkKind {
  @JsonValue('issue')
  issue('issue'),
  @JsonValue('pull_request')
  pullRequest('pull_request'),
  @JsonValue('link')
  link('link'),
  @JsonValue('unknown')
  unknown('unknown');

  const LinkKind(this.value);

  /// The text on the wire.
  final String value;
}
