// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'new_task.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$NewTask {

@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId get projectId; String get title;@JsonKey(name: 'due_date') LocalDate? get dueDate;/// The time of the day it is due; needs `due_date` (ADR 0054).
@JsonKey(name: 'due_time') LocalTime? get dueTime;/// An id chosen by the client, a UUID v7, so that repeating the request does not create
/// a second task (ADR 0068). Absent: the server generates it.
@JsonKey(includeIfNull: false)@NullableTaskIdConverter() TaskId? get id;/// Names of its labels in its project. A name with no label there creates one.
 List<String> get labels;@JsonKey(name: 'notes_md') String get notesMd;@JsonKey(name: 'parent_id')@NullableTaskIdConverter() TaskId? get parentId;/// Its stage (ADR 0072); `unknown` is refused.
@JsonKey(includeIfNull: false, unknownEnumValue: Stage.unknown) Stage? get stage;
/// Create a copy of NewTask
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$NewTaskCopyWith<NewTask> get copyWith => _$NewTaskCopyWithImpl<NewTask>(this as NewTask, _$identity);

  /// Serializes this NewTask to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as NewTask;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is NewTask&&(identical(other.projectId, _this.projectId) || other.projectId == _this.projectId)&&(identical(other.title, _this.title) || other.title == _this.title)&&(identical(other.dueDate, _this.dueDate) || other.dueDate == _this.dueDate)&&(identical(other.dueTime, _this.dueTime) || other.dueTime == _this.dueTime)&&(identical(other.id, _this.id) || other.id == _this.id)&&const DeepCollectionEquality().equals(other.labels, _this.labels)&&(identical(other.notesMd, _this.notesMd) || other.notesMd == _this.notesMd)&&(identical(other.parentId, _this.parentId) || other.parentId == _this.parentId)&&(identical(other.stage, _this.stage) || other.stage == _this.stage));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as NewTask;
  return Object.hash(runtimeType,_this.projectId,_this.title,_this.dueDate,_this.dueTime,_this.id,const DeepCollectionEquality().hash(_this.labels),_this.notesMd,_this.parentId,_this.stage);
}

@override
String toString() {
  final _this = this as NewTask;
  return 'NewTask(projectId: ${_this.projectId}, title: ${_this.title}, dueDate: ${_this.dueDate}, dueTime: ${_this.dueTime}, id: ${_this.id}, labels: ${_this.labels}, notesMd: ${_this.notesMd}, parentId: ${_this.parentId}, stage: ${_this.stage})';
}


}

/// @nodoc
abstract mixin class $NewTaskCopyWith<$Res>  {
  factory $NewTaskCopyWith(NewTask value, $Res Function(NewTask) _then) = _$NewTaskCopyWithImpl;
@useResult
$Res call({
@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId, String title,@JsonKey(name: 'due_date') LocalDate? dueDate,@JsonKey(name: 'due_time') LocalTime? dueTime,@JsonKey(includeIfNull: false)@NullableTaskIdConverter() TaskId? id, List<String> labels,@JsonKey(name: 'notes_md') String notesMd,@JsonKey(name: 'parent_id')@NullableTaskIdConverter() TaskId? parentId,@JsonKey(includeIfNull: false, unknownEnumValue: Stage.unknown) Stage? stage
});




}
/// @nodoc
class _$NewTaskCopyWithImpl<$Res>
    implements $NewTaskCopyWith<$Res> {
  _$NewTaskCopyWithImpl(this._self, this._then);

  final NewTask _self;
  final $Res Function(NewTask) _then;

/// Create a copy of NewTask
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? projectId = null,Object? title = null,Object? dueDate = freezed,Object? dueTime = freezed,Object? id = freezed,Object? labels = null,Object? notesMd = null,Object? parentId = freezed,Object? stage = freezed,}) {
  return _then(NewTask(
projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,title: null == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String,dueDate: freezed == dueDate ? _self.dueDate : dueDate // ignore: cast_nullable_to_non_nullable
as LocalDate?,dueTime: freezed == dueTime ? _self.dueTime : dueTime // ignore: cast_nullable_to_non_nullable
as LocalTime?,id: freezed == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as TaskId?,labels: null == labels ? _self.labels : labels // ignore: cast_nullable_to_non_nullable
as List<String>,notesMd: null == notesMd ? _self.notesMd : notesMd // ignore: cast_nullable_to_non_nullable
as String,parentId: freezed == parentId ? _self.parentId : parentId // ignore: cast_nullable_to_non_nullable
as TaskId?,stage: freezed == stage ? _self.stage : stage // ignore: cast_nullable_to_non_nullable
as Stage?,
  ));
}

}


/// Adds pattern-matching-related methods to [NewTask].
extension NewTaskPatterns on NewTask {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _NewTask value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _NewTask() when $default != null:
return $default(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _NewTask value)  $default,){
final _that = this;
switch (_that) {
case _NewTask():
return $default(_that);case _:
  throw StateError('Unexpected subclass');

}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _NewTask value)?  $default,){
final _that = this;
switch (_that) {
case _NewTask() when $default != null:
return $default(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String title, @JsonKey(name: 'due_date')  LocalDate? dueDate, @JsonKey(name: 'due_time')  LocalTime? dueTime, @JsonKey(includeIfNull: false)@NullableTaskIdConverter()  TaskId? id,  List<String> labels, @JsonKey(name: 'notes_md')  String notesMd, @JsonKey(name: 'parent_id')@NullableTaskIdConverter()  TaskId? parentId, @JsonKey(includeIfNull: false, unknownEnumValue: Stage.unknown)  Stage? stage)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _NewTask() when $default != null:
return $default(_that.projectId,_that.title,_that.dueDate,_that.dueTime,_that.id,_that.labels,_that.notesMd,_that.parentId,_that.stage);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String title, @JsonKey(name: 'due_date')  LocalDate? dueDate, @JsonKey(name: 'due_time')  LocalTime? dueTime, @JsonKey(includeIfNull: false)@NullableTaskIdConverter()  TaskId? id,  List<String> labels, @JsonKey(name: 'notes_md')  String notesMd, @JsonKey(name: 'parent_id')@NullableTaskIdConverter()  TaskId? parentId, @JsonKey(includeIfNull: false, unknownEnumValue: Stage.unknown)  Stage? stage)  $default,) {final _that = this;
switch (_that) {
case _NewTask():
return $default(_that.projectId,_that.title,_that.dueDate,_that.dueTime,_that.id,_that.labels,_that.notesMd,_that.parentId,_that.stage);case _:
  throw StateError('Unexpected subclass');

}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String title, @JsonKey(name: 'due_date')  LocalDate? dueDate, @JsonKey(name: 'due_time')  LocalTime? dueTime, @JsonKey(includeIfNull: false)@NullableTaskIdConverter()  TaskId? id,  List<String> labels, @JsonKey(name: 'notes_md')  String notesMd, @JsonKey(name: 'parent_id')@NullableTaskIdConverter()  TaskId? parentId, @JsonKey(includeIfNull: false, unknownEnumValue: Stage.unknown)  Stage? stage)?  $default,) {final _that = this;
switch (_that) {
case _NewTask() when $default != null:
return $default(_that.projectId,_that.title,_that.dueDate,_that.dueTime,_that.id,_that.labels,_that.notesMd,_that.parentId,_that.stage);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _NewTask implements NewTask {
  const _NewTask({@JsonKey(name: 'project_id')@ProjectIdConverter() required this.projectId, required this.title, @JsonKey(name: 'due_date') this.dueDate, @JsonKey(name: 'due_time') this.dueTime, @JsonKey(includeIfNull: false)@NullableTaskIdConverter() this.id,  List<String> labels = const <String>[], @JsonKey(name: 'notes_md') this.notesMd = '', @JsonKey(name: 'parent_id')@NullableTaskIdConverter() this.parentId, @JsonKey(includeIfNull: false, unknownEnumValue: Stage.unknown) this.stage}): _labels = labels;
  factory _NewTask.fromJson(Map<String, dynamic> json) => _$NewTaskFromJson(json);

@override@JsonKey(name: 'project_id')@ProjectIdConverter() final  ProjectId projectId;
@override final  String title;
@override@JsonKey(name: 'due_date') final  LocalDate? dueDate;
/// The time of the day it is due; needs `due_date` (ADR 0054).
@override@JsonKey(name: 'due_time') final  LocalTime? dueTime;
/// An id chosen by the client, a UUID v7, so that repeating the request does not create
/// a second task (ADR 0068). Absent: the server generates it.
@override@JsonKey(includeIfNull: false)@NullableTaskIdConverter() final  TaskId? id;
/// Names of its labels in its project. A name with no label there creates one.
 final  List<String> _labels;
/// Names of its labels in its project. A name with no label there creates one.
@override@JsonKey() List<String> get labels {
  if (_labels is EqualUnmodifiableListView) return _labels;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_labels);
}

@override@JsonKey(name: 'notes_md') final  String notesMd;
@override@JsonKey(name: 'parent_id')@NullableTaskIdConverter() final  TaskId? parentId;
/// Its stage (ADR 0072); `unknown` is refused.
@override@JsonKey(includeIfNull: false, unknownEnumValue: Stage.unknown) final  Stage? stage;

/// Create a copy of NewTask
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$NewTaskCopyWith<_NewTask> get copyWith => __$NewTaskCopyWithImpl<_NewTask>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$NewTaskToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _NewTask&&(identical(other.projectId, projectId) || other.projectId == projectId)&&(identical(other.title, title) || other.title == title)&&(identical(other.dueDate, dueDate) || other.dueDate == dueDate)&&(identical(other.dueTime, dueTime) || other.dueTime == dueTime)&&(identical(other.id, id) || other.id == id)&&const DeepCollectionEquality().equals(other.labels, _labels)&&(identical(other.notesMd, notesMd) || other.notesMd == notesMd)&&(identical(other.parentId, parentId) || other.parentId == parentId)&&(identical(other.stage, stage) || other.stage == stage));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,projectId,title,dueDate,dueTime,id,const DeepCollectionEquality().hash(_labels),notesMd,parentId,stage);
}

@override
String toString() {
    return 'NewTask(projectId: $projectId, title: $title, dueDate: $dueDate, dueTime: $dueTime, id: $id, labels: $labels, notesMd: $notesMd, parentId: $parentId, stage: $stage)';
}


}

/// @nodoc
abstract mixin class _$NewTaskCopyWith<$Res> implements $NewTaskCopyWith<$Res> {
  factory _$NewTaskCopyWith(_NewTask value, $Res Function(_NewTask) _then) = __$NewTaskCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId, String title,@JsonKey(name: 'due_date') LocalDate? dueDate,@JsonKey(name: 'due_time') LocalTime? dueTime,@JsonKey(includeIfNull: false)@NullableTaskIdConverter() TaskId? id, List<String> labels,@JsonKey(name: 'notes_md') String notesMd,@JsonKey(name: 'parent_id')@NullableTaskIdConverter() TaskId? parentId,@JsonKey(includeIfNull: false, unknownEnumValue: Stage.unknown) Stage? stage
});




}
/// @nodoc
class __$NewTaskCopyWithImpl<$Res>
    implements _$NewTaskCopyWith<$Res> {
  __$NewTaskCopyWithImpl(this._self, this._then);

  final _NewTask _self;
  final $Res Function(_NewTask) _then;

/// Create a copy of NewTask
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? projectId = null,Object? title = null,Object? dueDate = freezed,Object? dueTime = freezed,Object? id = freezed,Object? labels = null,Object? notesMd = null,Object? parentId = freezed,Object? stage = freezed,}) {
  return _then(_NewTask(
projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,title: null == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String,dueDate: freezed == dueDate ? _self.dueDate : dueDate // ignore: cast_nullable_to_non_nullable
as LocalDate?,dueTime: freezed == dueTime ? _self.dueTime : dueTime // ignore: cast_nullable_to_non_nullable
as LocalTime?,id: freezed == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as TaskId?,labels: null == labels ? _self._labels : labels // ignore: cast_nullable_to_non_nullable
as List<String>,notesMd: null == notesMd ? _self.notesMd : notesMd // ignore: cast_nullable_to_non_nullable
as String,parentId: freezed == parentId ? _self.parentId : parentId // ignore: cast_nullable_to_non_nullable
as TaskId?,stage: freezed == stage ? _self.stage : stage // ignore: cast_nullable_to_non_nullable
as Stage?,
  ));
}


}

// dart format on
