// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../local_date.dart';
import '../local_time.dart';
import 'ids.dart';
import 'stage.dart';

part 'new_task.freezed.dart';
part 'new_task.g.dart';

@freezed
abstract class NewTask with _$NewTask {
  const factory NewTask({
    @JsonKey(name: 'project_id') @ProjectIdConverter() required ProjectId projectId,
    required String title,
    @JsonKey(name: 'due_date') LocalDate? dueDate,

    /// The time of the day it is due; needs `due_date` (ADR 0054).
    @JsonKey(name: 'due_time') LocalTime? dueTime,

    /// An id chosen by the client, a UUID v7, so that repeating the request does not create
    /// a second task (ADR 0068). Absent: the server generates it.
    @JsonKey(includeIfNull: false) @NullableTaskIdConverter() TaskId? id,

    /// Names of its labels in its project. A name with no label there creates one.
    @Default(<String>[]) List<String> labels,
    @JsonKey(name: 'notes_md') @Default('') String notesMd,
    @JsonKey(name: 'parent_id') @NullableTaskIdConverter() TaskId? parentId,

    /// Its stage (ADR 0072); `unknown` is refused.
    @JsonKey(includeIfNull: false, unknownEnumValue: Stage.unknown) Stage? stage,
  }) = _NewTask;

  factory NewTask.fromJson(Map<String, dynamic> json) => _$NewTaskFromJson(json);
}
