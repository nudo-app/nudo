// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'task_link.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$TaskLink {

@LinkIdConverter() LinkId get id;@JsonKey(name: 'short_id') String get shortId; String get source;@JsonKey(unknownEnumValue: LinkKind.unknown) LinkKind get kind;@JsonKey(name: 'remote_id') String get remoteId; String get url; String get title;@JsonKey(unknownEnumValue: LinkState.unknown) LinkState get state; String get name;
/// Create a copy of TaskLink
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TaskLinkCopyWith<TaskLink> get copyWith => _$TaskLinkCopyWithImpl<TaskLink>(this as TaskLink, _$identity);

  /// Serializes this TaskLink to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as TaskLink;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is TaskLink&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.shortId, _this.shortId) || other.shortId == _this.shortId)&&(identical(other.source, _this.source) || other.source == _this.source)&&(identical(other.kind, _this.kind) || other.kind == _this.kind)&&(identical(other.remoteId, _this.remoteId) || other.remoteId == _this.remoteId)&&(identical(other.url, _this.url) || other.url == _this.url)&&(identical(other.title, _this.title) || other.title == _this.title)&&(identical(other.state, _this.state) || other.state == _this.state)&&(identical(other.name, _this.name) || other.name == _this.name));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as TaskLink;
  return Object.hash(runtimeType,_this.id,_this.shortId,_this.source,_this.kind,_this.remoteId,_this.url,_this.title,_this.state,_this.name);
}

@override
String toString() {
  final _this = this as TaskLink;
  return 'TaskLink(id: ${_this.id}, shortId: ${_this.shortId}, source: ${_this.source}, kind: ${_this.kind}, remoteId: ${_this.remoteId}, url: ${_this.url}, title: ${_this.title}, state: ${_this.state}, name: ${_this.name})';
}


}

/// @nodoc
abstract mixin class $TaskLinkCopyWith<$Res>  {
  factory $TaskLinkCopyWith(TaskLink value, $Res Function(TaskLink) _then) = _$TaskLinkCopyWithImpl;
@useResult
$Res call({
@LinkIdConverter() LinkId id,@JsonKey(name: 'short_id') String shortId, String source,@JsonKey(unknownEnumValue: LinkKind.unknown) LinkKind kind,@JsonKey(name: 'remote_id') String remoteId, String url, String title,@JsonKey(unknownEnumValue: LinkState.unknown) LinkState state, String name
});




}
/// @nodoc
class _$TaskLinkCopyWithImpl<$Res>
    implements $TaskLinkCopyWith<$Res> {
  _$TaskLinkCopyWithImpl(this._self, this._then);

  final TaskLink _self;
  final $Res Function(TaskLink) _then;

/// Create a copy of TaskLink
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? shortId = null,Object? source = null,Object? kind = null,Object? remoteId = null,Object? url = null,Object? title = null,Object? state = null,Object? name = null,}) {
  return _then(TaskLink(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as LinkId,shortId: null == shortId ? _self.shortId : shortId // ignore: cast_nullable_to_non_nullable
as String,source: null == source ? _self.source : source // ignore: cast_nullable_to_non_nullable
as String,kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as LinkKind,remoteId: null == remoteId ? _self.remoteId : remoteId // ignore: cast_nullable_to_non_nullable
as String,url: null == url ? _self.url : url // ignore: cast_nullable_to_non_nullable
as String,title: null == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String,state: null == state ? _self.state : state // ignore: cast_nullable_to_non_nullable
as LinkState,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [TaskLink].
extension TaskLinkPatterns on TaskLink {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _TaskLink value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _TaskLink() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _TaskLink value)  $default,){
final _that = this;
switch (_that) {
case _TaskLink():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _TaskLink value)?  $default,){
final _that = this;
switch (_that) {
case _TaskLink() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@LinkIdConverter()  LinkId id, @JsonKey(name: 'short_id')  String shortId,  String source, @JsonKey(unknownEnumValue: LinkKind.unknown)  LinkKind kind, @JsonKey(name: 'remote_id')  String remoteId,  String url,  String title, @JsonKey(unknownEnumValue: LinkState.unknown)  LinkState state,  String name)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _TaskLink() when $default != null:
return $default(_that.id,_that.shortId,_that.source,_that.kind,_that.remoteId,_that.url,_that.title,_that.state,_that.name);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@LinkIdConverter()  LinkId id, @JsonKey(name: 'short_id')  String shortId,  String source, @JsonKey(unknownEnumValue: LinkKind.unknown)  LinkKind kind, @JsonKey(name: 'remote_id')  String remoteId,  String url,  String title, @JsonKey(unknownEnumValue: LinkState.unknown)  LinkState state,  String name)  $default,) {final _that = this;
switch (_that) {
case _TaskLink():
return $default(_that.id,_that.shortId,_that.source,_that.kind,_that.remoteId,_that.url,_that.title,_that.state,_that.name);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@LinkIdConverter()  LinkId id, @JsonKey(name: 'short_id')  String shortId,  String source, @JsonKey(unknownEnumValue: LinkKind.unknown)  LinkKind kind, @JsonKey(name: 'remote_id')  String remoteId,  String url,  String title, @JsonKey(unknownEnumValue: LinkState.unknown)  LinkState state,  String name)?  $default,) {final _that = this;
switch (_that) {
case _TaskLink() when $default != null:
return $default(_that.id,_that.shortId,_that.source,_that.kind,_that.remoteId,_that.url,_that.title,_that.state,_that.name);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _TaskLink implements TaskLink {
  const _TaskLink({@LinkIdConverter() required this.id, @JsonKey(name: 'short_id') required this.shortId, required this.source, @JsonKey(unknownEnumValue: LinkKind.unknown) required this.kind, @JsonKey(name: 'remote_id') required this.remoteId, required this.url, required this.title, @JsonKey(unknownEnumValue: LinkState.unknown) required this.state, required this.name});
  factory _TaskLink.fromJson(Map<String, dynamic> json) => _$TaskLinkFromJson(json);

@override@LinkIdConverter() final  LinkId id;
@override@JsonKey(name: 'short_id') final  String shortId;
@override final  String source;
@override@JsonKey(unknownEnumValue: LinkKind.unknown) final  LinkKind kind;
@override@JsonKey(name: 'remote_id') final  String remoteId;
@override final  String url;
@override final  String title;
@override@JsonKey(unknownEnumValue: LinkState.unknown) final  LinkState state;
@override final  String name;

/// Create a copy of TaskLink
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$TaskLinkCopyWith<_TaskLink> get copyWith => __$TaskLinkCopyWithImpl<_TaskLink>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$TaskLinkToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _TaskLink&&(identical(other.id, id) || other.id == id)&&(identical(other.shortId, shortId) || other.shortId == shortId)&&(identical(other.source, source) || other.source == source)&&(identical(other.kind, kind) || other.kind == kind)&&(identical(other.remoteId, remoteId) || other.remoteId == remoteId)&&(identical(other.url, url) || other.url == url)&&(identical(other.title, title) || other.title == title)&&(identical(other.state, state) || other.state == state)&&(identical(other.name, name) || other.name == name));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,shortId,source,kind,remoteId,url,title,state,name);
}

@override
String toString() {
    return 'TaskLink(id: $id, shortId: $shortId, source: $source, kind: $kind, remoteId: $remoteId, url: $url, title: $title, state: $state, name: $name)';
}


}

/// @nodoc
abstract mixin class _$TaskLinkCopyWith<$Res> implements $TaskLinkCopyWith<$Res> {
  factory _$TaskLinkCopyWith(_TaskLink value, $Res Function(_TaskLink) _then) = __$TaskLinkCopyWithImpl;
@override @useResult
$Res call({
@LinkIdConverter() LinkId id,@JsonKey(name: 'short_id') String shortId, String source,@JsonKey(unknownEnumValue: LinkKind.unknown) LinkKind kind,@JsonKey(name: 'remote_id') String remoteId, String url, String title,@JsonKey(unknownEnumValue: LinkState.unknown) LinkState state, String name
});




}
/// @nodoc
class __$TaskLinkCopyWithImpl<$Res>
    implements _$TaskLinkCopyWith<$Res> {
  __$TaskLinkCopyWithImpl(this._self, this._then);

  final _TaskLink _self;
  final $Res Function(_TaskLink) _then;

/// Create a copy of TaskLink
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? shortId = null,Object? source = null,Object? kind = null,Object? remoteId = null,Object? url = null,Object? title = null,Object? state = null,Object? name = null,}) {
  return _then(_TaskLink(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as LinkId,shortId: null == shortId ? _self.shortId : shortId // ignore: cast_nullable_to_non_nullable
as String,source: null == source ? _self.source : source // ignore: cast_nullable_to_non_nullable
as String,kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as LinkKind,remoteId: null == remoteId ? _self.remoteId : remoteId // ignore: cast_nullable_to_non_nullable
as String,url: null == url ? _self.url : url // ignore: cast_nullable_to_non_nullable
as String,title: null == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String,state: null == state ? _self.state : state // ignore: cast_nullable_to_non_nullable
as LinkState,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
