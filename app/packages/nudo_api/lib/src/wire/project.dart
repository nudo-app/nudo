// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';
import 'ids.dart';
import 'project_kind.dart';
import 'role.dart';
import 'stage_def.dart';

part 'project.freezed.dart';
part 'project.g.dart';

@freezed
abstract class Project with _$Project {
  const factory Project({
    @ProjectIdConverter() required ProjectId id,
    required String key,
    required String name,
    @JsonKey(unknownEnumValue: ProjectKind.unknown) required ProjectKind kind,
    @JsonKey(name: 'created_at') @UtcConverter() required DateTime createdAt,
    @JsonKey(name: 'updated_at') @UtcConverter() required DateTime updatedAt,
    @JsonKey(name: 'archived_at') @NullableUtcConverter() DateTime? archivedAt,

    /// What the user who asks is on the project. Lists and the events of a stream say it for
    /// whoever receives them; other answers leave `owner`, which is what a project with a
    /// single user always has.
    @Default(Role.owner) Role role,

    /// Whether the project has more than one member.
    @Default(false) bool shared,

    /// The stages of the project, resolved: a server of level 12 always sends at least
    /// `open` and `needs-input`. See [`Project::stage_defs`].
    @Default(<StageDef>[]) List<StageDef> stages,
  }) = _Project;

  factory Project.fromJson(Map<String, dynamic> json) => _$ProjectFromJson(json);
}
