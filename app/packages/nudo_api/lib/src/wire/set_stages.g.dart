// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'set_stages.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_SetStages _$SetStagesFromJson(Map<String, dynamic> json) => _SetStages(
  stages: (json['stages'] as List<dynamic>)
      .map((e) => StageDef.fromJson(e as Map<String, dynamic>))
      .toList(),
  moves:
      (json['moves'] as Map<String, dynamic>?)?.map((k, e) => MapEntry(k, e as String?)) ??
      const <String, String?>{},
);

Map<String, dynamic> _$SetStagesToJson(_SetStages instance) => <String, dynamic>{
  'stages': instance.stages,
  'moves': instance.moves,
};
