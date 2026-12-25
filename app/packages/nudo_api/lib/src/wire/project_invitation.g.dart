// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'project_invitation.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_ProjectInvitation _$ProjectInvitationFromJson(Map<String, dynamic> json) => _ProjectInvitation(
  projectId: const ProjectIdConverter().fromJson(json['project_id'] as String),
  name: json['name'] as String,
  role: $enumDecode(_$RoleEnumMap, json['role']),
  invitedBy: json['invited_by'] as String,
  invitedAt: const UtcConverter().fromJson(json['invited_at'] as String),
  keys: (json['keys'] as List<dynamic>?)?.map((e) => e as String).toList() ?? const <String>[],
);

Map<String, dynamic> _$ProjectInvitationToJson(_ProjectInvitation instance) => <String, dynamic>{
  'project_id': const ProjectIdConverter().toJson(instance.projectId),
  'name': instance.name,
  'role': _$RoleEnumMap[instance.role]!,
  'invited_by': instance.invitedBy,
  'invited_at': const UtcConverter().toJson(instance.invitedAt),
  'keys': instance.keys,
};

const _$RoleEnumMap = {Role.editor: 'editor', Role.owner: 'owner'};
