// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';
import 'comment_kind.dart';
import 'ids.dart';

part 'comment.freezed.dart';
part 'comment.g.dart';

/// Wire form of `Comment`: keep its fields in sync.
@freezed
abstract class Comment with _$Comment {
  const factory Comment({
    @CommentIdConverter() required CommentId id,
    @JsonKey(name: 'short_id') required String shortId,
    @JsonKey(name: 'task_id') @TaskIdConverter() required TaskId taskId,
    @JsonKey(name: 'body_md') required String bodyMd,
    required String author,
    @JsonKey(name: 'created_at') @UtcConverter() required DateTime createdAt,
    @JsonKey(unknownEnumValue: CommentKind.unknown) required CommentKind kind,
    required List<String> options,
    @JsonKey(name: 'created_by') String? createdBy,
    @JsonKey(name: 'reply_to') @NullableCommentIdConverter() CommentId? replyTo,
    @JsonKey(name: 'withdrawn_at') @NullableUtcConverter() DateTime? withdrawnAt,
  }) = _Comment;

  factory Comment.fromJson(Map<String, dynamic> json) => _$CommentFromJson(json);
}
