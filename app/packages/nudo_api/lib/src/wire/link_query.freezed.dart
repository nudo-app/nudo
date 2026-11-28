// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'link_query.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$LinkQuery {

 String get url; String? get service;
/// Create a copy of LinkQuery
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LinkQueryCopyWith<LinkQuery> get copyWith => _$LinkQueryCopyWithImpl<LinkQuery>(this as LinkQuery, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as LinkQuery;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is LinkQuery&&(identical(other.url, _this.url) || other.url == _this.url)&&(identical(other.service, _this.service) || other.service == _this.service));
}


@override
int get hashCode {
  final _this = this as LinkQuery;
  return Object.hash(runtimeType,_this.url,_this.service);
}

@override
String toString() {
  final _this = this as LinkQuery;
  return 'LinkQuery(url: ${_this.url}, service: ${_this.service})';
}


}

/// @nodoc
abstract mixin class $LinkQueryCopyWith<$Res>  {
  factory $LinkQueryCopyWith(LinkQuery value, $Res Function(LinkQuery) _then) = _$LinkQueryCopyWithImpl;
@useResult
$Res call({
 String url, String? service
});




}
/// @nodoc
class _$LinkQueryCopyWithImpl<$Res>
    implements $LinkQueryCopyWith<$Res> {
  _$LinkQueryCopyWithImpl(this._self, this._then);

  final LinkQuery _self;
  final $Res Function(LinkQuery) _then;

/// Create a copy of LinkQuery
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? url = null,Object? service = freezed,}) {
  return _then(LinkQuery(
url: null == url ? _self.url : url // ignore: cast_nullable_to_non_nullable
as String,service: freezed == service ? _self.service : service // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

}


/// Adds pattern-matching-related methods to [LinkQuery].
extension LinkQueryPatterns on LinkQuery {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _LinkQuery value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _LinkQuery() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _LinkQuery value)  $default,){
final _that = this;
switch (_that) {
case _LinkQuery():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _LinkQuery value)?  $default,){
final _that = this;
switch (_that) {
case _LinkQuery() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String url,  String? service)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _LinkQuery() when $default != null:
return $default(_that.url,_that.service);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String url,  String? service)  $default,) {final _that = this;
switch (_that) {
case _LinkQuery():
return $default(_that.url,_that.service);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String url,  String? service)?  $default,) {final _that = this;
switch (_that) {
case _LinkQuery() when $default != null:
return $default(_that.url,_that.service);case _:
  return null;

}
}

}

/// @nodoc


class _LinkQuery extends LinkQuery {
  const _LinkQuery({required this.url, this.service}): super._();
  

@override final  String url;
@override final  String? service;

/// Create a copy of LinkQuery
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$LinkQueryCopyWith<_LinkQuery> get copyWith => __$LinkQueryCopyWithImpl<_LinkQuery>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _LinkQuery&&(identical(other.url, url) || other.url == url)&&(identical(other.service, service) || other.service == service));
}


@override
int get hashCode {
    return Object.hash(runtimeType,url,service);
}

@override
String toString() {
    return 'LinkQuery(url: $url, service: $service)';
}


}

/// @nodoc
abstract mixin class _$LinkQueryCopyWith<$Res> implements $LinkQueryCopyWith<$Res> {
  factory _$LinkQueryCopyWith(_LinkQuery value, $Res Function(_LinkQuery) _then) = __$LinkQueryCopyWithImpl;
@override @useResult
$Res call({
 String url, String? service
});




}
/// @nodoc
class __$LinkQueryCopyWithImpl<$Res>
    implements _$LinkQueryCopyWith<$Res> {
  __$LinkQueryCopyWithImpl(this._self, this._then);

  final _LinkQuery _self;
  final $Res Function(_LinkQuery) _then;

/// Create a copy of LinkQuery
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? url = null,Object? service = freezed,}) {
  return _then(_LinkQuery(
url: null == url ? _self.url : url // ignore: cast_nullable_to_non_nullable
as String,service: freezed == service ? _self.service : service // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

// dart format on
