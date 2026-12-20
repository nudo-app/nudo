// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'search_hit.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_SearchHit _$SearchHitFromJson(Map<String, dynamic> json) => _SearchHit(
  id: const TaskIdConverter().fromJson(json['id'] as String),
  shortId: json['short_id'] as String,
  projectId: const ProjectIdConverter().fromJson(json['project_id'] as String),
  title: json['title'] as String,
  notesMd: json['notes_md'] as String,
  notesHash: json['notes_hash'] as String,
  position: (json['position'] as num).toDouble(),
  createdAt: const UtcConverter().fromJson(json['created_at'] as String),
  updatedAt: const UtcConverter().fromJson(json['updated_at'] as String),
  labels: (json['labels'] as List<dynamic>)
      .map((e) => Label.fromJson(e as Map<String, dynamic>))
      .toList(),
  comments: (json['comments'] as List<dynamic>)
      .map((e) => Comment.fromJson(e as Map<String, dynamic>))
      .toList(),
  links: (json['links'] as List<dynamic>)
      .map((e) => TaskLink.fromJson(e as Map<String, dynamic>))
      .toList(),
  dependsOn: (json['depends_on'] as List<dynamic>)
      .map((e) => TaskRef.fromJson(e as Map<String, dynamic>))
      .toList(),
  blocks: (json['blocks'] as List<dynamic>)
      .map((e) => TaskRef.fromJson(e as Map<String, dynamic>))
      .toList(),
  blocked: json['blocked'] as bool,
  completedAt: const NullableUtcConverter().fromJson(json['completed_at'] as String?),
  completedBy: json['completed_by'] as String?,
  completedFrom: json['completed_from'] as String?,
  createdBy: json['created_by'] as String?,
  deletedAt: const NullableUtcConverter().fromJson(json['deleted_at'] as String?),
  dueDate: json['due_date'] == null ? null : LocalDate.fromJson(json['due_date'] as String),
  dueTime: json['due_time'] == null ? null : LocalTime.fromJson(json['due_time'] as String),
  parentId: const NullableTaskIdConverter().fromJson(json['parent_id'] as String?),
  snippet: json['snippet'] as String?,
  stage: json['stage'] as String?,
  stageEnteredAt: const NullableUtcConverter().fromJson(json['stage_entered_at'] as String?),
);

Map<String, dynamic> _$SearchHitToJson(_SearchHit instance) => <String, dynamic>{
  'id': const TaskIdConverter().toJson(instance.id),
  'short_id': instance.shortId,
  'project_id': const ProjectIdConverter().toJson(instance.projectId),
  'title': instance.title,
  'notes_md': instance.notesMd,
  'notes_hash': instance.notesHash,
  'position': instance.position,
  'created_at': const UtcConverter().toJson(instance.createdAt),
  'updated_at': const UtcConverter().toJson(instance.updatedAt),
  'labels': instance.labels,
  'comments': instance.comments,
  'links': instance.links,
  'depends_on': instance.dependsOn,
  'blocks': instance.blocks,
  'blocked': instance.blocked,
  'completed_at': const NullableUtcConverter().toJson(instance.completedAt),
  'completed_by': instance.completedBy,
  'completed_from': instance.completedFrom,
  'created_by': instance.createdBy,
  'deleted_at': const NullableUtcConverter().toJson(instance.deletedAt),
  'due_date': instance.dueDate,
  'due_time': instance.dueTime,
  'parent_id': const NullableTaskIdConverter().toJson(instance.parentId),
  'snippet': instance.snippet,
  'stage': instance.stage,
  'stage_entered_at': const NullableUtcConverter().toJson(instance.stageEnteredAt),
};
