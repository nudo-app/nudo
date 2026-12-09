// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'add_link.freezed.dart';
part 'add_link.g.dart';

/// Body of `POST /tasks/{task}/links`: the issue or pull request to link (ADR 0038).
/// `service` names the forge of a host that is not a known one (ADR 0039); `new_remote`
/// asks for registering the item's repo as a remote of the task's project.
@freezed
abstract class AddLink with _$AddLink {
  const factory AddLink({
    /// The text the link shows in place of its short reference (ADR 0104): `None` leaves it
    /// as it is, `Some("")` removes it.
    String? name,
    @JsonKey(name: 'new_remote') @Default(false) bool newRemote,
    String? service,
    @Default('') String url,
  }) = _AddLink;

  factory AddLink.fromJson(Map<String, dynamic> json) => _$AddLinkFromJson(json);
}
