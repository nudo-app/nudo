// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'event.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
Event _$EventFromJson(
  Map<String, dynamic> json
) {
        switch (json['type']) {
                  case 'task_created':
          return EventTaskCreated.fromJson(
            json
          );
                case 'task_updated':
          return EventTaskUpdated.fromJson(
            json
          );
                case 'task_deleted':
          return EventTaskDeleted.fromJson(
            json
          );
                case 'project_updated':
          return EventProjectUpdated.fromJson(
            json
          );
                case 'project_deleted':
          return EventProjectDeleted.fromJson(
            json
          );
                case 'comment_added':
          return EventCommentAdded.fromJson(
            json
          );
                case 'labels_changed':
          return EventLabelsChanged.fromJson(
            json
          );
                case 'resync':
          return EventResync.fromJson(
            json
          );
        
          default:
            return EventUnknown.fromJson(
  json
);
        }
      
}

/// @nodoc
mixin _$Event {



  /// Serializes this Event to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is Event);
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'Event()';
}


}

/// @nodoc
class $EventCopyWith<$Res>  {
$EventCopyWith(Event _, $Res Function(Event) __);
}


/// Adds pattern-matching-related methods to [Event].
extension EventPatterns on Event {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( EventTaskCreated value)?  taskCreated,TResult Function( EventTaskUpdated value)?  taskUpdated,TResult Function( EventTaskDeleted value)?  taskDeleted,TResult Function( EventProjectUpdated value)?  projectUpdated,TResult Function( EventProjectDeleted value)?  projectDeleted,TResult Function( EventCommentAdded value)?  commentAdded,TResult Function( EventLabelsChanged value)?  labelsChanged,TResult Function( EventResync value)?  resync,TResult Function( EventUnknown value)?  unknown,required TResult orElse(),}){
final _that = this;
switch (_that) {
case EventTaskCreated() when taskCreated != null:
return taskCreated(_that);case EventTaskUpdated() when taskUpdated != null:
return taskUpdated(_that);case EventTaskDeleted() when taskDeleted != null:
return taskDeleted(_that);case EventProjectUpdated() when projectUpdated != null:
return projectUpdated(_that);case EventProjectDeleted() when projectDeleted != null:
return projectDeleted(_that);case EventCommentAdded() when commentAdded != null:
return commentAdded(_that);case EventLabelsChanged() when labelsChanged != null:
return labelsChanged(_that);case EventResync() when resync != null:
return resync(_that);case EventUnknown() when unknown != null:
return unknown(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( EventTaskCreated value)  taskCreated,required TResult Function( EventTaskUpdated value)  taskUpdated,required TResult Function( EventTaskDeleted value)  taskDeleted,required TResult Function( EventProjectUpdated value)  projectUpdated,required TResult Function( EventProjectDeleted value)  projectDeleted,required TResult Function( EventCommentAdded value)  commentAdded,required TResult Function( EventLabelsChanged value)  labelsChanged,required TResult Function( EventResync value)  resync,required TResult Function( EventUnknown value)  unknown,}){
final _that = this;
switch (_that) {
case EventTaskCreated():
return taskCreated(_that);case EventTaskUpdated():
return taskUpdated(_that);case EventTaskDeleted():
return taskDeleted(_that);case EventProjectUpdated():
return projectUpdated(_that);case EventProjectDeleted():
return projectDeleted(_that);case EventCommentAdded():
return commentAdded(_that);case EventLabelsChanged():
return labelsChanged(_that);case EventResync():
return resync(_that);case EventUnknown():
return unknown(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( EventTaskCreated value)?  taskCreated,TResult? Function( EventTaskUpdated value)?  taskUpdated,TResult? Function( EventTaskDeleted value)?  taskDeleted,TResult? Function( EventProjectUpdated value)?  projectUpdated,TResult? Function( EventProjectDeleted value)?  projectDeleted,TResult? Function( EventCommentAdded value)?  commentAdded,TResult? Function( EventLabelsChanged value)?  labelsChanged,TResult? Function( EventResync value)?  resync,TResult? Function( EventUnknown value)?  unknown,}){
final _that = this;
switch (_that) {
case EventTaskCreated() when taskCreated != null:
return taskCreated(_that);case EventTaskUpdated() when taskUpdated != null:
return taskUpdated(_that);case EventTaskDeleted() when taskDeleted != null:
return taskDeleted(_that);case EventProjectUpdated() when projectUpdated != null:
return projectUpdated(_that);case EventProjectDeleted() when projectDeleted != null:
return projectDeleted(_that);case EventCommentAdded() when commentAdded != null:
return commentAdded(_that);case EventLabelsChanged() when labelsChanged != null:
return labelsChanged(_that);case EventResync() when resync != null:
return resync(_that);case EventUnknown() when unknown != null:
return unknown(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( Task task)?  taskCreated,TResult Function( Task task)?  taskUpdated,TResult Function(@TaskIdConverter()  TaskId id, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId)?  taskDeleted,TResult Function( Project project)?  projectUpdated,TResult Function(@ProjectIdConverter()  ProjectId id)?  projectDeleted,TResult Function( Comment comment, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId, @JsonKey(name: 'parent_id', includeIfNull: false)@NullableTaskIdConverter()  TaskId? parentId)?  commentAdded,TResult Function(@JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId)?  labelsChanged,TResult Function()?  resync,TResult Function()?  unknown,required TResult orElse(),}) {final _that = this;
switch (_that) {
case EventTaskCreated() when taskCreated != null:
return taskCreated(_that.task);case EventTaskUpdated() when taskUpdated != null:
return taskUpdated(_that.task);case EventTaskDeleted() when taskDeleted != null:
return taskDeleted(_that.id,_that.projectId);case EventProjectUpdated() when projectUpdated != null:
return projectUpdated(_that.project);case EventProjectDeleted() when projectDeleted != null:
return projectDeleted(_that.id);case EventCommentAdded() when commentAdded != null:
return commentAdded(_that.comment,_that.projectId,_that.parentId);case EventLabelsChanged() when labelsChanged != null:
return labelsChanged(_that.projectId);case EventResync() when resync != null:
return resync();case EventUnknown() when unknown != null:
return unknown();case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( Task task)  taskCreated,required TResult Function( Task task)  taskUpdated,required TResult Function(@TaskIdConverter()  TaskId id, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId)  taskDeleted,required TResult Function( Project project)  projectUpdated,required TResult Function(@ProjectIdConverter()  ProjectId id)  projectDeleted,required TResult Function( Comment comment, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId, @JsonKey(name: 'parent_id', includeIfNull: false)@NullableTaskIdConverter()  TaskId? parentId)  commentAdded,required TResult Function(@JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId)  labelsChanged,required TResult Function()  resync,required TResult Function()  unknown,}) {final _that = this;
switch (_that) {
case EventTaskCreated():
return taskCreated(_that.task);case EventTaskUpdated():
return taskUpdated(_that.task);case EventTaskDeleted():
return taskDeleted(_that.id,_that.projectId);case EventProjectUpdated():
return projectUpdated(_that.project);case EventProjectDeleted():
return projectDeleted(_that.id);case EventCommentAdded():
return commentAdded(_that.comment,_that.projectId,_that.parentId);case EventLabelsChanged():
return labelsChanged(_that.projectId);case EventResync():
return resync();case EventUnknown():
return unknown();}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( Task task)?  taskCreated,TResult? Function( Task task)?  taskUpdated,TResult? Function(@TaskIdConverter()  TaskId id, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId)?  taskDeleted,TResult? Function( Project project)?  projectUpdated,TResult? Function(@ProjectIdConverter()  ProjectId id)?  projectDeleted,TResult? Function( Comment comment, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId, @JsonKey(name: 'parent_id', includeIfNull: false)@NullableTaskIdConverter()  TaskId? parentId)?  commentAdded,TResult? Function(@JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId)?  labelsChanged,TResult? Function()?  resync,TResult? Function()?  unknown,}) {final _that = this;
switch (_that) {
case EventTaskCreated() when taskCreated != null:
return taskCreated(_that.task);case EventTaskUpdated() when taskUpdated != null:
return taskUpdated(_that.task);case EventTaskDeleted() when taskDeleted != null:
return taskDeleted(_that.id,_that.projectId);case EventProjectUpdated() when projectUpdated != null:
return projectUpdated(_that.project);case EventProjectDeleted() when projectDeleted != null:
return projectDeleted(_that.id);case EventCommentAdded() when commentAdded != null:
return commentAdded(_that.comment,_that.projectId,_that.parentId);case EventLabelsChanged() when labelsChanged != null:
return labelsChanged(_that.projectId);case EventResync() when resync != null:
return resync();case EventUnknown() when unknown != null:
return unknown();case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class EventTaskCreated implements Event {
  const EventTaskCreated({required this.task,  String? $type}): $type = $type ?? 'task_created';
  factory EventTaskCreated.fromJson(Map<String, dynamic> json) => _$EventTaskCreatedFromJson(json);

 final  Task task;

@JsonKey(name: 'type')
final String $type;


/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EventTaskCreatedCopyWith<EventTaskCreated> get copyWith => _$EventTaskCreatedCopyWithImpl<EventTaskCreated>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$EventTaskCreatedToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EventTaskCreated&&(identical(other.task, task) || other.task == task));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,task);
}

@override
String toString() {
    return 'Event.taskCreated(task: $task)';
}


}

/// @nodoc
abstract mixin class $EventTaskCreatedCopyWith<$Res> implements $EventCopyWith<$Res> {
  factory $EventTaskCreatedCopyWith(EventTaskCreated value, $Res Function(EventTaskCreated) _then) = _$EventTaskCreatedCopyWithImpl;
@useResult
$Res call({
 Task task
});


$TaskCopyWith<$Res> get task;

}
/// @nodoc
class _$EventTaskCreatedCopyWithImpl<$Res>
    implements $EventTaskCreatedCopyWith<$Res> {
  _$EventTaskCreatedCopyWithImpl(this._self, this._then);

  final EventTaskCreated _self;
  final $Res Function(EventTaskCreated) _then;

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? task = null,}) {
  return _then(EventTaskCreated(
task: null == task ? _self.task : task // ignore: cast_nullable_to_non_nullable
as Task,
  ));
}

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$TaskCopyWith<$Res> get task {
  
  return $TaskCopyWith<$Res>(_self.task, (value) {
    return _then(_self.copyWith(task: value));
  });
}
}

/// @nodoc
@JsonSerializable()

class EventTaskUpdated implements Event {
  const EventTaskUpdated({required this.task,  String? $type}): $type = $type ?? 'task_updated';
  factory EventTaskUpdated.fromJson(Map<String, dynamic> json) => _$EventTaskUpdatedFromJson(json);

 final  Task task;

@JsonKey(name: 'type')
final String $type;


/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EventTaskUpdatedCopyWith<EventTaskUpdated> get copyWith => _$EventTaskUpdatedCopyWithImpl<EventTaskUpdated>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$EventTaskUpdatedToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EventTaskUpdated&&(identical(other.task, task) || other.task == task));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,task);
}

@override
String toString() {
    return 'Event.taskUpdated(task: $task)';
}


}

/// @nodoc
abstract mixin class $EventTaskUpdatedCopyWith<$Res> implements $EventCopyWith<$Res> {
  factory $EventTaskUpdatedCopyWith(EventTaskUpdated value, $Res Function(EventTaskUpdated) _then) = _$EventTaskUpdatedCopyWithImpl;
@useResult
$Res call({
 Task task
});


$TaskCopyWith<$Res> get task;

}
/// @nodoc
class _$EventTaskUpdatedCopyWithImpl<$Res>
    implements $EventTaskUpdatedCopyWith<$Res> {
  _$EventTaskUpdatedCopyWithImpl(this._self, this._then);

  final EventTaskUpdated _self;
  final $Res Function(EventTaskUpdated) _then;

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? task = null,}) {
  return _then(EventTaskUpdated(
task: null == task ? _self.task : task // ignore: cast_nullable_to_non_nullable
as Task,
  ));
}

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$TaskCopyWith<$Res> get task {
  
  return $TaskCopyWith<$Res>(_self.task, (value) {
    return _then(_self.copyWith(task: value));
  });
}
}

/// @nodoc
@JsonSerializable()

class EventTaskDeleted implements Event {
  const EventTaskDeleted({@TaskIdConverter() required this.id, @JsonKey(name: 'project_id')@ProjectIdConverter() required this.projectId,  String? $type}): $type = $type ?? 'task_deleted';
  factory EventTaskDeleted.fromJson(Map<String, dynamic> json) => _$EventTaskDeletedFromJson(json);

@TaskIdConverter() final  TaskId id;
@JsonKey(name: 'project_id')@ProjectIdConverter() final  ProjectId projectId;

@JsonKey(name: 'type')
final String $type;


/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EventTaskDeletedCopyWith<EventTaskDeleted> get copyWith => _$EventTaskDeletedCopyWithImpl<EventTaskDeleted>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$EventTaskDeletedToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EventTaskDeleted&&(identical(other.id, id) || other.id == id)&&(identical(other.projectId, projectId) || other.projectId == projectId));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,projectId);
}

@override
String toString() {
    return 'Event.taskDeleted(id: $id, projectId: $projectId)';
}


}

/// @nodoc
abstract mixin class $EventTaskDeletedCopyWith<$Res> implements $EventCopyWith<$Res> {
  factory $EventTaskDeletedCopyWith(EventTaskDeleted value, $Res Function(EventTaskDeleted) _then) = _$EventTaskDeletedCopyWithImpl;
@useResult
$Res call({
@TaskIdConverter() TaskId id,@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId
});




}
/// @nodoc
class _$EventTaskDeletedCopyWithImpl<$Res>
    implements $EventTaskDeletedCopyWith<$Res> {
  _$EventTaskDeletedCopyWithImpl(this._self, this._then);

  final EventTaskDeleted _self;
  final $Res Function(EventTaskDeleted) _then;

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? id = null,Object? projectId = null,}) {
  return _then(EventTaskDeleted(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as TaskId,projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,
  ));
}


}

/// @nodoc
@JsonSerializable()

class EventProjectUpdated implements Event {
  const EventProjectUpdated({required this.project,  String? $type}): $type = $type ?? 'project_updated';
  factory EventProjectUpdated.fromJson(Map<String, dynamic> json) => _$EventProjectUpdatedFromJson(json);

 final  Project project;

@JsonKey(name: 'type')
final String $type;


/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EventProjectUpdatedCopyWith<EventProjectUpdated> get copyWith => _$EventProjectUpdatedCopyWithImpl<EventProjectUpdated>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$EventProjectUpdatedToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EventProjectUpdated&&(identical(other.project, project) || other.project == project));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,project);
}

@override
String toString() {
    return 'Event.projectUpdated(project: $project)';
}


}

/// @nodoc
abstract mixin class $EventProjectUpdatedCopyWith<$Res> implements $EventCopyWith<$Res> {
  factory $EventProjectUpdatedCopyWith(EventProjectUpdated value, $Res Function(EventProjectUpdated) _then) = _$EventProjectUpdatedCopyWithImpl;
@useResult
$Res call({
 Project project
});


$ProjectCopyWith<$Res> get project;

}
/// @nodoc
class _$EventProjectUpdatedCopyWithImpl<$Res>
    implements $EventProjectUpdatedCopyWith<$Res> {
  _$EventProjectUpdatedCopyWithImpl(this._self, this._then);

  final EventProjectUpdated _self;
  final $Res Function(EventProjectUpdated) _then;

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? project = null,}) {
  return _then(EventProjectUpdated(
project: null == project ? _self.project : project // ignore: cast_nullable_to_non_nullable
as Project,
  ));
}

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$ProjectCopyWith<$Res> get project {
  
  return $ProjectCopyWith<$Res>(_self.project, (value) {
    return _then(_self.copyWith(project: value));
  });
}
}

/// @nodoc
@JsonSerializable()

class EventProjectDeleted implements Event {
  const EventProjectDeleted({@ProjectIdConverter() required this.id,  String? $type}): $type = $type ?? 'project_deleted';
  factory EventProjectDeleted.fromJson(Map<String, dynamic> json) => _$EventProjectDeletedFromJson(json);

@ProjectIdConverter() final  ProjectId id;

@JsonKey(name: 'type')
final String $type;


/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EventProjectDeletedCopyWith<EventProjectDeleted> get copyWith => _$EventProjectDeletedCopyWithImpl<EventProjectDeleted>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$EventProjectDeletedToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EventProjectDeleted&&(identical(other.id, id) || other.id == id));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id);
}

@override
String toString() {
    return 'Event.projectDeleted(id: $id)';
}


}

/// @nodoc
abstract mixin class $EventProjectDeletedCopyWith<$Res> implements $EventCopyWith<$Res> {
  factory $EventProjectDeletedCopyWith(EventProjectDeleted value, $Res Function(EventProjectDeleted) _then) = _$EventProjectDeletedCopyWithImpl;
@useResult
$Res call({
@ProjectIdConverter() ProjectId id
});




}
/// @nodoc
class _$EventProjectDeletedCopyWithImpl<$Res>
    implements $EventProjectDeletedCopyWith<$Res> {
  _$EventProjectDeletedCopyWithImpl(this._self, this._then);

  final EventProjectDeleted _self;
  final $Res Function(EventProjectDeleted) _then;

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? id = null,}) {
  return _then(EventProjectDeleted(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as ProjectId,
  ));
}


}

/// @nodoc
@JsonSerializable()

class EventCommentAdded implements Event {
  const EventCommentAdded({required this.comment, @JsonKey(name: 'project_id')@ProjectIdConverter() required this.projectId, @JsonKey(name: 'parent_id', includeIfNull: false)@NullableTaskIdConverter() this.parentId,  String? $type}): $type = $type ?? 'comment_added';
  factory EventCommentAdded.fromJson(Map<String, dynamic> json) => _$EventCommentAddedFromJson(json);

 final  Comment comment;
@JsonKey(name: 'project_id')@ProjectIdConverter() final  ProjectId projectId;
/// The parent of the task commented on, if it is a subtask.
@JsonKey(name: 'parent_id', includeIfNull: false)@NullableTaskIdConverter() final  TaskId? parentId;

@JsonKey(name: 'type')
final String $type;


/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EventCommentAddedCopyWith<EventCommentAdded> get copyWith => _$EventCommentAddedCopyWithImpl<EventCommentAdded>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$EventCommentAddedToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EventCommentAdded&&(identical(other.comment, comment) || other.comment == comment)&&(identical(other.projectId, projectId) || other.projectId == projectId)&&(identical(other.parentId, parentId) || other.parentId == parentId));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,comment,projectId,parentId);
}

@override
String toString() {
    return 'Event.commentAdded(comment: $comment, projectId: $projectId, parentId: $parentId)';
}


}

/// @nodoc
abstract mixin class $EventCommentAddedCopyWith<$Res> implements $EventCopyWith<$Res> {
  factory $EventCommentAddedCopyWith(EventCommentAdded value, $Res Function(EventCommentAdded) _then) = _$EventCommentAddedCopyWithImpl;
@useResult
$Res call({
 Comment comment,@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId,@JsonKey(name: 'parent_id', includeIfNull: false)@NullableTaskIdConverter() TaskId? parentId
});


$CommentCopyWith<$Res> get comment;

}
/// @nodoc
class _$EventCommentAddedCopyWithImpl<$Res>
    implements $EventCommentAddedCopyWith<$Res> {
  _$EventCommentAddedCopyWithImpl(this._self, this._then);

  final EventCommentAdded _self;
  final $Res Function(EventCommentAdded) _then;

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? comment = null,Object? projectId = null,Object? parentId = freezed,}) {
  return _then(EventCommentAdded(
comment: null == comment ? _self.comment : comment // ignore: cast_nullable_to_non_nullable
as Comment,projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,parentId: freezed == parentId ? _self.parentId : parentId // ignore: cast_nullable_to_non_nullable
as TaskId?,
  ));
}

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$CommentCopyWith<$Res> get comment {
  
  return $CommentCopyWith<$Res>(_self.comment, (value) {
    return _then(_self.copyWith(comment: value));
  });
}
}

/// @nodoc
@JsonSerializable()

class EventLabelsChanged implements Event {
  const EventLabelsChanged({@JsonKey(name: 'project_id')@ProjectIdConverter() required this.projectId,  String? $type}): $type = $type ?? 'labels_changed';
  factory EventLabelsChanged.fromJson(Map<String, dynamic> json) => _$EventLabelsChangedFromJson(json);

@JsonKey(name: 'project_id')@ProjectIdConverter() final  ProjectId projectId;

@JsonKey(name: 'type')
final String $type;


/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EventLabelsChangedCopyWith<EventLabelsChanged> get copyWith => _$EventLabelsChangedCopyWithImpl<EventLabelsChanged>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$EventLabelsChangedToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EventLabelsChanged&&(identical(other.projectId, projectId) || other.projectId == projectId));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,projectId);
}

@override
String toString() {
    return 'Event.labelsChanged(projectId: $projectId)';
}


}

/// @nodoc
abstract mixin class $EventLabelsChangedCopyWith<$Res> implements $EventCopyWith<$Res> {
  factory $EventLabelsChangedCopyWith(EventLabelsChanged value, $Res Function(EventLabelsChanged) _then) = _$EventLabelsChangedCopyWithImpl;
@useResult
$Res call({
@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId
});




}
/// @nodoc
class _$EventLabelsChangedCopyWithImpl<$Res>
    implements $EventLabelsChangedCopyWith<$Res> {
  _$EventLabelsChangedCopyWithImpl(this._self, this._then);

  final EventLabelsChanged _self;
  final $Res Function(EventLabelsChanged) _then;

/// Create a copy of Event
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? projectId = null,}) {
  return _then(EventLabelsChanged(
projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,
  ));
}


}

/// @nodoc
@JsonSerializable()

class EventResync implements Event {
  const EventResync({ String? $type}): $type = $type ?? 'resync';
  factory EventResync.fromJson(Map<String, dynamic> json) => _$EventResyncFromJson(json);



@JsonKey(name: 'type')
final String $type;



@override
Map<String, dynamic> toJson() {
  return _$EventResyncToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EventResync);
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'Event.resync()';
}


}




/// @nodoc
@JsonSerializable()

class EventUnknown implements Event {
  const EventUnknown({ String? $type}): $type = $type ?? 'unknown';
  factory EventUnknown.fromJson(Map<String, dynamic> json) => _$EventUnknownFromJson(json);



@JsonKey(name: 'type')
final String $type;



@override
Map<String, dynamic> toJson() {
  return _$EventUnknownToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is EventUnknown);
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'Event.unknown()';
}


}




// dart format on
