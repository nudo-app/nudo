import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:nudo_api/nudo_api.dart';

/// Which completed tasks the lists show, the choices of `c` in the TUI.
enum CompletedFilter { today, todayAndYesterday, all, none }

/// How this device shows the lists. It is the same for every view and server, and is stored
/// as one JSON object: a new setting is a new field with its default, so that what an older
/// app stored, or a value that is not known, gives the default.
@immutable
class ViewSettings {
  const ViewSettings({
    this.completed = CompletedFilter.todayAndYesterday,
    this.factory = false,
    this.folded = const {},
    this.showIds = false,
  });

  final CompletedFilter completed;

  /// Whether the projects that have a factory are shown grouped by stage.
  final bool factory;

  /// The tasks whose subtasks the lists hide, in every view. It is never cleaned: a task
  /// that is not loaded may come back.
  final Set<TaskId> folded;

  /// Whether the lists show the short id of each task before its title.
  final bool showIds;

  /// The settings stored as [raw]; the default for whatever is missing or not ours.
  static ViewSettings decode(String? raw) {
    const fallback = ViewSettings();
    if (raw == null) return fallback;
    try {
      final json = jsonDecode(raw);
      if (json is! Map<String, dynamic>) return fallback;
      return ViewSettings(
        completed: CompletedFilter.values.asNameMap()[json['completed']] ?? fallback.completed,
        factory: switch (json['factory']) {
          final bool factory => factory,
          _ => fallback.factory,
        },
        folded: switch (json['folded']) {
          final List<dynamic> ids => {for (final id in ids.whereType<String>()) TaskId(id)},
          _ => fallback.folded,
        },
        showIds: switch (json['showIds']) {
          final bool showIds => showIds,
          _ => fallback.showIds,
        },
      );
    } on FormatException {
      return fallback;
    }
  }

  /// The text they are stored as, which [decode] reads back.
  String encode() => jsonEncode({
    'completed': completed.name,
    'factory': factory,
    'folded': [for (final id in folded) id.value]..sort(),
    'showIds': showIds,
  });

  ViewSettings copyWith({
    CompletedFilter? completed,
    bool? factory,
    Set<TaskId>? folded,
    bool? showIds,
  }) => ViewSettings(
    completed: completed ?? this.completed,
    factory: factory ?? this.factory,
    folded: folded ?? this.folded,
    showIds: showIds ?? this.showIds,
  );

  @override
  bool operator ==(Object other) =>
      other is ViewSettings &&
      other.completed == completed &&
      other.factory == factory &&
      setEquals(other.folded, folded) &&
      other.showIds == showIds;

  @override
  int get hashCode => Object.hash(completed, factory, Object.hashAllUnordered(folded), showIds);
}
