// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'label_summary.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_LabelSummary _$LabelSummaryFromJson(Map<String, dynamic> json) => _LabelSummary(
  id: const LabelIdConverter().fromJson(json['id'] as String),
  projectId: const ProjectIdConverter().fromJson(json['project_id'] as String),
  name: json['name'] as String,
  color: json['color'] as String,
  openTasks: (json['open_tasks'] as num).toInt(),
  description: json['description'] as String? ?? '',
);

Map<String, dynamic> _$LabelSummaryToJson(_LabelSummary instance) => <String, dynamic>{
  'id': const LabelIdConverter().toJson(instance.id),
  'project_id': const ProjectIdConverter().toJson(instance.projectId),
  'name': instance.name,
  'color': instance.color,
  'open_tasks': instance.openTasks,
  'description': instance.description,
};
