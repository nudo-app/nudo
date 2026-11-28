// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'task_count.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_TaskCount _$TaskCountFromJson(Map<String, dynamic> json) => _TaskCount(
  total: (json['total'] as num).toInt(),
  byProject: Map<String, int>.from(json['by_project'] as Map),
);

Map<String, dynamic> _$TaskCountToJson(_TaskCount instance) => <String, dynamic>{
  'total': instance.total,
  'by_project': instance.byProject,
};
