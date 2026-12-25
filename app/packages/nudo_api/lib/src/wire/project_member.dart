// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';
import 'role.dart';

part 'project_member.freezed.dart';
part 'project_member.g.dart';

/// An element of the answer of `GET /projects/{id}/members`.
@freezed
abstract class ProjectMember with _$ProjectMember {
  const factory ProjectMember({
    @JsonKey(name: 'user_id') required String userId,
    required String name,
    required Role role,

    /// When they became a member, or when they were invited while `pending`.
    @JsonKey(name: 'added_at') @UtcConverter() required DateTime addedAt,

    /// They were invited and have not accepted, so they do not reach the project yet.
    @Default(false) bool pending,
  }) = _ProjectMember;

  factory ProjectMember.fromJson(Map<String, dynamic> json) => _$ProjectMemberFromJson(json);
}
