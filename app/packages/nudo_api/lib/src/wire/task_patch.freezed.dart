// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'task_patch.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$TaskPatch {

@JsonKey(name: 'add_labels') List<String> get addLabels;/// Who changes the notes, for their history (API level 15); ignored if the patch does not
/// change them. Trimmed, with the rules of a comment's author.
@JsonKey(includeIfNull: false) String? get author;/// This save goes on with the edit that wrote the notes being replaced, so they are not
/// kept as a version and one edit saved many times leaves a single one (API level 26).
/// Ignored without `notes_md` and `if_notes_hash`. Send it only once a save of this edit
/// has changed the notes (the `notes_hash` answered differs from the `if_notes_hash`
/// sent): until then no version keeps what was there. Start again without it after
/// taking as base notes the edit did not write, as after a `notes_changed` conflict.
@JsonKey(name: 'continues_edit') bool get continuesEdit;@JsonKey(name: 'due_date', includeFromJson: false, includeToJson: false) Patch<LocalDate> get dueDate;/// Absent leaves the time alone, even when `due_date` changes; `null` clears it
/// (ADR 0054). Clearing the date clears the time.
@JsonKey(name: 'due_time', includeFromJson: false, includeToJson: false) Patch<LocalTime> get dueTime;/// The [`notes_hash`] of the notes the client read: if the notes are not those any more,
/// the patch is refused with `notes_changed` and nothing is written (API level 14).
@JsonKey(name: 'if_notes_hash', includeIfNull: false) String? get ifNotesHash;/// Text for the end of the notes, as `notes_prepend` (API level 13).
@JsonKey(name: 'notes_append', includeIfNull: false) String? get notesAppend;@JsonKey(name: 'notes_md', includeIfNull: false) String? get notesMd;/// Text for the start of the notes, joined to them by a blank line in the same write
/// (API level 13). Refused together with `notes_md`; blank text changes nothing.
@JsonKey(name: 'notes_prepend', includeIfNull: false) String? get notesPrepend;@JsonKey(name: 'parent_id', includeFromJson: false, includeToJson: false) Patch<TaskId> get parentId;@JsonKey(name: 'project_id', includeIfNull: false)@NullableProjectIdConverter() ProjectId? get projectId;@JsonKey(name: 'remove_labels') List<String> get removeLabels;/// Absent leaves the stage alone; `null` clears it (ADR 0072). Setting one on a
/// completed task, or `unknown`, is refused.
@JsonKey(includeFromJson: false, includeToJson: false) Patch<String> get stage;@JsonKey(includeIfNull: false) String? get title;
/// Create a copy of TaskPatch
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TaskPatchCopyWith<TaskPatch> get copyWith => _$TaskPatchCopyWithImpl<TaskPatch>(this as TaskPatch, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as TaskPatch;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is TaskPatch&&const DeepCollectionEquality().equals(other.addLabels, _this.addLabels)&&(identical(other.author, _this.author) || other.author == _this.author)&&(identical(other.continuesEdit, _this.continuesEdit) || other.continuesEdit == _this.continuesEdit)&&(identical(other.dueDate, _this.dueDate) || other.dueDate == _this.dueDate)&&(identical(other.dueTime, _this.dueTime) || other.dueTime == _this.dueTime)&&(identical(other.ifNotesHash, _this.ifNotesHash) || other.ifNotesHash == _this.ifNotesHash)&&(identical(other.notesAppend, _this.notesAppend) || other.notesAppend == _this.notesAppend)&&(identical(other.notesMd, _this.notesMd) || other.notesMd == _this.notesMd)&&(identical(other.notesPrepend, _this.notesPrepend) || other.notesPrepend == _this.notesPrepend)&&(identical(other.parentId, _this.parentId) || other.parentId == _this.parentId)&&(identical(other.projectId, _this.projectId) || other.projectId == _this.projectId)&&const DeepCollectionEquality().equals(other.removeLabels, _this.removeLabels)&&(identical(other.stage, _this.stage) || other.stage == _this.stage)&&(identical(other.title, _this.title) || other.title == _this.title));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as TaskPatch;
  return Object.hash(runtimeType,const DeepCollectionEquality().hash(_this.addLabels),_this.author,_this.continuesEdit,_this.dueDate,_this.dueTime,_this.ifNotesHash,_this.notesAppend,_this.notesMd,_this.notesPrepend,_this.parentId,_this.projectId,const DeepCollectionEquality().hash(_this.removeLabels),_this.stage,_this.title);
}

@override
String toString() {
  final _this = this as TaskPatch;
  return 'TaskPatch(addLabels: ${_this.addLabels}, author: ${_this.author}, continuesEdit: ${_this.continuesEdit}, dueDate: ${_this.dueDate}, dueTime: ${_this.dueTime}, ifNotesHash: ${_this.ifNotesHash}, notesAppend: ${_this.notesAppend}, notesMd: ${_this.notesMd}, notesPrepend: ${_this.notesPrepend}, parentId: ${_this.parentId}, projectId: ${_this.projectId}, removeLabels: ${_this.removeLabels}, stage: ${_this.stage}, title: ${_this.title})';
}


}

/// @nodoc
abstract mixin class $TaskPatchCopyWith<$Res>  {
  factory $TaskPatchCopyWith(TaskPatch value, $Res Function(TaskPatch) _then) = _$TaskPatchCopyWithImpl;
@useResult
$Res call({
@JsonKey(name: 'add_labels') List<String> addLabels,@JsonKey(includeIfNull: false) String? author,@JsonKey(name: 'continues_edit') bool continuesEdit,@JsonKey(name: 'due_date', includeFromJson: false, includeToJson: false) Patch<LocalDate> dueDate,@JsonKey(name: 'due_time', includeFromJson: false, includeToJson: false) Patch<LocalTime> dueTime,@JsonKey(name: 'if_notes_hash', includeIfNull: false) String? ifNotesHash,@JsonKey(name: 'notes_append', includeIfNull: false) String? notesAppend,@JsonKey(name: 'notes_md', includeIfNull: false) String? notesMd,@JsonKey(name: 'notes_prepend', includeIfNull: false) String? notesPrepend,@JsonKey(name: 'parent_id', includeFromJson: false, includeToJson: false) Patch<TaskId> parentId,@JsonKey(name: 'project_id', includeIfNull: false)@NullableProjectIdConverter() ProjectId? projectId,@JsonKey(name: 'remove_labels') List<String> removeLabels,@JsonKey(includeFromJson: false, includeToJson: false) Patch<String> stage,@JsonKey(includeIfNull: false) String? title
});




}
/// @nodoc
class _$TaskPatchCopyWithImpl<$Res>
    implements $TaskPatchCopyWith<$Res> {
  _$TaskPatchCopyWithImpl(this._self, this._then);

  final TaskPatch _self;
  final $Res Function(TaskPatch) _then;

/// Create a copy of TaskPatch
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? addLabels = null,Object? author = freezed,Object? continuesEdit = null,Object? dueDate = null,Object? dueTime = null,Object? ifNotesHash = freezed,Object? notesAppend = freezed,Object? notesMd = freezed,Object? notesPrepend = freezed,Object? parentId = null,Object? projectId = freezed,Object? removeLabels = null,Object? stage = null,Object? title = freezed,}) {
  return _then(TaskPatch(
addLabels: null == addLabels ? _self.addLabels : addLabels // ignore: cast_nullable_to_non_nullable
as List<String>,author: freezed == author ? _self.author : author // ignore: cast_nullable_to_non_nullable
as String?,continuesEdit: null == continuesEdit ? _self.continuesEdit : continuesEdit // ignore: cast_nullable_to_non_nullable
as bool,dueDate: null == dueDate ? _self.dueDate : dueDate // ignore: cast_nullable_to_non_nullable
as Patch<LocalDate>,dueTime: null == dueTime ? _self.dueTime : dueTime // ignore: cast_nullable_to_non_nullable
as Patch<LocalTime>,ifNotesHash: freezed == ifNotesHash ? _self.ifNotesHash : ifNotesHash // ignore: cast_nullable_to_non_nullable
as String?,notesAppend: freezed == notesAppend ? _self.notesAppend : notesAppend // ignore: cast_nullable_to_non_nullable
as String?,notesMd: freezed == notesMd ? _self.notesMd : notesMd // ignore: cast_nullable_to_non_nullable
as String?,notesPrepend: freezed == notesPrepend ? _self.notesPrepend : notesPrepend // ignore: cast_nullable_to_non_nullable
as String?,parentId: null == parentId ? _self.parentId : parentId // ignore: cast_nullable_to_non_nullable
as Patch<TaskId>,projectId: freezed == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId?,removeLabels: null == removeLabels ? _self.removeLabels : removeLabels // ignore: cast_nullable_to_non_nullable
as List<String>,stage: null == stage ? _self.stage : stage // ignore: cast_nullable_to_non_nullable
as Patch<String>,title: freezed == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

}


/// Adds pattern-matching-related methods to [TaskPatch].
extension TaskPatchPatterns on TaskPatch {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _TaskPatch value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _TaskPatch() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _TaskPatch value)  $default,){
final _that = this;
switch (_that) {
case _TaskPatch():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _TaskPatch value)?  $default,){
final _that = this;
switch (_that) {
case _TaskPatch() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function(@JsonKey(name: 'add_labels')  List<String> addLabels, @JsonKey(includeIfNull: false)  String? author, @JsonKey(name: 'continues_edit')  bool continuesEdit, @JsonKey(name: 'due_date', includeFromJson: false, includeToJson: false)  Patch<LocalDate> dueDate, @JsonKey(name: 'due_time', includeFromJson: false, includeToJson: false)  Patch<LocalTime> dueTime, @JsonKey(name: 'if_notes_hash', includeIfNull: false)  String? ifNotesHash, @JsonKey(name: 'notes_append', includeIfNull: false)  String? notesAppend, @JsonKey(name: 'notes_md', includeIfNull: false)  String? notesMd, @JsonKey(name: 'notes_prepend', includeIfNull: false)  String? notesPrepend, @JsonKey(name: 'parent_id', includeFromJson: false, includeToJson: false)  Patch<TaskId> parentId, @JsonKey(name: 'project_id', includeIfNull: false)@NullableProjectIdConverter()  ProjectId? projectId, @JsonKey(name: 'remove_labels')  List<String> removeLabels, @JsonKey(includeFromJson: false, includeToJson: false)  Patch<String> stage, @JsonKey(includeIfNull: false)  String? title)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _TaskPatch() when $default != null:
return $default(_that.addLabels,_that.author,_that.continuesEdit,_that.dueDate,_that.dueTime,_that.ifNotesHash,_that.notesAppend,_that.notesMd,_that.notesPrepend,_that.parentId,_that.projectId,_that.removeLabels,_that.stage,_that.title);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function(@JsonKey(name: 'add_labels')  List<String> addLabels, @JsonKey(includeIfNull: false)  String? author, @JsonKey(name: 'continues_edit')  bool continuesEdit, @JsonKey(name: 'due_date', includeFromJson: false, includeToJson: false)  Patch<LocalDate> dueDate, @JsonKey(name: 'due_time', includeFromJson: false, includeToJson: false)  Patch<LocalTime> dueTime, @JsonKey(name: 'if_notes_hash', includeIfNull: false)  String? ifNotesHash, @JsonKey(name: 'notes_append', includeIfNull: false)  String? notesAppend, @JsonKey(name: 'notes_md', includeIfNull: false)  String? notesMd, @JsonKey(name: 'notes_prepend', includeIfNull: false)  String? notesPrepend, @JsonKey(name: 'parent_id', includeFromJson: false, includeToJson: false)  Patch<TaskId> parentId, @JsonKey(name: 'project_id', includeIfNull: false)@NullableProjectIdConverter()  ProjectId? projectId, @JsonKey(name: 'remove_labels')  List<String> removeLabels, @JsonKey(includeFromJson: false, includeToJson: false)  Patch<String> stage, @JsonKey(includeIfNull: false)  String? title)  $default,) {final _that = this;
switch (_that) {
case _TaskPatch():
return $default(_that.addLabels,_that.author,_that.continuesEdit,_that.dueDate,_that.dueTime,_that.ifNotesHash,_that.notesAppend,_that.notesMd,_that.notesPrepend,_that.parentId,_that.projectId,_that.removeLabels,_that.stage,_that.title);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function(@JsonKey(name: 'add_labels')  List<String> addLabels, @JsonKey(includeIfNull: false)  String? author, @JsonKey(name: 'continues_edit')  bool continuesEdit, @JsonKey(name: 'due_date', includeFromJson: false, includeToJson: false)  Patch<LocalDate> dueDate, @JsonKey(name: 'due_time', includeFromJson: false, includeToJson: false)  Patch<LocalTime> dueTime, @JsonKey(name: 'if_notes_hash', includeIfNull: false)  String? ifNotesHash, @JsonKey(name: 'notes_append', includeIfNull: false)  String? notesAppend, @JsonKey(name: 'notes_md', includeIfNull: false)  String? notesMd, @JsonKey(name: 'notes_prepend', includeIfNull: false)  String? notesPrepend, @JsonKey(name: 'parent_id', includeFromJson: false, includeToJson: false)  Patch<TaskId> parentId, @JsonKey(name: 'project_id', includeIfNull: false)@NullableProjectIdConverter()  ProjectId? projectId, @JsonKey(name: 'remove_labels')  List<String> removeLabels, @JsonKey(includeFromJson: false, includeToJson: false)  Patch<String> stage, @JsonKey(includeIfNull: false)  String? title)?  $default,) {final _that = this;
switch (_that) {
case _TaskPatch() when $default != null:
return $default(_that.addLabels,_that.author,_that.continuesEdit,_that.dueDate,_that.dueTime,_that.ifNotesHash,_that.notesAppend,_that.notesMd,_that.notesPrepend,_that.parentId,_that.projectId,_that.removeLabels,_that.stage,_that.title);case _:
  return null;

}
}

}

/// @nodoc

@JsonSerializable(createToJson: true)
class _TaskPatch extends TaskPatch {
  const _TaskPatch({@JsonKey(name: 'add_labels')  List<String> addLabels = const <String>[], @JsonKey(includeIfNull: false) this.author, @JsonKey(name: 'continues_edit') this.continuesEdit = false, @JsonKey(name: 'due_date', includeFromJson: false, includeToJson: false) this.dueDate = const Patch<LocalDate>.keep(), @JsonKey(name: 'due_time', includeFromJson: false, includeToJson: false) this.dueTime = const Patch<LocalTime>.keep(), @JsonKey(name: 'if_notes_hash', includeIfNull: false) this.ifNotesHash, @JsonKey(name: 'notes_append', includeIfNull: false) this.notesAppend, @JsonKey(name: 'notes_md', includeIfNull: false) this.notesMd, @JsonKey(name: 'notes_prepend', includeIfNull: false) this.notesPrepend, @JsonKey(name: 'parent_id', includeFromJson: false, includeToJson: false) this.parentId = const Patch<TaskId>.keep(), @JsonKey(name: 'project_id', includeIfNull: false)@NullableProjectIdConverter() this.projectId, @JsonKey(name: 'remove_labels')  List<String> removeLabels = const <String>[], @JsonKey(includeFromJson: false, includeToJson: false) this.stage = const Patch<String>.keep(), @JsonKey(includeIfNull: false) this.title}): _addLabels = addLabels,_removeLabels = removeLabels,super._();
  factory _TaskPatch.fromJson(Map<String, dynamic> json) => _$TaskPatchFromJson(json);

 final  List<String> _addLabels;
@override@JsonKey(name: 'add_labels') List<String> get addLabels {
  if (_addLabels is EqualUnmodifiableListView) return _addLabels;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_addLabels);
}

/// Who changes the notes, for their history (API level 15); ignored if the patch does not
/// change them. Trimmed, with the rules of a comment's author.
@override@JsonKey(includeIfNull: false) final  String? author;
/// This save goes on with the edit that wrote the notes being replaced, so they are not
/// kept as a version and one edit saved many times leaves a single one (API level 26).
/// Ignored without `notes_md` and `if_notes_hash`. Send it only once a save of this edit
/// has changed the notes (the `notes_hash` answered differs from the `if_notes_hash`
/// sent): until then no version keeps what was there. Start again without it after
/// taking as base notes the edit did not write, as after a `notes_changed` conflict.
@override@JsonKey(name: 'continues_edit') final  bool continuesEdit;
@override@JsonKey(name: 'due_date', includeFromJson: false, includeToJson: false) final  Patch<LocalDate> dueDate;
/// Absent leaves the time alone, even when `due_date` changes; `null` clears it
/// (ADR 0054). Clearing the date clears the time.
@override@JsonKey(name: 'due_time', includeFromJson: false, includeToJson: false) final  Patch<LocalTime> dueTime;
/// The [`notes_hash`] of the notes the client read: if the notes are not those any more,
/// the patch is refused with `notes_changed` and nothing is written (API level 14).
@override@JsonKey(name: 'if_notes_hash', includeIfNull: false) final  String? ifNotesHash;
/// Text for the end of the notes, as `notes_prepend` (API level 13).
@override@JsonKey(name: 'notes_append', includeIfNull: false) final  String? notesAppend;
@override@JsonKey(name: 'notes_md', includeIfNull: false) final  String? notesMd;
/// Text for the start of the notes, joined to them by a blank line in the same write
/// (API level 13). Refused together with `notes_md`; blank text changes nothing.
@override@JsonKey(name: 'notes_prepend', includeIfNull: false) final  String? notesPrepend;
@override@JsonKey(name: 'parent_id', includeFromJson: false, includeToJson: false) final  Patch<TaskId> parentId;
@override@JsonKey(name: 'project_id', includeIfNull: false)@NullableProjectIdConverter() final  ProjectId? projectId;
 final  List<String> _removeLabels;
@override@JsonKey(name: 'remove_labels') List<String> get removeLabels {
  if (_removeLabels is EqualUnmodifiableListView) return _removeLabels;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_removeLabels);
}

/// Absent leaves the stage alone; `null` clears it (ADR 0072). Setting one on a
/// completed task, or `unknown`, is refused.
@override@JsonKey(includeFromJson: false, includeToJson: false) final  Patch<String> stage;
@override@JsonKey(includeIfNull: false) final  String? title;

/// Create a copy of TaskPatch
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$TaskPatchCopyWith<_TaskPatch> get copyWith => __$TaskPatchCopyWithImpl<_TaskPatch>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _TaskPatch&&const DeepCollectionEquality().equals(other.addLabels, _addLabels)&&(identical(other.author, author) || other.author == author)&&(identical(other.continuesEdit, continuesEdit) || other.continuesEdit == continuesEdit)&&(identical(other.dueDate, dueDate) || other.dueDate == dueDate)&&(identical(other.dueTime, dueTime) || other.dueTime == dueTime)&&(identical(other.ifNotesHash, ifNotesHash) || other.ifNotesHash == ifNotesHash)&&(identical(other.notesAppend, notesAppend) || other.notesAppend == notesAppend)&&(identical(other.notesMd, notesMd) || other.notesMd == notesMd)&&(identical(other.notesPrepend, notesPrepend) || other.notesPrepend == notesPrepend)&&(identical(other.parentId, parentId) || other.parentId == parentId)&&(identical(other.projectId, projectId) || other.projectId == projectId)&&const DeepCollectionEquality().equals(other.removeLabels, _removeLabels)&&(identical(other.stage, stage) || other.stage == stage)&&(identical(other.title, title) || other.title == title));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,const DeepCollectionEquality().hash(_addLabels),author,continuesEdit,dueDate,dueTime,ifNotesHash,notesAppend,notesMd,notesPrepend,parentId,projectId,const DeepCollectionEquality().hash(_removeLabels),stage,title);
}

@override
String toString() {
    return 'TaskPatch(addLabels: $addLabels, author: $author, continuesEdit: $continuesEdit, dueDate: $dueDate, dueTime: $dueTime, ifNotesHash: $ifNotesHash, notesAppend: $notesAppend, notesMd: $notesMd, notesPrepend: $notesPrepend, parentId: $parentId, projectId: $projectId, removeLabels: $removeLabels, stage: $stage, title: $title)';
}


}

/// @nodoc
abstract mixin class _$TaskPatchCopyWith<$Res> implements $TaskPatchCopyWith<$Res> {
  factory _$TaskPatchCopyWith(_TaskPatch value, $Res Function(_TaskPatch) _then) = __$TaskPatchCopyWithImpl;
@override @useResult
$Res call({
@JsonKey(name: 'add_labels') List<String> addLabels,@JsonKey(includeIfNull: false) String? author,@JsonKey(name: 'continues_edit') bool continuesEdit,@JsonKey(name: 'due_date', includeFromJson: false, includeToJson: false) Patch<LocalDate> dueDate,@JsonKey(name: 'due_time', includeFromJson: false, includeToJson: false) Patch<LocalTime> dueTime,@JsonKey(name: 'if_notes_hash', includeIfNull: false) String? ifNotesHash,@JsonKey(name: 'notes_append', includeIfNull: false) String? notesAppend,@JsonKey(name: 'notes_md', includeIfNull: false) String? notesMd,@JsonKey(name: 'notes_prepend', includeIfNull: false) String? notesPrepend,@JsonKey(name: 'parent_id', includeFromJson: false, includeToJson: false) Patch<TaskId> parentId,@JsonKey(name: 'project_id', includeIfNull: false)@NullableProjectIdConverter() ProjectId? projectId,@JsonKey(name: 'remove_labels') List<String> removeLabels,@JsonKey(includeFromJson: false, includeToJson: false) Patch<String> stage,@JsonKey(includeIfNull: false) String? title
});




}
/// @nodoc
class __$TaskPatchCopyWithImpl<$Res>
    implements _$TaskPatchCopyWith<$Res> {
  __$TaskPatchCopyWithImpl(this._self, this._then);

  final _TaskPatch _self;
  final $Res Function(_TaskPatch) _then;

/// Create a copy of TaskPatch
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? addLabels = null,Object? author = freezed,Object? continuesEdit = null,Object? dueDate = null,Object? dueTime = null,Object? ifNotesHash = freezed,Object? notesAppend = freezed,Object? notesMd = freezed,Object? notesPrepend = freezed,Object? parentId = null,Object? projectId = freezed,Object? removeLabels = null,Object? stage = null,Object? title = freezed,}) {
  return _then(_TaskPatch(
addLabels: null == addLabels ? _self._addLabels : addLabels // ignore: cast_nullable_to_non_nullable
as List<String>,author: freezed == author ? _self.author : author // ignore: cast_nullable_to_non_nullable
as String?,continuesEdit: null == continuesEdit ? _self.continuesEdit : continuesEdit // ignore: cast_nullable_to_non_nullable
as bool,dueDate: null == dueDate ? _self.dueDate : dueDate // ignore: cast_nullable_to_non_nullable
as Patch<LocalDate>,dueTime: null == dueTime ? _self.dueTime : dueTime // ignore: cast_nullable_to_non_nullable
as Patch<LocalTime>,ifNotesHash: freezed == ifNotesHash ? _self.ifNotesHash : ifNotesHash // ignore: cast_nullable_to_non_nullable
as String?,notesAppend: freezed == notesAppend ? _self.notesAppend : notesAppend // ignore: cast_nullable_to_non_nullable
as String?,notesMd: freezed == notesMd ? _self.notesMd : notesMd // ignore: cast_nullable_to_non_nullable
as String?,notesPrepend: freezed == notesPrepend ? _self.notesPrepend : notesPrepend // ignore: cast_nullable_to_non_nullable
as String?,parentId: null == parentId ? _self.parentId : parentId // ignore: cast_nullable_to_non_nullable
as Patch<TaskId>,projectId: freezed == projectId ? _self.projectId : projectId // ignore: cast_nullable_to_non_nullable
as ProjectId?,removeLabels: null == removeLabels ? _self._removeLabels : removeLabels // ignore: cast_nullable_to_non_nullable
as List<String>,stage: null == stage ? _self.stage : stage // ignore: cast_nullable_to_non_nullable
as Patch<String>,title: freezed == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

// dart format on
