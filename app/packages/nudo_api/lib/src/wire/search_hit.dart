// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../local_date.dart';
import '../local_time.dart';
import '../wire_time.dart';
import 'comment.dart';
import 'ids.dart';
import 'label.dart';
import 'task_link.dart';
import 'task_ref.dart';

part 'search_hit.freezed.dart';
part 'search_hit.g.dart';

/// A search result: the task, plus an excerpt of its notes when the match is there.
@freezed
abstract class SearchHit with _$SearchHit {
  const factory SearchHit({
    @TaskIdConverter() required TaskId id,
    @JsonKey(name: 'short_id') required String shortId,
    @JsonKey(name: 'project_id') @ProjectIdConverter() required ProjectId projectId,
    required String title,
    @JsonKey(name: 'notes_md') required String notesMd,

    /// [`notes_hash`] of `notes_md`, for `TaskPatch::if_notes_hash`; deserializing ignores it.
    @JsonKey(name: 'notes_hash') required String notesHash,
    required double position,
    @JsonKey(name: 'created_at') @UtcConverter() required DateTime createdAt,
    @JsonKey(name: 'updated_at') @UtcConverter() required DateTime updatedAt,
    required List<Label> labels,
    required List<Comment> comments,
    required List<TaskLink> links,
    @JsonKey(name: 'depends_on') required List<TaskRef> dependsOn,
    required List<TaskRef> blocks,
    required bool blocked,
    @JsonKey(name: 'completed_at') @NullableUtcConverter() DateTime? completedAt,
    @JsonKey(name: 'completed_by') String? completedBy,
    @JsonKey(name: 'completed_from') String? completedFrom,
    @JsonKey(name: 'created_by') String? createdBy,
    @JsonKey(name: 'deleted_at') @NullableUtcConverter() DateTime? deletedAt,
    @JsonKey(name: 'due_date') LocalDate? dueDate,
    @JsonKey(name: 'due_time') LocalTime? dueTime,
    @JsonKey(name: 'parent_id') @NullableTaskIdConverter() TaskId? parentId,

    /// A one-line excerpt of the notes with the matched words in `**bold**`, as in
    /// Markdown. The notes' own emphasis is removed, so `**` only ever marks a match.
    /// `None` when the notes don't match.
    String? snippet,
    String? stage,
    @JsonKey(name: 'stage_entered_at') @NullableUtcConverter() DateTime? stageEnteredAt,
  }) = _SearchHit;

  factory SearchHit.fromJson(Map<String, dynamic> json) => _$SearchHitFromJson(json);
}
