// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'rename_project_request.freezed.dart';
part 'rename_project_request.g.dart';

/// Body of `PATCH /projects/{id}`.
@freezed
abstract class RenameProjectRequest with _$RenameProjectRequest {
  const factory RenameProjectRequest({required String name}) = _RenameProjectRequest;

  factory RenameProjectRequest.fromJson(Map<String, dynamic> json) =>
      _$RenameProjectRequestFromJson(json);
}
