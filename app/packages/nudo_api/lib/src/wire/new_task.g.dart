// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'new_task.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_NewTask _$NewTaskFromJson(Map<String, dynamic> json) => _NewTask(
  projectId: const ProjectIdConverter().fromJson(json['project_id'] as String),
  title: json['title'] as String,
  dueDate: json['due_date'] == null ? null : LocalDate.fromJson(json['due_date'] as String),
  dueTime: json['due_time'] == null ? null : LocalTime.fromJson(json['due_time'] as String),
  id: const NullableTaskIdConverter().fromJson(json['id'] as String?),
  labels: (json['labels'] as List<dynamic>?)?.map((e) => e as String).toList() ?? const <String>[],
  notesMd: json['notes_md'] as String? ?? '',
  parentId: const NullableTaskIdConverter().fromJson(json['parent_id'] as String?),
  stage: $enumDecodeNullable(_$StageEnumMap, json['stage'], unknownValue: Stage.unknown),
);

Map<String, dynamic> _$NewTaskToJson(_NewTask instance) => <String, dynamic>{
  'project_id': const ProjectIdConverter().toJson(instance.projectId),
  'title': instance.title,
  'due_date': instance.dueDate,
  'due_time': instance.dueTime,
  'id': ?const NullableTaskIdConverter().toJson(instance.id),
  'labels': instance.labels,
  'notes_md': instance.notesMd,
  'parent_id': const NullableTaskIdConverter().toJson(instance.parentId),
  'stage': ?_$StageEnumMap[instance.stage],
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
