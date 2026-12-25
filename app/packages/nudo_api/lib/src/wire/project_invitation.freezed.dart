// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'project_invitation.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$ProjectInvitation {

@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId get projectId;/// What the project is called.
 String get name; Role get role;/// The name of the user who shares it.
@JsonKey(name: 'invited_by') String get invitedBy;@JsonKey(name: 'invited_at')@UtcConverter() DateTime get invitedAt;/// Every key of the project, its own first. A repo of the user with one of the keys they
/// accept leads to this project from then on, so a client shows them all.
 List<String> get keys;
/// Create a copy of ProjectInvitation
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ProjectInvitationCopyWith<ProjectInvitation> get copyWith => _$ProjectInvitationCopyWithImpl<ProjectInvitation>(this as ProjectInvitation, _$identity);

  /// Serializes this ProjectInvitation to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as ProjectInvitation;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is ProjectInvitation&&(identical(other.projectId, _this.projectId) || other.projectId == _this.projectId)&&(identical(other.name, _this.name) || other.name == _this.name)&&(identical(other.role, _this.role) || other.role == _this.role)&&(identical(other.invitedBy, _this.invitedBy) || other.invitedBy == _this.invitedBy)&&(identical(other.invitedAt, _this.invitedAt) || other.invitedAt == _this.invitedAt)&&const DeepCollectionEquality().equals(other.keys, _this.keys));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as ProjectInvitation;
  return Object.hash(runtimeType,_this.projectId,_this.name,_this.role,_this.invitedBy,_this.invitedAt,const DeepCollectionEquality().hash(_this.keys));
}

@override
String toString() {
  final _this = this as ProjectInvitation;
  return 'ProjectInvitation(projectId: ${_this.projectId}, name: ${_this.name}, role: ${_this.role}, invitedBy: ${_this.invitedBy}, invitedAt: ${_this.invitedAt}, keys: ${_this.keys})';
}


}

/// @nodoc
abstract mixin class $ProjectInvitationCopyWith<$Res>  {
  factory $ProjectInvitationCopyWith(ProjectInvitation value, $Res Function(ProjectInvitation) _then) = _$ProjectInvitationCopyWithImpl;
@useResult
$Res call({
@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId, String name, Role role,@JsonKey(name: 'invited_by') String invitedBy,@JsonKey(name: 'invited_at')@UtcConverter() DateTime invitedAt, List<String> keys
});




}
/// @nodoc
class _$ProjectInvitationCopyWithImpl<$Res>
    implements $ProjectInvitationCopyWith<$Res> {
  _$ProjectInvitationCopyWithImpl(this._self, this._then);

  final ProjectInvitation _self;
  final $Res Function(ProjectInvitation) _then;

/// Create a copy of ProjectInvitation
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? projectId = null,Object? name = null,Object? role = null,Object? invitedBy = null,Object? invitedAt = null,Object? keys = null,}) {
  return _then(ProjectInvitation(
projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,role: null == role ? _self.role : role // ignore: cast_nullable_to_non_nullable
as Role,invitedBy: null == invitedBy ? _self.invitedBy : invitedBy // ignore: cast_nullable_to_non_nullable
as String,invitedAt: null == invitedAt ? _self.invitedAt : invitedAt // ignore: cast_nullable_to_non_nullable
as DateTime,keys: null == keys ? _self.keys : keys // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}

}


/// Adds pattern-matching-related methods to [ProjectInvitation].
extension ProjectInvitationPatterns on ProjectInvitation {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _ProjectInvitation value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _ProjectInvitation() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _ProjectInvitation value)  $default,){
final _that = this;
switch (_that) {
case _ProjectInvitation():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _ProjectInvitation value)?  $default,){
final _that = this;
switch (_that) {
case _ProjectInvitation() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String name,  Role role, @JsonKey(name: 'invited_by')  String invitedBy, @JsonKey(name: 'invited_at')@UtcConverter()  DateTime invitedAt,  List<String> keys)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _ProjectInvitation() when $default != null:
return $default(_that.projectId,_that.name,_that.role,_that.invitedBy,_that.invitedAt,_that.keys);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String name,  Role role, @JsonKey(name: 'invited_by')  String invitedBy, @JsonKey(name: 'invited_at')@UtcConverter()  DateTime invitedAt,  List<String> keys)  $default,) {final _that = this;
switch (_that) {
case _ProjectInvitation():
return $default(_that.projectId,_that.name,_that.role,_that.invitedBy,_that.invitedAt,_that.keys);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String name,  Role role, @JsonKey(name: 'invited_by')  String invitedBy, @JsonKey(name: 'invited_at')@UtcConverter()  DateTime invitedAt,  List<String> keys)?  $default,) {final _that = this;
switch (_that) {
case _ProjectInvitation() when $default != null:
return $default(_that.projectId,_that.name,_that.role,_that.invitedBy,_that.invitedAt,_that.keys);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _ProjectInvitation implements ProjectInvitation {
  const _ProjectInvitation({@JsonKey(name: 'project_id')@ProjectIdConverter() required this.projectId, required this.name, required this.role, @JsonKey(name: 'invited_by') required this.invitedBy, @JsonKey(name: 'invited_at')@UtcConverter() required this.invitedAt,  List<String> keys = const <String>[]}): _keys = keys;
  factory _ProjectInvitation.fromJson(Map<String, dynamic> json) => _$ProjectInvitationFromJson(json);

@override@JsonKey(name: 'project_id')@ProjectIdConverter() final  ProjectId projectId;
/// What the project is called.
@override final  String name;
@override final  Role role;
/// The name of the user who shares it.
@override@JsonKey(name: 'invited_by') final  String invitedBy;
@override@JsonKey(name: 'invited_at')@UtcConverter() final  DateTime invitedAt;
/// Every key of the project, its own first. A repo of the user with one of the keys they
/// accept leads to this project from then on, so a client shows them all.
 final  List<String> _keys;
/// Every key of the project, its own first. A repo of the user with one of the keys they
/// accept leads to this project from then on, so a client shows them all.
@override@JsonKey() List<String> get keys {
  if (_keys is EqualUnmodifiableListView) return _keys;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_keys);
}


/// Create a copy of ProjectInvitation
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$ProjectInvitationCopyWith<_ProjectInvitation> get copyWith => __$ProjectInvitationCopyWithImpl<_ProjectInvitation>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$ProjectInvitationToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _ProjectInvitation&&(identical(other.projectId, projectId) || other.projectId == projectId)&&(identical(other.name, name) || other.name == name)&&(identical(other.role, role) || other.role == role)&&(identical(other.invitedBy, invitedBy) || other.invitedBy == invitedBy)&&(identical(other.invitedAt, invitedAt) || other.invitedAt == invitedAt)&&const DeepCollectionEquality().equals(other.keys, _keys));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,projectId,name,role,invitedBy,invitedAt,const DeepCollectionEquality().hash(_keys));
}

@override
String toString() {
    return 'ProjectInvitation(projectId: $projectId, name: $name, role: $role, invitedBy: $invitedBy, invitedAt: $invitedAt, keys: $keys)';
}


}

/// @nodoc
abstract mixin class _$ProjectInvitationCopyWith<$Res> implements $ProjectInvitationCopyWith<$Res> {
  factory _$ProjectInvitationCopyWith(_ProjectInvitation value, $Res Function(_ProjectInvitation) _then) = __$ProjectInvitationCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId, String name, Role role,@JsonKey(name: 'invited_by') String invitedBy,@JsonKey(name: 'invited_at')@UtcConverter() DateTime invitedAt, List<String> keys
});




}
/// @nodoc
class __$ProjectInvitationCopyWithImpl<$Res>
    implements _$ProjectInvitationCopyWith<$Res> {
  __$ProjectInvitationCopyWithImpl(this._self, this._then);

  final _ProjectInvitation _self;
  final $Res Function(_ProjectInvitation) _then;

/// Create a copy of ProjectInvitation
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? projectId = null,Object? name = null,Object? role = null,Object? invitedBy = null,Object? invitedAt = null,Object? keys = null,}) {
  return _then(_ProjectInvitation(
projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,role: null == role ? _self.role : role // ignore: cast_nullable_to_non_nullable
as Role,invitedBy: null == invitedBy ? _self.invitedBy : invitedBy // ignore: cast_nullable_to_non_nullable
as String,invitedAt: null == invitedAt ? _self.invitedAt : invitedAt // ignore: cast_nullable_to_non_nullable
as DateTime,keys: null == keys ? _self._keys : keys // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}


}

// dart format on
