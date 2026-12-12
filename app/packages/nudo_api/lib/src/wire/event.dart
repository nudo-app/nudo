// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'comment.dart';
import 'ids.dart';
import 'project.dart';
import 'task.dart';

part 'event.freezed.dart';
part 'event.g.dart';

/// A change pushed to `/events` subscribers so clients can refresh live.
/// A `type` this version does not know reads as [Event.unknown].
@Freezed(unionKey: 'type', fallbackUnion: 'unknown')
sealed class Event with _$Event {
  @FreezedUnionValue('task_created')
  const factory Event.taskCreated({required Task task}) = EventTaskCreated;

  @FreezedUnionValue('task_updated')
  const factory Event.taskUpdated({required Task task}) = EventTaskUpdated;

  @FreezedUnionValue('task_deleted')
  const factory Event.taskDeleted({
    @TaskIdConverter() required TaskId id,
    @JsonKey(name: 'project_id') @ProjectIdConverter() required ProjectId projectId,
  }) = EventTaskDeleted;

  @FreezedUnionValue('project_updated')
  const factory Event.projectUpdated({required Project project}) = EventProjectUpdated;

  @FreezedUnionValue('project_deleted')
  const factory Event.projectDeleted({@ProjectIdConverter() required ProjectId id}) =
      EventProjectDeleted;

  @FreezedUnionValue('comment_added')
  const factory Event.commentAdded({
    required Comment comment,
    @JsonKey(name: 'project_id') @ProjectIdConverter() required ProjectId projectId,

    /// The parent of the task commented on, if it is a subtask.
    @JsonKey(name: 'parent_id', includeIfNull: false) @NullableTaskIdConverter() TaskId? parentId,
  }) = EventCommentAdded;

  @FreezedUnionValue('labels_changed')
  const factory Event.labelsChanged({
    @JsonKey(name: 'project_id') @ProjectIdConverter() required ProjectId projectId,
  }) = EventLabelsChanged;

  @FreezedUnionValue('resync')
  const factory Event.resync() = EventResync;

  const factory Event.unknown() = EventUnknown;

  factory Event.fromJson(Map<String, dynamic> json) => _$EventFromJson(json);
}
