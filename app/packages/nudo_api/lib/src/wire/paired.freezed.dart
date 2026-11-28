// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'paired.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$Paired {

 String get token;/// The name the device was given when its code was created.
 String get device;
/// Create a copy of Paired
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$PairedCopyWith<Paired> get copyWith => _$PairedCopyWithImpl<Paired>(this as Paired, _$identity);

  /// Serializes this Paired to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as Paired;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is Paired&&(identical(other.token, _this.token) || other.token == _this.token)&&(identical(other.device, _this.device) || other.device == _this.device));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as Paired;
  return Object.hash(runtimeType,_this.token,_this.device);
}

@override
String toString() {
  final _this = this as Paired;
  return 'Paired(token: ${_this.token}, device: ${_this.device})';
}


}

/// @nodoc
abstract mixin class $PairedCopyWith<$Res>  {
  factory $PairedCopyWith(Paired value, $Res Function(Paired) _then) = _$PairedCopyWithImpl;
@useResult
$Res call({
 String token, String device
});




}
/// @nodoc
class _$PairedCopyWithImpl<$Res>
    implements $PairedCopyWith<$Res> {
  _$PairedCopyWithImpl(this._self, this._then);

  final Paired _self;
  final $Res Function(Paired) _then;

/// Create a copy of Paired
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? token = null,Object? device = null,}) {
  return _then(Paired(
token: null == token ? _self.token : token // ignore: cast_nullable_to_non_nullable
as String,device: null == device ? _self.device : device // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [Paired].
extension PairedPatterns on Paired {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _Paired value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _Paired() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _Paired value)  $default,){
final _that = this;
switch (_that) {
case _Paired():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _Paired value)?  $default,){
final _that = this;
switch (_that) {
case _Paired() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String token,  String device)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _Paired() when $default != null:
return $default(_that.token,_that.device);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String token,  String device)  $default,) {final _that = this;
switch (_that) {
case _Paired():
return $default(_that.token,_that.device);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String token,  String device)?  $default,) {final _that = this;
switch (_that) {
case _Paired() when $default != null:
return $default(_that.token,_that.device);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _Paired implements Paired {
  const _Paired({required this.token, required this.device});
  factory _Paired.fromJson(Map<String, dynamic> json) => _$PairedFromJson(json);

@override final  String token;
/// The name the device was given when its code was created.
@override final  String device;

/// Create a copy of Paired
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$PairedCopyWith<_Paired> get copyWith => __$PairedCopyWithImpl<_Paired>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$PairedToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _Paired&&(identical(other.token, token) || other.token == token)&&(identical(other.device, device) || other.device == device));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,token,device);
}

@override
String toString() {
    return 'Paired(token: $token, device: $device)';
}


}

/// @nodoc
abstract mixin class _$PairedCopyWith<$Res> implements $PairedCopyWith<$Res> {
  factory _$PairedCopyWith(_Paired value, $Res Function(_Paired) _then) = __$PairedCopyWithImpl;
@override @useResult
$Res call({
 String token, String device
});




}
/// @nodoc
class __$PairedCopyWithImpl<$Res>
    implements _$PairedCopyWith<$Res> {
  __$PairedCopyWithImpl(this._self, this._then);

  final _Paired _self;
  final $Res Function(_Paired) _then;

/// Create a copy of Paired
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? token = null,Object? device = null,}) {
  return _then(_Paired(
token: null == token ? _self.token : token // ignore: cast_nullable_to_non_nullable
as String,device: null == device ? _self.device : device // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
