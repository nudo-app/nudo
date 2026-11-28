// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../local_date.dart';

part 'projects_query.freezed.dart';

/// Query of `GET /projects`: the client's "today", for the overdue counts.
@freezed
abstract class ProjectsQuery with _$ProjectsQuery {
  const ProjectsQuery._();

  const factory ProjectsQuery({LocalDate? today}) = _ProjectsQuery;

  /// The query string parameters; a field that is not set is left out.
  Map<String, String> toQueryParameters() => {
    if (today case final value?) 'today': value.toString(),
  };
}
