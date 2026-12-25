// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'accept_invitation.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$AcceptInvitation {

/// The keys the user was shown. One the project got since is not accepted.
 List<String> get keys;
/// Create a copy of AcceptInvitation
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$AcceptInvitationCopyWith<AcceptInvitation> get copyWith => _$AcceptInvitationCopyWithImpl<AcceptInvitation>(this as AcceptInvitation, _$identity);

  /// Serializes this AcceptInvitation to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as AcceptInvitation;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is AcceptInvitation&&const DeepCollectionEquality().equals(other.keys, _this.keys));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as AcceptInvitation;
  return Object.hash(runtimeType,const DeepCollectionEquality().hash(_this.keys));
}

@override
String toString() {
  final _this = this as AcceptInvitation;
  return 'AcceptInvitation(keys: ${_this.keys})';
}


}

/// @nodoc
abstract mixin class $AcceptInvitationCopyWith<$Res>  {
  factory $AcceptInvitationCopyWith(AcceptInvitation value, $Res Function(AcceptInvitation) _then) = _$AcceptInvitationCopyWithImpl;
@useResult
$Res call({
 List<String> keys
});




}
/// @nodoc
class _$AcceptInvitationCopyWithImpl<$Res>
    implements $AcceptInvitationCopyWith<$Res> {
  _$AcceptInvitationCopyWithImpl(this._self, this._then);

  final AcceptInvitation _self;
  final $Res Function(AcceptInvitation) _then;

/// Create a copy of AcceptInvitation
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? keys = null,}) {
  return _then(AcceptInvitation(
keys: null == keys ? _self.keys : keys // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}

}


/// Adds pattern-matching-related methods to [AcceptInvitation].
extension AcceptInvitationPatterns on AcceptInvitation {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _AcceptInvitation value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _AcceptInvitation() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _AcceptInvitation value)  $default,){
final _that = this;
switch (_that) {
case _AcceptInvitation():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _AcceptInvitation value)?  $default,){
final _that = this;
switch (_that) {
case _AcceptInvitation() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( List<String> keys)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _AcceptInvitation() when $default != null:
return $default(_that.keys);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( List<String> keys)  $default,) {final _that = this;
switch (_that) {
case _AcceptInvitation():
return $default(_that.keys);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( List<String> keys)?  $default,) {final _that = this;
switch (_that) {
case _AcceptInvitation() when $default != null:
return $default(_that.keys);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _AcceptInvitation implements AcceptInvitation {
  const _AcceptInvitation({ List<String> keys = const <String>[]}): _keys = keys;
  factory _AcceptInvitation.fromJson(Map<String, dynamic> json) => _$AcceptInvitationFromJson(json);

/// The keys the user was shown. One the project got since is not accepted.
 final  List<String> _keys;
/// The keys the user was shown. One the project got since is not accepted.
@override@JsonKey() List<String> get keys {
  if (_keys is EqualUnmodifiableListView) return _keys;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_keys);
}


/// Create a copy of AcceptInvitation
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$AcceptInvitationCopyWith<_AcceptInvitation> get copyWith => __$AcceptInvitationCopyWithImpl<_AcceptInvitation>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$AcceptInvitationToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _AcceptInvitation&&const DeepCollectionEquality().equals(other.keys, _keys));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,const DeepCollectionEquality().hash(_keys));
}

@override
String toString() {
    return 'AcceptInvitation(keys: $keys)';
}


}

/// @nodoc
abstract mixin class _$AcceptInvitationCopyWith<$Res> implements $AcceptInvitationCopyWith<$Res> {
  factory _$AcceptInvitationCopyWith(_AcceptInvitation value, $Res Function(_AcceptInvitation) _then) = __$AcceptInvitationCopyWithImpl;
@override @useResult
$Res call({
 List<String> keys
});




}
/// @nodoc
class __$AcceptInvitationCopyWithImpl<$Res>
    implements _$AcceptInvitationCopyWith<$Res> {
  __$AcceptInvitationCopyWithImpl(this._self, this._then);

  final _AcceptInvitation _self;
  final $Res Function(_AcceptInvitation) _then;

/// Create a copy of AcceptInvitation
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? keys = null,}) {
  return _then(_AcceptInvitation(
keys: null == keys ? _self._keys : keys // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}


}

// dart format on
