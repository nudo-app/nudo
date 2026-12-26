import 'dart:convert';

import 'package:flutter/foundation.dart';

/// The theme of the app: the system's, or always one of the two.
enum ThemeChoice { system, light, dark }

/// How the app looks on this device. It belongs to the device and not to the server, so
/// unpairing keeps it. It is stored as one JSON object: a new setting is a new field with its
/// default, so that what an older app stored, or a value that is not known, gives the default.
@immutable
class AppSettings {
  const AppSettings({this.theme = ThemeChoice.system});

  final ThemeChoice theme;

  /// The settings stored as [raw]; the default for whatever is missing or not ours.
  static AppSettings decode(String? raw) {
    const fallback = AppSettings();
    if (raw == null) return fallback;
    try {
      final json = jsonDecode(raw);
      if (json is! Map<String, dynamic>) return fallback;
      return AppSettings(theme: ThemeChoice.values.asNameMap()[json['theme']] ?? fallback.theme);
    } on FormatException {
      return fallback;
    }
  }

  /// The text they are stored as, which [decode] reads back.
  String encode() => jsonEncode({'theme': theme.name});

  AppSettings copyWith({ThemeChoice? theme}) => AppSettings(theme: theme ?? this.theme);

  @override
  bool operator ==(Object other) => other is AppSettings && other.theme == theme;

  @override
  int get hashCode => theme.hashCode;
}
