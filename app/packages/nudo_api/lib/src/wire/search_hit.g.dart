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
  completedFrom: $enumDecodeNullable(
    _$StageEnumMap,
    json['completed_from'],
    unknownValue: Stage.unknown,
  ),
  deletedAt: const NullableUtcConverter().fromJson(json['deleted_at'] as String?),
  dueDate: json['due_date'] == null ? null : LocalDate.fromJson(json['due_date'] as String),
  dueTime: json['due_time'] == null ? null : LocalTime.fromJson(json['due_time'] as String),
  parentId: const NullableTaskIdConverter().fromJson(json['parent_id'] as String?),
  snippet: json['snippet'] as String?,
  stage: $enumDecodeNullable(_$StageEnumMap, json['stage'], unknownValue: Stage.unknown),
);

Map<String, dynamic> _$SearchHitToJson(_SearchHit instance) => <String, dynamic>{
  'id': const TaskIdConverter().toJson(instance.id),
  'short_id': instance.shortId,
  'project_id': const ProjectIdConverter().toJson(instance.projectId),
  'title': instance.title,
  'notes_md': instance.notesMd,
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
  'completed_from': _$StageEnumMap[instance.completedFrom],
  'deleted_at': const NullableUtcConverter().toJson(instance.deletedAt),
  'due_date': instance.dueDate,
  'due_time': instance.dueTime,
  'parent_id': const NullableTaskIdConverter().toJson(instance.parentId),
  'snippet': instance.snippet,
  'stage': _$StageEnumMap[instance.stage],
};

const _$StageEnumMap = {
  Stage.refinement: 'refinement',
  Stage.ready: 'ready',
  Stage.wip: 'wip',
  Stage.onReview: 'on-review',
  Stage.ci: 'ci',
  Stage.needsInput: 'needs-input',
  Stage.open: 'open',
  Stage.unknown: 'unknown',
};
