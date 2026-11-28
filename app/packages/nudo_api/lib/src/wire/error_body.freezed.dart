// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'error_body.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$ErrorBody {

/// For people.
 String get error;/// For programs: it doesn't change when the wording does.
 String get code;/// The values the wording of `reason` needs, by name. Empty without a `reason`.
 Map<String, String> get args;/// What a `not_found` or `ambiguous` error was about (`task`, `comment`, `link`, ...), so
/// that a client words the error itself. A text, not an enum: a client that does not
/// know an entity keeps working. Absent in other errors and in older servers.
@JsonKey(includeIfNull: false) String? get entity;/// Why an `invalid` error was refused, when the reason has a name (`title_empty`,
/// `id_too_short`, ...), so that a client words it itself. A text, not an enum: a
/// client that does not know a reason falls back to `error`. Absent in other errors and
/// in older servers.
@JsonKey(includeIfNull: false) String? get reason;/// What the lookup named: the ID or fragment, the label name or the URL. Goes with `entity`.
@JsonKey(includeIfNull: false) String? get reference;
/// Create a copy of ErrorBody
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ErrorBodyCopyWith<ErrorBody> get copyWith => _$ErrorBodyCopyWithImpl<ErrorBody>(this as ErrorBody, _$identity);

  /// Serializes this ErrorBody to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as ErrorBody;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is ErrorBody&&(identical(other.error, _this.error) || other.error == _this.error)&&(identical(other.code, _this.code) || other.code == _this.code)&&const DeepCollectionEquality().equals(other.args, _this.args)&&(identical(other.entity, _this.entity) || other.entity == _this.entity)&&(identical(other.reason, _this.reason) || other.reason == _this.reason)&&(identical(other.reference, _this.reference) || other.reference == _this.reference));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as ErrorBody;
  return Object.hash(runtimeType,_this.error,_this.code,const DeepCollectionEquality().hash(_this.args),_this.entity,_this.reason,_this.reference);
}

@override
String toString() {
  final _this = this as ErrorBody;
  return 'ErrorBody(error: ${_this.error}, code: ${_this.code}, args: ${_this.args}, entity: ${_this.entity}, reason: ${_this.reason}, reference: ${_this.reference})';
}


}

/// @nodoc
abstract mixin class $ErrorBodyCopyWith<$Res>  {
  factory $ErrorBodyCopyWith(ErrorBody value, $Res Function(ErrorBody) _then) = _$ErrorBodyCopyWithImpl;
@useResult
$Res call({
 String error, String code, Map<String, String> args,@JsonKey(includeIfNull: false) String? entity,@JsonKey(includeIfNull: false) String? reason,@JsonKey(includeIfNull: false) String? reference
});




}
/// @nodoc
class _$ErrorBodyCopyWithImpl<$Res>
    implements $ErrorBodyCopyWith<$Res> {
  _$ErrorBodyCopyWithImpl(this._self, this._then);

  final ErrorBody _self;
  final $Res Function(ErrorBody) _then;

/// Create a copy of ErrorBody
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? error = null,Object? code = null,Object? args = null,Object? entity = freezed,Object? reason = freezed,Object? reference = freezed,}) {
  return _then(ErrorBody(
error: null == error ? _self.error : error // ignore: cast_nullable_to_non_nullable
as String,code: null == code ? _self.code : code // ignore: cast_nullable_to_non_nullable
as String,args: null == args ? _self.args : args // ignore: cast_nullable_to_non_nullable
as Map<String, String>,entity: freezed == entity ? _self.entity : entity // ignore: cast_nullable_to_non_nullable
as String?,reason: freezed == reason ? _self.reason : reason // ignore: cast_nullable_to_non_nullable
as String?,reference: freezed == reference ? _self.reference : reference // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

}


/// Adds pattern-matching-related methods to [ErrorBody].
extension ErrorBodyPatterns on ErrorBody {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _ErrorBody value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _ErrorBody() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _ErrorBody value)  $default,){
final _that = this;
switch (_that) {
case _ErrorBody():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _ErrorBody value)?  $default,){
final _that = this;
switch (_that) {
case _ErrorBody() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String error,  String code,  Map<String, String> args, @JsonKey(includeIfNull: false)  String? entity, @JsonKey(includeIfNull: false)  String? reason, @JsonKey(includeIfNull: false)  String? reference)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _ErrorBody() when $default != null:
return $default(_that.error,_that.code,_that.args,_that.entity,_that.reason,_that.reference);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String error,  String code,  Map<String, String> args, @JsonKey(includeIfNull: false)  String? entity, @JsonKey(includeIfNull: false)  String? reason, @JsonKey(includeIfNull: false)  String? reference)  $default,) {final _that = this;
switch (_that) {
case _ErrorBody():
return $default(_that.error,_that.code,_that.args,_that.entity,_that.reason,_that.reference);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String error,  String code,  Map<String, String> args, @JsonKey(includeIfNull: false)  String? entity, @JsonKey(includeIfNull: false)  String? reason, @JsonKey(includeIfNull: false)  String? reference)?  $default,) {final _that = this;
switch (_that) {
case _ErrorBody() when $default != null:
return $default(_that.error,_that.code,_that.args,_that.entity,_that.reason,_that.reference);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _ErrorBody implements ErrorBody {
  const _ErrorBody({required this.error, required this.code,  Map<String, String> args = const <String, String>{}, @JsonKey(includeIfNull: false) this.entity, @JsonKey(includeIfNull: false) this.reason, @JsonKey(includeIfNull: false) this.reference}): _args = args;
  factory _ErrorBody.fromJson(Map<String, dynamic> json) => _$ErrorBodyFromJson(json);

/// For people.
@override final  String error;
/// For programs: it doesn't change when the wording does.
@override final  String code;
/// The values the wording of `reason` needs, by name. Empty without a `reason`.
 final  Map<String, String> _args;
/// The values the wording of `reason` needs, by name. Empty without a `reason`.
@override@JsonKey() Map<String, String> get args {
  if (_args is EqualUnmodifiableMapView) return _args;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableMapView(_args);
}

/// What a `not_found` or `ambiguous` error was about (`task`, `comment`, `link`, ...), so
/// that a client words the error itself. A text, not an enum: a client that does not
/// know an entity keeps working. Absent in other errors and in older servers.
@override@JsonKey(includeIfNull: false) final  String? entity;
/// Why an `invalid` error was refused, when the reason has a name (`title_empty`,
/// `id_too_short`, ...), so that a client words it itself. A text, not an enum: a
/// client that does not know a reason falls back to `error`. Absent in other errors and
/// in older servers.
@override@JsonKey(includeIfNull: false) final  String? reason;
/// What the lookup named: the ID or fragment, the label name or the URL. Goes with `entity`.
@override@JsonKey(includeIfNull: false) final  String? reference;

/// Create a copy of ErrorBody
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$ErrorBodyCopyWith<_ErrorBody> get copyWith => __$ErrorBodyCopyWithImpl<_ErrorBody>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$ErrorBodyToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _ErrorBody&&(identical(other.error, error) || other.error == error)&&(identical(other.code, code) || other.code == code)&&const DeepCollectionEquality().equals(other.args, _args)&&(identical(other.entity, entity) || other.entity == entity)&&(identical(other.reason, reason) || other.reason == reason)&&(identical(other.reference, reference) || other.reference == reference));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,error,code,const DeepCollectionEquality().hash(_args),entity,reason,reference);
}

@override
String toString() {
    return 'ErrorBody(error: $error, code: $code, args: $args, entity: $entity, reason: $reason, reference: $reference)';
}


}

/// @nodoc
abstract mixin class _$ErrorBodyCopyWith<$Res> implements $ErrorBodyCopyWith<$Res> {
  factory _$ErrorBodyCopyWith(_ErrorBody value, $Res Function(_ErrorBody) _then) = __$ErrorBodyCopyWithImpl;
@override @useResult
$Res call({
 String error, String code, Map<String, String> args,@JsonKey(includeIfNull: false) String? entity,@JsonKey(includeIfNull: false) String? reason,@JsonKey(includeIfNull: false) String? reference
});




}
/// @nodoc
class __$ErrorBodyCopyWithImpl<$Res>
    implements _$ErrorBodyCopyWith<$Res> {
  __$ErrorBodyCopyWithImpl(this._self, this._then);

  final _ErrorBody _self;
  final $Res Function(_ErrorBody) _then;

/// Create a copy of ErrorBody
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? error = null,Object? code = null,Object? args = null,Object? entity = freezed,Object? reason = freezed,Object? reference = freezed,}) {
  return _then(_ErrorBody(
error: null == error ? _self.error : error // ignore: cast_nullable_to_non_nullable
as String,code: null == code ? _self.code : code // ignore: cast_nullable_to_non_nullable
as String,args: null == args ? _self._args : args // ignore: cast_nullable_to_non_nullable
as Map<String, String>,entity: freezed == entity ? _self.entity : entity // ignore: cast_nullable_to_non_nullable
as String?,reason: freezed == reason ? _self.reason : reason // ignore: cast_nullable_to_non_nullable
as String?,reference: freezed == reference ? _self.reference : reference // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

// dart format on
