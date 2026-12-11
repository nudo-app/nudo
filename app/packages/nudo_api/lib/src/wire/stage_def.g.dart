// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'stage_def.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_StageDef _$StageDefFromJson(Map<String, dynamic> json) => _StageDef(
  id: json['id'] as String,
  color: json['color'] as String,
  blink: json['blink'] as bool? ?? false,
  colorLight: json['color_light'] as String?,
  name: json['name'] as String?,
);

Map<String, dynamic> _$StageDefToJson(_StageDef instance) => <String, dynamic>{
  'id': instance.id,
  'color': instance.color,
  'blink': instance.blink,
  'color_light': instance.colorLight,
  'name': instance.name,
};
