// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'search_hit.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$SearchHit {

@TaskIdConverter() TaskId get id;@JsonKey(name: 'short_id') String get shortId;@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId get projectId; String get title;@JsonKey(name: 'notes_md') String get notesMd;/// [`notes_hash`] of `notes_md`, for `TaskPatch::if_notes_hash`; deserializing ignores it.
@JsonKey(name: 'notes_hash') String get notesHash; double get position;@JsonKey(name: 'created_at')@UtcConverter() DateTime get createdAt;@JsonKey(name: 'updated_at')@UtcConverter() DateTime get updatedAt; List<Label> get labels; List<Comment> get comments; List<TaskLink> get links;@JsonKey(name: 'depends_on') List<TaskRef> get dependsOn; List<TaskRef> get blocks; bool get blocked;@JsonKey(name: 'completed_at')@NullableUtcConverter() DateTime? get completedAt;@JsonKey(name: 'completed_by') String? get completedBy;@JsonKey(name: 'completed_from') String? get completedFrom;@JsonKey(name: 'created_by') String? get createdBy;@JsonKey(name: 'deleted_at')@NullableUtcConverter() DateTime? get deletedAt;@JsonKey(name: 'due_date') LocalDate? get dueDate;@JsonKey(name: 'due_time') LocalTime? get dueTime;@JsonKey(name: 'parent_id')@NullableTaskIdConverter() TaskId? get parentId;/// A one-line excerpt of the notes with the matched words in `**bold**`, as in
/// Markdown. The notes' own emphasis is removed, so `**` only ever marks a match.
/// `None` when the notes don't match.
 String? get snippet; String? get stage;@JsonKey(name: 'stage_entered_at')@NullableUtcConverter() DateTime? get stageEnteredAt;
/// Create a copy of SearchHit
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$SearchHitCopyWith<SearchHit> get copyWith => _$SearchHitCopyWithImpl<SearchHit>(this as SearchHit, _$identity);

  /// Serializes this SearchHit to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as SearchHit;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is SearchHit&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.shortId, _this.shortId) || other.shortId == _this.shortId)&&(identical(other.projectId, _this.projectId) || other.projectId == _this.projectId)&&(identical(other.title, _this.title) || other.title == _this.title)&&(identical(other.notesMd, _this.notesMd) || other.notesMd == _this.notesMd)&&(identical(other.notesHash, _this.notesHash) || other.notesHash == _this.notesHash)&&(identical(other.position, _this.position) || other.position == _this.position)&&(identical(other.createdAt, _this.createdAt) || other.createdAt == _this.createdAt)&&(identical(other.updatedAt, _this.updatedAt) || other.updatedAt == _this.updatedAt)&&const DeepCollectionEquality().equals(other.labels, _this.labels)&&const DeepCollectionEquality().equals(other.comments, _this.comments)&&const DeepCollectionEquality().equals(other.links, _this.links)&&const DeepCollectionEquality().equals(other.dependsOn, _this.dependsOn)&&const DeepCollectionEquality().equals(other.blocks, _this.blocks)&&(identical(other.blocked, _this.blocked) || other.blocked == _this.blocked)&&(identical(other.completedAt, _this.completedAt) || other.completedAt == _this.completedAt)&&(identical(other.completedBy, _this.completedBy) || other.completedBy == _this.completedBy)&&(identical(other.completedFrom, _this.completedFrom) || other.completedFrom == _this.completedFrom)&&(identical(other.createdBy, _this.createdBy) || other.createdBy == _this.createdBy)&&(identical(other.deletedAt, _this.deletedAt) || other.deletedAt == _this.deletedAt)&&(identical(other.dueDate, _this.dueDate) || other.dueDate == _this.dueDate)&&(identical(other.dueTime, _this.dueTime) || other.dueTime == _this.dueTime)&&(identical(other.parentId, _this.parentId) || other.parentId == _this.parentId)&&(identical(other.snippet, _this.snippet) || other.snippet == _this.snippet)&&(identical(other.stage, _this.stage) || other.stage == _this.stage)&&(identical(other.stageEnteredAt, _this.stageEnteredAt) || other.stageEnteredAt == _this.stageEnteredAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as SearchHit;
  return Object.hashAll([runtimeType,_this.id,_this.shortId,_this.projectId,_this.title,_this.notesMd,_this.notesHash,_this.position,_this.createdAt,_this.updatedAt,const DeepCollectionEquality().hash(_this.labels),const DeepCollectionEquality().hash(_this.comments),const DeepCollectionEquality().hash(_this.links),const DeepCollectionEquality().hash(_this.dependsOn),const DeepCollectionEquality().hash(_this.blocks),_this.blocked,_this.completedAt,_this.completedBy,_this.completedFrom,_this.createdBy,_this.deletedAt,_this.dueDate,_this.dueTime,_this.parentId,_this.snippet,_this.stage,_this.stageEnteredAt]);
}

@override
String toString() {
  final _this = this as SearchHit;
  return 'SearchHit(id: ${_this.id}, shortId: ${_this.shortId}, projectId: ${_this.projectId}, title: ${_this.title}, notesMd: ${_this.notesMd}, notesHash: ${_this.notesHash}, position: ${_this.position}, createdAt: ${_this.createdAt}, updatedAt: ${_this.updatedAt}, labels: ${_this.labels}, comments: ${_this.comments}, links: ${_this.links}, dependsOn: ${_this.dependsOn}, blocks: ${_this.blocks}, blocked: ${_this.blocked}, completedAt: ${_this.completedAt}, completedBy: ${_this.completedBy}, completedFrom: ${_this.completedFrom}, createdBy: ${_this.createdBy}, deletedAt: ${_this.deletedAt}, dueDate: ${_this.dueDate}, dueTime: ${_this.dueTime}, parentId: ${_this.parentId}, snippet: ${_this.snippet}, stage: ${_this.stage}, stageEnteredAt: ${_this.stageEnteredAt})';
}


}

/// @nodoc
abstract mixin class $SearchHitCopyWith<$Res>  {
  factory $SearchHitCopyWith(SearchHit value, $Res Function(SearchHit) _then) = _$SearchHitCopyWithImpl;
@useResult
$Res call({
@TaskIdConverter() TaskId id,@JsonKey(name: 'short_id') String shortId,@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId, String title,@JsonKey(name: 'notes_md') String notesMd,@JsonKey(name: 'notes_hash') String notesHash, double position,@JsonKey(name: 'created_at')@UtcConverter() DateTime createdAt,@JsonKey(name: 'updated_at')@UtcConverter() DateTime updatedAt, List<Label> labels, List<Comment> comments, List<TaskLink> links,@JsonKey(name: 'depends_on') List<TaskRef> dependsOn, List<TaskRef> blocks, bool blocked,@JsonKey(name: 'completed_at')@NullableUtcConverter() DateTime? completedAt,@JsonKey(name: 'completed_by') String? completedBy,@JsonKey(name: 'completed_from') String? completedFrom,@JsonKey(name: 'created_by') String? createdBy,@JsonKey(name: 'deleted_at')@NullableUtcConverter() DateTime? deletedAt,@JsonKey(name: 'due_date') LocalDate? dueDate,@JsonKey(name: 'due_time') LocalTime? dueTime,@JsonKey(name: 'parent_id')@NullableTaskIdConverter() TaskId? parentId, String? snippet, String? stage,@JsonKey(name: 'stage_entered_at')@NullableUtcConverter() DateTime? stageEnteredAt
});




}
/// @nodoc
class _$SearchHitCopyWithImpl<$Res>
    implements $SearchHitCopyWith<$Res> {
  _$SearchHitCopyWithImpl(this._self, this._then);

  final SearchHit _self;
  final $Res Function(SearchHit) _then;

/// Create a copy of SearchHit
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? shortId = null,Object? projectId = null,Object? title = null,Object? notesMd = null,Object? notesHash = null,Object? position = null,Object? createdAt = null,Object? updatedAt = null,Object? labels = null,Object? comments = null,Object? links = null,Object? dependsOn = null,Object? blocks = null,Object? blocked = null,Object? completedAt = freezed,Object? completedBy = freezed,Object? completedFrom = freezed,Object? createdBy = freezed,Object? deletedAt = freezed,Object? dueDate = freezed,Object? dueTime = freezed,Object? parentId = freezed,Object? snippet = freezed,Object? stage = freezed,Object? stageEnteredAt = freezed,}) {
  return _then(SearchHit(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as TaskId,shortId: null == shortId ? _self.shortId : shortId // ignore: cast_nullable_to_non_nullable
as String,projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,title: null == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String,notesMd: null == notesMd ? _self.notesMd : notesMd // ignore: cast_nullable_to_non_nullable
as String,notesHash: null == notesHash ? _self.notesHash : notesHash // ignore: cast_nullable_to_non_nullable
as String,position: null == position ? _self.position : position // ignore: cast_nullable_to_non_nullable
as double,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as DateTime,updatedAt: null == updatedAt ? _self.updatedAt : updatedAt // ignore: cast_nullable_to_non_nullable
as DateTime,labels: null == labels ? _self.labels : labels // ignore: cast_nullable_to_non_nullable
as List<Label>,comments: null == comments ? _self.comments : comments // ignore: cast_nullable_to_non_nullable
as List<Comment>,links: null == links ? _self.links : links // ignore: cast_nullable_to_non_nullable
as List<TaskLink>,dependsOn: null == dependsOn ? _self.dependsOn : dependsOn // ignore: cast_nullable_to_non_nullable
as List<TaskRef>,blocks: null == blocks ? _self.blocks : blocks // ignore: cast_nullable_to_non_nullable
as List<TaskRef>,blocked: null == blocked ? _self.blocked : blocked // ignore: cast_nullable_to_non_nullable
as bool,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as DateTime?,completedBy: freezed == completedBy ? _self.completedBy : completedBy // ignore: cast_nullable_to_non_nullable
as String?,completedFrom: freezed == completedFrom ? _self.completedFrom : completedFrom // ignore: cast_nullable_to_non_nullable
as String?,createdBy: freezed == createdBy ? _self.createdBy : createdBy // ignore: cast_nullable_to_non_nullable
as String?,deletedAt: freezed == deletedAt ? _self.deletedAt : deletedAt // ignore: cast_nullable_to_non_nullable
as DateTime?,dueDate: freezed == dueDate ? _self.dueDate : dueDate // ignore: cast_nullable_to_non_nullable
as LocalDate?,dueTime: freezed == dueTime ? _self.dueTime : dueTime // ignore: cast_nullable_to_non_nullable
as LocalTime?,parentId: freezed == parentId ? _self.parentId : parentId // ignore: cast_nullable_to_non_nullable
as TaskId?,snippet: freezed == snippet ? _self.snippet : snippet // ignore: cast_nullable_to_non_nullable
as String?,stage: freezed == stage ? _self.stage : stage // ignore: cast_nullable_to_non_nullable
as String?,stageEnteredAt: freezed == stageEnteredAt ? _self.stageEnteredAt : stageEnteredAt // ignore: cast_nullable_to_non_nullable
as DateTime?,
  ));
}

}


/// Adds pattern-matching-related methods to [SearchHit].
extension SearchHitPatterns on SearchHit {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _SearchHit value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _SearchHit() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _SearchHit value)  $default,){
final _that = this;
switch (_that) {
case _SearchHit():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _SearchHit value)?  $default,){
final _that = this;
switch (_that) {
case _SearchHit() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@TaskIdConverter()  TaskId id, @JsonKey(name: 'short_id')  String shortId, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String title, @JsonKey(name: 'notes_md')  String notesMd, @JsonKey(name: 'notes_hash')  String notesHash,  double position, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(name: 'updated_at')@UtcConverter()  DateTime updatedAt,  List<Label> labels,  List<Comment> comments,  List<TaskLink> links, @JsonKey(name: 'depends_on')  List<TaskRef> dependsOn,  List<TaskRef> blocks,  bool blocked, @JsonKey(name: 'completed_at')@NullableUtcConverter()  DateTime? completedAt, @JsonKey(name: 'completed_by')  String? completedBy, @JsonKey(name: 'completed_from')  String? completedFrom, @JsonKey(name: 'created_by')  String? createdBy, @JsonKey(name: 'deleted_at')@NullableUtcConverter()  DateTime? deletedAt, @JsonKey(name: 'due_date')  LocalDate? dueDate, @JsonKey(name: 'due_time')  LocalTime? dueTime, @JsonKey(name: 'parent_id')@NullableTaskIdConverter()  TaskId? parentId,  String? snippet,  String? stage, @JsonKey(name: 'stage_entered_at')@NullableUtcConverter()  DateTime? stageEnteredAt)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _SearchHit() when $default != null:
return $default(_that.id,_that.shortId,_that.projectId,_that.title,_that.notesMd,_that.notesHash,_that.position,_that.createdAt,_that.updatedAt,_that.labels,_that.comments,_that.links,_that.dependsOn,_that.blocks,_that.blocked,_that.completedAt,_that.completedBy,_that.completedFrom,_that.createdBy,_that.deletedAt,_that.dueDate,_that.dueTime,_that.parentId,_that.snippet,_that.stage,_that.stageEnteredAt);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@TaskIdConverter()  TaskId id, @JsonKey(name: 'short_id')  String shortId, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String title, @JsonKey(name: 'notes_md')  String notesMd, @JsonKey(name: 'notes_hash')  String notesHash,  double position, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(name: 'updated_at')@UtcConverter()  DateTime updatedAt,  List<Label> labels,  List<Comment> comments,  List<TaskLink> links, @JsonKey(name: 'depends_on')  List<TaskRef> dependsOn,  List<TaskRef> blocks,  bool blocked, @JsonKey(name: 'completed_at')@NullableUtcConverter()  DateTime? completedAt, @JsonKey(name: 'completed_by')  String? completedBy, @JsonKey(name: 'completed_from')  String? completedFrom, @JsonKey(name: 'created_by')  String? createdBy, @JsonKey(name: 'deleted_at')@NullableUtcConverter()  DateTime? deletedAt, @JsonKey(name: 'due_date')  LocalDate? dueDate, @JsonKey(name: 'due_time')  LocalTime? dueTime, @JsonKey(name: 'parent_id')@NullableTaskIdConverter()  TaskId? parentId,  String? snippet,  String? stage, @JsonKey(name: 'stage_entered_at')@NullableUtcConverter()  DateTime? stageEnteredAt)  $default,) {final _that = this;
switch (_that) {
case _SearchHit():
return $default(_that.id,_that.shortId,_that.projectId,_that.title,_that.notesMd,_that.notesHash,_that.position,_that.createdAt,_that.updatedAt,_that.labels,_that.comments,_that.links,_that.dependsOn,_that.blocks,_that.blocked,_that.completedAt,_that.completedBy,_that.completedFrom,_that.createdBy,_that.deletedAt,_that.dueDate,_that.dueTime,_that.parentId,_that.snippet,_that.stage,_that.stageEnteredAt);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@TaskIdConverter()  TaskId id, @JsonKey(name: 'short_id')  String shortId, @JsonKey(name: 'project_id')@ProjectIdConverter()  ProjectId projectId,  String title, @JsonKey(name: 'notes_md')  String notesMd, @JsonKey(name: 'notes_hash')  String notesHash,  double position, @JsonKey(name: 'created_at')@UtcConverter()  DateTime createdAt, @JsonKey(name: 'updated_at')@UtcConverter()  DateTime updatedAt,  List<Label> labels,  List<Comment> comments,  List<TaskLink> links, @JsonKey(name: 'depends_on')  List<TaskRef> dependsOn,  List<TaskRef> blocks,  bool blocked, @JsonKey(name: 'completed_at')@NullableUtcConverter()  DateTime? completedAt, @JsonKey(name: 'completed_by')  String? completedBy, @JsonKey(name: 'completed_from')  String? completedFrom, @JsonKey(name: 'created_by')  String? createdBy, @JsonKey(name: 'deleted_at')@NullableUtcConverter()  DateTime? deletedAt, @JsonKey(name: 'due_date')  LocalDate? dueDate, @JsonKey(name: 'due_time')  LocalTime? dueTime, @JsonKey(name: 'parent_id')@NullableTaskIdConverter()  TaskId? parentId,  String? snippet,  String? stage, @JsonKey(name: 'stage_entered_at')@NullableUtcConverter()  DateTime? stageEnteredAt)?  $default,) {final _that = this;
switch (_that) {
case _SearchHit() when $default != null:
return $default(_that.id,_that.shortId,_that.projectId,_that.title,_that.notesMd,_that.notesHash,_that.position,_that.createdAt,_that.updatedAt,_that.labels,_that.comments,_that.links,_that.dependsOn,_that.blocks,_that.blocked,_that.completedAt,_that.completedBy,_that.completedFrom,_that.createdBy,_that.deletedAt,_that.dueDate,_that.dueTime,_that.parentId,_that.snippet,_that.stage,_that.stageEnteredAt);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _SearchHit implements SearchHit {
  const _SearchHit({@TaskIdConverter() required this.id, @JsonKey(name: 'short_id') required this.shortId, @JsonKey(name: 'project_id')@ProjectIdConverter() required this.projectId, required this.title, @JsonKey(name: 'notes_md') required this.notesMd, @JsonKey(name: 'notes_hash') required this.notesHash, required this.position, @JsonKey(name: 'created_at')@UtcConverter() required this.createdAt, @JsonKey(name: 'updated_at')@UtcConverter() required this.updatedAt, required  List<Label> labels, required  List<Comment> comments, required  List<TaskLink> links, @JsonKey(name: 'depends_on') required  List<TaskRef> dependsOn, required  List<TaskRef> blocks, required this.blocked, @JsonKey(name: 'completed_at')@NullableUtcConverter() this.completedAt, @JsonKey(name: 'completed_by') this.completedBy, @JsonKey(name: 'completed_from') this.completedFrom, @JsonKey(name: 'created_by') this.createdBy, @JsonKey(name: 'deleted_at')@NullableUtcConverter() this.deletedAt, @JsonKey(name: 'due_date') this.dueDate, @JsonKey(name: 'due_time') this.dueTime, @JsonKey(name: 'parent_id')@NullableTaskIdConverter() this.parentId, this.snippet, this.stage, @JsonKey(name: 'stage_entered_at')@NullableUtcConverter() this.stageEnteredAt}): _labels = labels,_comments = comments,_links = links,_dependsOn = dependsOn,_blocks = blocks;
  factory _SearchHit.fromJson(Map<String, dynamic> json) => _$SearchHitFromJson(json);

@override@TaskIdConverter() final  TaskId id;
@override@JsonKey(name: 'short_id') final  String shortId;
@override@JsonKey(name: 'project_id')@ProjectIdConverter() final  ProjectId projectId;
@override final  String title;
@override@JsonKey(name: 'notes_md') final  String notesMd;
/// [`notes_hash`] of `notes_md`, for `TaskPatch::if_notes_hash`; deserializing ignores it.
@override@JsonKey(name: 'notes_hash') final  String notesHash;
@override final  double position;
@override@JsonKey(name: 'created_at')@UtcConverter() final  DateTime createdAt;
@override@JsonKey(name: 'updated_at')@UtcConverter() final  DateTime updatedAt;
 final  List<Label> _labels;
@override List<Label> get labels {
  if (_labels is EqualUnmodifiableListView) return _labels;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_labels);
}

 final  List<Comment> _comments;
@override List<Comment> get comments {
  if (_comments is EqualUnmodifiableListView) return _comments;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_comments);
}

 final  List<TaskLink> _links;
@override List<TaskLink> get links {
  if (_links is EqualUnmodifiableListView) return _links;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_links);
}

 final  List<TaskRef> _dependsOn;
@override@JsonKey(name: 'depends_on') List<TaskRef> get dependsOn {
  if (_dependsOn is EqualUnmodifiableListView) return _dependsOn;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_dependsOn);
}

 final  List<TaskRef> _blocks;
@override List<TaskRef> get blocks {
  if (_blocks is EqualUnmodifiableListView) return _blocks;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_blocks);
}

@override final  bool blocked;
@override@JsonKey(name: 'completed_at')@NullableUtcConverter() final  DateTime? completedAt;
@override@JsonKey(name: 'completed_by') final  String? completedBy;
@override@JsonKey(name: 'completed_from') final  String? completedFrom;
@override@JsonKey(name: 'created_by') final  String? createdBy;
@override@JsonKey(name: 'deleted_at')@NullableUtcConverter() final  DateTime? deletedAt;
@override@JsonKey(name: 'due_date') final  LocalDate? dueDate;
@override@JsonKey(name: 'due_time') final  LocalTime? dueTime;
@override@JsonKey(name: 'parent_id')@NullableTaskIdConverter() final  TaskId? parentId;
/// A one-line excerpt of the notes with the matched words in `**bold**`, as in
/// Markdown. The notes' own emphasis is removed, so `**` only ever marks a match.
/// `None` when the notes don't match.
@override final  String? snippet;
@override final  String? stage;
@override@JsonKey(name: 'stage_entered_at')@NullableUtcConverter() final  DateTime? stageEnteredAt;

/// Create a copy of SearchHit
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$SearchHitCopyWith<_SearchHit> get copyWith => __$SearchHitCopyWithImpl<_SearchHit>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$SearchHitToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _SearchHit&&(identical(other.id, id) || other.id == id)&&(identical(other.shortId, shortId) || other.shortId == shortId)&&(identical(other.projectId, projectId) || other.projectId == projectId)&&(identical(other.title, title) || other.title == title)&&(identical(other.notesMd, notesMd) || other.notesMd == notesMd)&&(identical(other.notesHash, notesHash) || other.notesHash == notesHash)&&(identical(other.position, position) || other.position == position)&&(identical(other.createdAt, createdAt) || other.createdAt == createdAt)&&(identical(other.updatedAt, updatedAt) || other.updatedAt == updatedAt)&&const DeepCollectionEquality().equals(other.labels, _labels)&&const DeepCollectionEquality().equals(other.comments, _comments)&&const DeepCollectionEquality().equals(other.links, _links)&&const DeepCollectionEquality().equals(other.dependsOn, _dependsOn)&&const DeepCollectionEquality().equals(other.blocks, _blocks)&&(identical(other.blocked, blocked) || other.blocked == blocked)&&(identical(other.completedAt, completedAt) || other.completedAt == completedAt)&&(identical(other.completedBy, completedBy) || other.completedBy == completedBy)&&(identical(other.completedFrom, completedFrom) || other.completedFrom == completedFrom)&&(identical(other.createdBy, createdBy) || other.createdBy == createdBy)&&(identical(other.deletedAt, deletedAt) || other.deletedAt == deletedAt)&&(identical(other.dueDate, dueDate) || other.dueDate == dueDate)&&(identical(other.dueTime, dueTime) || other.dueTime == dueTime)&&(identical(other.parentId, parentId) || other.parentId == parentId)&&(identical(other.snippet, snippet) || other.snippet == snippet)&&(identical(other.stage, stage) || other.stage == stage)&&(identical(other.stageEnteredAt, stageEnteredAt) || other.stageEnteredAt == stageEnteredAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hashAll([runtimeType,id,shortId,projectId,title,notesMd,notesHash,position,createdAt,updatedAt,const DeepCollectionEquality().hash(_labels),const DeepCollectionEquality().hash(_comments),const DeepCollectionEquality().hash(_links),const DeepCollectionEquality().hash(_dependsOn),const DeepCollectionEquality().hash(_blocks),blocked,completedAt,completedBy,completedFrom,createdBy,deletedAt,dueDate,dueTime,parentId,snippet,stage,stageEnteredAt]);
}

@override
String toString() {
    return 'SearchHit(id: $id, shortId: $shortId, projectId: $projectId, title: $title, notesMd: $notesMd, notesHash: $notesHash, position: $position, createdAt: $createdAt, updatedAt: $updatedAt, labels: $labels, comments: $comments, links: $links, dependsOn: $dependsOn, blocks: $blocks, blocked: $blocked, completedAt: $completedAt, completedBy: $completedBy, completedFrom: $completedFrom, createdBy: $createdBy, deletedAt: $deletedAt, dueDate: $dueDate, dueTime: $dueTime, parentId: $parentId, snippet: $snippet, stage: $stage, stageEnteredAt: $stageEnteredAt)';
}


}

/// @nodoc
abstract mixin class _$SearchHitCopyWith<$Res> implements $SearchHitCopyWith<$Res> {
  factory _$SearchHitCopyWith(_SearchHit value, $Res Function(_SearchHit) _then) = __$SearchHitCopyWithImpl;
@override @useResult
$Res call({
@TaskIdConverter() TaskId id,@JsonKey(name: 'short_id') String shortId,@JsonKey(name: 'project_id')@ProjectIdConverter() ProjectId projectId, String title,@JsonKey(name: 'notes_md') String notesMd,@JsonKey(name: 'notes_hash') String notesHash, double position,@JsonKey(name: 'created_at')@UtcConverter() DateTime createdAt,@JsonKey(name: 'updated_at')@UtcConverter() DateTime updatedAt, List<Label> labels, List<Comment> comments, List<TaskLink> links,@JsonKey(name: 'depends_on') List<TaskRef> dependsOn, List<TaskRef> blocks, bool blocked,@JsonKey(name: 'completed_at')@NullableUtcConverter() DateTime? completedAt,@JsonKey(name: 'completed_by') String? completedBy,@JsonKey(name: 'completed_from') String? completedFrom,@JsonKey(name: 'created_by') String? createdBy,@JsonKey(name: 'deleted_at')@NullableUtcConverter() DateTime? deletedAt,@JsonKey(name: 'due_date') LocalDate? dueDate,@JsonKey(name: 'due_time') LocalTime? dueTime,@JsonKey(name: 'parent_id')@NullableTaskIdConverter() TaskId? parentId, String? snippet, String? stage,@JsonKey(name: 'stage_entered_at')@NullableUtcConverter() DateTime? stageEnteredAt
});




}
/// @nodoc
class __$SearchHitCopyWithImpl<$Res>
    implements _$SearchHitCopyWith<$Res> {
  __$SearchHitCopyWithImpl(this._self, this._then);

  final _SearchHit _self;
  final $Res Function(_SearchHit) _then;

/// Create a copy of SearchHit
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? shortId = null,Object? projectId = null,Object? title = null,Object? notesMd = null,Object? notesHash = null,Object? position = null,Object? createdAt = null,Object? updatedAt = null,Object? labels = null,Object? comments = null,Object? links = null,Object? dependsOn = null,Object? blocks = null,Object? blocked = null,Object? completedAt = freezed,Object? completedBy = freezed,Object? completedFrom = freezed,Object? createdBy = freezed,Object? deletedAt = freezed,Object? dueDate = freezed,Object? dueTime = freezed,Object? parentId = freezed,Object? snippet = freezed,Object? stage = freezed,Object? stageEnteredAt = freezed,}) {
  return _then(_SearchHit(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as TaskId,shortId: null == shortId ? _self.shortId : shortId // ignore: cast_nullable_to_non_nullable
as String,projectId: null == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId,title: null == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String,notesMd: null == notesMd ? _self.notesMd : notesMd // ignore: cast_nullable_to_non_nullable
as String,notesHash: null == notesHash ? _self.notesHash : notesHash // ignore: cast_nullable_to_non_nullable
as String,position: null == position ? _self.position : position // ignore: cast_nullable_to_non_nullable
as double,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as DateTime,updatedAt: null == updatedAt ? _self.updatedAt : updatedAt // ignore: cast_nullable_to_non_nullable
as DateTime,labels: null == labels ? _self._labels : labels // ignore: cast_nullable_to_non_nullable
as List<Label>,comments: null == comments ? _self._comments : comments // ignore: cast_nullable_to_non_nullable
as List<Comment>,links: null == links ? _self._links : links // ignore: cast_nullable_to_non_nullable
as List<TaskLink>,dependsOn: null == dependsOn ? _self._dependsOn : dependsOn // ignore: cast_nullable_to_non_nullable
as List<TaskRef>,blocks: null == blocks ? _self._blocks : blocks // ignore: cast_nullable_to_non_nullable
as List<TaskRef>,blocked: null == blocked ? _self.blocked : blocked // ignore: cast_nullable_to_non_nullable
as bool,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as DateTime?,completedBy: freezed == completedBy ? _self.completedBy : completedBy // ignore: cast_nullable_to_non_nullable
as String?,completedFrom: freezed == completedFrom ? _self.completedFrom : completedFrom // ignore: cast_nullable_to_non_nullable
as String?,createdBy: freezed == createdBy ? _self.createdBy : createdBy // ignore: cast_nullable_to_non_nullable
as String?,deletedAt: freezed == deletedAt ? _self.deletedAt : deletedAt // ignore: cast_nullable_to_non_nullable
as DateTime?,dueDate: freezed == dueDate ? _self.dueDate : dueDate // ignore: cast_nullable_to_non_nullable
as LocalDate?,dueTime: freezed == dueTime ? _self.dueTime : dueTime // ignore: cast_nullable_to_non_nullable
as LocalTime?,parentId: freezed == parentId ? _self.parentId : parentId // ignore: cast_nullable_to_non_nullable
as TaskId?,snippet: freezed == snippet ? _self.snippet : snippet // ignore: cast_nullable_to_non_nullable
as String?,stage: freezed == stage ? _self.stage : stage // ignore: cast_nullable_to_non_nullable
as String?,stageEnteredAt: freezed == stageEnteredAt ? _self.stageEnteredAt : stageEnteredAt // ignore: cast_nullable_to_non_nullable
as DateTime?,
  ));
}


}

// dart format on
