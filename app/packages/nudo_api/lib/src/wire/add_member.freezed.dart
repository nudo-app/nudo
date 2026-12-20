// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'add_member.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$AddMember {

@JsonKey(name: 'user_id') String get userId;/// What the user will be on the project. Only `editor`: a project has one owner.
 Role get role;
/// Create a copy of AddMember
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$AddMemberCopyWith<AddMember> get copyWith => _$AddMemberCopyWithImpl<AddMember>(this as AddMember, _$identity);

  /// Serializes this AddMember to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as AddMember;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is AddMember&&(identical(other.userId, _this.userId) || other.userId == _this.userId)&&(identical(other.role, _this.role) || other.role == _this.role));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as AddMember;
  return Object.hash(runtimeType,_this.userId,_this.role);
}

@override
String toString() {
  final _this = this as AddMember;
  return 'AddMember(userId: ${_this.userId}, role: ${_this.role})';
}


}

/// @nodoc
abstract mixin class $AddMemberCopyWith<$Res>  {
  factory $AddMemberCopyWith(AddMember value, $Res Function(AddMember) _then) = _$AddMemberCopyWithImpl;
@useResult
$Res call({
@JsonKey(name: 'user_id') String userId, Role role
});




}
/// @nodoc
class _$AddMemberCopyWithImpl<$Res>
    implements $AddMemberCopyWith<$Res> {
  _$AddMemberCopyWithImpl(this._self, this._then);

  final AddMember _self;
  final $Res Function(AddMember) _then;

/// Create a copy of AddMember
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? userId = null,Object? role = null,}) {
  return _then(AddMember(
userId: null == userId ? _self.userId : userId // ignore: cast_nullable_to_non_nullable
as String,role: null == role ? _self.role : role // ignore: cast_nullable_to_non_nullable
as Role,
  ));
}

}


/// Adds pattern-matching-related methods to [AddMember].
extension AddMemberPatterns on AddMember {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _AddMember value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _AddMember() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _AddMember value)  $default,){
final _that = this;
switch (_that) {
case _AddMember():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _AddMember value)?  $default,){
final _that = this;
switch (_that) {
case _AddMember() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(name: 'user_id')  String userId,  Role role)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _AddMember() when $default != null:
return $default(_that.userId,_that.role);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(name: 'user_id')  String userId,  Role role)  $default,) {final _that = this;
switch (_that) {
case _AddMember():
return $default(_that.userId,_that.role);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(name: 'user_id')  String userId,  Role role)?  $default,) {final _that = this;
switch (_that) {
case _AddMember() when $default != null:
return $default(_that.userId,_that.role);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _AddMember implements AddMember {
  const _AddMember({@JsonKey(name: 'user_id') required this.userId, this.role = Role.editor});
  factory _AddMember.fromJson(Map<String, dynamic> json) => _$AddMemberFromJson(json);

@override@JsonKey(name: 'user_id') final  String userId;
/// What the user will be on the project. Only `editor`: a project has one owner.
@override@JsonKey() final  Role role;

/// Create a copy of AddMember
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$AddMemberCopyWith<_AddMember> get copyWith => __$AddMemberCopyWithImpl<_AddMember>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$AddMemberToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _AddMember&&(identical(other.userId, userId) || other.userId == userId)&&(identical(other.role, role) || other.role == role));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,userId,role);
}

@override
String toString() {
    return 'AddMember(userId: $userId, role: $role)';
}


}

/// @nodoc
abstract mixin class _$AddMemberCopyWith<$Res> implements $AddMemberCopyWith<$Res> {
  factory _$AddMemberCopyWith(_AddMember value, $Res Function(_AddMember) _then) = __$AddMemberCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(name: 'user_id') String userId, Role role
});




}
/// @nodoc
class __$AddMemberCopyWithImpl<$Res>
    implements _$AddMemberCopyWith<$Res> {
  __$AddMemberCopyWithImpl(this._self, this._then);

  final _AddMember _self;
  final $Res Function(_AddMember) _then;

/// Create a copy of AddMember
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? userId = null,Object? role = null,}) {
  return _then(_AddMember(
userId: null == userId ? _self.userId : userId // ignore: cast_nullable_to_non_nullable
as String,role: null == role ? _self.role : role // ignore: cast_nullable_to_non_nullable
as Role,
  ));
}


}

// dart format on
