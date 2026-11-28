// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'add_comment.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$AddComment {

 String get author;@JsonKey(name: 'body_md') String get bodyMd;
/// Create a copy of AddComment
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$AddCommentCopyWith<AddComment> get copyWith => _$AddCommentCopyWithImpl<AddComment>(this as AddComment, _$identity);

  /// Serializes this AddComment to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as AddComment;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is AddComment&&(identical(other.author, _this.author) || other.author == _this.author)&&(identical(other.bodyMd, _this.bodyMd) || other.bodyMd == _this.bodyMd));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as AddComment;
  return Object.hash(runtimeType,_this.author,_this.bodyMd);
}

@override
String toString() {
  final _this = this as AddComment;
  return 'AddComment(author: ${_this.author}, bodyMd: ${_this.bodyMd})';
}


}

/// @nodoc
abstract mixin class $AddCommentCopyWith<$Res>  {
  factory $AddCommentCopyWith(AddComment value, $Res Function(AddComment) _then) = _$AddCommentCopyWithImpl;
@useResult
$Res call({
 String author,@JsonKey(name: 'body_md') String bodyMd
});




}
/// @nodoc
class _$AddCommentCopyWithImpl<$Res>
    implements $AddCommentCopyWith<$Res> {
  _$AddCommentCopyWithImpl(this._self, this._then);

  final AddComment _self;
  final $Res Function(AddComment) _then;

/// Create a copy of AddComment
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? author = null,Object? bodyMd = null,}) {
  return _then(AddComment(
author: null == author ? _self.author : author // ignore: cast_nullable_to_non_nullable
as String,bodyMd: null == bodyMd ? _self.bodyMd : bodyMd // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [AddComment].
extension AddCommentPatterns on AddComment {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _AddComment value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _AddComment() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _AddComment value)  $default,){
final _that = this;
switch (_that) {
case _AddComment():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _AddComment value)?  $default,){
final _that = this;
switch (_that) {
case _AddComment() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String author, @JsonKey(name: 'body_md')  String bodyMd)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _AddComment() when $default != null:
return $default(_that.author,_that.bodyMd);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String author, @JsonKey(name: 'body_md')  String bodyMd)  $default,) {final _that = this;
switch (_that) {
case _AddComment():
return $default(_that.author,_that.bodyMd);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String author, @JsonKey(name: 'body_md')  String bodyMd)?  $default,) {final _that = this;
switch (_that) {
case _AddComment() when $default != null:
return $default(_that.author,_that.bodyMd);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _AddComment implements AddComment {
  const _AddComment({this.author = '', @JsonKey(name: 'body_md') this.bodyMd = ''});
  factory _AddComment.fromJson(Map<String, dynamic> json) => _$AddCommentFromJson(json);

@override@JsonKey() final  String author;
@override@JsonKey(name: 'body_md') final  String bodyMd;

/// Create a copy of AddComment
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$AddCommentCopyWith<_AddComment> get copyWith => __$AddCommentCopyWithImpl<_AddComment>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$AddCommentToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _AddComment&&(identical(other.author, author) || other.author == author)&&(identical(other.bodyMd, bodyMd) || other.bodyMd == bodyMd));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,author,bodyMd);
}

@override
String toString() {
    return 'AddComment(author: $author, bodyMd: $bodyMd)';
}


}

/// @nodoc
abstract mixin class _$AddCommentCopyWith<$Res> implements $AddCommentCopyWith<$Res> {
  factory _$AddCommentCopyWith(_AddComment value, $Res Function(_AddComment) _then) = __$AddCommentCopyWithImpl;
@override @useResult
$Res call({
 String author,@JsonKey(name: 'body_md') String bodyMd
});




}
/// @nodoc
class __$AddCommentCopyWithImpl<$Res>
    implements _$AddCommentCopyWith<$Res> {
  __$AddCommentCopyWithImpl(this._self, this._then);

  final _AddComment _self;
  final $Res Function(_AddComment) _then;

/// Create a copy of AddComment
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? author = null,Object? bodyMd = null,}) {
  return _then(_AddComment(
author: null == author ? _self.author : author // ignore: cast_nullable_to_non_nullable
as String,bodyMd: null == bodyMd ? _self.bodyMd : bodyMd // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
