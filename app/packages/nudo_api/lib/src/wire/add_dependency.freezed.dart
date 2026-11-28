// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'add_dependency.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$AddDependency {

@JsonKey(name: 'depends_on') String get dependsOn;
/// Create a copy of AddDependency
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$AddDependencyCopyWith<AddDependency> get copyWith => _$AddDependencyCopyWithImpl<AddDependency>(this as AddDependency, _$identity);

  /// Serializes this AddDependency to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as AddDependency;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is AddDependency&&(identical(other.dependsOn, _this.dependsOn) || other.dependsOn == _this.dependsOn));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as AddDependency;
  return Object.hash(runtimeType,_this.dependsOn);
}

@override
String toString() {
  final _this = this as AddDependency;
  return 'AddDependency(dependsOn: ${_this.dependsOn})';
}


}

/// @nodoc
abstract mixin class $AddDependencyCopyWith<$Res>  {
  factory $AddDependencyCopyWith(AddDependency value, $Res Function(AddDependency) _then) = _$AddDependencyCopyWithImpl;
@useResult
$Res call({
@JsonKey(name: 'depends_on') String dependsOn
});




}
/// @nodoc
class _$AddDependencyCopyWithImpl<$Res>
    implements $AddDependencyCopyWith<$Res> {
  _$AddDependencyCopyWithImpl(this._self, this._then);

  final AddDependency _self;
  final $Res Function(AddDependency) _then;

/// Create a copy of AddDependency
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? dependsOn = null,}) {
  return _then(AddDependency(
dependsOn: null == dependsOn ? _self.dependsOn : dependsOn // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [AddDependency].
extension AddDependencyPatterns on AddDependency {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _AddDependency value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _AddDependency() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _AddDependency value)  $default,){
final _that = this;
switch (_that) {
case _AddDependency():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _AddDependency value)?  $default,){
final _that = this;
switch (_that) {
case _AddDependency() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(name: 'depends_on')  String dependsOn)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _AddDependency() when $default != null:
return $default(_that.dependsOn);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(name: 'depends_on')  String dependsOn)  $default,) {final _that = this;
switch (_that) {
case _AddDependency():
return $default(_that.dependsOn);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(name: 'depends_on')  String dependsOn)?  $default,) {final _that = this;
switch (_that) {
case _AddDependency() when $default != null:
return $default(_that.dependsOn);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _AddDependency implements AddDependency {
  const _AddDependency({@JsonKey(name: 'depends_on') this.dependsOn = ''});
  factory _AddDependency.fromJson(Map<String, dynamic> json) => _$AddDependencyFromJson(json);

@override@JsonKey(name: 'depends_on') final  String dependsOn;

/// Create a copy of AddDependency
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$AddDependencyCopyWith<_AddDependency> get copyWith => __$AddDependencyCopyWithImpl<_AddDependency>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$AddDependencyToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _AddDependency&&(identical(other.dependsOn, dependsOn) || other.dependsOn == dependsOn));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,dependsOn);
}

@override
String toString() {
    return 'AddDependency(dependsOn: $dependsOn)';
}


}

/// @nodoc
abstract mixin class _$AddDependencyCopyWith<$Res> implements $AddDependencyCopyWith<$Res> {
  factory _$AddDependencyCopyWith(_AddDependency value, $Res Function(_AddDependency) _then) = __$AddDependencyCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(name: 'depends_on') String dependsOn
});




}
/// @nodoc
class __$AddDependencyCopyWithImpl<$Res>
    implements _$AddDependencyCopyWith<$Res> {
  __$AddDependencyCopyWithImpl(this._self, this._then);

  final _AddDependency _self;
  final $Res Function(_AddDependency) _then;

/// Create a copy of AddDependency
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? dependsOn = null,}) {
  return _then(_AddDependency(
dependsOn: null == dependsOn ? _self.dependsOn : dependsOn // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
