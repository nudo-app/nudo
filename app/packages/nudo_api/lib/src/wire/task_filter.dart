// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../local_date.dart';
import '../wire_time.dart';
import 'due_filter.dart';
import 'ids.dart';
import 'status_filter.dart';

part 'task_filter.freezed.dart';

/// Listing filter. `today` comes from the client: "today" depends on its time zone,
/// not the server's.
@freezed
abstract class TaskFilter with _$TaskFilter {
  const TaskFilter._();

  const factory TaskFilter({
    /// Leaves out tasks completed at or after this instant; open tasks are unaffected.
    DateTime? completedBefore,

    /// Leaves out tasks completed before this instant; open tasks are unaffected.
    DateTime? completedSince,

    /// With `parent_id`, the whole subtree of that task, not only its direct subtasks.
    @Default(false) bool descendants,
    DueFilter? due,

    /// At most this many tasks. With `status=completed` the most recently completed come
    /// first, so a growing limit pages back in time.
    int? limit,

    /// Only subtasks of this task.
    TaskId? parentId,

    /// `None` means every project (global view).
    ProjectId? projectId,

    /// Only tasks in this stage (ADR 0072).
    String? stage,
    @Default(StatusFilter.open) StatusFilter status,
    LocalDate? today,

    /// Only open tasks with no open dependency (ADR 0059).
    @Default(false) bool unblocked,
  }) = _TaskFilter;

  /// The query string parameters; a field that is not set is left out.
  Map<String, String> toQueryParameters() => {
    if (completedBefore case final value?) 'completed_before': formatUtc(value),
    if (completedSince case final value?) 'completed_since': formatUtc(value),
    'descendants': descendants.toString(),
    if (due case final value?) 'due': value.value,
    if (limit case final value?) 'limit': value.toString(),
    if (parentId case final value?) 'parent_id': value.value,
    if (projectId case final value?) 'project_id': value.value,
    'stage': ?stage,
    'status': status.value,
    if (today case final value?) 'today': value.toString(),
    'unblocked': unblocked.toString(),
  };
}
