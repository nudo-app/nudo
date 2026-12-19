// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'event_envelope.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$EventEnvelope {

 Event get event; String? get cursor; String? get sessionId;
/// Create a copy of EventEnvelope
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$EventEnvelopeCopyWith<EventEnvelope> get copyWith => _$EventEnvelopeCopyWithImpl<EventEnvelope>(this as EventEnvelope, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as EventEnvelope;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is EventEnvelope&&(identical(other.event, _this.event) || other.event == _this.event)&&(identical(other.cursor, _this.cursor) || other.cursor == _this.cursor)&&(identical(other.sessionId, _this.sessionId) || other.sessionId == _this.sessionId));
}


@override
int get hashCode {
  final _this = this as EventEnvelope;
  return Object.hash(runtimeType,_this.event,_this.cursor,_this.sessionId);
}

@override
String toString() {
  final _this = this as EventEnvelope;
  return 'EventEnvelope(event: ${_this.event}, cursor: ${_this.cursor}, sessionId: ${_this.sessionId})';
}


}

/// @nodoc
abstract mixin class $EventEnvelopeCopyWith<$Res>  {
  factory $EventEnvelopeCopyWith(EventEnvelope value, $Res Function(EventEnvelope) _then) = _$EventEnvelopeCopyWithImpl;
@useResult
$Res call({
 Event event, String? cursor, String? sessionId
});


$EventCopyWith<$Res> get event;

}
/// @nodoc
class _$EventEnvelopeCopyWithImpl<$Res>
    implements $EventEnvelopeCopyWith<$Res> {
  _$EventEnvelopeCopyWithImpl(this._self, this._then);

  final EventEnvelope _self;
  final $Res Function(EventEnvelope) _then;

/// Create a copy of EventEnvelope
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? event = null,Object? cursor = freezed,Object? sessionId = freezed,}) {
  return _then(EventEnvelope(
event: null == event ? _self.event : event // ignore: cast_nullable_to_non_nullable
as Event,cursor: freezed == cursor ? _self.cursor : cursor // ignore: cast_nullable_to_non_nullable
as String?,sessionId: freezed == sessionId ? _self.sessionId : sessionId // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}
/// Create a copy of EventEnvelope
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$EventCopyWith<$Res> get event {
  
  return $EventCopyWith<$Res>(_self.event, (value) {
    return _then(_self.copyWith(event: value));
  });
}
}


/// Adds pattern-matching-related methods to [EventEnvelope].
extension EventEnvelopePatterns on EventEnvelope {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _EventEnvelope value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _EventEnvelope() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _EventEnvelope value)  $default,){
final _that = this;
switch (_that) {
case _EventEnvelope():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _EventEnvelope value)?  $default,){
final _that = this;
switch (_that) {
case _EventEnvelope() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( Event event,  String? cursor,  String? sessionId)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _EventEnvelope() when $default != null:
return $default(_that.event,_that.cursor,_that.sessionId);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( Event event,  String? cursor,  String? sessionId)  $default,) {final _that = this;
switch (_that) {
case _EventEnvelope():
return $default(_that.event,_that.cursor,_that.sessionId);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( Event event,  String? cursor,  String? sessionId)?  $default,) {final _that = this;
switch (_that) {
case _EventEnvelope() when $default != null:
return $default(_that.event,_that.cursor,_that.sessionId);case _:
  return null;

}
}

}

/// @nodoc


class _EventEnvelope extends EventEnvelope {
  const _EventEnvelope({required this.event, this.cursor, this.sessionId}): super._();
  

@override final  Event event;
@override final  String? cursor;
@override final  String? sessionId;

/// Create a copy of EventEnvelope
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$EventEnvelopeCopyWith<_EventEnvelope> get copyWith => __$EventEnvelopeCopyWithImpl<_EventEnvelope>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _EventEnvelope&&(identical(other.event, event) || other.event == event)&&(identical(other.cursor, cursor) || other.cursor == cursor)&&(identical(other.sessionId, sessionId) || other.sessionId == sessionId));
}


@override
int get hashCode {
    return Object.hash(runtimeType,event,cursor,sessionId);
}

@override
String toString() {
    return 'EventEnvelope(event: $event, cursor: $cursor, sessionId: $sessionId)';
}


}

/// @nodoc
abstract mixin class _$EventEnvelopeCopyWith<$Res> implements $EventEnvelopeCopyWith<$Res> {
  factory _$EventEnvelopeCopyWith(_EventEnvelope value, $Res Function(_EventEnvelope) _then) = __$EventEnvelopeCopyWithImpl;
@override @useResult
$Res call({
 Event event, String? cursor, String? sessionId
});


@override $EventCopyWith<$Res> get event;

}
/// @nodoc
class __$EventEnvelopeCopyWithImpl<$Res>
    implements _$EventEnvelopeCopyWith<$Res> {
  __$EventEnvelopeCopyWithImpl(this._self, this._then);

  final _EventEnvelope _self;
  final $Res Function(_EventEnvelope) _then;

/// Create a copy of EventEnvelope
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? event = null,Object? cursor = freezed,Object? sessionId = freezed,}) {
  return _then(_EventEnvelope(
event: null == event ? _self.event : event // ignore: cast_nullable_to_non_nullable
as Event,cursor: freezed == cursor ? _self.cursor : cursor // ignore: cast_nullable_to_non_nullable
as String?,sessionId: freezed == sessionId ? _self.sessionId : sessionId // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

/// Create a copy of EventEnvelope
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$EventCopyWith<$Res> get event {
  
  return $EventCopyWith<$Res>(_self.event, (value) {
    return _then(_self.copyWith(event: value));
  });
}
}

// dart format on
