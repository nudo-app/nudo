// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'create_project.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$CreateProject {

@ProjectIdConverter() ProjectId get id; String get name;
/// Create a copy of CreateProject
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CreateProjectCopyWith<CreateProject> get copyWith => _$CreateProjectCopyWithImpl<CreateProject>(this as CreateProject, _$identity);

  /// Serializes this CreateProject to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as CreateProject;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is CreateProject&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.name, _this.name) || other.name == _this.name));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as CreateProject;
  return Object.hash(runtimeType,_this.id,_this.name);
}

@override
String toString() {
  final _this = this as CreateProject;
  return 'CreateProject(id: ${_this.id}, name: ${_this.name})';
}


}

/// @nodoc
abstract mixin class $CreateProjectCopyWith<$Res>  {
  factory $CreateProjectCopyWith(CreateProject value, $Res Function(CreateProject) _then) = _$CreateProjectCopyWithImpl;
@useResult
$Res call({
@ProjectIdConverter() ProjectId id, String name
});




}
/// @nodoc
class _$CreateProjectCopyWithImpl<$Res>
    implements $CreateProjectCopyWith<$Res> {
  _$CreateProjectCopyWithImpl(this._self, this._then);

  final CreateProject _self;
  final $Res Function(CreateProject) _then;

/// Create a copy of CreateProject
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? name = null,}) {
  return _then(CreateProject(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as ProjectId,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [CreateProject].
extension CreateProjectPatterns on CreateProject {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _CreateProject value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _CreateProject() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _CreateProject value)  $default,){
final _that = this;
switch (_that) {
case _CreateProject():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _CreateProject value)?  $default,){
final _that = this;
switch (_that) {
case _CreateProject() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@ProjectIdConverter()  ProjectId id,  String name)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _CreateProject() when $default != null:
return $default(_that.id,_that.name);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@ProjectIdConverter()  ProjectId id,  String name)  $default,) {final _that = this;
switch (_that) {
case _CreateProject():
return $default(_that.id,_that.name);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@ProjectIdConverter()  ProjectId id,  String name)?  $default,) {final _that = this;
switch (_that) {
case _CreateProject() when $default != null:
return $default(_that.id,_that.name);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _CreateProject implements CreateProject {
  const _CreateProject({@ProjectIdConverter() required this.id, required this.name});
  factory _CreateProject.fromJson(Map<String, dynamic> json) => _$CreateProjectFromJson(json);

@override@ProjectIdConverter() final  ProjectId id;
@override final  String name;

/// Create a copy of CreateProject
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$CreateProjectCopyWith<_CreateProject> get copyWith => __$CreateProjectCopyWithImpl<_CreateProject>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$CreateProjectToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _CreateProject&&(identical(other.id, id) || other.id == id)&&(identical(other.name, name) || other.name == name));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,name);
}

@override
String toString() {
    return 'CreateProject(id: $id, name: $name)';
}


}

/// @nodoc
abstract mixin class _$CreateProjectCopyWith<$Res> implements $CreateProjectCopyWith<$Res> {
  factory _$CreateProjectCopyWith(_CreateProject value, $Res Function(_CreateProject) _then) = __$CreateProjectCopyWithImpl;
@override @useResult
$Res call({
@ProjectIdConverter() ProjectId id, String name
});




}
/// @nodoc
class __$CreateProjectCopyWithImpl<$Res>
    implements _$CreateProjectCopyWith<$Res> {
  __$CreateProjectCopyWithImpl(this._self, this._then);

  final _CreateProject _self;
  final $Res Function(_CreateProject) _then;

/// Create a copy of CreateProject
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? name = null,}) {
  return _then(_CreateProject(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as ProjectId,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
