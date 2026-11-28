// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'create_pairing.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$CreatePairing {

/// What the new device will be called.
@JsonKey(name: 'device_name') String get deviceName;
/// Create a copy of CreatePairing
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CreatePairingCopyWith<CreatePairing> get copyWith => _$CreatePairingCopyWithImpl<CreatePairing>(this as CreatePairing, _$identity);

  /// Serializes this CreatePairing to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as CreatePairing;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CreatePairing&&(identical(other.deviceName, _this.deviceName) || other.deviceName == _this.deviceName));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as CreatePairing;
  return Object.hash(runtimeType,_this.deviceName);
}

@override
String toString() {
  final _this = this as CreatePairing;
  return 'CreatePairing(deviceName: ${_this.deviceName})';
}


}

/// @nodoc
abstract mixin class $CreatePairingCopyWith<$Res>  {
  factory $CreatePairingCopyWith(CreatePairing value, $Res Function(CreatePairing) _then) = _$CreatePairingCopyWithImpl;
@useResult
$Res call({
@JsonKey(name: 'device_name') String deviceName
});




}
/// @nodoc
class _$CreatePairingCopyWithImpl<$Res>
    implements $CreatePairingCopyWith<$Res> {
  _$CreatePairingCopyWithImpl(this._self, this._then);

  final CreatePairing _self;
  final $Res Function(CreatePairing) _then;

/// Create a copy of CreatePairing
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? deviceName = null,}) {
  return _then(CreatePairing(
deviceName: null == deviceName ? _self.deviceName : deviceName // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [CreatePairing].
extension CreatePairingPatterns on CreatePairing {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _CreatePairing value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _CreatePairing() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _CreatePairing value)  $default,){
final _that = this;
switch (_that) {
case _CreatePairing():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _CreatePairing value)?  $default,){
final _that = this;
switch (_that) {
case _CreatePairing() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(name: 'device_name')  String deviceName)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _CreatePairing() when $default != null:
return $default(_that.deviceName);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(name: 'device_name')  String deviceName)  $default,) {final _that = this;
switch (_that) {
case _CreatePairing():
return $default(_that.deviceName);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(name: 'device_name')  String deviceName)?  $default,) {final _that = this;
switch (_that) {
case _CreatePairing() when $default != null:
return $default(_that.deviceName);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _CreatePairing implements CreatePairing {
  const _CreatePairing({@JsonKey(name: 'device_name') required this.deviceName});
  factory _CreatePairing.fromJson(Map<String, dynamic> json) => _$CreatePairingFromJson(json);

/// What the new device will be called.
@override@JsonKey(name: 'device_name') final  String deviceName;

/// Create a copy of CreatePairing
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$CreatePairingCopyWith<_CreatePairing> get copyWith => __$CreatePairingCopyWithImpl<_CreatePairing>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$CreatePairingToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _CreatePairing&&(identical(other.deviceName, deviceName) || other.deviceName == deviceName));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,deviceName);
}

@override
String toString() {
    return 'CreatePairing(deviceName: $deviceName)';
}


}

/// @nodoc
abstract mixin class _$CreatePairingCopyWith<$Res> implements $CreatePairingCopyWith<$Res> {
  factory _$CreatePairingCopyWith(_CreatePairing value, $Res Function(_CreatePairing) _then) = __$CreatePairingCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(name: 'device_name') String deviceName
});




}
/// @nodoc
class __$CreatePairingCopyWithImpl<$Res>
    implements _$CreatePairingCopyWith<$Res> {
  __$CreatePairingCopyWithImpl(this._self, this._then);

  final _CreatePairing _self;
  final $Res Function(_CreatePairing) _then;

/// Create a copy of CreatePairing
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? deviceName = null,}) {
  return _then(_CreatePairing(
deviceName: null == deviceName ? _self.deviceName : deviceName // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
