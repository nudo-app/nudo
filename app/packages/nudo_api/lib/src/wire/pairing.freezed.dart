// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'pairing.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$Pairing {

/// As people read it, `ABCD-EFGH`.
 String get code;@JsonKey(name: 'expires_at')@UtcConverter() DateTime get expiresAt;
/// Create a copy of Pairing
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$PairingCopyWith<Pairing> get copyWith => _$PairingCopyWithImpl<Pairing>(this as Pairing, _$identity);

  /// Serializes this Pairing to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as Pairing;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is Pairing&&(identical(other.code, _this.code) || other.code == _this.code)&&(identical(other.expiresAt, _this.expiresAt) || other.expiresAt == _this.expiresAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as Pairing;
  return Object.hash(runtimeType,_this.code,_this.expiresAt);
}

@override
String toString() {
  final _this = this as Pairing;
  return 'Pairing(code: ${_this.code}, expiresAt: ${_this.expiresAt})';
}


}

/// @nodoc
abstract mixin class $PairingCopyWith<$Res>  {
  factory $PairingCopyWith(Pairing value, $Res Function(Pairing) _then) = _$PairingCopyWithImpl;
@useResult
$Res call({
 String code,@JsonKey(name: 'expires_at')@UtcConverter() DateTime expiresAt
});




}
/// @nodoc
class _$PairingCopyWithImpl<$Res>
    implements $PairingCopyWith<$Res> {
  _$PairingCopyWithImpl(this._self, this._then);

  final Pairing _self;
  final $Res Function(Pairing) _then;

/// Create a copy of Pairing
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? code = null,Object? expiresAt = null,}) {
  return _then(Pairing(
code: null == code ? _self.code : code // ignore: cast_nullable_to_non_nullable
as String,expiresAt: null == expiresAt ? _self.expiresAt : expiresAt // ignore: cast_nullable_to_non_nullable
as DateTime,
  ));
}

}


/// Adds pattern-matching-related methods to [Pairing].
extension PairingPatterns on Pairing {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _Pairing value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _Pairing() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _Pairing value)  $default,){
final _that = this;
switch (_that) {
case _Pairing():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _Pairing value)?  $default,){
final _that = this;
switch (_that) {
case _Pairing() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String code, @JsonKey(name: 'expires_at')@UtcConverter()  DateTime expiresAt)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _Pairing() when $default != null:
return $default(_that.code,_that.expiresAt);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String code, @JsonKey(name: 'expires_at')@UtcConverter()  DateTime expiresAt)  $default,) {final _that = this;
switch (_that) {
case _Pairing():
return $default(_that.code,_that.expiresAt);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String code, @JsonKey(name: 'expires_at')@UtcConverter()  DateTime expiresAt)?  $default,) {final _that = this;
switch (_that) {
case _Pairing() when $default != null:
return $default(_that.code,_that.expiresAt);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _Pairing implements Pairing {
  const _Pairing({required this.code, @JsonKey(name: 'expires_at')@UtcConverter() required this.expiresAt});
  factory _Pairing.fromJson(Map<String, dynamic> json) => _$PairingFromJson(json);

/// As people read it, `ABCD-EFGH`.
@override final  String code;
@override@JsonKey(name: 'expires_at')@UtcConverter() final  DateTime expiresAt;

/// Create a copy of Pairing
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$PairingCopyWith<_Pairing> get copyWith => __$PairingCopyWithImpl<_Pairing>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$PairingToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _Pairing&&(identical(other.code, code) || other.code == code)&&(identical(other.expiresAt, expiresAt) || other.expiresAt == expiresAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,code,expiresAt);
}

@override
String toString() {
    return 'Pairing(code: $code, expiresAt: $expiresAt)';
}


}

/// @nodoc
abstract mixin class _$PairingCopyWith<$Res> implements $PairingCopyWith<$Res> {
  factory _$PairingCopyWith(_Pairing value, $Res Function(_Pairing) _then) = __$PairingCopyWithImpl;
@override @useResult
$Res call({
 String code,@JsonKey(name: 'expires_at')@UtcConverter() DateTime expiresAt
});




}
/// @nodoc
class __$PairingCopyWithImpl<$Res>
    implements _$PairingCopyWith<$Res> {
  __$PairingCopyWithImpl(this._self, this._then);

  final _Pairing _self;
  final $Res Function(_Pairing) _then;

/// Create a copy of Pairing
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? code = null,Object? expiresAt = null,}) {
  return _then(_Pairing(
code: null == code ? _self.code : code // ignore: cast_nullable_to_non_nullable
as String,expiresAt: null == expiresAt ? _self.expiresAt : expiresAt // ignore: cast_nullable_to_non_nullable
as DateTime,
  ));
}


}

// dart format on
