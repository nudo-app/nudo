// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'accept_invitation.freezed.dart';
part 'accept_invitation.g.dart';

/// Body of `POST /invitations/{project}/accept`.
@freezed
abstract class AcceptInvitation with _$AcceptInvitation {
  const factory AcceptInvitation({
    /// The keys the user was shown. One the project got since is not accepted.
    @Default(<String>[]) List<String> keys,
  }) = _AcceptInvitation;

  factory AcceptInvitation.fromJson(Map<String, dynamic> json) => _$AcceptInvitationFromJson(json);
}
