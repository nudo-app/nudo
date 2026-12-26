import 'dart:convert';

import 'package:flutter/foundation.dart';

/// The theme of the app: the system's, or always one of the two.
enum ThemeChoice { system, light, dark }

/// The language of the app: the system's, or always one of its two.
enum AppLanguage { system, en, es }

/// How much room the rows of the lists leave around them.
enum AppDensity { comfortable, compact }

/// The most characters a comment's author can have, counted as the server does: code points.
const maxCommentNameChars = 100;

/// Control characters and the ones that reorder text: what the server refuses in an author. The
/// direction marks of right-to-left text are not among them.
final commentNameForbidden = RegExp(r'[\x00-\x1f\x7f-\x9f\u202a-\u202e\u2066-\u2069]');

/// [raw] as a name the server takes as the author of a comment: without the characters it
/// refuses, trimmed and no longer than [maxCommentNameChars].
String cleanCommentName(String raw) {
  final name = raw.replaceAll(commentNameForbidden, '').trim();
  return String.fromCharCodes(name.runes.take(maxCommentNameChars)).trimRight();
}

/// How the app looks on this device and how it signs. It belongs to the device and not to the
/// server, so unpairing keeps it. It is stored as one JSON object: a new setting is a new field
/// with its default, so that what an older app stored, or a value that is not known, gives the
/// default.
@immutable
class AppSettings {
  const AppSettings({
    this.theme = ThemeChoice.system,
    this.language = AppLanguage.system,
    this.density = AppDensity.comfortable,
    this.commentName = '',
  });

  final ThemeChoice theme;
  final AppLanguage language;
  final AppDensity density;

  /// The name that signs what is written here, cleaned by [cleanCommentName]; empty signs
  /// with the account's.
  final String commentName;

  /// The settings stored as [raw]; the default for whatever is missing or not ours.
  static AppSettings decode(String? raw) {
    const fallback = AppSettings();
    if (raw == null) return fallback;
    try {
      final json = jsonDecode(raw);
      if (json is! Map<String, dynamic>) return fallback;
      final name = json['comment_name'];
      return AppSettings(
        theme: ThemeChoice.values.asNameMap()[json['theme']] ?? fallback.theme,
        language: AppLanguage.values.asNameMap()[json['language']] ?? fallback.language,
        density: AppDensity.values.asNameMap()[json['density']] ?? fallback.density,
        commentName: name is String ? cleanCommentName(name) : fallback.commentName,
      );
    } on FormatException {
      return fallback;
    }
  }

  /// The text they are stored as, which [decode] reads back.
  String encode() => jsonEncode({
    'theme': theme.name,
    'language': language.name,
    'density': density.name,
    'comment_name': commentName,
  });

  AppSettings copyWith({
    ThemeChoice? theme,
    AppLanguage? language,
    AppDensity? density,
    String? commentName,
  }) => AppSettings(
    theme: theme ?? this.theme,
    language: language ?? this.language,
    density: density ?? this.density,
    commentName: commentName ?? this.commentName,
  );

  @override
  bool operator ==(Object other) =>
      other is AppSettings &&
      other.theme == theme &&
      other.language == language &&
      other.density == density &&
      other.commentName == commentName;

  @override
  int get hashCode => Object.hash(theme, language, density, commentName);
}
