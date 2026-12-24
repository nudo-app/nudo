// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'task_filter.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$TaskFilter {

/// Leaves out tasks completed at or after this instant; open tasks are unaffected.
 DateTime? get completedBefore;/// Leaves out tasks completed before this instant; open tasks are unaffected.
 DateTime? get completedSince;/// With `parent_id`, the whole subtree of that task, not only its direct subtasks.
 bool get descendants; DueFilter? get due;/// At most this many tasks. With `status=completed` the most recently completed come
/// first, so a growing limit pages back in time.
 int? get limit;/// Only subtasks of this task.
 TaskId? get parentId;/// `None` means every project (global view).
 ProjectId? get projectId;/// Only tasks in this stage (ADR 0072).
 String? get stage; StatusFilter get status; LocalDate? get today;/// Only open tasks with no open dependency (ADR 0059).
 bool get unblocked;
/// Create a copy of TaskFilter
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TaskFilterCopyWith<TaskFilter> get copyWith => _$TaskFilterCopyWithImpl<TaskFilter>(this as TaskFilter, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as TaskFilter;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is TaskFilter&&(identical(other.completedBefore, _this.completedBefore) || other.completedBefore == _this.completedBefore)&&(identical(other.completedSince, _this.completedSince) || other.completedSince == _this.completedSince)&&(identical(other.descendants, _this.descendants) || other.descendants == _this.descendants)&&(identical(other.due, _this.due) || other.due == _this.due)&&(identical(other.limit, _this.limit) || other.limit == _this.limit)&&(identical(other.parentId, _this.parentId) || other.parentId == _this.parentId)&&(identical(other.projectId, _this.projectId) || other.projectId == _this.projectId)&&(identical(other.stage, _this.stage) || other.stage == _this.stage)&&(identical(other.status, _this.status) || other.status == _this.status)&&(identical(other.today, _this.today) || other.today == _this.today)&&(identical(other.unblocked, _this.unblocked) || other.unblocked == _this.unblocked));
}


@override
int get hashCode {
  final _this = this as TaskFilter;
  return Object.hash(runtimeType,_this.completedBefore,_this.completedSince,_this.descendants,_this.due,_this.limit,_this.parentId,_this.projectId,_this.stage,_this.status,_this.today,_this.unblocked);
}

@override
String toString() {
  final _this = this as TaskFilter;
  return 'TaskFilter(completedBefore: ${_this.completedBefore}, completedSince: ${_this.completedSince}, descendants: ${_this.descendants}, due: ${_this.due}, limit: ${_this.limit}, parentId: ${_this.parentId}, projectId: ${_this.projectId}, stage: ${_this.stage}, status: ${_this.status}, today: ${_this.today}, unblocked: ${_this.unblocked})';
}


}

/// @nodoc
abstract mixin class $TaskFilterCopyWith<$Res>  {
  factory $TaskFilterCopyWith(TaskFilter value, $Res Function(TaskFilter) _then) = _$TaskFilterCopyWithImpl;
@useResult
$Res call({
 DateTime? completedBefore, DateTime? completedSince, bool descendants, DueFilter? due, int? limit, TaskId? parentId, ProjectId? projectId, String? stage, StatusFilter status, LocalDate? today, bool unblocked
});




}
/// @nodoc
class _$TaskFilterCopyWithImpl<$Res>
    implements $TaskFilterCopyWith<$Res> {
  _$TaskFilterCopyWithImpl(this._self, this._then);

  final TaskFilter _self;
  final $Res Function(TaskFilter) _then;

/// Create a copy of TaskFilter
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? completedBefore = freezed,Object? completedSince = freezed,Object? descendants = null,Object? due = freezed,Object? limit = freezed,Object? parentId = freezed,Object? projectId = freezed,Object? stage = freezed,Object? status = null,Object? today = freezed,Object? unblocked = null,}) {
  return _then(TaskFilter(
completedBefore: freezed == completedBefore ? _self.completedBefore : completedBefore // ignore: cast_nullable_to_non_nullable
as DateTime?,completedSince: freezed == completedSince ? _self.completedSince : completedSince // ignore: cast_nullable_to_non_nullable
as DateTime?,descendants: null == descendants ? _self.descendants : descendants // ignore: cast_nullable_to_non_nullable
as bool,due: freezed == due ? _self.due : due // ignore: cast_nullable_to_non_nullable
as DueFilter?,limit: freezed == limit ? _self.limit : limit // ignore: cast_nullable_to_non_nullable
as int?,parentId: freezed == parentId ? _self.parentId : parentId // ignore: cast_nullable_to_non_nullable
as TaskId?,projectId: freezed == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId?,stage: freezed == stage ? _self.stage : stage // ignore: cast_nullable_to_non_nullable
as String?,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as StatusFilter,today: freezed == today ? _self.today : today // ignore: cast_nullable_to_non_nullable
as LocalDate?,unblocked: null == unblocked ? _self.unblocked : unblocked // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}

}


/// Adds pattern-matching-related methods to [TaskFilter].
extension TaskFilterPatterns on TaskFilter {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _TaskFilter value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _TaskFilter() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _TaskFilter value)  $default,){
final _that = this;
switch (_that) {
case _TaskFilter():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _TaskFilter value)?  $default,){
final _that = this;
switch (_that) {
case _TaskFilter() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( DateTime? completedBefore,  DateTime? completedSince,  bool descendants,  DueFilter? due,  int? limit,  TaskId? parentId,  ProjectId? projectId,  String? stage,  StatusFilter status,  LocalDate? today,  bool unblocked)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _TaskFilter() when $default != null:
return $default(_that.completedBefore,_that.completedSince,_that.descendants,_that.due,_that.limit,_that.parentId,_that.projectId,_that.stage,_that.status,_that.today,_that.unblocked);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( DateTime? completedBefore,  DateTime? completedSince,  bool descendants,  DueFilter? due,  int? limit,  TaskId? parentId,  ProjectId? projectId,  String? stage,  StatusFilter status,  LocalDate? today,  bool unblocked)  $default,) {final _that = this;
switch (_that) {
case _TaskFilter():
return $default(_that.completedBefore,_that.completedSince,_that.descendants,_that.due,_that.limit,_that.parentId,_that.projectId,_that.stage,_that.status,_that.today,_that.unblocked);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( DateTime? completedBefore,  DateTime? completedSince,  bool descendants,  DueFilter? due,  int? limit,  TaskId? parentId,  ProjectId? projectId,  String? stage,  StatusFilter status,  LocalDate? today,  bool unblocked)?  $default,) {final _that = this;
switch (_that) {
case _TaskFilter() when $default != null:
return $default(_that.completedBefore,_that.completedSince,_that.descendants,_that.due,_that.limit,_that.parentId,_that.projectId,_that.stage,_that.status,_that.today,_that.unblocked);case _:
  return null;

}
}

}

/// @nodoc


class _TaskFilter extends TaskFilter {
  const _TaskFilter({this.completedBefore, this.completedSince, this.descendants = false, this.due, this.limit, this.parentId, this.projectId, this.stage, this.status = StatusFilter.open, this.today, this.unblocked = false}): super._();
  

/// Leaves out tasks completed at or after this instant; open tasks are unaffected.
@override final  DateTime? completedBefore;
/// Leaves out tasks completed before this instant; open tasks are unaffected.
@override final  DateTime? completedSince;
/// With `parent_id`, the whole subtree of that task, not only its direct subtasks.
@override@JsonKey() final  bool descendants;
@override final  DueFilter? due;
/// At most this many tasks. With `status=completed` the most recently completed come
/// first, so a growing limit pages back in time.
@override final  int? limit;
/// Only subtasks of this task.
@override final  TaskId? parentId;
/// `None` means every project (global view).
@override final  ProjectId? projectId;
/// Only tasks in this stage (ADR 0072).
@override final  String? stage;
@override@JsonKey() final  StatusFilter status;
@override final  LocalDate? today;
/// Only open tasks with no open dependency (ADR 0059).
@override@JsonKey() final  bool unblocked;

/// Create a copy of TaskFilter
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$TaskFilterCopyWith<_TaskFilter> get copyWith => __$TaskFilterCopyWithImpl<_TaskFilter>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _TaskFilter&&(identical(other.completedBefore, completedBefore) || other.completedBefore == completedBefore)&&(identical(other.completedSince, completedSince) || other.completedSince == completedSince)&&(identical(other.descendants, descendants) || other.descendants == descendants)&&(identical(other.due, due) || other.due == due)&&(identical(other.limit, limit) || other.limit == limit)&&(identical(other.parentId, parentId) || other.parentId == parentId)&&(identical(other.projectId, projectId) || other.projectId == projectId)&&(identical(other.stage, stage) || other.stage == stage)&&(identical(other.status, status) || other.status == status)&&(identical(other.today, today) || other.today == today)&&(identical(other.unblocked, unblocked) || other.unblocked == unblocked));
}


@override
int get hashCode {
    return Object.hash(runtimeType,completedBefore,completedSince,descendants,due,limit,parentId,projectId,stage,status,today,unblocked);
}

@override
String toString() {
    return 'TaskFilter(completedBefore: $completedBefore, completedSince: $completedSince, descendants: $descendants, due: $due, limit: $limit, parentId: $parentId, projectId: $projectId, stage: $stage, status: $status, today: $today, unblocked: $unblocked)';
}


}

/// @nodoc
abstract mixin class _$TaskFilterCopyWith<$Res> implements $TaskFilterCopyWith<$Res> {
  factory _$TaskFilterCopyWith(_TaskFilter value, $Res Function(_TaskFilter) _then) = __$TaskFilterCopyWithImpl;
@override @useResult
$Res call({
 DateTime? completedBefore, DateTime? completedSince, bool descendants, DueFilter? due, int? limit, TaskId? parentId, ProjectId? projectId, String? stage, StatusFilter status, LocalDate? today, bool unblocked
});




}
/// @nodoc
class __$TaskFilterCopyWithImpl<$Res>
    implements _$TaskFilterCopyWith<$Res> {
  __$TaskFilterCopyWithImpl(this._self, this._then);

  final _TaskFilter _self;
  final $Res Function(_TaskFilter) _then;

/// Create a copy of TaskFilter
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? completedBefore = freezed,Object? completedSince = freezed,Object? descendants = null,Object? due = freezed,Object? limit = freezed,Object? parentId = freezed,Object? projectId = freezed,Object? stage = freezed,Object? status = null,Object? today = freezed,Object? unblocked = null,}) {
  return _then(_TaskFilter(
completedBefore: freezed == completedBefore ? _self.completedBefore : completedBefore // ignore: cast_nullable_to_non_nullable
as DateTime?,completedSince: freezed == completedSince ? _self.completedSince : completedSince // ignore: cast_nullable_to_non_nullable
as DateTime?,descendants: null == descendants ? _self.descendants : descendants // ignore: cast_nullable_to_non_nullable
as bool,due: freezed == due ? _self.due : due // ignore: cast_nullable_to_non_nullable
as DueFilter?,limit: freezed == limit ? _self.limit : limit // ignore: cast_nullable_to_non_nullable
as int?,parentId: freezed == parentId ? _self.parentId : parentId // ignore: cast_nullable_to_non_nullable
as TaskId?,projectId: freezed == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId?,stage: freezed == stage ? _self.stage : stage // ignore: cast_nullable_to_non_nullable
as String?,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as StatusFilter,today: freezed == today ? _self.today : today // ignore: cast_nullable_to_non_nullable
as LocalDate?,unblocked: null == unblocked ? _self.unblocked : unblocked // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

// dart format on
