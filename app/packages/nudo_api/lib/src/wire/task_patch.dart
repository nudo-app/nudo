// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../local_date.dart';
import '../local_time.dart';
import '../patch.dart';
import 'ids.dart';

part 'task_patch.freezed.dart';
part 'task_patch.g.dart';

/// Partial update of a task. `None` leaves a field unchanged;
/// for `due_date`, `Some(None)` clears the date. A new `project_id` moves the task to the
/// end of that project, with its subtasks; a subtask cannot leave its parent's project.
/// A new `parent_id` moves the task to the end of that parent's subtasks, and
/// `Some(None)` moves it to the end of the top level; the parent is a task of the same
/// project that is neither the task itself nor under it.
@Freezed(toJson: false)
abstract class TaskPatch with _$TaskPatch {
  const TaskPatch._();

  @JsonSerializable(createToJson: true)
  const factory TaskPatch({
    @JsonKey(name: 'add_labels') @Default(<String>[]) List<String> addLabels,

    /// Who changes the notes, for their history (API level 15); ignored if the patch does not
    /// change them. Trimmed, with the rules of a comment's author.
    @JsonKey(includeIfNull: false) String? author,

    /// This save goes on with the edit that wrote the notes being replaced, so they are not
    /// kept as a version and one edit saved many times leaves a single one (API level 26).
    /// Ignored without `notes_md` and `if_notes_hash`. Send it only once a save of this edit
    /// has changed the notes (the `notes_hash` answered differs from the `if_notes_hash`
    /// sent): until then no version keeps what was there. Start again without it after
    /// taking as base notes the edit did not write, as after a `notes_changed` conflict.
    @JsonKey(name: 'continues_edit') @Default(false) bool continuesEdit,
    @JsonKey(name: 'due_date', includeFromJson: false, includeToJson: false)
    @Default(Patch<LocalDate>.keep())
    Patch<LocalDate> dueDate,

    /// Absent leaves the time alone, even when `due_date` changes; `null` clears it
    /// (ADR 0054). Clearing the date clears the time.
    @JsonKey(name: 'due_time', includeFromJson: false, includeToJson: false)
    @Default(Patch<LocalTime>.keep())
    Patch<LocalTime> dueTime,

    /// The [`notes_hash`] of the notes the client read: if the notes are not those any more,
    /// the patch is refused with `notes_changed` and nothing is written (API level 14).
    @JsonKey(name: 'if_notes_hash', includeIfNull: false) String? ifNotesHash,

    /// Text for the end of the notes, as `notes_prepend` (API level 13).
    @JsonKey(name: 'notes_append', includeIfNull: false) String? notesAppend,
    @JsonKey(name: 'notes_md', includeIfNull: false) String? notesMd,

    /// Text for the start of the notes, joined to them by a blank line in the same write
    /// (API level 13). Refused together with `notes_md`; blank text changes nothing.
    @JsonKey(name: 'notes_prepend', includeIfNull: false) String? notesPrepend,
    @JsonKey(name: 'parent_id', includeFromJson: false, includeToJson: false)
    @Default(Patch<TaskId>.keep())
    Patch<TaskId> parentId,
    @JsonKey(name: 'project_id', includeIfNull: false)
    @NullableProjectIdConverter()
    ProjectId? projectId,
    @JsonKey(name: 'remove_labels') @Default(<String>[]) List<String> removeLabels,

    /// Absent leaves the stage alone; `null` clears it (ADR 0072). Setting one on a
    /// completed task, or `unknown`, is refused.
    @JsonKey(includeFromJson: false, includeToJson: false)
    @Default(Patch<String>.keep())
    Patch<String> stage,
    @JsonKey(includeIfNull: false) String? title,
  }) = _TaskPatch;

  /// A key that is absent is [Patch.keep], `null` is [Patch.clear], a value is [Patch.set].
  factory TaskPatch.fromJson(Map<String, dynamic> json) => _$TaskPatchFromJson(json).copyWith(
    dueDate: Patch.read<LocalDate, String>(json, 'due_date', LocalDate.fromJson),
    dueTime: Patch.read<LocalTime, String>(json, 'due_time', LocalTime.fromJson),
    parentId: Patch.read<TaskId, String>(json, 'parent_id', TaskId.fromJson),
    stage: Patch.read<String, String>(json, 'stage', (String v) => v),
  );

  /// A [Patch.keep] field is left out of the JSON.
  Map<String, dynamic> toJson() {
    final json = _$TaskPatchToJson(this as _TaskPatch);
    dueDate.writeTo<String>(json, 'due_date', (v) => v.toJson());
    dueTime.writeTo<String>(json, 'due_time', (v) => v.toJson());
    parentId.writeTo<String>(json, 'parent_id', (v) => v.toJson());
    stage.writeTo<String>(json, 'stage', (v) => v);
    if (!continuesEdit) json.remove('continues_edit');
    return json;
  }
}
