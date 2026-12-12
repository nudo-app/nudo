// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'event.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EventTaskCreated _$EventTaskCreatedFromJson(Map<String, dynamic> json) => EventTaskCreated(
  task: Task.fromJson(json['task'] as Map<String, dynamic>),
  $type: json['type'] as String?,
);

Map<String, dynamic> _$EventTaskCreatedToJson(EventTaskCreated instance) => <String, dynamic>{
  'task': instance.task,
  'type': instance.$type,
};

EventTaskUpdated _$EventTaskUpdatedFromJson(Map<String, dynamic> json) => EventTaskUpdated(
  task: Task.fromJson(json['task'] as Map<String, dynamic>),
  $type: json['type'] as String?,
);

Map<String, dynamic> _$EventTaskUpdatedToJson(EventTaskUpdated instance) => <String, dynamic>{
  'task': instance.task,
  'type': instance.$type,
};

EventTaskDeleted _$EventTaskDeletedFromJson(Map<String, dynamic> json) => EventTaskDeleted(
  id: const TaskIdConverter().fromJson(json['id'] as String),
  projectId: const ProjectIdConverter().fromJson(json['project_id'] as String),
  $type: json['type'] as String?,
);

Map<String, dynamic> _$EventTaskDeletedToJson(EventTaskDeleted instance) => <String, dynamic>{
  'id': const TaskIdConverter().toJson(instance.id),
  'project_id': const ProjectIdConverter().toJson(instance.projectId),
  'type': instance.$type,
};

EventProjectUpdated _$EventProjectUpdatedFromJson(Map<String, dynamic> json) => EventProjectUpdated(
  project: Project.fromJson(json['project'] as Map<String, dynamic>),
  $type: json['type'] as String?,
);

Map<String, dynamic> _$EventProjectUpdatedToJson(EventProjectUpdated instance) => <String, dynamic>{
  'project': instance.project,
  'type': instance.$type,
};

EventProjectDeleted _$EventProjectDeletedFromJson(Map<String, dynamic> json) => EventProjectDeleted(
  id: const ProjectIdConverter().fromJson(json['id'] as String),
  $type: json['type'] as String?,
);

Map<String, dynamic> _$EventProjectDeletedToJson(EventProjectDeleted instance) => <String, dynamic>{
  'id': const ProjectIdConverter().toJson(instance.id),
  'type': instance.$type,
};

EventCommentAdded _$EventCommentAddedFromJson(Map<String, dynamic> json) => EventCommentAdded(
  comment: Comment.fromJson(json['comment'] as Map<String, dynamic>),
  projectId: const ProjectIdConverter().fromJson(json['project_id'] as String),
  parentId: const NullableTaskIdConverter().fromJson(json['parent_id'] as String?),
  $type: json['type'] as String?,
);

Map<String, dynamic> _$EventCommentAddedToJson(EventCommentAdded instance) => <String, dynamic>{
  'comment': instance.comment,
  'project_id': const ProjectIdConverter().toJson(instance.projectId),
  'parent_id': ?const NullableTaskIdConverter().toJson(instance.parentId),
  'type': instance.$type,
};

EventLabelsChanged _$EventLabelsChangedFromJson(Map<String, dynamic> json) => EventLabelsChanged(
  projectId: const ProjectIdConverter().fromJson(json['project_id'] as String),
  $type: json['type'] as String?,
);

Map<String, dynamic> _$EventLabelsChangedToJson(EventLabelsChanged instance) => <String, dynamic>{
  'project_id': const ProjectIdConverter().toJson(instance.projectId),
  'type': instance.$type,
};

EventResync _$EventResyncFromJson(Map<String, dynamic> json) =>
    EventResync($type: json['type'] as String?);

Map<String, dynamic> _$EventResyncToJson(EventResync instance) => <String, dynamic>{
  'type': instance.$type,
};

EventUnknown _$EventUnknownFromJson(Map<String, dynamic> json) =>
    EventUnknown($type: json['type'] as String?);

Map<String, dynamic> _$EventUnknownToJson(EventUnknown instance) => <String, dynamic>{
  'type': instance.$type,
};
