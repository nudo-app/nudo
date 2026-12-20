// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'project.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$Project {

@ProjectIdConverter() ProjectId get id; String get key; String get name;@JsonKey(unknownEnumValue: ProjectKind.unknown) ProjectKind get kind;@JsonKey(name: 'created_at')@UtcConverter() DateTime get createdAt;@JsonKey(name: 'updated_at')@UtcConverter() DateTime get updatedAt;@JsonKey(name: 'archived_at')@NullableUtcConverter() DateTime? get archivedAt;/// What the user who asks is on the project. Lists and the events of a stream say it for
/// whoever receives them; other answers leave `owner`, which is what a project with a
/// single user always has.
 Role get role;/// Whether the project has more than one member.
 bool get shared;/// The stages of the project, resolved: a server of level 12 always sends at least
/// `open` and `needs-input`. See [`Project::stage_defs`].
 List<StageDef> get stages;
/// Create a copy of Project
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ProjectCopyWith<Project> get copyWith => _$ProjectCopyWithImpl<Project>(this as Project, _$identity);

  /// Serializes this Project to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as Project;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is Project&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.key, _this.key) || other.key == _this.key)&&(identical(other.name, _this.name) || other.name == _this.name)&&(identical(other.kind, _this.kind) || other.kind == _this.kind)&&(identical(other.createdAt, _this.createdAt) || other.createdAt == _this.createdAt)&&(identical(other.updatedAt, _this.updatedAt) || other.updatedAt == _this.updatedAt)&&(identical(other.archivedAt, _this.archivedAt) || other.archivedAt == _this.archivedAt)&&(identical(other.role, _this.role) || other.role == _this.role)&&(identical(other.shared, _this.shared) || other.shared == _this.shared)&&const DeepCollectionEquality().equals(other.stages, _this.stages));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as Project;
  return Object.hash(runtimeType,_this.id,_this.key,_this.name,_this.kind,_this.createdAt,_this.updatedAt,_this.archivedAt,_this.role,_this.shared,const DeepCollectionEquality().hash(_this.stages));
}

@override
String toString() {
  final _this = this as Project;
  return 'Project(id: ${_this.id}, key: ${_this.key}, name: ${_this.name}, kind: ${_this.kind}, createdAt: ${_this.createdAt}, updatedAt: ${_this.updatedAt}, archivedAt: ${_this.archivedAt}, role: ${_this.role}, shared: ${_this.shared}, stages: ${_this.stages})';
}


}

/// @nodoc
abstract mixin class $ProjectCopyWith<$Res>  {
  factory $ProjectCopyWith(Project value, $Res Function(Project) _then) = _$ProjectCopyWithImpl;
@useResult
$Res call({
@ProjectIdConverter() ProjectId id, String key, String name,@JsonKey(unknownEnumValue: ProjectKind.unknown) ProjectKind kind,@JsonKey(name: 'created_at')@UtcConverter() DateTime createdAt,@JsonKey(name: 'updated_at')@UtcConverter() DateTime updatedAt,@JsonKey(name: 'archived_at')@NullableUtcConverter() DateTime? archivedAt, Role role, bool shared, List<StageDef> stages
});




}
/// @nodoc
class _$ProjectCopyWithImpl<$Res>
    implements $ProjectCopyWith<$Res> {
  _$ProjectCopyWithImpl(this._self, this._then);

  final Project _self;
  final $Res Function(Project) _then;

/// Create a copy of Project
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? key = null,Object? name = null,Object? kind = null,Object? createdAt = null,Object? updatedAt = null,Object? archivedAt = freezed,Object? role = null,Object? shared = null,Object? stages = null,}) {
  return _then(Project(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as ProjectId,key: null == key ? _self.key : key // ignore: cast_nullable_to_non_nullable
as String,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as ProjectKind,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as DateTime,updatedAt: null == updatedAt ? _self.updatedAt : updatedAt // ignore: cast_nullable_to_non_nullable
as DateTime,archivedAt: freezed == archivedAt ? _self.archivedAt : archivedAt // ignore: cast_nullable_to_non_nullable
as DateTime?,role: null == role ? _self.role : role // ignore: cast_nullable_to_non_nullable
as Role,shared: null == shared ? _self.shared : shared // ignore: cast_nullable_to_non_nullable
as bool,stages: null == stages ? _self.stages : stages // ignore: cast_nullable_to_non_nullable
as List<StageDef>,
  ));
}

}


/// Adds pattern-matching-related methods to [Project].
extension ProjectPatterns on Project {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _Project value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _Project() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _Project value)  $default,){
final _that = this;
switch (_that) {
case _Project():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _Project value)?  $default,){
final _that = this;
switch (_that) {
case _Project() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@ProjectIdConverter()  ProjectId id,  String key,  String name, @JsonKey(unknownEnumValue: ProjectKind.unknown)  ProjectKind kind, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(name: 'updated_at')@UtcConverter()  DateTime updatedAt, @JsonKey(name: 'archived_at')@NullableUtcConverter()  DateTime? archivedAt,  Role role,  bool shared,  List<StageDef> stages)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _Project() when $default != null:
return $default(_that.id,_that.key,_that.name,_that.kind,_that.createdAt,_that.updatedAt,_that.archivedAt,_that.role,_that.shared,_that.stages);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@ProjectIdConverter()  ProjectId id,  String key,  String name, @JsonKey(unknownEnumValue: ProjectKind.unknown)  ProjectKind kind, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(name: 'updated_at')@UtcConverter()  DateTime updatedAt, @JsonKey(name: 'archived_at')@NullableUtcConverter()  DateTime? archivedAt,  Role role,  bool shared,  List<StageDef> stages)  $default,) {final _that = this;
switch (_that) {
case _Project():
return $default(_that.id,_that.key,_that.name,_that.kind,_that.createdAt,_that.updatedAt,_that.archivedAt,_that.role,_that.shared,_that.stages);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@ProjectIdConverter()  ProjectId id,  String key,  String name, @JsonKey(unknownEnumValue: ProjectKind.unknown)  ProjectKind kind, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(name: 'updated_at')@UtcConverter()  DateTime updatedAt, @JsonKey(name: 'archived_at')@NullableUtcConverter()  DateTime? archivedAt,  Role role,  bool shared,  List<StageDef> stages)?  $default,) {final _that = this;
switch (_that) {
case _Project() when $default != null:
return $default(_that.id,_that.key,_that.name,_that.kind,_that.createdAt,_that.updatedAt,_that.archivedAt,_that.role,_that.shared,_that.stages);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _Project implements Project {
  const _Project({@ProjectIdConverter() required this.id, required this.key, required this.name, @JsonKey(unknownEnumValue: ProjectKind.unknown) required this.kind, @JsonKey(name: 'created_at')@UtcConverter() required this.createdAt, @JsonKey(name: 'updated_at')@UtcConverter() required this.updatedAt, @JsonKey(name: 'archived_at')@NullableUtcConverter() this.archivedAt, this.role = Role.owner, this.shared = false,  List<StageDef> stages = const <StageDef>[]}): _stages = stages;
  factory _Project.fromJson(Map<String, dynamic> json) => _$ProjectFromJson(json);

@override@ProjectIdConverter() final  ProjectId id;
@override final  String key;
@override final  String name;
@override@JsonKey(unknownEnumValue: ProjectKind.unknown) final  ProjectKind kind;
@override@JsonKey(name: 'created_at')@UtcConverter() final  DateTime createdAt;
@override@JsonKey(name: 'updated_at')@UtcConverter() final  DateTime updatedAt;
@override@JsonKey(name: 'archived_at')@NullableUtcConverter() final  DateTime? archivedAt;
/// What the user who asks is on the project. Lists and the events of a stream say it for
/// whoever receives them; other answers leave `owner`, which is what a project with a
/// single user always has.
@override@JsonKey() final  Role role;
/// Whether the project has more than one member.
@override@JsonKey() final  bool shared;
/// The stages of the project, resolved: a server of level 12 always sends at least
/// `open` and `needs-input`. See [`Project::stage_defs`].
 final  List<StageDef> _stages;
/// The stages of the project, resolved: a server of level 12 always sends at least
/// `open` and `needs-input`. See [`Project::stage_defs`].
@override@JsonKey() List<StageDef> get stages {
  if (_stages is EqualUnmodifiableListView) return _stages;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_stages);
}


/// Create a copy of Project
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$ProjectCopyWith<_Project> get copyWith => __$ProjectCopyWithImpl<_Project>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$ProjectToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _Project&&(identical(other.id, id) || other.id == id)&&(identical(other.key, key) || other.key == key)&&(identical(other.name, name) || other.name == name)&&(identical(other.kind, kind) || other.kind == kind)&&(identical(other.createdAt, createdAt) || other.createdAt == createdAt)&&(identical(other.updatedAt, updatedAt) || other.updatedAt == updatedAt)&&(identical(other.archivedAt, archivedAt) || other.archivedAt == archivedAt)&&(identical(other.role, role) || other.role == role)&&(identical(other.shared, shared) || other.shared == shared)&&const DeepCollectionEquality().equals(other.stages, _stages));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,key,name,kind,createdAt,updatedAt,archivedAt,role,shared,const DeepCollectionEquality().hash(_stages));
}

@override
String toString() {
    return 'Project(id: $id, key: $key, name: $name, kind: $kind, createdAt: $createdAt, updatedAt: $updatedAt, archivedAt: $archivedAt, role: $role, shared: $shared, stages: $stages)';
}


}

/// @nodoc
abstract mixin class _$ProjectCopyWith<$Res> implements $ProjectCopyWith<$Res> {
  factory _$ProjectCopyWith(_Project value, $Res Function(_Project) _then) = __$ProjectCopyWithImpl;
@override @useResult
$Res call({
@ProjectIdConverter() ProjectId id, String key, String name,@JsonKey(unknownEnumValue: ProjectKind.unknown) ProjectKind kind,@JsonKey(name: 'created_at')@UtcConverter() DateTime createdAt,@JsonKey(name: 'updated_at')@UtcConverter() DateTime updatedAt,@JsonKey(name: 'archived_at')@NullableUtcConverter() DateTime? archivedAt, Role role, bool shared, List<StageDef> stages
});




}
/// @nodoc
class __$ProjectCopyWithImpl<$Res>
    implements _$ProjectCopyWith<$Res> {
  __$ProjectCopyWithImpl(this._self, this._then);

  final _Project _self;
  final $Res Function(_Project) _then;

/// Create a copy of Project
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? key = null,Object? name = null,Object? kind = null,Object? createdAt = null,Object? updatedAt = null,Object? archivedAt = freezed,Object? role = null,Object? shared = null,Object? stages = null,}) {
  return _then(_Project(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as ProjectId,key: null == key ? _self.key : key // ignore: cast_nullable_to_non_nullable
as String,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as ProjectKind,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as DateTime,updatedAt: null == updatedAt ? _self.updatedAt : updatedAt // ignore: cast_nullable_to_non_nullable
as DateTime,archivedAt: freezed == archivedAt ? _self.archivedAt : archivedAt // ignore: cast_nullable_to_non_nullable
as DateTime?,role: null == role ? _self.role : role // ignore: cast_nullable_to_non_nullable
as Role,shared: null == shared ? _self.shared : shared // ignore: cast_nullable_to_non_nullable
as bool,stages: null == stages ? _self._stages : stages // ignore: cast_nullable_to_non_nullable
as List<StageDef>,
  ));
}


}

// dart format on
