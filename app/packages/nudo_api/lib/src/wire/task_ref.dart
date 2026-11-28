// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';
import 'ids.dart';

part 'task_ref.freezed.dart';
part 'task_ref.g.dart';

/// Wire form of `TaskRef`: keep its fields in sync.
@freezed
abstract class TaskRef with _$TaskRef {
  const factory TaskRef({
    @TaskIdConverter() required TaskId id,
    @JsonKey(name: 'short_id') required String shortId,
    @JsonKey(name: 'project_id') @ProjectIdConverter() required ProjectId projectId,
    required String title,
    @JsonKey(name: 'completed_at') @NullableUtcConverter() DateTime? completedAt,
  }) = _TaskRef;

  factory TaskRef.fromJson(Map<String, dynamic> json) => _$TaskRefFromJson(json);
}
