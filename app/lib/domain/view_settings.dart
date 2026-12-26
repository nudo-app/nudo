import 'dart:convert';

import 'package:flutter/foundation.dart';

/// Which completed tasks the lists show, the choices of `c` in the TUI.
enum CompletedFilter { today, todayAndYesterday, all, none }

/// How this device shows the lists. It is the same for every view and server, and is stored
/// as one JSON object: a new setting is a new field with its default, so that what an older
/// app stored, or a value that is not known, gives the default.
@immutable
class ViewSettings {
  const ViewSettings({this.completed = CompletedFilter.todayAndYesterday, this.factory = false});

  final CompletedFilter completed;

  /// Whether the projects that have a factory are shown grouped by stage.
  final bool factory;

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
      );
    } on FormatException {
      return fallback;
    }
  }

  /// The text they are stored as, which [decode] reads back.
  String encode() => jsonEncode({'completed': completed.name, 'factory': factory});

  ViewSettings copyWith({CompletedFilter? completed, bool? factory}) =>
      ViewSettings(completed: completed ?? this.completed, factory: factory ?? this.factory);

  @override
  bool operator ==(Object other) =>
      other is ViewSettings && other.completed == completed && other.factory == factory;

  @override
  int get hashCode => Object.hash(completed, factory);
}
