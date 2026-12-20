// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'add_member.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_AddMember _$AddMemberFromJson(Map<String, dynamic> json) => _AddMember(
  userId: json['user_id'] as String,
  role: $enumDecodeNullable(_$RoleEnumMap, json['role']) ?? Role.editor,
);

Map<String, dynamic> _$AddMemberToJson(_AddMember instance) => <String, dynamic>{
  'user_id': instance.userId,
  'role': _$RoleEnumMap[instance.role]!,
};

const _$RoleEnumMap = {Role.editor: 'editor', Role.owner: 'owner'};
