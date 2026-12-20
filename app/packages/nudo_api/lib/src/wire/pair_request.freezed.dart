// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'pair_request.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$PairRequest {

/// As typed: it is normalised before it is looked up.
 String get code;/// What the first device of an invited user is called; their name when absent. A code for
/// a device has its name already, and ignores this.
@JsonKey(name: 'device_name', includeIfNull: false) String? get deviceName;
/// Create a copy of PairRequest
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$PairRequestCopyWith<PairRequest> get copyWith => _$PairRequestCopyWithImpl<PairRequest>(this as PairRequest, _$identity);

  /// Serializes this PairRequest to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as PairRequest;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is PairRequest&&(identical(other.code, _this.code) || other.code == _this.code)&&(identical(other.deviceName, _this.deviceName) || other.deviceName == _this.deviceName));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as PairRequest;
  return Object.hash(runtimeType,_this.code,_this.deviceName);
}

@override
String toString() {
  final _this = this as PairRequest;
  return 'PairRequest(code: ${_this.code}, deviceName: ${_this.deviceName})';
}


}

/// @nodoc
abstract mixin class $PairRequestCopyWith<$Res>  {
  factory $PairRequestCopyWith(PairRequest value, $Res Function(PairRequest) _then) = _$PairRequestCopyWithImpl;
@useResult
$Res call({
 String code,@JsonKey(name: 'device_name', includeIfNull: false) String? deviceName
});




}
/// @nodoc
class _$PairRequestCopyWithImpl<$Res>
    implements $PairRequestCopyWith<$Res> {
  _$PairRequestCopyWithImpl(this._self, this._then);

  final PairRequest _self;
  final $Res Function(PairRequest) _then;

/// Create a copy of PairRequest
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? code = null,Object? deviceName = freezed,}) {
  return _then(PairRequest(
code: null == code ? _self.code : code // ignore: cast_nullable_to_non_nullable
as String,deviceName: freezed == deviceName ? _self.deviceName : deviceName // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

}


/// Adds pattern-matching-related methods to [PairRequest].
extension PairRequestPatterns on PairRequest {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _PairRequest value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _PairRequest() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _PairRequest value)  $default,){
final _that = this;
switch (_that) {
case _PairRequest():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _PairRequest value)?  $default,){
final _that = this;
switch (_that) {
case _PairRequest() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String code, @JsonKey(name: 'device_name', includeIfNull: false)  String? deviceName)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _PairRequest() when $default != null:
return $default(_that.code,_that.deviceName);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String code, @JsonKey(name: 'device_name', includeIfNull: false)  String? deviceName)  $default,) {final _that = this;
switch (_that) {
case _PairRequest():
return $default(_that.code,_that.deviceName);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String code, @JsonKey(name: 'device_name', includeIfNull: false)  String? deviceName)?  $default,) {final _that = this;
switch (_that) {
case _PairRequest() when $default != null:
return $default(_that.code,_that.deviceName);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _PairRequest implements PairRequest {
  const _PairRequest({required this.code, @JsonKey(name: 'device_name', includeIfNull: false) this.deviceName});
  factory _PairRequest.fromJson(Map<String, dynamic> json) => _$PairRequestFromJson(json);

/// As typed: it is normalised before it is looked up.
@override final  String code;
/// What the first device of an invited user is called; their name when absent. A code for
/// a device has its name already, and ignores this.
@override@JsonKey(name: 'device_name', includeIfNull: false) final  String? deviceName;

/// Create a copy of PairRequest
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$PairRequestCopyWith<_PairRequest> get copyWith => __$PairRequestCopyWithImpl<_PairRequest>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$PairRequestToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _PairRequest&&(identical(other.code, code) || other.code == code)&&(identical(other.deviceName, deviceName) || other.deviceName == deviceName));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,code,deviceName);
}

@override
String toString() {
    return 'PairRequest(code: $code, deviceName: $deviceName)';
}


}

/// @nodoc
abstract mixin class _$PairRequestCopyWith<$Res> implements $PairRequestCopyWith<$Res> {
  factory _$PairRequestCopyWith(_PairRequest value, $Res Function(_PairRequest) _then) = __$PairRequestCopyWithImpl;
@override @useResult
$Res call({
 String code,@JsonKey(name: 'device_name', includeIfNull: false) String? deviceName
});




}
/// @nodoc
class __$PairRequestCopyWithImpl<$Res>
    implements _$PairRequestCopyWith<$Res> {
  __$PairRequestCopyWithImpl(this._self, this._then);

  final _PairRequest _self;
  final $Res Function(_PairRequest) _then;

/// Create a copy of PairRequest
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? code = null,Object? deviceName = freezed,}) {
  return _then(_PairRequest(
code: null == code ? _self.code : code // ignore: cast_nullable_to_non_nullable
as String,deviceName: freezed == deviceName ? _self.deviceName : deviceName // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

// dart format on
