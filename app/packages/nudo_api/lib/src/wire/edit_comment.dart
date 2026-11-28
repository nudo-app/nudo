// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'edit_comment.freezed.dart';
part 'edit_comment.g.dart';

/// Body of `PATCH /comments/{comment}`: the comment's new body, in Markdown (ADR 0041).
@freezed
abstract class EditComment with _$EditComment {
  const factory EditComment({@JsonKey(name: 'body_md') @Default('') String bodyMd}) = _EditComment;

  factory EditComment.fromJson(Map<String, dynamic> json) => _$EditCommentFromJson(json);
}
