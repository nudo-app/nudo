// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'task_ref.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$TaskRef {

@TaskIdConverter() TaskId get id;@JsonKey(name: 'short_id') String get shortId;@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId get projectId; String get title;@JsonKey(name: 'completed_at')@NullableUtcConverter() DateTime? get completedAt;
/// Create a copy of TaskRef
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TaskRefCopyWith<TaskRef> get copyWith => _$TaskRefCopyWithImpl<TaskRef>(this as TaskRef, _$identity);

  /// Serializes this TaskRef to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as TaskRef;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is TaskRef&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.shortId, _this.shortId) || other.shortId == _this.shortId)&&(identical(other.projectId, _this.projectId) || other.projectId == _this.projectId)&&(identical(other.title, _this.title) || other.title == _this.title)&&(identical(other.completedAt, _this.completedAt) || other.completedAt == _this.completedAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as TaskRef;
  return Object.hash(runtimeType,_this.id,_this.shortId,_this.projectId,_this.title,_this.completedAt);
}

@override
String toString() {
  final _this = this as TaskRef;
  return 'TaskRef(id: ${_this.id}, shortId: ${_this.shortId}, projectId: ${_this.projectId}, title: ${_this.title}, completedAt: ${_this.completedAt})';
}


}

/// @nodoc
abstract mixin class $TaskRefCopyWith<$Res>  {
  factory $TaskRefCopyWith(TaskRef value, $Res Function(TaskRef) _then) = _$TaskRefCopyWithImpl;
@useResult
$Res call({
@TaskIdConverter() TaskId id,@JsonKey(name: 'short_id') String shortId,@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId, String title,@JsonKey(name: 'completed_at')@NullableUtcConverter() DateTime? completedAt
});




}
/// @nodoc
class _$TaskRefCopyWithImpl<$Res>
    implements $TaskRefCopyWith<$Res> {
  _$TaskRefCopyWithImpl(this._self, this._then);

  final TaskRef _self;
  final $Res Function(TaskRef) _then;

/// Create a copy of TaskRef
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? shortId = null,Object? projectId = null,Object? title = null,Object? completedAt = freezed,}) {
  return _then(TaskRef(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as TaskId,shortId: null == shortId ? _self.shortId : shortId // ignore: cast_nullable_to_non_nullable
as String,projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,title: null == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as DateTime?,
  ));
}

}


/// Adds pattern-matching-related methods to [TaskRef].
extension TaskRefPatterns on TaskRef {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _TaskRef value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _TaskRef() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _TaskRef value)  $default,){
final _that = this;
switch (_that) {
case _TaskRef():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _TaskRef value)?  $default,){
final _that = this;
switch (_that) {
case _TaskRef() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@TaskIdConverter()  TaskId id, @JsonKey(name: 'short_id')  String shortId, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String title, @JsonKey(name: 'completed_at')@NullableUtcConverter()  DateTime? completedAt)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _TaskRef() when $default != null:
return $default(_that.id,_that.shortId,_that.projectId,_that.title,_that.completedAt);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@TaskIdConverter()  TaskId id, @JsonKey(name: 'short_id')  String shortId, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String title, @JsonKey(name: 'completed_at')@NullableUtcConverter()  DateTime? completedAt)  $default,) {final _that = this;
switch (_that) {
case _TaskRef():
return $default(_that.id,_that.shortId,_that.projectId,_that.title,_that.completedAt);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@TaskIdConverter()  TaskId id, @JsonKey(name: 'short_id')  String shortId, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String title, @JsonKey(name: 'completed_at')@NullableUtcConverter()  DateTime? completedAt)?  $default,) {final _that = this;
switch (_that) {
case _TaskRef() when $default != null:
return $default(_that.id,_that.shortId,_that.projectId,_that.title,_that.completedAt);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _TaskRef implements TaskRef {
  const _TaskRef({@TaskIdConverter() required this.id, @JsonKey(name: 'short_id') required this.shortId, @JsonKey(name: 'project_id')@ProjectIdConverter() required this.projectId, required this.title, @JsonKey(name: 'completed_at')@NullableUtcConverter() this.completedAt});
  factory _TaskRef.fromJson(Map<String, dynamic> json) => _$TaskRefFromJson(json);

@override@TaskIdConverter() final  TaskId id;
@override@JsonKey(name: 'short_id') final  String shortId;
@override@JsonKey(name: 'project_id')@ProjectIdConverter() final  ProjectId projectId;
@override final  String title;
@override@JsonKey(name: 'completed_at')@NullableUtcConverter() final  DateTime? completedAt;

/// Create a copy of TaskRef
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$TaskRefCopyWith<_TaskRef> get copyWith => __$TaskRefCopyWithImpl<_TaskRef>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$TaskRefToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _TaskRef&&(identical(other.id, id) || other.id == id)&&(identical(other.shortId, shortId) || other.shortId == shortId)&&(identical(other.projectId, projectId) || other.projectId == projectId)&&(identical(other.title, title) || other.title == title)&&(identical(other.completedAt, completedAt) || other.completedAt == completedAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,shortId,projectId,title,completedAt);
}

@override
String toString() {
    return 'TaskRef(id: $id, shortId: $shortId, projectId: $projectId, title: $title, completedAt: $completedAt)';
}


}

/// @nodoc
abstract mixin class _$TaskRefCopyWith<$Res> implements $TaskRefCopyWith<$Res> {
  factory _$TaskRefCopyWith(_TaskRef value, $Res Function(_TaskRef) _then) = __$TaskRefCopyWithImpl;
@override @useResult
$Res call({
@TaskIdConverter() TaskId id,@JsonKey(name: 'short_id') String shortId,@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId, String title,@JsonKey(name: 'completed_at')@NullableUtcConverter() DateTime? completedAt
});




}
/// @nodoc
class __$TaskRefCopyWithImpl<$Res>
    implements _$TaskRefCopyWith<$Res> {
  __$TaskRefCopyWithImpl(this._self, this._then);

  final _TaskRef _self;
  final $Res Function(_TaskRef) _then;

/// Create a copy of TaskRef
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? shortId = null,Object? projectId = null,Object? title = null,Object? completedAt = freezed,}) {
  return _then(_TaskRef(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as TaskId,shortId: null == shortId ? _self.shortId : shortId // ignore: cast_nullable_to_non_nullable
as String,projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,title: null == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as DateTime?,
  ));
}


}

// dart format on
