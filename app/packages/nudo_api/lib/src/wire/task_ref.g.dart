// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'task_ref.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_TaskRef _$TaskRefFromJson(Map<String, dynamic> json) => _TaskRef(
  id: const TaskIdConverter().fromJson(json['id'] as String),
  shortId: json['short_id'] as String,
  projectId: const ProjectIdConverter().fromJson(json['project_id'] as String),
  title: json['title'] as String,
  completedAt: const NullableUtcConverter().fromJson(json['completed_at'] as String?),
);

Map<String, dynamic> _$TaskRefToJson(_TaskRef instance) => <String, dynamic>{
  'id': const TaskIdConverter().toJson(instance.id),
  'short_id': instance.shortId,
  'project_id': const ProjectIdConverter().toJson(instance.projectId),
  'title': instance.title,
  'completed_at': const NullableUtcConverter().toJson(instance.completedAt),
};
