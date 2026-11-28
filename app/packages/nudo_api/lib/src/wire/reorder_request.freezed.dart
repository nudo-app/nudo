// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'reorder_request.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$ReorderRequest {

/// Place the task right after this sibling.
@JsonKey(includeIfNull: false)@NullableTaskIdConverter() TaskId? get after;/// Place the task right before this sibling.
@JsonKey(includeIfNull: false)@NullableTaskIdConverter() TaskId? get before;
/// Create a copy of ReorderRequest
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ReorderRequestCopyWith<ReorderRequest> get copyWith => _$ReorderRequestCopyWithImpl<ReorderRequest>(this as ReorderRequest, _$identity);

  /// Serializes this ReorderRequest to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as ReorderRequest;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is ReorderRequest&&(identical(other.after, _this.after) || other.after == _this.after)&&(identical(other.before, _this.before) || other.before == _this.before));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as ReorderRequest;
  return Object.hash(runtimeType,_this.after,_this.before);
}

@override
String toString() {
  final _this = this as ReorderRequest;
  return 'ReorderRequest(after: ${_this.after}, before: ${_this.before})';
}


}

/// @nodoc
abstract mixin class $ReorderRequestCopyWith<$Res>  {
  factory $ReorderRequestCopyWith(ReorderRequest value, $Res Function(ReorderRequest) _then) = _$ReorderRequestCopyWithImpl;
@useResult
$Res call({
@JsonKey(includeIfNull: false)@NullableTaskIdConverter() TaskId? after,@JsonKey(includeIfNull: false)@NullableTaskIdConverter() TaskId? before
});




}
/// @nodoc
class _$ReorderRequestCopyWithImpl<$Res>
    implements $ReorderRequestCopyWith<$Res> {
  _$ReorderRequestCopyWithImpl(this._self, this._then);

  final ReorderRequest _self;
  final $Res Function(ReorderRequest) _then;

/// Create a copy of ReorderRequest
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? after = freezed,Object? before = freezed,}) {
  return _then(ReorderRequest(
after: freezed == after ? _self.after : after // ignore: cast_nullable_to_non_nullable
as TaskId?,before: freezed == before ? _self.before : before // ignore: cast_nullable_to_non_nullable
as TaskId?,
  ));
}

}


/// Adds pattern-matching-related methods to [ReorderRequest].
extension ReorderRequestPatterns on ReorderRequest {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _ReorderRequest value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _ReorderRequest() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _ReorderRequest value)  $default,){
final _that = this;
switch (_that) {
case _ReorderRequest():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _ReorderRequest value)?  $default,){
final _that = this;
switch (_that) {
case _ReorderRequest() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(includeIfNull: false)@NullableTaskIdConverter()  TaskId? after, @JsonKey(includeIfNull: false)@NullableTaskIdConverter()  TaskId? before)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _ReorderRequest() when $default != null:
return $default(_that.after,_that.before);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(includeIfNull: false)@NullableTaskIdConverter()  TaskId? after, @JsonKey(includeIfNull: false)@NullableTaskIdConverter()  TaskId? before)  $default,) {final _that = this;
switch (_that) {
case _ReorderRequest():
return $default(_that.after,_that.before);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(includeIfNull: false)@NullableTaskIdConverter()  TaskId? after, @JsonKey(includeIfNull: false)@NullableTaskIdConverter()  TaskId? before)?  $default,) {final _that = this;
switch (_that) {
case _ReorderRequest() when $default != null:
return $default(_that.after,_that.before);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _ReorderRequest implements ReorderRequest {
  const _ReorderRequest({@JsonKey(includeIfNull: false)@NullableTaskIdConverter() this.after, @JsonKey(includeIfNull: false)@NullableTaskIdConverter() this.before});
  factory _ReorderRequest.fromJson(Map<String, dynamic> json) => _$ReorderRequestFromJson(json);

/// Place the task right after this sibling.
@override@JsonKey(includeIfNull: false)@NullableTaskIdConverter() final  TaskId? after;
/// Place the task right before this sibling.
@override@JsonKey(includeIfNull: false)@NullableTaskIdConverter() final  TaskId? before;

/// Create a copy of ReorderRequest
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$ReorderRequestCopyWith<_ReorderRequest> get copyWith => __$ReorderRequestCopyWithImpl<_ReorderRequest>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$ReorderRequestToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _ReorderRequest&&(identical(other.after, after) || other.after == after)&&(identical(other.before, before) || other.before == before));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,after,before);
}

@override
String toString() {
    return 'ReorderRequest(after: $after, before: $before)';
}


}

/// @nodoc
abstract mixin class _$ReorderRequestCopyWith<$Res> implements $ReorderRequestCopyWith<$Res> {
  factory _$ReorderRequestCopyWith(_ReorderRequest value, $Res Function(_ReorderRequest) _then) = __$ReorderRequestCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(includeIfNull: false)@NullableTaskIdConverter() TaskId? after,@JsonKey(includeIfNull: false)@NullableTaskIdConverter() TaskId? before
});




}
/// @nodoc
class __$ReorderRequestCopyWithImpl<$Res>
    implements _$ReorderRequestCopyWith<$Res> {
  __$ReorderRequestCopyWithImpl(this._self, this._then);

  final _ReorderRequest _self;
  final $Res Function(_ReorderRequest) _then;

/// Create a copy of ReorderRequest
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? after = freezed,Object? before = freezed,}) {
  return _then(_ReorderRequest(
after: freezed == after ? _self.after : after // ignore: cast_nullable_to_non_nullable
as TaskId?,before: freezed == before ? _self.before : before // ignore: cast_nullable_to_non_nullable
as TaskId?,
  ));
}


}

// dart format on
