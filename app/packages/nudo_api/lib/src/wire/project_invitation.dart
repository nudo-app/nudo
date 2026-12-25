// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';
import 'ids.dart';
import 'role.dart';

part 'project_invitation.freezed.dart';
part 'project_invitation.g.dart';

/// An element of the answer of `GET /invitations`: a project someone wants to share with the
/// user who asks.
@freezed
abstract class ProjectInvitation with _$ProjectInvitation {
  const factory ProjectInvitation({
    @JsonKey(name: 'project_id') @ProjectIdConverter() required ProjectId projectId,

    /// What the project is called.
    required String name,
    required Role role,

    /// The name of the user who shares it.
    @JsonKey(name: 'invited_by') required String invitedBy,
    @JsonKey(name: 'invited_at') @UtcConverter() required DateTime invitedAt,

    /// Every key of the project, its own first. A repo of the user with one of the keys they
    /// accept leads to this project from then on, so a client shows them all.
    @Default(<String>[]) List<String> keys,
  }) = _ProjectInvitation;

  factory ProjectInvitation.fromJson(Map<String, dynamic> json) =>
      _$ProjectInvitationFromJson(json);
}
