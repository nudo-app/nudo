// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'task_count.freezed.dart';
part 'task_count.g.dart';

/// How many tasks match a filter, in total and per project.
@freezed
abstract class TaskCount with _$TaskCount {
  const factory TaskCount({
    required int total,
    @JsonKey(name: 'by_project') required Map<String, int> byProject,
  }) = _TaskCount;

  factory TaskCount.fromJson(Map<String, dynamic> json) => _$TaskCountFromJson(json);
}
