// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'stage_def.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$StageDef {

 String get id;/// The colour on a dark terminal.
 String get color; bool get blink;/// The colour on a light terminal; the dark one when it is absent.
@JsonKey(name: 'color_light') String? get colorLight;/// What the stage is called when it is not its id.
 String? get name;/// The tone or role of the theme the stage is painted with; the colours above are its
/// fallback, and the server writes them from it (ADR 0137).
@JsonKey(includeIfNull: false, unknownEnumValue: JsonKey.nullForUndefinedEnumValue) StageTone? get tone;
/// Create a copy of StageDef
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$StageDefCopyWith<StageDef> get copyWith => _$StageDefCopyWithImpl<StageDef>(this as StageDef, _$identity);

  /// Serializes this StageDef to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as StageDef;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is StageDef&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.color, _this.color) || other.color == _this.color)&&(identical(other.blink, _this.blink) || other.blink == _this.blink)&&(identical(other.colorLight, _this.colorLight) || other.colorLight == _this.colorLight)&&(identical(other.name, _this.name) || other.name == _this.name)&&(identical(other.tone, _this.tone) || other.tone == _this.tone));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as StageDef;
  return Object.hash(runtimeType,_this.id,_this.color,_this.blink,_this.colorLight,_this.name,_this.tone);
}

@override
String toString() {
  final _this = this as StageDef;
  return 'StageDef(id: ${_this.id}, color: ${_this.color}, blink: ${_this.blink}, colorLight: ${_this.colorLight}, name: ${_this.name}, tone: ${_this.tone})';
}


}

/// @nodoc
abstract mixin class $StageDefCopyWith<$Res>  {
  factory $StageDefCopyWith(StageDef value, $Res Function(StageDef) _then) = _$StageDefCopyWithImpl;
@useResult
$Res call({
 String id, String color, bool blink,@JsonKey(name: 'color_light') String? colorLight, String? name,@JsonKey(includeIfNull: false, unknownEnumValue: JsonKey.nullForUndefinedEnumValue) StageTone? tone
});




}
/// @nodoc
class _$StageDefCopyWithImpl<$Res>
    implements $StageDefCopyWith<$Res> {
  _$StageDefCopyWithImpl(this._self, this._then);

  final StageDef _self;
  final $Res Function(StageDef) _then;

/// Create a copy of StageDef
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? color = null,Object? blink = null,Object? colorLight = freezed,Object? name = freezed,Object? tone = freezed,}) {
  return _then(StageDef(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as String,color: null == color ? _self.color : color // ignore: cast_nullable_to_non_nullable
as String,blink: null == blink ? _self.blink : blink // ignore: cast_nullable_to_non_nullable
as bool,colorLight: freezed == colorLight ? _self.colorLight : colorLight // ignore: cast_nullable_to_non_nullable
as String?,name: freezed == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String?,tone: freezed == tone ? _self.tone : tone // ignore: cast_nullable_to_non_nullable
as StageTone?,
  ));
}

}


/// Adds pattern-matching-related methods to [StageDef].
extension StageDefPatterns on StageDef {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _StageDef value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _StageDef() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _StageDef value)  $default,){
final _that = this;
switch (_that) {
case _StageDef():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _StageDef value)?  $default,){
final _that = this;
switch (_that) {
case _StageDef() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String id,  String color,  bool blink, @JsonKey(name: 'color_light')  String? colorLight,  String? name, @JsonKey(includeIfNull: false, unknownEnumValue: JsonKey.nullForUndefinedEnumValue)  StageTone? tone)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _StageDef() when $default != null:
return $default(_that.id,_that.color,_that.blink,_that.colorLight,_that.name,_that.tone);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String id,  String color,  bool blink, @JsonKey(name: 'color_light')  String? colorLight,  String? name, @JsonKey(includeIfNull: false, unknownEnumValue: JsonKey.nullForUndefinedEnumValue)  StageTone? tone)  $default,) {final _that = this;
switch (_that) {
case _StageDef():
return $default(_that.id,_that.color,_that.blink,_that.colorLight,_that.name,_that.tone);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String id,  String color,  bool blink, @JsonKey(name: 'color_light')  String? colorLight,  String? name, @JsonKey(includeIfNull: false, unknownEnumValue: JsonKey.nullForUndefinedEnumValue)  StageTone? tone)?  $default,) {final _that = this;
switch (_that) {
case _StageDef() when $default != null:
return $default(_that.id,_that.color,_that.blink,_that.colorLight,_that.name,_that.tone);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _StageDef implements StageDef {
  const _StageDef({required this.id, required this.color, this.blink = false, @JsonKey(name: 'color_light') this.colorLight, this.name, @JsonKey(includeIfNull: false, unknownEnumValue: JsonKey.nullForUndefinedEnumValue) this.tone});
  factory _StageDef.fromJson(Map<String, dynamic> json) => _$StageDefFromJson(json);

@override final  String id;
/// The colour on a dark terminal.
@override final  String color;
@override@JsonKey() final  bool blink;
/// The colour on a light terminal; the dark one when it is absent.
@override@JsonKey(name: 'color_light') final  String? colorLight;
/// What the stage is called when it is not its id.
@override final  String? name;
/// The tone or role of the theme the stage is painted with; the colours above are its
/// fallback, and the server writes them from it (ADR 0137).
@override@JsonKey(includeIfNull: false, unknownEnumValue: JsonKey.nullForUndefinedEnumValue) final  StageTone? tone;

/// Create a copy of StageDef
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$StageDefCopyWith<_StageDef> get copyWith => __$StageDefCopyWithImpl<_StageDef>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$StageDefToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _StageDef&&(identical(other.id, id) || other.id == id)&&(identical(other.color, color) || other.color == color)&&(identical(other.blink, blink) || other.blink == blink)&&(identical(other.colorLight, colorLight) || other.colorLight == colorLight)&&(identical(other.name, name) || other.name == name)&&(identical(other.tone, tone) || other.tone == tone));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,color,blink,colorLight,name,tone);
}

@override
String toString() {
    return 'StageDef(id: $id, color: $color, blink: $blink, colorLight: $colorLight, name: $name, tone: $tone)';
}


}

/// @nodoc
abstract mixin class _$StageDefCopyWith<$Res> implements $StageDefCopyWith<$Res> {
  factory _$StageDefCopyWith(_StageDef value, $Res Function(_StageDef) _then) = __$StageDefCopyWithImpl;
@override @useResult
$Res call({
 String id, String color, bool blink,@JsonKey(name: 'color_light') String? colorLight, String? name,@JsonKey(includeIfNull: false, unknownEnumValue: JsonKey.nullForUndefinedEnumValue) StageTone? tone
});




}
/// @nodoc
class __$StageDefCopyWithImpl<$Res>
    implements _$StageDefCopyWith<$Res> {
  __$StageDefCopyWithImpl(this._self, this._then);

  final _StageDef _self;
  final $Res Function(_StageDef) _then;

/// Create a copy of StageDef
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? color = null,Object? blink = null,Object? colorLight = freezed,Object? name = freezed,Object? tone = freezed,}) {
  return _then(_StageDef(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as String,color: null == color ? _self.color : color // ignore: cast_nullable_to_non_nullable
as String,blink: null == blink ? _self.blink : blink // ignore: cast_nullable_to_non_nullable
as bool,colorLight: freezed == colorLight ? _self.colorLight : colorLight // ignore: cast_nullable_to_non_nullable
as String?,name: freezed == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String?,tone: freezed == tone ? _self.tone : tone // ignore: cast_nullable_to_non_nullable
as StageTone?,
  ));
}


}

// dart format on
