// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'ids.dart';

part 'labels_query.freezed.dart';

/// Query of `GET /labels`: the project whose labels to list.
@freezed
abstract class LabelsQuery with _$LabelsQuery {
  const LabelsQuery._();

  const factory LabelsQuery({required ProjectId project}) = _LabelsQuery;

  /// The query string parameters; a field that is not set is left out.
  Map<String, String> toQueryParameters() => {'project': project.value};
}
