// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'completion_history.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$CompletionHistory {

 List<CompletionSlot> get slots;
/// Create a copy of CompletionHistory
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CompletionHistoryCopyWith<CompletionHistory> get copyWith => _$CompletionHistoryCopyWithImpl<CompletionHistory>(this as CompletionHistory, _$identity);

  /// Serializes this CompletionHistory to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as CompletionHistory;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CompletionHistory&&const DeepCollectionEquality().equals(other.slots, _this.slots));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as CompletionHistory;
  return Object.hash(runtimeType,const DeepCollectionEquality().hash(_this.slots));
}

@override
String toString() {
  final _this = this as CompletionHistory;
  return 'CompletionHistory(slots: ${_this.slots})';
}


}

/// @nodoc
abstract mixin class $CompletionHistoryCopyWith<$Res>  {
  factory $CompletionHistoryCopyWith(CompletionHistory value, $Res Function(CompletionHistory) _then) = _$CompletionHistoryCopyWithImpl;
@useResult
$Res call({
 List<CompletionSlot> slots
});




}
/// @nodoc
class _$CompletionHistoryCopyWithImpl<$Res>
    implements $CompletionHistoryCopyWith<$Res> {
  _$CompletionHistoryCopyWithImpl(this._self, this._then);

  final CompletionHistory _self;
  final $Res Function(CompletionHistory) _then;

/// Create a copy of CompletionHistory
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? slots = null,}) {
  return _then(CompletionHistory(
slots: null == slots ? _self.slots : slots // ignore: cast_nullable_to_non_nullable
as List<CompletionSlot>,
  ));
}

}


/// Adds pattern-matching-related methods to [CompletionHistory].
extension CompletionHistoryPatterns on CompletionHistory {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _CompletionHistory value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _CompletionHistory() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _CompletionHistory value)  $default,){
final _that = this;
switch (_that) {
case _CompletionHistory():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _CompletionHistory value)?  $default,){
final _that = this;
switch (_that) {
case _CompletionHistory() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( List<CompletionSlot> slots)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _CompletionHistory() when $default != null:
return $default(_that.slots);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( List<CompletionSlot> slots)  $default,) {final _that = this;
switch (_that) {
case _CompletionHistory():
return $default(_that.slots);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( List<CompletionSlot> slots)?  $default,) {final _that = this;
switch (_that) {
case _CompletionHistory() when $default != null:
return $default(_that.slots);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _CompletionHistory implements CompletionHistory {
  const _CompletionHistory({ List<CompletionSlot> slots = const <CompletionSlot>[]}): _slots = slots;
  factory _CompletionHistory.fromJson(Map<String, dynamic> json) => _$CompletionHistoryFromJson(json);

 final  List<CompletionSlot> _slots;
@override@JsonKey() List<CompletionSlot> get slots {
  if (_slots is EqualUnmodifiableListView) return _slots;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_slots);
}


/// Create a copy of CompletionHistory
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$CompletionHistoryCopyWith<_CompletionHistory> get copyWith => __$CompletionHistoryCopyWithImpl<_CompletionHistory>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$CompletionHistoryToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _CompletionHistory&&const DeepCollectionEquality().equals(other.slots, _slots));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,const DeepCollectionEquality().hash(_slots));
}

@override
String toString() {
    return 'CompletionHistory(slots: $slots)';
}


}

/// @nodoc
abstract mixin class _$CompletionHistoryCopyWith<$Res> implements $CompletionHistoryCopyWith<$Res> {
  factory _$CompletionHistoryCopyWith(_CompletionHistory value, $Res Function(_CompletionHistory) _then) = __$CompletionHistoryCopyWithImpl;
@override @useResult
$Res call({
 List<CompletionSlot> slots
});




}
/// @nodoc
class __$CompletionHistoryCopyWithImpl<$Res>
    implements _$CompletionHistoryCopyWith<$Res> {
  __$CompletionHistoryCopyWithImpl(this._self, this._then);

  final _CompletionHistory _self;
  final $Res Function(_CompletionHistory) _then;

/// Create a copy of CompletionHistory
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? slots = null,}) {
  return _then(_CompletionHistory(
slots: null == slots ? _self._slots : slots // ignore: cast_nullable_to_non_nullable
as List<CompletionSlot>,
  ));
}


}

// dart format on
