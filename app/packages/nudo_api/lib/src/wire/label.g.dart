// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'label.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_Label _$LabelFromJson(Map<String, dynamic> json) => _Label(
  id: const LabelIdConverter().fromJson(json['id'] as String),
  projectId: const ProjectIdConverter().fromJson(json['project_id'] as String),
  name: json['name'] as String,
  color: json['color'] as String,
  description: json['description'] as String? ?? '',
);

Map<String, dynamic> _$LabelToJson(_Label instance) => <String, dynamic>{
  'id': const LabelIdConverter().toJson(instance.id),
  'project_id': const ProjectIdConverter().toJson(instance.projectId),
  'name': instance.name,
  'color': instance.color,
  'description': instance.description,
};
