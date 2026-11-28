// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'search_query.freezed.dart';

/// Query of `GET /search`, next to a [`TaskFilter`](crate::model::TaskFilter).
@freezed
abstract class SearchQuery with _$SearchQuery {
  const SearchQuery._();

  const factory SearchQuery({required String q}) = _SearchQuery;

  /// The query string parameters; a field that is not set is left out.
  Map<String, String> toQueryParameters() => {'q': q};
}
