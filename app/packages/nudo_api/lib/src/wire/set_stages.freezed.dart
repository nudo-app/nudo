// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'set_stages.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$SetStages {

 List<StageDef> get stages;/// Where the tasks of each stage that disappears go: to a stage of the new list, or to
/// `null` for none. A disappearing stage with live tasks needs one.
 Map<String, String?> get moves;
/// Create a copy of SetStages
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$SetStagesCopyWith<SetStages> get copyWith => _$SetStagesCopyWithImpl<SetStages>(this as SetStages, _$identity);

  /// Serializes this SetStages to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as SetStages;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is SetStages&&const DeepCollectionEquality().equals(other.stages, _this.stages)&&const DeepCollectionEquality().equals(other.moves, _this.moves));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as SetStages;
  return Object.hash(runtimeType,const DeepCollectionEquality().hash(_this.stages),const DeepCollectionEquality().hash(_this.moves));
}

@override
String toString() {
  final _this = this as SetStages;
  return 'SetStages(stages: ${_this.stages}, moves: ${_this.moves})';
}


}

/// @nodoc
abstract mixin class $SetStagesCopyWith<$Res>  {
  factory $SetStagesCopyWith(SetStages value, $Res Function(SetStages) _then) = _$SetStagesCopyWithImpl;
@useResult
$Res call({
 List<StageDef> stages, Map<String, String?> moves
});




}
/// @nodoc
class _$SetStagesCopyWithImpl<$Res>
    implements $SetStagesCopyWith<$Res> {
  _$SetStagesCopyWithImpl(this._self, this._then);

  final SetStages _self;
  final $Res Function(SetStages) _then;

/// Create a copy of SetStages
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? stages = null,Object? moves = null,}) {
  return _then(SetStages(
stages: null == stages ? _self.stages : stages // ignore: cast_nullable_to_non_nullable
as List<StageDef>,moves: null == moves ? _self.moves : moves // ignore: cast_nullable_to_non_nullable
as Map<String, String?>,
  ));
}

}


/// Adds pattern-matching-related methods to [SetStages].
extension SetStagesPatterns on SetStages {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _SetStages value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _SetStages() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _SetStages value)  $default,){
final _that = this;
switch (_that) {
case _SetStages():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _SetStages value)?  $default,){
final _that = this;
switch (_that) {
case _SetStages() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( List<StageDef> stages,  Map<String, String?> moves)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _SetStages() when $default != null:
return $default(_that.stages,_that.moves);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( List<StageDef> stages,  Map<String, String?> moves)  $default,) {final _that = this;
switch (_that) {
case _SetStages():
return $default(_that.stages,_that.moves);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( List<StageDef> stages,  Map<String, String?> moves)?  $default,) {final _that = this;
switch (_that) {
case _SetStages() when $default != null:
return $default(_that.stages,_that.moves);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _SetStages implements SetStages {
  const _SetStages({required  List<StageDef> stages,  Map<String, String?> moves = const <String, String?>{}}): _stages = stages,_moves = moves;
  factory _SetStages.fromJson(Map<String, dynamic> json) => _$SetStagesFromJson(json);

 final  List<StageDef> _stages;
@override List<StageDef> get stages {
  if (_stages is EqualUnmodifiableListView) return _stages;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_stages);
}

/// Where the tasks of each stage that disappears go: to a stage of the new list, or to
/// `null` for none. A disappearing stage with live tasks needs one.
 final  Map<String, String?> _moves;
/// Where the tasks of each stage that disappears go: to a stage of the new list, or to
/// `null` for none. A disappearing stage with live tasks needs one.
@override@JsonKey() Map<String, String?> get moves {
  if (_moves is EqualUnmodifiableMapView) return _moves;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableMapView(_moves);
}


/// Create a copy of SetStages
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$SetStagesCopyWith<_SetStages> get copyWith => __$SetStagesCopyWithImpl<_SetStages>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$SetStagesToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _SetStages&&const DeepCollectionEquality().equals(other.stages, _stages)&&const DeepCollectionEquality().equals(other.moves, _moves));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,const DeepCollectionEquality().hash(_stages),const DeepCollectionEquality().hash(_moves));
}

@override
String toString() {
    return 'SetStages(stages: $stages, moves: $moves)';
}


}

/// @nodoc
abstract mixin class _$SetStagesCopyWith<$Res> implements $SetStagesCopyWith<$Res> {
  factory _$SetStagesCopyWith(_SetStages value, $Res Function(_SetStages) _then) = __$SetStagesCopyWithImpl;
@override @useResult
$Res call({
 List<StageDef> stages, Map<String, String?> moves
});




}
/// @nodoc
class __$SetStagesCopyWithImpl<$Res>
    implements _$SetStagesCopyWith<$Res> {
  __$SetStagesCopyWithImpl(this._self, this._then);

  final _SetStages _self;
  final $Res Function(_SetStages) _then;

/// Create a copy of SetStages
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? stages = null,Object? moves = null,}) {
  return _then(_SetStages(
stages: null == stages ? _self._stages : stages // ignore: cast_nullable_to_non_nullable
as List<StageDef>,moves: null == moves ? _self._moves : moves // ignore: cast_nullable_to_non_nullable
as Map<String, String?>,
  ));
}


}

// dart format on
