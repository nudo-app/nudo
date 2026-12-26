// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'completion_slot.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$CompletionSlot {

/// Start of the quarter hour.
@UtcConverter() DateTime get start; int get count;
/// Create a copy of CompletionSlot
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CompletionSlotCopyWith<CompletionSlot> get copyWith => _$CompletionSlotCopyWithImpl<CompletionSlot>(this as CompletionSlot, _$identity);

  /// Serializes this CompletionSlot to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as CompletionSlot;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CompletionSlot&&(identical(other.start, _this.start) || other.start == _this.start)&&(identical(other.count, _this.count) || other.count == _this.count));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as CompletionSlot;
  return Object.hash(runtimeType,_this.start,_this.count);
}

@override
String toString() {
  final _this = this as CompletionSlot;
  return 'CompletionSlot(start: ${_this.start}, count: ${_this.count})';
}


}

/// @nodoc
abstract mixin class $CompletionSlotCopyWith<$Res>  {
  factory $CompletionSlotCopyWith(CompletionSlot value, $Res Function(CompletionSlot) _then) = _$CompletionSlotCopyWithImpl;
@useResult
$Res call({
@UtcConverter() DateTime start, int count
});




}
/// @nodoc
class _$CompletionSlotCopyWithImpl<$Res>
    implements $CompletionSlotCopyWith<$Res> {
  _$CompletionSlotCopyWithImpl(this._self, this._then);

  final CompletionSlot _self;
  final $Res Function(CompletionSlot) _then;

/// Create a copy of CompletionSlot
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? start = null,Object? count = null,}) {
  return _then(CompletionSlot(
start: null == start ? _self.start : start // ignore: cast_nullable_to_non_nullable
as DateTime,count: null == count ? _self.count : count // ignore: cast_nullable_to_non_nullable
as int,
  ));
}

}


/// Adds pattern-matching-related methods to [CompletionSlot].
extension CompletionSlotPatterns on CompletionSlot {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _CompletionSlot value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _CompletionSlot() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _CompletionSlot value)  $default,){
final _that = this;
switch (_that) {
case _CompletionSlot():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _CompletionSlot value)?  $default,){
final _that = this;
switch (_that) {
case _CompletionSlot() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@UtcConverter()  DateTime start,  int count)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _CompletionSlot() when $default != null:
return $default(_that.start,_that.count);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@UtcConverter()  DateTime start,  int count)  $default,) {final _that = this;
switch (_that) {
case _CompletionSlot():
return $default(_that.start,_that.count);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@UtcConverter()  DateTime start,  int count)?  $default,) {final _that = this;
switch (_that) {
case _CompletionSlot() when $default != null:
return $default(_that.start,_that.count);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _CompletionSlot implements CompletionSlot {
  const _CompletionSlot({@UtcConverter() required this.start, this.count = 0});
  factory _CompletionSlot.fromJson(Map<String, dynamic> json) => _$CompletionSlotFromJson(json);

/// Start of the quarter hour.
@override@UtcConverter() final  DateTime start;
@override@JsonKey() final  int count;

/// Create a copy of CompletionSlot
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$CompletionSlotCopyWith<_CompletionSlot> get copyWith => __$CompletionSlotCopyWithImpl<_CompletionSlot>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$CompletionSlotToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _CompletionSlot&&(identical(other.start, start) || other.start == start)&&(identical(other.count, count) || other.count == count));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,start,count);
}

@override
String toString() {
    return 'CompletionSlot(start: $start, count: $count)';
}


}

/// @nodoc
abstract mixin class _$CompletionSlotCopyWith<$Res> implements $CompletionSlotCopyWith<$Res> {
  factory _$CompletionSlotCopyWith(_CompletionSlot value, $Res Function(_CompletionSlot) _then) = __$CompletionSlotCopyWithImpl;
@override @useResult
$Res call({
@UtcConverter() DateTime start, int count
});




}
/// @nodoc
class __$CompletionSlotCopyWithImpl<$Res>
    implements _$CompletionSlotCopyWith<$Res> {
  __$CompletionSlotCopyWithImpl(this._self, this._then);

  final _CompletionSlot _self;
  final $Res Function(_CompletionSlot) _then;

/// Create a copy of CompletionSlot
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? start = null,Object? count = null,}) {
  return _then(_CompletionSlot(
start: null == start ? _self.start : start // ignore: cast_nullable_to_non_nullable
as DateTime,count: null == count ? _self.count : count // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

// dart format on
