// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'ids.dart';

part 'create_project.freezed.dart';
part 'create_project.g.dart';

/// Body of `POST /projects`: a project without a directory, to be given paths later or never.
@freezed
abstract class CreateProject with _$CreateProject {
  const factory CreateProject({@ProjectIdConverter() required ProjectId id, required String name}) =
      _CreateProject;

  factory CreateProject.fromJson(Map<String, dynamic> json) => _$CreateProjectFromJson(json);
}
