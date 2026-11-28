// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';
import 'ids.dart';
import 'project_kind.dart';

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
  }) = _Project;

  factory Project.fromJson(Map<String, dynamic> json) => _$ProjectFromJson(json);
}
