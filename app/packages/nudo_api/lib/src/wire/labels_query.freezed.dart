// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'labels_query.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$LabelsQuery {

 ProjectId get project;
/// Create a copy of LabelsQuery
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LabelsQueryCopyWith<LabelsQuery> get copyWith => _$LabelsQueryCopyWithImpl<LabelsQuery>(this as LabelsQuery, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as LabelsQuery;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is LabelsQuery&&(identical(other.project, _this.project) || other.project == _this.project));
}


@override
int get hashCode {
  final _this = this as LabelsQuery;
  return Object.hash(runtimeType,_this.project);
}

@override
String toString() {
  final _this = this as LabelsQuery;
  return 'LabelsQuery(project: ${_this.project})';
}


}

/// @nodoc
abstract mixin class $LabelsQueryCopyWith<$Res>  {
  factory $LabelsQueryCopyWith(LabelsQuery value, $Res Function(LabelsQuery) _then) = _$LabelsQueryCopyWithImpl;
@useResult
$Res call({
 ProjectId project
});




}
/// @nodoc
class _$LabelsQueryCopyWithImpl<$Res>
    implements $LabelsQueryCopyWith<$Res> {
  _$LabelsQueryCopyWithImpl(this._self, this._then);

  final LabelsQuery _self;
  final $Res Function(LabelsQuery) _then;

/// Create a copy of LabelsQuery
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? project = null,}) {
  return _then(LabelsQuery(
project: null == project ? _self.project : project // ignore: cast_nullable_to_non_nullable
as ProjectId,
  ));
}

}


/// Adds pattern-matching-related methods to [LabelsQuery].
extension LabelsQueryPatterns on LabelsQuery {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _LabelsQuery value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _LabelsQuery() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _LabelsQuery value)  $default,){
final _that = this;
switch (_that) {
case _LabelsQuery():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _LabelsQuery value)?  $default,){
final _that = this;
switch (_that) {
case _LabelsQuery() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( ProjectId project)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _LabelsQuery() when $default != null:
return $default(_that.project);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( ProjectId project)  $default,) {final _that = this;
switch (_that) {
case _LabelsQuery():
return $default(_that.project);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( ProjectId project)?  $default,) {final _that = this;
switch (_that) {
case _LabelsQuery() when $default != null:
return $default(_that.project);case _:
  return null;

}
}

}

/// @nodoc


class _LabelsQuery extends LabelsQuery {
  const _LabelsQuery({required this.project}): super._();
  

@override final  ProjectId project;

/// Create a copy of LabelsQuery
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$LabelsQueryCopyWith<_LabelsQuery> get copyWith => __$LabelsQueryCopyWithImpl<_LabelsQuery>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _LabelsQuery&&(identical(other.project, project) || other.project == project));
}


@override
int get hashCode {
    return Object.hash(runtimeType,project);
}

@override
String toString() {
    return 'LabelsQuery(project: $project)';
}


}

/// @nodoc
abstract mixin class _$LabelsQueryCopyWith<$Res> implements $LabelsQueryCopyWith<$Res> {
  factory _$LabelsQueryCopyWith(_LabelsQuery value, $Res Function(_LabelsQuery) _then) = __$LabelsQueryCopyWithImpl;
@override @useResult
$Res call({
 ProjectId project
});




}
/// @nodoc
class __$LabelsQueryCopyWithImpl<$Res>
    implements _$LabelsQueryCopyWith<$Res> {
  __$LabelsQueryCopyWithImpl(this._self, this._then);

  final _LabelsQuery _self;
  final $Res Function(_LabelsQuery) _then;

/// Create a copy of LabelsQuery
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? project = null,}) {
  return _then(_LabelsQuery(
project: null == project ? _self.project : project // ignore: cast_nullable_to_non_nullable
as ProjectId,
  ));
}


}

// dart format on
