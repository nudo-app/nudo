// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'projects_query.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$ProjectsQuery {

 LocalDate? get today;
/// Create a copy of ProjectsQuery
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ProjectsQueryCopyWith<ProjectsQuery> get copyWith => _$ProjectsQueryCopyWithImpl<ProjectsQuery>(this as ProjectsQuery, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as ProjectsQuery;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is ProjectsQuery&&(identical(other.today, _this.today) || other.today == _this.today));
}


@override
int get hashCode {
  final _this = this as ProjectsQuery;
  return Object.hash(runtimeType,_this.today);
}

@override
String toString() {
  final _this = this as ProjectsQuery;
  return 'ProjectsQuery(today: ${_this.today})';
}


}

/// @nodoc
abstract mixin class $ProjectsQueryCopyWith<$Res>  {
  factory $ProjectsQueryCopyWith(ProjectsQuery value, $Res Function(ProjectsQuery) _then) = _$ProjectsQueryCopyWithImpl;
@useResult
$Res call({
 LocalDate? today
});




}
/// @nodoc
class _$ProjectsQueryCopyWithImpl<$Res>
    implements $ProjectsQueryCopyWith<$Res> {
  _$ProjectsQueryCopyWithImpl(this._self, this._then);

  final ProjectsQuery _self;
  final $Res Function(ProjectsQuery) _then;

/// Create a copy of ProjectsQuery
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? today = freezed,}) {
  return _then(ProjectsQuery(
today: freezed == today ? _self.today : today // ignore: cast_nullable_to_non_nullable
as LocalDate?,
  ));
}

}


/// Adds pattern-matching-related methods to [ProjectsQuery].
extension ProjectsQueryPatterns on ProjectsQuery {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _ProjectsQuery value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _ProjectsQuery() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _ProjectsQuery value)  $default,){
final _that = this;
switch (_that) {
case _ProjectsQuery():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _ProjectsQuery value)?  $default,){
final _that = this;
switch (_that) {
case _ProjectsQuery() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( LocalDate? today)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _ProjectsQuery() when $default != null:
return $default(_that.today);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( LocalDate? today)  $default,) {final _that = this;
switch (_that) {
case _ProjectsQuery():
return $default(_that.today);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( LocalDate? today)?  $default,) {final _that = this;
switch (_that) {
case _ProjectsQuery() when $default != null:
return $default(_that.today);case _:
  return null;

}
}

}

/// @nodoc


class _ProjectsQuery extends ProjectsQuery {
  const _ProjectsQuery({this.today}): super._();
  

@override final  LocalDate? today;

/// Create a copy of ProjectsQuery
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$ProjectsQueryCopyWith<_ProjectsQuery> get copyWith => __$ProjectsQueryCopyWithImpl<_ProjectsQuery>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _ProjectsQuery&&(identical(other.today, today) || other.today == today));
}


@override
int get hashCode {
    return Object.hash(runtimeType,today);
}

@override
String toString() {
    return 'ProjectsQuery(today: $today)';
}


}

/// @nodoc
abstract mixin class _$ProjectsQueryCopyWith<$Res> implements $ProjectsQueryCopyWith<$Res> {
  factory _$ProjectsQueryCopyWith(_ProjectsQuery value, $Res Function(_ProjectsQuery) _then) = __$ProjectsQueryCopyWithImpl;
@override @useResult
$Res call({
 LocalDate? today
});




}
/// @nodoc
class __$ProjectsQueryCopyWithImpl<$Res>
    implements _$ProjectsQueryCopyWith<$Res> {
  __$ProjectsQueryCopyWithImpl(this._self, this._then);

  final _ProjectsQuery _self;
  final $Res Function(_ProjectsQuery) _then;

/// Create a copy of ProjectsQuery
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? today = freezed,}) {
  return _then(_ProjectsQuery(
today: freezed == today ? _self.today : today // ignore: cast_nullable_to_non_nullable
as LocalDate?,
  ));
}


}

// dart format on
