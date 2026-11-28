// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:json_annotation/json_annotation.dart';

/// The id of a comment on a task: a `UUIDv7`, written like a [`TaskId`], and a type of its
/// own. `Default` is the nil UUID, which names no comment.
extension type const CommentId(String value) {
  factory CommentId.fromJson(String json) => CommentId(json);

  String toJson() => value;
}

/// Reads a `CommentId` field.
class CommentIdConverter implements JsonConverter<CommentId, String> {
  const CommentIdConverter();

  @override
  CommentId fromJson(String json) => CommentId(json);

  @override
  String toJson(CommentId object) => object.value;
}

/// Reads a `CommentId?` field.
class NullableCommentIdConverter implements JsonConverter<CommentId?, String?> {
  const NullableCommentIdConverter();

  @override
  CommentId? fromJson(String? json) => json == null ? null : CommentId(json);

  @override
  String? toJson(CommentId? object) => object?.value;
}

/// The id of a label: a `UUIDv7`, written like a [`TaskId`], and a type of its own.
/// `Default` is the nil UUID, which names no label.
extension type const LabelId(String value) {
  factory LabelId.fromJson(String json) => LabelId(json);

  String toJson() => value;
}

/// Reads a `LabelId` field.
class LabelIdConverter implements JsonConverter<LabelId, String> {
  const LabelIdConverter();

  @override
  LabelId fromJson(String json) => LabelId(json);

  @override
  String toJson(LabelId object) => object.value;
}

/// Reads a `LabelId?` field.
class NullableLabelIdConverter implements JsonConverter<LabelId?, String?> {
  const NullableLabelIdConverter();

  @override
  LabelId? fromJson(String? json) => json == null ? null : LabelId(json);

  @override
  String? toJson(LabelId? object) => object?.value;
}

/// The id of a task's link to a remote item (ADR 0038): a `UUIDv7`, written like a
/// [`TaskId`], and a type of its own. `Default` is the nil UUID, which names no link.
extension type const LinkId(String value) {
  factory LinkId.fromJson(String json) => LinkId(json);

  String toJson() => value;
}

/// Reads a `LinkId` field.
class LinkIdConverter implements JsonConverter<LinkId, String> {
  const LinkIdConverter();

  @override
  LinkId fromJson(String json) => LinkId(json);

  @override
  String toJson(LinkId object) => object.value;
}

/// Reads a `LinkId?` field.
class NullableLinkIdConverter implements JsonConverter<LinkId?, String?> {
  const NullableLinkIdConverter();

  @override
  LinkId? fromJson(String? json) => json == null ? null : LinkId(json);

  @override
  String? toJson(LinkId? object) => object?.value;
}

/// The id of a project: a `UUIDv7`, written like a [`TaskId`], and a different type from it,
/// so one can't be passed where the other is expected:
extension type const ProjectId(String value) {
  factory ProjectId.fromJson(String json) => ProjectId(json);

  String toJson() => value;
}

/// Reads a `ProjectId` field.
class ProjectIdConverter implements JsonConverter<ProjectId, String> {
  const ProjectIdConverter();

  @override
  ProjectId fromJson(String json) => ProjectId(json);

  @override
  String toJson(ProjectId object) => object.value;
}

/// Reads a `ProjectId?` field.
class NullableProjectIdConverter implements JsonConverter<ProjectId?, String?> {
  const NullableProjectIdConverter();

  @override
  ProjectId? fromJson(String? json) => json == null ? null : ProjectId(json);

  @override
  String? toJson(ProjectId? object) => object?.value;
}

/// The id of a task: a `UUIDv7`, written as the hyphenated lowercase text of the UUID on the
/// wire, in `--json` output and in the database. It is a different type from
/// [`ProjectId`], so one can't be passed where the other is expected:
extension type const TaskId(String value) {
  factory TaskId.fromJson(String json) => TaskId(json);

  String toJson() => value;
}

/// Reads a `TaskId` field.
class TaskIdConverter implements JsonConverter<TaskId, String> {
  const TaskIdConverter();

  @override
  TaskId fromJson(String json) => TaskId(json);

  @override
  String toJson(TaskId object) => object.value;
}

/// Reads a `TaskId?` field.
class NullableTaskIdConverter implements JsonConverter<TaskId?, String?> {
  const NullableTaskIdConverter();

  @override
  TaskId? fromJson(String? json) => json == null ? null : TaskId(json);

  @override
  String? toJson(TaskId? object) => object?.value;
}
