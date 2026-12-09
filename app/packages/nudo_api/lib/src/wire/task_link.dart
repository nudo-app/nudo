// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'ids.dart';
import 'link_kind.dart';
import 'link_state.dart';

part 'task_link.freezed.dart';
part 'task_link.g.dart';

/// Wire form of `TaskLink`: keep its fields in sync.
@freezed
abstract class TaskLink with _$TaskLink {
  const factory TaskLink({
    @LinkIdConverter() required LinkId id,
    @JsonKey(name: 'short_id') required String shortId,
    required String source,
    @JsonKey(unknownEnumValue: LinkKind.unknown) required LinkKind kind,
    @JsonKey(name: 'remote_id') required String remoteId,
    required String url,
    required String title,
    @JsonKey(unknownEnumValue: LinkState.unknown) required LinkState state,
    required String name,
  }) = _TaskLink;

  factory TaskLink.fromJson(Map<String, dynamic> json) => _$TaskLinkFromJson(json);
}
