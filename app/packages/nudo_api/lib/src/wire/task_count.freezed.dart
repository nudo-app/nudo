// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'task_count.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$TaskCount {

 int get total;@JsonKey(name: 'by_project') Map<String, int> get byProject;
/// Create a copy of TaskCount
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TaskCountCopyWith<TaskCount> get copyWith => _$TaskCountCopyWithImpl<TaskCount>(this as TaskCount, _$identity);

  /// Serializes this TaskCount to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as TaskCount;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is TaskCount&&(identical(other.total, _this.total) || other.total == _this.total)&&const DeepCollectionEquality().equals(other.byProject, _this.byProject));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as TaskCount;
  return Object.hash(runtimeType,_this.total,const DeepCollectionEquality().hash(_this.byProject));
}

@override
String toString() {
  final _this = this as TaskCount;
  return 'TaskCount(total: ${_this.total}, byProject: ${_this.byProject})';
}


}

/// @nodoc
abstract mixin class $TaskCountCopyWith<$Res>  {
  factory $TaskCountCopyWith(TaskCount value, $Res Function(TaskCount) _then) = _$TaskCountCopyWithImpl;
@useResult
$Res call({
 int total,@JsonKey(name: 'by_project') Map<String, int> byProject
});




}
/// @nodoc
class _$TaskCountCopyWithImpl<$Res>
    implements $TaskCountCopyWith<$Res> {
  _$TaskCountCopyWithImpl(this._self, this._then);

  final TaskCount _self;
  final $Res Function(TaskCount) _then;

/// Create a copy of TaskCount
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? total = null,Object? byProject = null,}) {
  return _then(TaskCount(
total: null == total ? _self.total : total // ignore: cast_nullable_to_non_nullable
as int,byProject: null == byProject ? _self.byProject : byProject // ignore: cast_nullable_to_non_nullable
as Map<String, int>,
  ));
}

}


/// Adds pattern-matching-related methods to [TaskCount].
extension TaskCountPatterns on TaskCount {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _TaskCount value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _TaskCount() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _TaskCount value)  $default,){
final _that = this;
switch (_that) {
case _TaskCount():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _TaskCount value)?  $default,){
final _that = this;
switch (_that) {
case _TaskCount() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int total, @JsonKey(name: 'by_project')  Map<String, int> byProject)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _TaskCount() when $default != null:
return $default(_that.total,_that.byProject);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int total, @JsonKey(name: 'by_project')  Map<String, int> byProject)  $default,) {final _that = this;
switch (_that) {
case _TaskCount():
return $default(_that.total,_that.byProject);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int total, @JsonKey(name: 'by_project')  Map<String, int> byProject)?  $default,) {final _that = this;
switch (_that) {
case _TaskCount() when $default != null:
return $default(_that.total,_that.byProject);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _TaskCount implements TaskCount {
  const _TaskCount({required this.total, @JsonKey(name: 'by_project') required  Map<String, int> byProject}): _byProject = byProject;
  factory _TaskCount.fromJson(Map<String, dynamic> json) => _$TaskCountFromJson(json);

@override final  int total;
 final  Map<String, int> _byProject;
@override@JsonKey(name: 'by_project') Map<String, int> get byProject {
  if (_byProject is EqualUnmodifiableMapView) return _byProject;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableMapView(_byProject);
}


/// Create a copy of TaskCount
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$TaskCountCopyWith<_TaskCount> get copyWith => __$TaskCountCopyWithImpl<_TaskCount>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$TaskCountToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _TaskCount&&(identical(other.total, total) || other.total == total)&&const DeepCollectionEquality().equals(other.byProject, _byProject));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,total,const DeepCollectionEquality().hash(_byProject));
}

@override
String toString() {
    return 'TaskCount(total: $total, byProject: $byProject)';
}


}

/// @nodoc
abstract mixin class _$TaskCountCopyWith<$Res> implements $TaskCountCopyWith<$Res> {
  factory _$TaskCountCopyWith(_TaskCount value, $Res Function(_TaskCount) _then) = __$TaskCountCopyWithImpl;
@override @useResult
$Res call({
 int total,@JsonKey(name: 'by_project') Map<String, int> byProject
});




}
/// @nodoc
class __$TaskCountCopyWithImpl<$Res>
    implements _$TaskCountCopyWith<$Res> {
  __$TaskCountCopyWithImpl(this._self, this._then);

  final _TaskCount _self;
  final $Res Function(_TaskCount) _then;

/// Create a copy of TaskCount
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? total = null,Object? byProject = null,}) {
  return _then(_TaskCount(
total: null == total ? _self.total : total // ignore: cast_nullable_to_non_nullable
as int,byProject: null == byProject ? _self._byProject : byProject // ignore: cast_nullable_to_non_nullable
as Map<String, int>,
  ));
}


}

// dart format on
