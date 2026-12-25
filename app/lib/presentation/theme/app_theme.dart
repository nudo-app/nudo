import 'package:material_ui/material_ui.dart';

/// The app is dark only (Superlist style): large type, round checkboxes and quiet surfaces.
/// The system font, with a large title.
final ThemeData nudoDarkTheme = _build();

/// The colour of what is overdue.
const overdueColor = Color(0xFFFF6B6B);

/// The colour of what needs attention without being overdue.
const warningColor = Color(0xFFFFC857);

/// The colour of a completed task's title: a little darker than the muted text.
const completedColor = Color(0xFF737684);

ThemeData _build() {
  const scheme = ColorScheme.dark(
    primary: Color(0xFF8C9BFF),
    onPrimary: Color(0xFF10131F),
    surface: Color(0xFF0F1014),
    onSurface: Color(0xFFECEDF2),
    onSurfaceVariant: Color(0xFF9A9DAA),
    outline: Color(0xFF5B5E6B),
    outlineVariant: Color(0xFF262932),
    error: overdueColor,
    surfaceContainerHighest: Color(0xFF1B1D24),
  );
  final base = ThemeData(brightness: Brightness.dark, colorScheme: scheme);
  return base.copyWith(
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
