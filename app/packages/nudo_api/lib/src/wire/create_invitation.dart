// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'create_invitation.freezed.dart';
part 'create_invitation.g.dart';

/// Body of `POST /users/invitations`.
@freezed
abstract class CreateInvitation with _$CreateInvitation {
  const factory CreateInvitation({
    /// What the user will be called once they redeem the code.
    required String name,
  }) = _CreateInvitation;

  factory CreateInvitation.fromJson(Map<String, dynamic> json) => _$CreateInvitationFromJson(json);
}
