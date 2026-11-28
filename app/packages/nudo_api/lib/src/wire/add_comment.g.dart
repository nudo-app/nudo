// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'add_comment.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_AddComment _$AddCommentFromJson(Map<String, dynamic> json) =>
    _AddComment(author: json['author'] as String? ?? '', bodyMd: json['body_md'] as String? ?? '');

Map<String, dynamic> _$AddCommentToJson(_AddComment instance) => <String, dynamic>{
  'author': instance.author,
  'body_md': instance.bodyMd,
};
