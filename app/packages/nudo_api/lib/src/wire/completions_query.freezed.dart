// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'completions_query.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$CompletionsQuery {

 DateTime? get since;
/// Create a copy of CompletionsQuery
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CompletionsQueryCopyWith<CompletionsQuery> get copyWith => _$CompletionsQueryCopyWithImpl<CompletionsQuery>(this as CompletionsQuery, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as CompletionsQuery;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CompletionsQuery&&(identical(other.since, _this.since) || other.since == _this.since));
}


@override
int get hashCode {
  final _this = this as CompletionsQuery;
  return Object.hash(runtimeType,_this.since);
}

@override
String toString() {
  final _this = this as CompletionsQuery;
  return 'CompletionsQuery(since: ${_this.since})';
}


}

/// @nodoc
abstract mixin class $CompletionsQueryCopyWith<$Res>  {
  factory $CompletionsQueryCopyWith(CompletionsQuery value, $Res Function(CompletionsQuery) _then) = _$CompletionsQueryCopyWithImpl;
@useResult
$Res call({
 DateTime? since
});




}
/// @nodoc
class _$CompletionsQueryCopyWithImpl<$Res>
    implements $CompletionsQueryCopyWith<$Res> {
  _$CompletionsQueryCopyWithImpl(this._self, this._then);

  final CompletionsQuery _self;
  final $Res Function(CompletionsQuery) _then;

/// Create a copy of CompletionsQuery
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? since = freezed,}) {
  return _then(CompletionsQuery(
since: freezed == since ? _self.since : since // ignore: cast_nullable_to_non_nullable
as DateTime?,
  ));
}

}


/// Adds pattern-matching-related methods to [CompletionsQuery].
extension CompletionsQueryPatterns on CompletionsQuery {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _CompletionsQuery value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _CompletionsQuery() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _CompletionsQuery value)  $default,){
final _that = this;
switch (_that) {
case _CompletionsQuery():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _CompletionsQuery value)?  $default,){
final _that = this;
switch (_that) {
case _CompletionsQuery() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( DateTime? since)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _CompletionsQuery() when $default != null:
return $default(_that.since);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( DateTime? since)  $default,) {final _that = this;
switch (_that) {
case _CompletionsQuery():
return $default(_that.since);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( DateTime? since)?  $default,) {final _that = this;
switch (_that) {
case _CompletionsQuery() when $default != null:
return $default(_that.since);case _:
  return null;

}
}

}

/// @nodoc


class _CompletionsQuery extends CompletionsQuery {
  const _CompletionsQuery({this.since}): super._();
  

@override final  DateTime? since;

/// Create a copy of CompletionsQuery
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$CompletionsQueryCopyWith<_CompletionsQuery> get copyWith => __$CompletionsQueryCopyWithImpl<_CompletionsQuery>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _CompletionsQuery&&(identical(other.since, since) || other.since == since));
}


@override
int get hashCode {
    return Object.hash(runtimeType,since);
}

@override
String toString() {
    return 'CompletionsQuery(since: $since)';
}


}

/// @nodoc
abstract mixin class _$CompletionsQueryCopyWith<$Res> implements $CompletionsQueryCopyWith<$Res> {
  factory _$CompletionsQueryCopyWith(_CompletionsQuery value, $Res Function(_CompletionsQuery) _then) = __$CompletionsQueryCopyWithImpl;
@override @useResult
$Res call({
 DateTime? since
});




}
/// @nodoc
class __$CompletionsQueryCopyWithImpl<$Res>
    implements _$CompletionsQueryCopyWith<$Res> {
  __$CompletionsQueryCopyWithImpl(this._self, this._then);

  final _CompletionsQuery _self;
  final $Res Function(_CompletionsQuery) _then;

/// Create a copy of CompletionsQuery
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? since = freezed,}) {
  return _then(_CompletionsQuery(
since: freezed == since ? _self.since : since // ignore: cast_nullable_to_non_nullable
as DateTime?,
  ));
}


}

// dart format on
