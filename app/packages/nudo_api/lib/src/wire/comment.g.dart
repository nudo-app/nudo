// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'comment.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_Comment _$CommentFromJson(Map<String, dynamic> json) => _Comment(
  id: const CommentIdConverter().fromJson(json['id'] as String),
  shortId: json['short_id'] as String,
  taskId: const TaskIdConverter().fromJson(json['task_id'] as String),
  bodyMd: json['body_md'] as String,
  author: json['author'] as String,
  createdAt: const UtcConverter().fromJson(json['created_at'] as String),
  kind: $enumDecode(_$CommentKindEnumMap, json['kind'], unknownValue: CommentKind.unknown),
  options: (json['options'] as List<dynamic>).map((e) => e as String).toList(),
  createdBy: json['created_by'] as String?,
  replyTo: const NullableCommentIdConverter().fromJson(json['reply_to'] as String?),
  withdrawnAt: const NullableUtcConverter().fromJson(json['withdrawn_at'] as String?),
);

Map<String, dynamic> _$CommentToJson(_Comment instance) => <String, dynamic>{
  'id': const CommentIdConverter().toJson(instance.id),
  'short_id': instance.shortId,
  'task_id': const TaskIdConverter().toJson(instance.taskId),
  'body_md': instance.bodyMd,
  'author': instance.author,
  'created_at': const UtcConverter().toJson(instance.createdAt),
  'kind': _$CommentKindEnumMap[instance.kind]!,
  'options': instance.options,
  'created_by': instance.createdBy,
  'reply_to': const NullableCommentIdConverter().toJson(instance.replyTo),
  'withdrawn_at': const NullableUtcConverter().toJson(instance.withdrawnAt),
};

const _$CommentKindEnumMap = {
  CommentKind.note: 'note',
  CommentKind.question: 'question',
  CommentKind.unknown: 'unknown',
};
