// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'task_patch.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_TaskPatch _$TaskPatchFromJson(Map<String, dynamic> json) => _TaskPatch(
  addLabels:
      (json['add_labels'] as List<dynamic>?)?.map((e) => e as String).toList() ?? const <String>[],
  author: json['author'] as String?,
  continuesEdit: json['continues_edit'] as bool? ?? false,
  ifNotesHash: json['if_notes_hash'] as String?,
  notesAppend: json['notes_append'] as String?,
  notesMd: json['notes_md'] as String?,
  notesPrepend: json['notes_prepend'] as String?,
  projectId: const NullableProjectIdConverter().fromJson(json['project_id'] as String?),
  removeLabels:
      (json['remove_labels'] as List<dynamic>?)?.map((e) => e as String).toList() ??
      const <String>[],
  title: json['title'] as String?,
);

Map<String, dynamic> _$TaskPatchToJson(_TaskPatch instance) => <String, dynamic>{
  'add_labels': instance.addLabels,
  'author': ?instance.author,
  'continues_edit': instance.continuesEdit,
  'if_notes_hash': ?instance.ifNotesHash,
  'notes_append': ?instance.notesAppend,
  'notes_md': ?instance.notesMd,
  'notes_prepend': ?instance.notesPrepend,
  'project_id': ?const NullableProjectIdConverter().toJson(instance.projectId),
  'remove_labels': instance.removeLabels,
  'title': ?instance.title,
};
