// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'comment.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$Comment {

@CommentIdConverter() CommentId get id;@JsonKey(name: 'short_id') String get shortId;@JsonKey(name: 'task_id')@TaskIdConverter() TaskId get taskId;@JsonKey(name: 'body_md') String get bodyMd; String get author;@JsonKey(name: 'created_at')@UtcConverter() DateTime get createdAt;@JsonKey(unknownEnumValue: CommentKind.unknown) CommentKind get kind; List<String> get options;@JsonKey(name: 'created_by') String? get createdBy;@JsonKey(name: 'reply_to')@NullableCommentIdConverter() CommentId? get replyTo;@JsonKey(name: 'withdrawn_at')@NullableUtcConverter() DateTime? get withdrawnAt;
/// Create a copy of Comment
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CommentCopyWith<Comment> get copyWith => _$CommentCopyWithImpl<Comment>(this as Comment, _$identity);

  /// Serializes this Comment to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as Comment;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is Comment&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.shortId, _this.shortId) || other.shortId == _this.shortId)&&(identical(other.taskId, _this.taskId) || other.taskId == _this.taskId)&&(identical(other.bodyMd, _this.bodyMd) || other.bodyMd == _this.bodyMd)&&(identical(other.author, _this.author) || other.author == _this.author)&&(identical(other.createdAt, _this.createdAt) || other.createdAt == _this.createdAt)&&(identical(other.kind, _this.kind) || other.kind == _this.kind)&&const DeepCollectionEquality().equals(other.options, _this.options)&&(identical(other.createdBy, _this.createdBy) || other.createdBy == _this.createdBy)&&(identical(other.replyTo, _this.replyTo) || other.replyTo == _this.replyTo)&&(identical(other.withdrawnAt, _this.withdrawnAt) || other.withdrawnAt == _this.withdrawnAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as Comment;
  return Object.hash(runtimeType,_this.id,_this.shortId,_this.taskId,_this.bodyMd,_this.author,_this.createdAt,_this.kind,const DeepCollectionEquality().hash(_this.options),_this.createdBy,_this.replyTo,_this.withdrawnAt);
}

@override
String toString() {
  final _this = this as Comment;
  return 'Comment(id: ${_this.id}, shortId: ${_this.shortId}, taskId: ${_this.taskId}, bodyMd: ${_this.bodyMd}, author: ${_this.author}, createdAt: ${_this.createdAt}, kind: ${_this.kind}, options: ${_this.options}, createdBy: ${_this.createdBy}, replyTo: ${_this.replyTo}, withdrawnAt: ${_this.withdrawnAt})';
}


}

/// @nodoc
abstract mixin class $CommentCopyWith<$Res>  {
  factory $CommentCopyWith(Comment value, $Res Function(Comment) _then) = _$CommentCopyWithImpl;
@useResult
$Res call({
@CommentIdConverter() CommentId id,@JsonKey(name: 'short_id') String shortId,@JsonKey(name: 'task_id')@TaskIdConverter() TaskId taskId,@JsonKey(name: 'body_md') String bodyMd, String author,@JsonKey(name: 'created_at')@UtcConverter() DateTime createdAt,@JsonKey(unknownEnumValue: CommentKind.unknown) CommentKind kind, List<String> options,@JsonKey(name: 'created_by') String? createdBy,@JsonKey(name: 'reply_to')@NullableCommentIdConverter() CommentId? replyTo,@JsonKey(name: 'withdrawn_at')@NullableUtcConverter() DateTime? withdrawnAt
});




}
/// @nodoc
class _$CommentCopyWithImpl<$Res>
    implements $CommentCopyWith<$Res> {
  _$CommentCopyWithImpl(this._self, this._then);

  final Comment _self;
  final $Res Function(Comment) _then;

/// Create a copy of Comment
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? shortId = null,Object? taskId = null,Object? bodyMd = null,Object? author = null,Object? createdAt = null,Object? kind = null,Object? options = null,Object? createdBy = freezed,Object? replyTo = freezed,Object? withdrawnAt = freezed,}) {
  return _then(Comment(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as CommentId,shortId: null == shortId ? _self.shortId : shortId // ignore: cast_nullable_to_non_nullable
as String,taskId: null == taskId ? _self.taskId : taskId // ignore: cast_nullable_to_non_nullable
as TaskId,bodyMd: null == bodyMd ? _self.bodyMd : bodyMd // ignore: cast_nullable_to_non_nullable
as String,author: null == author ? _self.author : author // ignore: cast_nullable_to_non_nullable
as String,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as DateTime,kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as CommentKind,options: null == options ? _self.options : options // ignore: cast_nullable_to_non_nullable
as List<String>,createdBy: freezed == createdBy ? _self.createdBy : createdBy // ignore: cast_nullable_to_non_nullable
as String?,replyTo: freezed == replyTo ? _self.replyTo : replyTo // ignore: cast_nullable_to_non_nullable
as CommentId?,withdrawnAt: freezed == withdrawnAt ? _self.withdrawnAt : withdrawnAt // ignore: cast_nullable_to_non_nullable
as DateTime?,
  ));
}

}


/// Adds pattern-matching-related methods to [Comment].
extension CommentPatterns on Comment {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _Comment value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _Comment() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _Comment value)  $default,){
final _that = this;
switch (_that) {
case _Comment():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _Comment value)?  $default,){
final _that = this;
switch (_that) {
case _Comment() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@CommentIdConverter()  CommentId id, @JsonKey(name: 'short_id')  String shortId, @JsonKey(name: 'task_id')@TaskIdConverter()  TaskId taskId, @JsonKey(name: 'body_md')  String bodyMd,  String author, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(unknownEnumValue: CommentKind.unknown)  CommentKind kind,  List<String> options, @JsonKey(name: 'created_by')  String? createdBy, @JsonKey(name: 'reply_to')@NullableCommentIdConverter()  CommentId? replyTo, @JsonKey(name: 'withdrawn_at')@NullableUtcConverter()  DateTime? withdrawnAt)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _Comment() when $default != null:
return $default(_that.id,_that.shortId,_that.taskId,_that.bodyMd,_that.author,_that.createdAt,_that.kind,_that.options,_that.createdBy,_that.replyTo,_that.withdrawnAt);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@CommentIdConverter()  CommentId id, @JsonKey(name: 'short_id')  String shortId, @JsonKey(name: 'task_id')@TaskIdConverter()  TaskId taskId, @JsonKey(name: 'body_md')  String bodyMd,  String author, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(unknownEnumValue: CommentKind.unknown)  CommentKind kind,  List<String> options, @JsonKey(name: 'created_by')  String? createdBy, @JsonKey(name: 'reply_to')@NullableCommentIdConverter()  CommentId? replyTo, @JsonKey(name: 'withdrawn_at')@NullableUtcConverter()  DateTime? withdrawnAt)  $default,) {final _that = this;
switch (_that) {
case _Comment():
return $default(_that.id,_that.shortId,_that.taskId,_that.bodyMd,_that.author,_that.createdAt,_that.kind,_that.options,_that.createdBy,_that.replyTo,_that.withdrawnAt);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@CommentIdConverter()  CommentId id, @JsonKey(name: 'short_id')  String shortId, @JsonKey(name: 'task_id')@TaskIdConverter()  TaskId taskId, @JsonKey(name: 'body_md')  String bodyMd,  String author, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(unknownEnumValue: CommentKind.unknown)  CommentKind kind,  List<String> options, @JsonKey(name: 'created_by')  String? createdBy, @JsonKey(name: 'reply_to')@NullableCommentIdConverter()  CommentId? replyTo, @JsonKey(name: 'withdrawn_at')@NullableUtcConverter()  DateTime? withdrawnAt)?  $default,) {final _that = this;
switch (_that) {
case _Comment() when $default != null:
return $default(_that.id,_that.shortId,_that.taskId,_that.bodyMd,_that.author,_that.createdAt,_that.kind,_that.options,_that.createdBy,_that.replyTo,_that.withdrawnAt);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _Comment implements Comment {
  const _Comment({@CommentIdConverter() required this.id, @JsonKey(name: 'short_id') required this.shortId, @JsonKey(name: 'task_id')@TaskIdConverter() required this.taskId, @JsonKey(name: 'body_md') required this.bodyMd, required this.author, @JsonKey(name: 'created_at')@UtcConverter() required this.createdAt, @JsonKey(unknownEnumValue: CommentKind.unknown) required this.kind, required  List<String> options, @JsonKey(name: 'created_by') this.createdBy, @JsonKey(name: 'reply_to')@NullableCommentIdConverter() this.replyTo, @JsonKey(name: 'withdrawn_at')@NullableUtcConverter() this.withdrawnAt}): _options = options;
  factory _Comment.fromJson(Map<String, dynamic> json) => _$CommentFromJson(json);

@override@CommentIdConverter() final  CommentId id;
@override@JsonKey(name: 'short_id') final  String shortId;
@override@JsonKey(name: 'task_id')@TaskIdConverter() final  TaskId taskId;
@override@JsonKey(name: 'body_md') final  String bodyMd;
@override final  String author;
@override@JsonKey(name: 'created_at')@UtcConverter() final  DateTime createdAt;
@override@JsonKey(unknownEnumValue: CommentKind.unknown) final  CommentKind kind;
 final  List<String> _options;
@override List<String> get options {
  if (_options is EqualUnmodifiableListView) return _options;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_options);
}

@override@JsonKey(name: 'created_by') final  String? createdBy;
@override@JsonKey(name: 'reply_to')@NullableCommentIdConverter() final  CommentId? replyTo;
@override@JsonKey(name: 'withdrawn_at')@NullableUtcConverter() final  DateTime? withdrawnAt;

/// Create a copy of Comment
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$CommentCopyWith<_Comment> get copyWith => __$CommentCopyWithImpl<_Comment>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$CommentToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _Comment&&(identical(other.id, id) || other.id == id)&&(identical(other.shortId, shortId) || other.shortId == shortId)&&(identical(other.taskId, taskId) || other.taskId == taskId)&&(identical(other.bodyMd, bodyMd) || other.bodyMd == bodyMd)&&(identical(other.author, author) || other.author == author)&&(identical(other.createdAt, createdAt) || other.createdAt == createdAt)&&(identical(other.kind, kind) || other.kind == kind)&&const DeepCollectionEquality().equals(other.options, _options)&&(identical(other.createdBy, createdBy) || other.createdBy == createdBy)&&(identical(other.replyTo, replyTo) || other.replyTo == replyTo)&&(identical(other.withdrawnAt, withdrawnAt) || other.withdrawnAt == withdrawnAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,shortId,taskId,bodyMd,author,createdAt,kind,const DeepCollectionEquality().hash(_options),createdBy,replyTo,withdrawnAt);
}

@override
String toString() {
    return 'Comment(id: $id, shortId: $shortId, taskId: $taskId, bodyMd: $bodyMd, author: $author, createdAt: $createdAt, kind: $kind, options: $options, createdBy: $createdBy, replyTo: $replyTo, withdrawnAt: $withdrawnAt)';
}


}

/// @nodoc
abstract mixin class _$CommentCopyWith<$Res> implements $CommentCopyWith<$Res> {
  factory _$CommentCopyWith(_Comment value, $Res Function(_Comment) _then) = __$CommentCopyWithImpl;
@override @useResult
$Res call({
@CommentIdConverter() CommentId id,@JsonKey(name: 'short_id') String shortId,@JsonKey(name: 'task_id')@TaskIdConverter() TaskId taskId,@JsonKey(name: 'body_md') String bodyMd, String author,@JsonKey(name: 'created_at')@UtcConverter() DateTime createdAt,@JsonKey(unknownEnumValue: CommentKind.unknown) CommentKind kind, List<String> options,@JsonKey(name: 'created_by') String? createdBy,@JsonKey(name: 'reply_to')@NullableCommentIdConverter() CommentId? replyTo,@JsonKey(name: 'withdrawn_at')@NullableUtcConverter() DateTime? withdrawnAt
});




}
/// @nodoc
class __$CommentCopyWithImpl<$Res>
    implements _$CommentCopyWith<$Res> {
  __$CommentCopyWithImpl(this._self, this._then);

  final _Comment _self;
  final $Res Function(_Comment) _then;

/// Create a copy of Comment
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? shortId = null,Object? taskId = null,Object? bodyMd = null,Object? author = null,Object? createdAt = null,Object? kind = null,Object? options = null,Object? createdBy = freezed,Object? replyTo = freezed,Object? withdrawnAt = freezed,}) {
  return _then(_Comment(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as CommentId,shortId: null == shortId ? _self.shortId : shortId // ignore: cast_nullable_to_non_nullable
as String,taskId: null == taskId ? _self.taskId : taskId // ignore: cast_nullable_to_non_nullable
as TaskId,bodyMd: null == bodyMd ? _self.bodyMd : bodyMd // ignore: cast_nullable_to_non_nullable
as String,author: null == author ? _self.author : author // ignore: cast_nullable_to_non_nullable
as String,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as DateTime,kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as CommentKind,options: null == options ? _self._options : options // ignore: cast_nullable_to_non_nullable
as List<String>,createdBy: freezed == createdBy ? _self.createdBy : createdBy // ignore: cast_nullable_to_non_nullable
as String?,replyTo: freezed == replyTo ? _self.replyTo : replyTo // ignore: cast_nullable_to_non_nullable
as CommentId?,withdrawnAt: freezed == withdrawnAt ? _self.withdrawnAt : withdrawnAt // ignore: cast_nullable_to_non_nullable
as DateTime?,
  ));
}


}

// dart format on
