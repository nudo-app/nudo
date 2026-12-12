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
  tone: $enumDecodeNullable(
    _$StageToneEnumMap,
    json['tone'],
    unknownValue: JsonKey.nullForUndefinedEnumValue,
  ),
);

Map<String, dynamic> _$StageDefToJson(_StageDef instance) => <String, dynamic>{
  'id': instance.id,
  'color': instance.color,
  'blink': instance.blink,
  'color_light': instance.colorLight,
  'name': instance.name,
  'tone': ?_$StageToneEnumMap[instance.tone],
};

const _$StageToneEnumMap = {
  StageTone.red: 'red',
  StageTone.green: 'green',
  StageTone.yellow: 'yellow',
  StageTone.blue: 'blue',
  StageTone.magenta: 'magenta',
  StageTone.cyan: 'cyan',
  StageTone.brightRed: 'bright-red',
  StageTone.brightGreen: 'bright-green',
  StageTone.brightYellow: 'bright-yellow',
  StageTone.brightBlue: 'bright-blue',
  StageTone.brightMagenta: 'bright-magenta',
  StageTone.brightCyan: 'bright-cyan',
  StageTone.orange: 'orange',
  StageTone.lime: 'lime',
  StageTone.teal: 'teal',
  StageTone.azure: 'azure',
  StageTone.violet: 'violet',
  StageTone.pink: 'pink',
  StageTone.accent: 'accent',
  StageTone.success: 'success',
  StageTone.warning: 'warning',
  StageTone.danger: 'danger',
};
