// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'add_link.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$AddLink {

/// The text the link shows in place of its short reference (ADR 0104): `None` leaves it
/// as it is, `Some("")` removes it.
 String? get name;@JsonKey(name: 'new_remote') bool get newRemote; String? get service; String get url;
/// Create a copy of AddLink
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$AddLinkCopyWith<AddLink> get copyWith => _$AddLinkCopyWithImpl<AddLink>(this as AddLink, _$identity);

  /// Serializes this AddLink to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as AddLink;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is AddLink&&(identical(other.name, _this.name) || other.name == _this.name)&&(identical(other.newRemote, _this.newRemote) || other.newRemote == _this.newRemote)&&(identical(other.service, _this.service) || other.service == _this.service)&&(identical(other.url, _this.url) || other.url == _this.url));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as AddLink;
  return Object.hash(runtimeType,_this.name,_this.newRemote,_this.service,_this.url);
}

@override
String toString() {
  final _this = this as AddLink;
  return 'AddLink(name: ${_this.name}, newRemote: ${_this.newRemote}, service: ${_this.service}, url: ${_this.url})';
}


}

/// @nodoc
abstract mixin class $AddLinkCopyWith<$Res>  {
  factory $AddLinkCopyWith(AddLink value, $Res Function(AddLink) _then) = _$AddLinkCopyWithImpl;
@useResult
$Res call({
 String? name,@JsonKey(name: 'new_remote') bool newRemote, String? service, String url
});




}
/// @nodoc
class _$AddLinkCopyWithImpl<$Res>
    implements $AddLinkCopyWith<$Res> {
  _$AddLinkCopyWithImpl(this._self, this._then);

  final AddLink _self;
  final $Res Function(AddLink) _then;

/// Create a copy of AddLink
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? name = freezed,Object? newRemote = null,Object? service = freezed,Object? url = null,}) {
  return _then(AddLink(
name: freezed == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String?,newRemote: null == newRemote ? _self.newRemote : newRemote // ignore: cast_nullable_to_non_nullable
as bool,service: freezed == service ? _self.service : service // ignore: cast_nullable_to_non_nullable
as String?,url: null == url ? _self.url : url // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [AddLink].
extension AddLinkPatterns on AddLink {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _AddLink value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _AddLink() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _AddLink value)  $default,){
final _that = this;
switch (_that) {
case _AddLink():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _AddLink value)?  $default,){
final _that = this;
switch (_that) {
case _AddLink() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String? name, @JsonKey(name: 'new_remote')  bool newRemote,  String? service,  String url)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _AddLink() when $default != null:
return $default(_that.name,_that.newRemote,_that.service,_that.url);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String? name, @JsonKey(name: 'new_remote')  bool newRemote,  String? service,  String url)  $default,) {final _that = this;
switch (_that) {
case _AddLink():
return $default(_that.name,_that.newRemote,_that.service,_that.url);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String? name, @JsonKey(name: 'new_remote')  bool newRemote,  String? service,  String url)?  $default,) {final _that = this;
switch (_that) {
case _AddLink() when $default != null:
return $default(_that.name,_that.newRemote,_that.service,_that.url);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _AddLink implements AddLink {
  const _AddLink({this.name, @JsonKey(name: 'new_remote') this.newRemote = false, this.service, this.url = ''});
  factory _AddLink.fromJson(Map<String, dynamic> json) => _$AddLinkFromJson(json);

/// The text the link shows in place of its short reference (ADR 0104): `None` leaves it
/// as it is, `Some("")` removes it.
@override final  String? name;
@override@JsonKey(name: 'new_remote') final  bool newRemote;
@override final  String? service;
@override@JsonKey() final  String url;

/// Create a copy of AddLink
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$AddLinkCopyWith<_AddLink> get copyWith => __$AddLinkCopyWithImpl<_AddLink>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$AddLinkToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _AddLink&&(identical(other.name, name) || other.name == name)&&(identical(other.newRemote, newRemote) || other.newRemote == newRemote)&&(identical(other.service, service) || other.service == service)&&(identical(other.url, url) || other.url == url));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,name,newRemote,service,url);
}

@override
String toString() {
    return 'AddLink(name: $name, newRemote: $newRemote, service: $service, url: $url)';
}


}

/// @nodoc
abstract mixin class _$AddLinkCopyWith<$Res> implements $AddLinkCopyWith<$Res> {
  factory _$AddLinkCopyWith(_AddLink value, $Res Function(_AddLink) _then) = __$AddLinkCopyWithImpl;
@override @useResult
$Res call({
 String? name,@JsonKey(name: 'new_remote') bool newRemote, String? service, String url
});




}
/// @nodoc
class __$AddLinkCopyWithImpl<$Res>
    implements _$AddLinkCopyWith<$Res> {
  __$AddLinkCopyWithImpl(this._self, this._then);

  final _AddLink _self;
  final $Res Function(_AddLink) _then;

/// Create a copy of AddLink
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? name = freezed,Object? newRemote = null,Object? service = freezed,Object? url = null,}) {
  return _then(_AddLink(
name: freezed == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String?,newRemote: null == newRemote ? _self.newRemote : newRemote // ignore: cast_nullable_to_non_nullable
as bool,service: freezed == service ? _self.service : service // ignore: cast_nullable_to_non_nullable
as String?,url: null == url ? _self.url : url // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
