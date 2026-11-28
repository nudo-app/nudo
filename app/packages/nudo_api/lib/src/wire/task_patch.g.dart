// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'task_patch.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_TaskPatch _$TaskPatchFromJson(Map<String, dynamic> json) => _TaskPatch(
  addLabels:
      (json['add_labels'] as List<dynamic>?)?.map((e) => e as String).toList() ?? const <String>[],
  notesMd: json['notes_md'] as String?,
  projectId: const NullableProjectIdConverter().fromJson(json['project_id'] as String?),
  removeLabels:
      (json['remove_labels'] as List<dynamic>?)?.map((e) => e as String).toList() ??
      const <String>[],
  title: json['title'] as String?,
);

Map<String, dynamic> _$TaskPatchToJson(_TaskPatch instance) => <String, dynamic>{
  'add_labels': instance.addLabels,
  'notes_md': ?instance.notesMd,
  'project_id': ?const NullableProjectIdConverter().toJson(instance.projectId),
  'remove_labels': instance.removeLabels,
  'title': ?instance.title,
};
