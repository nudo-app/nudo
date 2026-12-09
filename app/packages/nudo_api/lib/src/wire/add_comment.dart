// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'comment_kind.dart';

part 'add_comment.freezed.dart';
part 'add_comment.g.dart';

/// Body of `POST /tasks/{task}/comments`: the comment, in Markdown (ADR 0030), and who
/// writes it, which the client resolved (ADR 0040); empty for none. `reply_to` names the
/// comment it answers by its ID or a fragment of it, `kind` makes it a question, and
/// `options` (which make it one too) are the answers it suggests (ADR 0103).
@freezed
abstract class AddComment with _$AddComment {
  const factory AddComment({
    @Default('') String author,
    @JsonKey(name: 'body_md') @Default('') String bodyMd,
    @JsonKey(unknownEnumValue: CommentKind.unknown) @Default(CommentKind.note) CommentKind kind,
    @Default(<String>[]) List<String> options,
    @JsonKey(name: 'reply_to') String? replyTo,
  }) = _AddComment;

  factory AddComment.fromJson(Map<String, dynamic> json) => _$AddCommentFromJson(json);
}
