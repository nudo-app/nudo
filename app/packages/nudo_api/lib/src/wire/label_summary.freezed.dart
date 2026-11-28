// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'label_summary.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$LabelSummary {

@LabelIdConverter() LabelId get id;@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId get projectId; String get name; String get color;@JsonKey(name: 'open_tasks') int get openTasks;/// Empty when it has none.
 String get description;
/// Create a copy of LabelSummary
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LabelSummaryCopyWith<LabelSummary> get copyWith => _$LabelSummaryCopyWithImpl<LabelSummary>(this as LabelSummary, _$identity);

  /// Serializes this LabelSummary to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as LabelSummary;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is LabelSummary&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.projectId, _this.projectId) || other.projectId == _this.projectId)&&(identical(other.name, _this.name) || other.name == _this.name)&&(identical(other.color, _this.color) || other.color == _this.color)&&(identical(other.openTasks, _this.openTasks) || other.openTasks == _this.openTasks)&&(identical(other.description, _this.description) || other.description == _this.description));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as LabelSummary;
  return Object.hash(runtimeType,_this.id,_this.projectId,_this.name,_this.color,_this.openTasks,_this.description);
}

@override
String toString() {
  final _this = this as LabelSummary;
  return 'LabelSummary(id: ${_this.id}, projectId: ${_this.projectId}, name: ${_this.name}, color: ${_this.color}, openTasks: ${_this.openTasks}, description: ${_this.description})';
}


}

/// @nodoc
abstract mixin class $LabelSummaryCopyWith<$Res>  {
  factory $LabelSummaryCopyWith(LabelSummary value, $Res Function(LabelSummary) _then) = _$LabelSummaryCopyWithImpl;
@useResult
$Res call({
@LabelIdConverter() LabelId id,@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId, String name, String color,@JsonKey(name: 'open_tasks') int openTasks, String description
});




}
/// @nodoc
class _$LabelSummaryCopyWithImpl<$Res>
    implements $LabelSummaryCopyWith<$Res> {
  _$LabelSummaryCopyWithImpl(this._self, this._then);

  final LabelSummary _self;
  final $Res Function(LabelSummary) _then;

/// Create a copy of LabelSummary
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? projectId = null,Object? name = null,Object? color = null,Object? openTasks = null,Object? description = null,}) {
  return _then(LabelSummary(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as LabelId,projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,color: null == color ? _self.color : color // ignore: cast_nullable_to_non_nullable
as String,openTasks: null == openTasks ? _self.openTasks : openTasks // ignore: cast_nullable_to_non_nullable
as int,description: null == description ? _self.description : description // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [LabelSummary].
extension LabelSummaryPatterns on LabelSummary {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _LabelSummary value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _LabelSummary() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _LabelSummary value)  $default,){
final _that = this;
switch (_that) {
case _LabelSummary():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _LabelSummary value)?  $default,){
final _that = this;
switch (_that) {
case _LabelSummary() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@LabelIdConverter()  LabelId id, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String name,  String color, @JsonKey(name: 'open_tasks')  int openTasks,  String description)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _LabelSummary() when $default != null:
return $default(_that.id,_that.projectId,_that.name,_that.color,_that.openTasks,_that.description);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@LabelIdConverter()  LabelId id, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String name,  String color, @JsonKey(name: 'open_tasks')  int openTasks,  String description)  $default,) {final _that = this;
switch (_that) {
case _LabelSummary():
return $default(_that.id,_that.projectId,_that.name,_that.color,_that.openTasks,_that.description);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@LabelIdConverter()  LabelId id, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String name,  String color, @JsonKey(name: 'open_tasks')  int openTasks,  String description)?  $default,) {final _that = this;
switch (_that) {
case _LabelSummary() when $default != null:
return $default(_that.id,_that.projectId,_that.name,_that.color,_that.openTasks,_that.description);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _LabelSummary implements LabelSummary {
  const _LabelSummary({@LabelIdConverter() required this.id, @JsonKey(name: 'project_id')@ProjectIdConverter() required this.projectId, required this.name, required this.color, @JsonKey(name: 'open_tasks') required this.openTasks, this.description = ''});
  factory _LabelSummary.fromJson(Map<String, dynamic> json) => _$LabelSummaryFromJson(json);

@override@LabelIdConverter() final  LabelId id;
@override@JsonKey(name: 'project_id')@ProjectIdConverter() final  ProjectId projectId;
@override final  String name;
@override final  String color;
@override@JsonKey(name: 'open_tasks') final  int openTasks;
/// Empty when it has none.
@override@JsonKey() final  String description;

/// Create a copy of LabelSummary
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$LabelSummaryCopyWith<_LabelSummary> get copyWith => __$LabelSummaryCopyWithImpl<_LabelSummary>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$LabelSummaryToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _LabelSummary&&(identical(other.id, id) || other.id == id)&&(identical(other.projectId, projectId) || other.projectId == projectId)&&(identical(other.name, name) || other.name == name)&&(identical(other.color, color) || other.color == color)&&(identical(other.openTasks, openTasks) || other.openTasks == openTasks)&&(identical(other.description, description) || other.description == description));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,projectId,name,color,openTasks,description);
}

@override
String toString() {
    return 'LabelSummary(id: $id, projectId: $projectId, name: $name, color: $color, openTasks: $openTasks, description: $description)';
}


}

/// @nodoc
abstract mixin class _$LabelSummaryCopyWith<$Res> implements $LabelSummaryCopyWith<$Res> {
  factory _$LabelSummaryCopyWith(_LabelSummary value, $Res Function(_LabelSummary) _then) = __$LabelSummaryCopyWithImpl;
@override @useResult
$Res call({
@LabelIdConverter() LabelId id,@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId, String name, String color,@JsonKey(name: 'open_tasks') int openTasks, String description
});




}
/// @nodoc
class __$LabelSummaryCopyWithImpl<$Res>
    implements _$LabelSummaryCopyWith<$Res> {
  __$LabelSummaryCopyWithImpl(this._self, this._then);

  final _LabelSummary _self;
  final $Res Function(_LabelSummary) _then;

/// Create a copy of LabelSummary
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? projectId = null,Object? name = null,Object? color = null,Object? openTasks = null,Object? description = null,}) {
  return _then(_LabelSummary(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as LabelId,projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,name: null == name ? _self.name : name // ignore: cast_nullable_to_non_nullable
as String,color: null == color ? _self.color : color // ignore: cast_nullable_to_non_nullable
as String,openTasks: null == openTasks ? _self.openTasks : openTasks // ignore: cast_nullable_to_non_nullable
as int,description: null == description ? _self.description : description // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
