// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'edit_comment.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$EditComment {

@JsonKey(name: 'body_md') String get bodyMd;
/// Create a copy of EditComment
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EditCommentCopyWith<EditComment> get copyWith => _$EditCommentCopyWithImpl<EditComment>(this as EditComment, _$identity);

  /// Serializes this EditComment to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as EditComment;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is EditComment&&(identical(other.bodyMd, _this.bodyMd) || other.bodyMd == _this.bodyMd));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as EditComment;
  return Object.hash(runtimeType,_this.bodyMd);
}

@override
String toString() {
  final _this = this as EditComment;
  return 'EditComment(bodyMd: ${_this.bodyMd})';
}


}

/// @nodoc
abstract mixin class $EditCommentCopyWith<$Res>  {
  factory $EditCommentCopyWith(EditComment value, $Res Function(EditComment) _then) = _$EditCommentCopyWithImpl;
@useResult
$Res call({
@JsonKey(name: 'body_md') String bodyMd
});




}
/// @nodoc
class _$EditCommentCopyWithImpl<$Res>
    implements $EditCommentCopyWith<$Res> {
  _$EditCommentCopyWithImpl(this._self, this._then);

  final EditComment _self;
  final $Res Function(EditComment) _then;

/// Create a copy of EditComment
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? bodyMd = null,}) {
  return _then(EditComment(
bodyMd: null == bodyMd ? _self.bodyMd : bodyMd // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [EditComment].
extension EditCommentPatterns on EditComment {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _EditComment value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _EditComment() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _EditComment value)  $default,){
final _that = this;
switch (_that) {
case _EditComment():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _EditComment value)?  $default,){
final _that = this;
switch (_that) {
case _EditComment() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(name: 'body_md')  String bodyMd)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _EditComment() when $default != null:
return $default(_that.bodyMd);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(name: 'body_md')  String bodyMd)  $default,) {final _that = this;
switch (_that) {
case _EditComment():
return $default(_that.bodyMd);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(name: 'body_md')  String bodyMd)?  $default,) {final _that = this;
switch (_that) {
case _EditComment() when $default != null:
return $default(_that.bodyMd);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _EditComment implements EditComment {
  const _EditComment({@JsonKey(name: 'body_md') this.bodyMd = ''});
  factory _EditComment.fromJson(Map<String, dynamic> json) => _$EditCommentFromJson(json);

@override@JsonKey(name: 'body_md') final  String bodyMd;

/// Create a copy of EditComment
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$EditCommentCopyWith<_EditComment> get copyWith => __$EditCommentCopyWithImpl<_EditComment>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$EditCommentToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _EditComment&&(identical(other.bodyMd, bodyMd) || other.bodyMd == bodyMd));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,bodyMd);
}

@override
String toString() {
    return 'EditComment(bodyMd: $bodyMd)';
}


}

/// @nodoc
abstract mixin class _$EditCommentCopyWith<$Res> implements $EditCommentCopyWith<$Res> {
  factory _$EditCommentCopyWith(_EditComment value, $Res Function(_EditComment) _then) = __$EditCommentCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(name: 'body_md') String bodyMd
});




}
/// @nodoc
class __$EditCommentCopyWithImpl<$Res>
    implements _$EditCommentCopyWith<$Res> {
  __$EditCommentCopyWithImpl(this._self, this._then);

  final _EditComment _self;
  final $Res Function(_EditComment) _then;

/// Create a copy of EditComment
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? bodyMd = null,}) {
  return _then(_EditComment(
bodyMd: null == bodyMd ? _self.bodyMd : bodyMd // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
