// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'ids.dart';

part 'reorder_request.freezed.dart';
part 'reorder_request.g.dart';

/// Body of `POST /tasks/{task}/reorder`: the sibling to sit next to. Exactly one of the two
/// must be set.
@freezed
abstract class ReorderRequest with _$ReorderRequest {
  const factory ReorderRequest({
    /// Place the task right after this sibling.
    @JsonKey(includeIfNull: false) @NullableTaskIdConverter() TaskId? after,

    /// Place the task right before this sibling.
    @JsonKey(includeIfNull: false) @NullableTaskIdConverter() TaskId? before,
  }) = _ReorderRequest;

  factory ReorderRequest.fromJson(Map<String, dynamic> json) => _$ReorderRequestFromJson(json);
}
