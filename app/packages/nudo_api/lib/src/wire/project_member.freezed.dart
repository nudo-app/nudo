// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'project_member.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$ProjectMember {

@JsonKey(name: 'user_id') String get userId; String get name; Role get role;/// When they became a member, or when they were invited while `pending`.
@JsonKey(name: 'added_at')@UtcConverter() DateTime get addedAt;/// They were invited and have not accepted, so they do not reach the project yet.
 bool get pending;
/// Create a copy of ProjectMember
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$ProjectMemberCopyWith<ProjectMember> get copyWith => _$ProjectMemberCopyWithImpl<ProjectMember>(this as ProjectMember, _$identity);

  /// Serializes this ProjectMember to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as ProjectMember;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is ProjectMember&&(identical(other.userId, _this.userId) || other.userId == _this.userId)&&(identical(other.name, _this.name) || other.name == _this.name)&&(identical(other.role, _this.role) || other.role == _this.role)&&(identical(other.addedAt, _this.addedAt) || other.addedAt == _this.addedAt)&&(identical(other.pending, _this.pending) || other.pending == _this.pending));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as ProjectMember;
  return Object.hash(runtimeType,_this.userId,_this.name,_this.role,_this.addedAt,_this.pending);
}

@override
String toString() {
  final _this = this as ProjectMember;
  return 'ProjectMember(userId: ${_this.userId}, name: ${_this.name}, role: ${_this.role}, addedAt: ${_this.addedAt}, pending: ${_this.pending})';
}


}

/// @nodoc
abstract mixin class $ProjectMemberCopyWith<$Res>  {
  factory $ProjectMemberCopyWith(ProjectMember value, $Res Function(ProjectMember) _then) = _$ProjectMemberCopyWithImpl;
@useResult
$Res call({
@JsonKey(name: 'user_id') String userId, String name, Role role,@JsonKey(name: 'added_at')@UtcConverter() DateTime addedAt, bool pending
});




}
/// @nodoc
class _$ProjectMemberCopyWithImpl<$Res>
    implements $ProjectMemberCopyWith<$Res> {
  _$ProjectMemberCopyWithImpl(this._self, this._then);

  final ProjectMember _self;
  final $Res Function(ProjectMember) _then;

/// Create a copy of ProjectMember
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? userId = null,Object? name = null,Object? role = null,Object? addedAt = null,Object? pending = null,}) {
  return _then(ProjectMember(
userId: null == userId ? _self.userId : userId // ignore: cast_nullable_to_non_nullable
as String,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,role: null == role ? _self.role : role // ignore: cast_nullable_to_non_nullable
as Role,addedAt: null == addedAt ? _self.addedAt : addedAt // ignore: cast_nullable_to_non_nullable
as DateTime,pending: null == pending ? _self.pending : pending // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}

}


/// Adds pattern-matching-related methods to [ProjectMember].
extension ProjectMemberPatterns on ProjectMember {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _ProjectMember value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _ProjectMember() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _ProjectMember value)  $default,){
final _that = this;
switch (_that) {
case _ProjectMember():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _ProjectMember value)?  $default,){
final _that = this;
switch (_that) {
case _ProjectMember() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(name: 'user_id')  String userId,  String name,  Role role, @JsonKey(name: 'added_at')@UtcConverter()  DateTime addedAt,  bool pending)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _ProjectMember() when $default != null:
return $default(_that.userId,_that.name,_that.role,_that.addedAt,_that.pending);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(name: 'user_id')  String userId,  String name,  Role role, @JsonKey(name: 'added_at')@UtcConverter()  DateTime addedAt,  bool pending)  $default,) {final _that = this;
switch (_that) {
case _ProjectMember():
return $default(_that.userId,_that.name,_that.role,_that.addedAt,_that.pending);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(name: 'user_id')  String userId,  String name,  Role role, @JsonKey(name: 'added_at')@UtcConverter()  DateTime addedAt,  bool pending)?  $default,) {final _that = this;
switch (_that) {
case _ProjectMember() when $default != null:
return $default(_that.userId,_that.name,_that.role,_that.addedAt,_that.pending);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _ProjectMember implements ProjectMember {
  const _ProjectMember({@JsonKey(name: 'user_id') required this.userId, required this.name, required this.role, @JsonKey(name: 'added_at')@UtcConverter() required this.addedAt, this.pending = false});
  factory _ProjectMember.fromJson(Map<String, dynamic> json) => _$ProjectMemberFromJson(json);

@override@JsonKey(name: 'user_id') final  String userId;
@override final  String name;
@override final  Role role;
/// When they became a member, or when they were invited while `pending`.
@override@JsonKey(name: 'added_at')@UtcConverter() final  DateTime addedAt;
/// They were invited and have not accepted, so they do not reach the project yet.
@override@JsonKey() final  bool pending;

/// Create a copy of ProjectMember
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$ProjectMemberCopyWith<_ProjectMember> get copyWith => __$ProjectMemberCopyWithImpl<_ProjectMember>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$ProjectMemberToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _ProjectMember&&(identical(other.userId, userId) || other.userId == userId)&&(identical(other.name, name) || other.name == name)&&(identical(other.role, role) || other.role == role)&&(identical(other.addedAt, addedAt) || other.addedAt == addedAt)&&(identical(other.pending, pending) || other.pending == pending));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,userId,name,role,addedAt,pending);
}

@override
String toString() {
    return 'ProjectMember(userId: $userId, name: $name, role: $role, addedAt: $addedAt, pending: $pending)';
}


}

/// @nodoc
abstract mixin class _$ProjectMemberCopyWith<$Res> implements $ProjectMemberCopyWith<$Res> {
  factory _$ProjectMemberCopyWith(_ProjectMember value, $Res Function(_ProjectMember) _then) = __$ProjectMemberCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(name: 'user_id') String userId, String name, Role role,@JsonKey(name: 'added_at')@UtcConverter() DateTime addedAt, bool pending
});




}
/// @nodoc
class __$ProjectMemberCopyWithImpl<$Res>
    implements _$ProjectMemberCopyWith<$Res> {
  __$ProjectMemberCopyWithImpl(this._self, this._then);

  final _ProjectMember _self;
  final $Res Function(_ProjectMember) _then;

/// Create a copy of ProjectMember
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? userId = null,Object? name = null,Object? role = null,Object? addedAt = null,Object? pending = null,}) {
  return _then(_ProjectMember(
userId: null == userId ? _self.userId : userId // ignore: cast_nullable_to_non_nullable
as String,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,role: null == role ? _self.role : role // ignore: cast_nullable_to_non_nullable
as Role,addedAt: null == addedAt ? _self.addedAt : addedAt // ignore: cast_nullable_to_non_nullable
as DateTime,pending: null == pending ? _self.pending : pending // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

// dart format on
