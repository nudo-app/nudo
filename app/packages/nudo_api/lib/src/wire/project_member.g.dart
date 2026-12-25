// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'project_member.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_ProjectMember _$ProjectMemberFromJson(Map<String, dynamic> json) => _ProjectMember(
  userId: json['user_id'] as String,
  name: json['name'] as String,
  role: $enumDecode(_$RoleEnumMap, json['role']),
  addedAt: const UtcConverter().fromJson(json['added_at'] as String),
  pending: json['pending'] as bool? ?? false,
);

Map<String, dynamic> _$ProjectMemberToJson(_ProjectMember instance) => <String, dynamic>{
  'user_id': instance.userId,
  'name': instance.name,
  'role': _$RoleEnumMap[instance.role]!,
  'added_at': const UtcConverter().toJson(instance.addedAt),
  'pending': instance.pending,
};

const _$RoleEnumMap = {Role.editor: 'editor', Role.owner: 'owner'};
