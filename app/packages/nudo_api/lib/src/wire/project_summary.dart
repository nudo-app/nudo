// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';
import 'ids.dart';
import 'project_kind.dart';
import 'role.dart';
import 'stage_def.dart';

part 'project_summary.freezed.dart';
part 'project_summary.g.dart';

/// A project with its number of open tasks, for listings. `overdue_tasks` counts the open
/// ones due before the `today` the listing was asked for, and is 0 when none was given.
@freezed
abstract class ProjectSummary with _$ProjectSummary {
  const factory ProjectSummary({
    @ProjectIdConverter() required ProjectId id,
    required String key,
    required String name,
    @JsonKey(unknownEnumValue: ProjectKind.unknown) required ProjectKind kind,
    @JsonKey(name: 'created_at') @UtcConverter() required DateTime createdAt,
    @JsonKey(name: 'updated_at') @UtcConverter() required DateTime updatedAt,
    @JsonKey(name: 'open_tasks') required int openTasks,
    @JsonKey(name: 'archived_at') @NullableUtcConverter() DateTime? archivedAt,
    @JsonKey(name: 'overdue_tasks') @Default(0) int overdueTasks,

    /// What the user who asks is on the project. Lists and the events of a stream say it for
    /// whoever receives them; other answers leave `owner`, which is what a project with a
    /// single user always has.
    @Default(Role.owner) Role role,

    /// Whether the project has more than one member.
    @Default(false) bool shared,

    /// The stages of the project, resolved: a server of level 12 always sends at least
    /// `open` and `needs-input`. See [`Project::stage_defs`].
    @Default(<StageDef>[]) List<StageDef> stages,
  }) = _ProjectSummary;

  factory ProjectSummary.fromJson(Map<String, dynamic> json) => _$ProjectSummaryFromJson(json);
}
