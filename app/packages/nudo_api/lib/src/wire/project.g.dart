// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'project.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_Project _$ProjectFromJson(Map<String, dynamic> json) => _Project(
  id: const ProjectIdConverter().fromJson(json['id'] as String),
  key: json['key'] as String,
  name: json['name'] as String,
  kind: $enumDecode(_$ProjectKindEnumMap, json['kind'], unknownValue: ProjectKind.unknown),
  createdAt: const UtcConverter().fromJson(json['created_at'] as String),
  updatedAt: const UtcConverter().fromJson(json['updated_at'] as String),
  archivedAt: const NullableUtcConverter().fromJson(json['archived_at'] as String?),
  role: $enumDecodeNullable(_$RoleEnumMap, json['role']) ?? Role.owner,
  shared: json['shared'] as bool? ?? false,
  stages:
      (json['stages'] as List<dynamic>?)
          ?.map((e) => StageDef.fromJson(e as Map<String, dynamic>))
          .toList() ??
      const <StageDef>[],
);

Map<String, dynamic> _$ProjectToJson(_Project instance) => <String, dynamic>{
  'id': const ProjectIdConverter().toJson(instance.id),
  'key': instance.key,
  'name': instance.name,
  'kind': _$ProjectKindEnumMap[instance.kind]!,
  'created_at': const UtcConverter().toJson(instance.createdAt),
  'updated_at': const UtcConverter().toJson(instance.updatedAt),
  'archived_at': const NullableUtcConverter().toJson(instance.archivedAt),
  'role': _$RoleEnumMap[instance.role]!,
  'shared': instance.shared,
  'stages': instance.stages,
};

const _$ProjectKindEnumMap = {
  ProjectKind.git: 'git',
  ProjectKind.dir: 'dir',
  ProjectKind.inbox: 'inbox',
  ProjectKind.unknown: 'unknown',
};

const _$RoleEnumMap = {Role.editor: 'editor', Role.owner: 'owner'};
