// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'create_project.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_CreateProject _$CreateProjectFromJson(Map<String, dynamic> json) => _CreateProject(
  id: const ProjectIdConverter().fromJson(json['id'] as String),
  name: json['name'] as String,
);

Map<String, dynamic> _$CreateProjectToJson(_CreateProject instance) => <String, dynamic>{
  'id': const ProjectIdConverter().toJson(instance.id),
  'name': instance.name,
};
