// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'project_summary.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$ProjectSummary {

@ProjectIdConverter() ProjectId get id; String get key; String get name;@JsonKey(unknownEnumValue: ProjectKind.unknown) ProjectKind get kind;@JsonKey(name: 'created_at')@UtcConverter() DateTime get createdAt;@JsonKey(name: 'updated_at')@UtcConverter() DateTime get updatedAt;@JsonKey(name: 'open_tasks') int get openTasks;@JsonKey(name: 'archived_at')@NullableUtcConverter() DateTime? get archivedAt;@JsonKey(name: 'overdue_tasks') int get overdueTasks;/// What the user who asks is on the project. Lists and the events of a stream say it for
/// whoever receives them; other answers leave `owner`, which is what a project with a
/// single user always has.
 Role get role;/// Whether the project has more than one member.
 bool get shared;/// The stages of the project, resolved: a server of level 12 always sends at least
/// `open` and `needs-input`. See [`Project::stage_defs`].
 List<StageDef> get stages;
/// Create a copy of ProjectSummary
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ProjectSummaryCopyWith<ProjectSummary> get copyWith => _$ProjectSummaryCopyWithImpl<ProjectSummary>(this as ProjectSummary, _$identity);

  /// Serializes this ProjectSummary to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as ProjectSummary;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is ProjectSummary&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.key, _this.key) || other.key == _this.key)&&(identical(other.name, _this.name) || other.name == _this.name)&&(identical(other.kind, _this.kind) || other.kind == _this.kind)&&(identical(other.createdAt, _this.createdAt) || other.createdAt == _this.createdAt)&&(identical(other.updatedAt, _this.updatedAt) || other.updatedAt == _this.updatedAt)&&(identical(other.openTasks, _this.openTasks) || other.openTasks == _this.openTasks)&&(identical(other.archivedAt, _this.archivedAt) || other.archivedAt == _this.archivedAt)&&(identical(other.overdueTasks, _this.overdueTasks) || other.overdueTasks == _this.overdueTasks)&&(identical(other.role, _this.role) || other.role == _this.role)&&(identical(other.shared, _this.shared) || other.shared == _this.shared)&&const DeepCollectionEquality().equals(other.stages, _this.stages));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as ProjectSummary;
  return Object.hash(runtimeType,_this.id,_this.key,_this.name,_this.kind,_this.createdAt,_this.updatedAt,_this.openTasks,_this.archivedAt,_this.overdueTasks,_this.role,_this.shared,const DeepCollectionEquality().hash(_this.stages));
}

@override
String toString() {
  final _this = this as ProjectSummary;
  return 'ProjectSummary(id: ${_this.id}, key: ${_this.key}, name: ${_this.name}, kind: ${_this.kind}, createdAt: ${_this.createdAt}, updatedAt: ${_this.updatedAt}, openTasks: ${_this.openTasks}, archivedAt: ${_this.archivedAt}, overdueTasks: ${_this.overdueTasks}, role: ${_this.role}, shared: ${_this.shared}, stages: ${_this.stages})';
}


}

/// @nodoc
abstract mixin class $ProjectSummaryCopyWith<$Res>  {
  factory $ProjectSummaryCopyWith(ProjectSummary value, $Res Function(ProjectSummary) _then) = _$ProjectSummaryCopyWithImpl;
@useResult
$Res call({
@ProjectIdConverter() ProjectId id, String key, String name,@JsonKey(unknownEnumValue: ProjectKind.unknown) ProjectKind kind,@JsonKey(name: 'created_at')@UtcConverter() DateTime createdAt,@JsonKey(name: 'updated_at')@UtcConverter() DateTime updatedAt,@JsonKey(name: 'open_tasks') int openTasks,@JsonKey(name: 'archived_at')@NullableUtcConverter() DateTime? archivedAt,@JsonKey(name: 'overdue_tasks') int overdueTasks, Role role, bool shared, List<StageDef> stages
});




}
/// @nodoc
class _$ProjectSummaryCopyWithImpl<$Res>
    implements $ProjectSummaryCopyWith<$Res> {
  _$ProjectSummaryCopyWithImpl(this._self, this._then);

  final ProjectSummary _self;
  final $Res Function(ProjectSummary) _then;

/// Create a copy of ProjectSummary
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? key = null,Object? name = null,Object? kind = null,Object? createdAt = null,Object? updatedAt = null,Object? openTasks = null,Object? archivedAt = freezed,Object? overdueTasks = null,Object? role = null,Object? shared = null,Object? stages = null,}) {
  return _then(ProjectSummary(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as ProjectId,key: null == key ? _self.key : key // ignore: cast_nullable_to_non_nullable
as String,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as ProjectKind,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as DateTime,updatedAt: null == updatedAt ? _self.updatedAt : updatedAt // ignore: cast_nullable_to_non_nullable
as DateTime,openTasks: null == openTasks ? _self.openTasks : openTasks // ignore: cast_nullable_to_non_nullable
as int,archivedAt: freezed == archivedAt ? _self.archivedAt : archivedAt // ignore: cast_nullable_to_non_nullable
as DateTime?,overdueTasks: null == overdueTasks ? _self.overdueTasks : overdueTasks // ignore: cast_nullable_to_non_nullable
as int,role: null == role ? _self.role : role // ignore: cast_nullable_to_non_nullable
as Role,shared: null == shared ? _self.shared : shared // ignore: cast_nullable_to_non_nullable
as bool,stages: null == stages ? _self.stages : stages // ignore: cast_nullable_to_non_nullable
as List<StageDef>,
  ));
}

}


/// Adds pattern-matching-related methods to [ProjectSummary].
extension ProjectSummaryPatterns on ProjectSummary {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _ProjectSummary value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _ProjectSummary() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _ProjectSummary value)  $default,){
final _that = this;
switch (_that) {
case _ProjectSummary():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _ProjectSummary value)?  $default,){
final _that = this;
switch (_that) {
case _ProjectSummary() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@ProjectIdConverter()  ProjectId id,  String key,  String name, @JsonKey(unknownEnumValue: ProjectKind.unknown)  ProjectKind kind, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(name: 'updated_at')@UtcConverter()  DateTime updatedAt, @JsonKey(name: 'open_tasks')  int openTasks, @JsonKey(name: 'archived_at')@NullableUtcConverter()  DateTime? archivedAt, @JsonKey(name: 'overdue_tasks')  int overdueTasks,  Role role,  bool shared,  List<StageDef> stages)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _ProjectSummary() when $default != null:
return $default(_that.id,_that.key,_that.name,_that.kind,_that.createdAt,_that.updatedAt,_that.openTasks,_that.archivedAt,_that.overdueTasks,_that.role,_that.shared,_that.stages);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@ProjectIdConverter()  ProjectId id,  String key,  String name, @JsonKey(unknownEnumValue: ProjectKind.unknown)  ProjectKind kind, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(name: 'updated_at')@UtcConverter()  DateTime updatedAt, @JsonKey(name: 'open_tasks')  int openTasks, @JsonKey(name: 'archived_at')@NullableUtcConverter()  DateTime? archivedAt, @JsonKey(name: 'overdue_tasks')  int overdueTasks,  Role role,  bool shared,  List<StageDef> stages)  $default,) {final _that = this;
switch (_that) {
case _ProjectSummary():
return $default(_that.id,_that.key,_that.name,_that.kind,_that.createdAt,_that.updatedAt,_that.openTasks,_that.archivedAt,_that.overdueTasks,_that.role,_that.shared,_that.stages);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@ProjectIdConverter()  ProjectId id,  String key,  String name, @JsonKey(unknownEnumValue: ProjectKind.unknown)  ProjectKind kind, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(name: 'updated_at')@UtcConverter()  DateTime updatedAt, @JsonKey(name: 'open_tasks')  int openTasks, @JsonKey(name: 'archived_at')@NullableUtcConverter()  DateTime? archivedAt, @JsonKey(name: 'overdue_tasks')  int overdueTasks,  Role role,  bool shared,  List<StageDef> stages)?  $default,) {final _that = this;
switch (_that) {
case _ProjectSummary() when $default != null:
return $default(_that.id,_that.key,_that.name,_that.kind,_that.createdAt,_that.updatedAt,_that.openTasks,_that.archivedAt,_that.overdueTasks,_that.role,_that.shared,_that.stages);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _ProjectSummary implements ProjectSummary {
  const _ProjectSummary({@ProjectIdConverter() required this.id, required this.key, required this.name, @JsonKey(unknownEnumValue: ProjectKind.unknown) required this.kind, @JsonKey(name: 'created_at')@UtcConverter() required this.createdAt, @JsonKey(name: 'updated_at')@UtcConverter() required this.updatedAt, @JsonKey(name: 'open_tasks') required this.openTasks, @JsonKey(name: 'archived_at')@NullableUtcConverter() this.archivedAt, @JsonKey(name: 'overdue_tasks') this.overdueTasks = 0, this.role = Role.owner, this.shared = false,  List<StageDef> stages = const <StageDef>[]}): _stages = stages;
  factory _ProjectSummary.fromJson(Map<String, dynamic> json) => _$ProjectSummaryFromJson(json);

@override@ProjectIdConverter() final  ProjectId id;
@override final  String key;
@override final  String name;
@override@JsonKey(unknownEnumValue: ProjectKind.unknown) final  ProjectKind kind;
@override@JsonKey(name: 'created_at')@UtcConverter() final  DateTime createdAt;
@override@JsonKey(name: 'updated_at')@UtcConverter() final  DateTime updatedAt;
@override@JsonKey(name: 'open_tasks') final  int openTasks;
@override@JsonKey(name: 'archived_at')@NullableUtcConverter() final  DateTime? archivedAt;
@override@JsonKey(name: 'overdue_tasks') final  int overdueTasks;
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


/// Create a copy of ProjectSummary
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$ProjectSummaryCopyWith<_ProjectSummary> get copyWith => __$ProjectSummaryCopyWithImpl<_ProjectSummary>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$ProjectSummaryToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _ProjectSummary&&(identical(other.id, id) || other.id == id)&&(identical(other.key, key) || other.key == key)&&(identical(other.name, name) || other.name == name)&&(identical(other.kind, kind) || other.kind == kind)&&(identical(other.createdAt, createdAt) || other.createdAt == createdAt)&&(identical(other.updatedAt, updatedAt) || other.updatedAt == updatedAt)&&(identical(other.openTasks, openTasks) || other.openTasks == openTasks)&&(identical(other.archivedAt, archivedAt) || other.archivedAt == archivedAt)&&(identical(other.overdueTasks, overdueTasks) || other.overdueTasks == overdueTasks)&&(identical(other.role, role) || other.role == role)&&(identical(other.shared, shared) || other.shared == shared)&&const DeepCollectionEquality().equals(other.stages, _stages));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,key,name,kind,createdAt,updatedAt,openTasks,archivedAt,overdueTasks,role,shared,const DeepCollectionEquality().hash(_stages));
}

@override
String toString() {
    return 'ProjectSummary(id: $id, key: $key, name: $name, kind: $kind, createdAt: $createdAt, updatedAt: $updatedAt, openTasks: $openTasks, archivedAt: $archivedAt, overdueTasks: $overdueTasks, role: $role, shared: $shared, stages: $stages)';
}


}

/// @nodoc
abstract mixin class _$ProjectSummaryCopyWith<$Res> implements $ProjectSummaryCopyWith<$Res> {
  factory _$ProjectSummaryCopyWith(_ProjectSummary value, $Res Function(_ProjectSummary) _then) = __$ProjectSummaryCopyWithImpl;
@override @useResult
$Res call({
@ProjectIdConverter() ProjectId id, String key, String name,@JsonKey(unknownEnumValue: ProjectKind.unknown) ProjectKind kind,@JsonKey(name: 'created_at')@UtcConverter() DateTime createdAt,@JsonKey(name: 'updated_at')@UtcConverter() DateTime updatedAt,@JsonKey(name: 'open_tasks') int openTasks,@JsonKey(name: 'archived_at')@NullableUtcConverter() DateTime? archivedAt,@JsonKey(name: 'overdue_tasks') int overdueTasks, Role role, bool shared, List<StageDef> stages
});




}
/// @nodoc
class __$ProjectSummaryCopyWithImpl<$Res>
    implements _$ProjectSummaryCopyWith<$Res> {
  __$ProjectSummaryCopyWithImpl(this._self, this._then);

  final _ProjectSummary _self;
  final $Res Function(_ProjectSummary) _then;

/// Create a copy of ProjectSummary
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? key = null,Object? name = null,Object? kind = null,Object? createdAt = null,Object? updatedAt = null,Object? openTasks = null,Object? archivedAt = freezed,Object? overdueTasks = null,Object? role = null,Object? shared = null,Object? stages = null,}) {
  return _then(_ProjectSummary(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as ProjectId,key: null == key ? _self.key : key // ignore: cast_nullable_to_non_nullable
as String,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as ProjectKind,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as DateTime,updatedAt: null == updatedAt ? _self.updatedAt : updatedAt // ignore: cast_nullable_to_non_nullable
as DateTime,openTasks: null == openTasks ? _self.openTasks : openTasks // ignore: cast_nullable_to_non_nullable
as int,archivedAt: freezed == archivedAt ? _self.archivedAt : archivedAt // ignore: cast_nullable_to_non_nullable
as DateTime?,overdueTasks: null == overdueTasks ? _self.overdueTasks : overdueTasks // ignore: cast_nullable_to_non_nullable
as int,role: null == role ? _self.role : role // ignore: cast_nullable_to_non_nullable
as Role,shared: null == shared ? _self.shared : shared // ignore: cast_nullable_to_non_nullable
as bool,stages: null == stages ? _self._stages : stages // ignore: cast_nullable_to_non_nullable
as List<StageDef>,
  ));
}


}

// dart format on
