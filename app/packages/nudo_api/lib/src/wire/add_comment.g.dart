// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'add_comment.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_AddComment _$AddCommentFromJson(Map<String, dynamic> json) => _AddComment(
  author: json['author'] as String? ?? '',
  bodyMd: json['body_md'] as String? ?? '',
  kind:
      $enumDecodeNullable(_$CommentKindEnumMap, json['kind'], unknownValue: CommentKind.unknown) ??
      CommentKind.note,
  options:
      (json['options'] as List<dynamic>?)?.map((e) => e as String).toList() ?? const <String>[],
  replyTo: json['reply_to'] as String?,
);

Map<String, dynamic> _$AddCommentToJson(_AddComment instance) => <String, dynamic>{
  'author': instance.author,
  'body_md': instance.bodyMd,
  'kind': _$CommentKindEnumMap[instance.kind]!,
  'options': instance.options,
  'reply_to': instance.replyTo,
};

const _$CommentKindEnumMap = {
  CommentKind.note: 'note',
  CommentKind.question: 'question',
  CommentKind.unknown: 'unknown',
};
