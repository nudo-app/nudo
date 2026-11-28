// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'link_query.freezed.dart';

/// Query of `GET /links`: the item whose task to find, by its URL and, for a host that is
/// not a known one, its service.
@freezed
abstract class LinkQuery with _$LinkQuery {
  const LinkQuery._();

  const factory LinkQuery({required String url, String? service}) = _LinkQuery;

  /// The query string parameters; a field that is not set is left out.
  Map<String, String> toQueryParameters() => {'url': url, 'service': ?service};
}
