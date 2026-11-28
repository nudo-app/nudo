// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'add_comment.freezed.dart';
part 'add_comment.g.dart';

/// Body of `POST /tasks/{task}/comments`: the comment, in Markdown (ADR 0030), and who
/// writes it, which the client resolved (ADR 0040); empty for none.
@freezed
abstract class AddComment with _$AddComment {
  const factory AddComment({
    @Default('') String author,
    @JsonKey(name: 'body_md') @Default('') String bodyMd,
  }) = _AddComment;

  factory AddComment.fromJson(Map<String, dynamic> json) => _$AddCommentFromJson(json);
}
