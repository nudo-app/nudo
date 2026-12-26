import 'package:material_ui/material_ui.dart';

/// Superlist style, in dark and in light: large type, round checkboxes and quiet surfaces.
/// The system font, with a large title.
final ThemeData nudoDarkTheme = _build(
  const ColorScheme.dark(
    primary: Color(0xFF8C9BFF),
    onPrimary: Color(0xFF10131F),
    surface: Color(0xFF0F1014),
    onSurface: Color(0xFFECEDF2),
    onSurfaceVariant: Color(0xFF9A9DAA),
    outline: Color(0xFF5B5E6B),
    outlineVariant: Color(0xFF262932),
    error: Color(0xFFFF6B6B),
    surfaceContainerHighest: Color(0xFF1B1D24),
  ),
  const NudoColors(
    overdue: Color(0xFFFF6B6B),
    warning: Color(0xFFFFC857),
    completed: Color(0xFF737684),
    subtask: Color(0xFFB4B7C2),
  ),
);

/// Its texts keep a contrast of at least 4.5 over the surface (3 the completed ones).
final ThemeData nudoLightTheme = _build(
  const ColorScheme.light(
    primary: Color(0xFF4353D6),
    onPrimary: Color(0xFFFFFFFF),
    surface: Color(0xFFFAFAFC),
    onSurface: Color(0xFF16181F),
    onSurfaceVariant: Color(0xFF5F6270),
    outline: Color(0xFF8A8D99),
    outlineVariant: Color(0xFFE3E5EC),
    error: Color(0xFFC62828),
    surfaceContainerHighest: Color(0xFFECEEF3),
  ),
  const NudoColors(
    overdue: Color(0xFFC62828),
    warning: Color(0xFF8A5A00),
    completed: Color(0xFF7A7D89),
    subtask: Color(0xFF3F424D),
  ),
);

/// The colours of the app that a [ColorScheme] has no name for. A widget takes them from its
/// theme, with [NudoColors.of], so that they follow light and dark.
@immutable
class NudoColors extends ThemeExtension<NudoColors> {
  const NudoColors({
    required this.overdue,
    required this.warning,
    required this.completed,
    required this.subtask,
  });

  /// What is overdue.
  final Color overdue;

  /// What needs attention without being overdue.
  final Color warning;

  /// A completed task's title: dimmer than the muted text.
  final Color completed;

  /// An open subtask's title in a list: between the text and the muted text.
  final Color subtask;

  static NudoColors of(BuildContext context) => Theme.of(context).extension<NudoColors>()!;

  @override
  NudoColors copyWith({Color? overdue, Color? warning, Color? completed, Color? subtask}) =>
      NudoColors(
        overdue: overdue ?? this.overdue,
        warning: warning ?? this.warning,
        completed: completed ?? this.completed,
        subtask: subtask ?? this.subtask,
      );

  @override
  NudoColors lerp(NudoColors? other, double t) {
    if (other == null) return this;
    return NudoColors(
      overdue: Color.lerp(overdue, other.overdue, t)!,
      warning: Color.lerp(warning, other.warning, t)!,
      completed: Color.lerp(completed, other.completed, t)!,
      subtask: Color.lerp(subtask, other.subtask, t)!,
    );
  }
}

ThemeData _build(ColorScheme scheme, NudoColors colors) {
  final base = ThemeData(brightness: scheme.brightness, colorScheme: scheme);
  return base.copyWith(
    extensions: [colors],
    scaffoldBackgroundColor: scheme.surface,
    appBarTheme: AppBarTheme(
      backgroundColor: scheme.surface,
      surfaceTintColor: Colors.transparent,
      elevation: 0,
    ),
    textTheme: base.textTheme.copyWith(
      displaySmall: base.textTheme.displaySmall?.copyWith(
        fontWeight: FontWeight.w700,
        letterSpacing: -0.5,
      ),
    ),
    dividerTheme: DividerThemeData(color: scheme.outlineVariant, space: 1),
  );
}
