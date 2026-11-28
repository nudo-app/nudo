// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'add_dependency.freezed.dart';
part 'add_dependency.g.dart';

/// Body of `POST /tasks/{task}/dependencies`: the task that the one in the path waits for
/// (ADR 0059), by its full ID or a fragment of it.
@freezed
abstract class AddDependency with _$AddDependency {
  const factory AddDependency({@JsonKey(name: 'depends_on') @Default('') String dependsOn}) =
      _AddDependency;

  factory AddDependency.fromJson(Map<String, dynamic> json) => _$AddDependencyFromJson(json);
}
