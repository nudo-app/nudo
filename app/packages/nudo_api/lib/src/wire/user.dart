// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'user.freezed.dart';
part 'user.g.dart';

/// Answer of `GET /me` and an element of the answer of `GET /users`.
@freezed
abstract class User with _$User {
  const factory User({
    required String id,
    required String name,

    /// Whether they manage the instance: users, backups and the server.
    @JsonKey(name: 'is_admin') @Default(false) bool isAdmin,
  }) = _User;

  factory User.fromJson(Map<String, dynamic> json) => _$UserFromJson(json);
}
