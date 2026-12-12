// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'update_label.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$UpdateLabel {

@JsonKey(includeIfNull: false) String? get color;@JsonKey(includeIfNull: false) String? get name;
/// Create a copy of UpdateLabel
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$UpdateLabelCopyWith<UpdateLabel> get copyWith => _$UpdateLabelCopyWithImpl<UpdateLabel>(this as UpdateLabel, _$identity);

  /// Serializes this UpdateLabel to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as UpdateLabel;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is UpdateLabel&&(identical(other.color, _this.color) || other.color == _this.color)&&(identical(other.name, _this.name) || other.name == _this.name));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as UpdateLabel;
  return Object.hash(runtimeType,_this.color,_this.name);
}

@override
String toString() {
  final _this = this as UpdateLabel;
  return 'UpdateLabel(color: ${_this.color}, name: ${_this.name})';
}


}

/// @nodoc
abstract mixin class $UpdateLabelCopyWith<$Res>  {
  factory $UpdateLabelCopyWith(UpdateLabel value, $Res Function(UpdateLabel) _then) = _$UpdateLabelCopyWithImpl;
@useResult
$Res call({
@JsonKey(includeIfNull: false) String? color,@JsonKey(includeIfNull: false) String? name
});




}
/// @nodoc
class _$UpdateLabelCopyWithImpl<$Res>
    implements $UpdateLabelCopyWith<$Res> {
  _$UpdateLabelCopyWithImpl(this._self, this._then);

  final UpdateLabel _self;
  final $Res Function(UpdateLabel) _then;

/// Create a copy of UpdateLabel
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? color = freezed,Object? name = freezed,}) {
  return _then(UpdateLabel(
color: freezed == color ? _self.color : color // ignore: cast_nullable_to_non_nullable
as String?,name: freezed == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

}


/// Adds pattern-matching-related methods to [UpdateLabel].
extension UpdateLabelPatterns on UpdateLabel {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _UpdateLabel value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _UpdateLabel() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _UpdateLabel value)  $default,){
final _that = this;
switch (_that) {
case _UpdateLabel():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _UpdateLabel value)?  $default,){
final _that = this;
switch (_that) {
case _UpdateLabel() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(includeIfNull: false)  String? color, @JsonKey(includeIfNull: false)  String? name)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _UpdateLabel() when $default != null:
return $default(_that.color,_that.name);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(includeIfNull: false)  String? color, @JsonKey(includeIfNull: false)  String? name)  $default,) {final _that = this;
switch (_that) {
case _UpdateLabel():
return $default(_that.color,_that.name);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(includeIfNull: false)  String? color, @JsonKey(includeIfNull: false)  String? name)?  $default,) {final _that = this;
switch (_that) {
case _UpdateLabel() when $default != null:
return $default(_that.color,_that.name);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _UpdateLabel implements UpdateLabel {
  const _UpdateLabel({@JsonKey(includeIfNull: false) this.color, @JsonKey(includeIfNull: false) this.name});
  factory _UpdateLabel.fromJson(Map<String, dynamic> json) => _$UpdateLabelFromJson(json);

@override@JsonKey(includeIfNull: false) final  String? color;
@override@JsonKey(includeIfNull: false) final  String? name;

/// Create a copy of UpdateLabel
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$UpdateLabelCopyWith<_UpdateLabel> get copyWith => __$UpdateLabelCopyWithImpl<_UpdateLabel>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$UpdateLabelToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _UpdateLabel&&(identical(other.color, color) || other.color == color)&&(identical(other.name, name) || other.name == name));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,color,name);
}

@override
String toString() {
    return 'UpdateLabel(color: $color, name: $name)';
}


}

/// @nodoc
abstract mixin class _$UpdateLabelCopyWith<$Res> implements $UpdateLabelCopyWith<$Res> {
  factory _$UpdateLabelCopyWith(_UpdateLabel value, $Res Function(_UpdateLabel) _then) = __$UpdateLabelCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(includeIfNull: false) String? color,@JsonKey(includeIfNull: false) String? name
});




}
/// @nodoc
class __$UpdateLabelCopyWithImpl<$Res>
    implements _$UpdateLabelCopyWith<$Res> {
  __$UpdateLabelCopyWithImpl(this._self, this._then);

  final _UpdateLabel _self;
  final $Res Function(_UpdateLabel) _then;

/// Create a copy of UpdateLabel
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? color = freezed,Object? name = freezed,}) {
  return _then(_UpdateLabel(
color: freezed == color ? _self.color : color // ignore: cast_nullable_to_non_nullable
as String?,name: freezed == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

// dart format on
