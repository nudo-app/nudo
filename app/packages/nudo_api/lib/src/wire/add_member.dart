// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'role.dart';

part 'add_member.freezed.dart';
part 'add_member.g.dart';

/// Body of `POST /projects/{id}/members`.
@freezed
abstract class AddMember with _$AddMember {
  const factory AddMember({
    @JsonKey(name: 'user_id') required String userId,

    /// What the user will be on the project. Only `editor`: a project has one owner.
    @Default(Role.editor) Role role,
  }) = _AddMember;

  factory AddMember.fromJson(Map<String, dynamic> json) => _$AddMemberFromJson(json);
}
