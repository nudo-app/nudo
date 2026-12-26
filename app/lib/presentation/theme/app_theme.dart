import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/app_settings.dart';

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

/// [theme] with the margins of [density].
ThemeData withDensity(ThemeData theme, AppDensity density) => theme.copyWith(
  extensions: [
    ...theme.extensions.values,
    switch (density) {
      AppDensity.comfortable => NudoDensity.comfortable,
      AppDensity.compact => NudoDensity.compact,
    },
  ],
);

/// The vertical room of the rows of the lists. A widget takes it from its theme, with
/// [NudoDensity.of].
@immutable
class NudoDensity extends ThemeExtension<NudoDensity> {
  const NudoDensity({
    required this.taskRow,
    required this.sectionTop,
    required this.sectionBottom,
    required this.homeRow,
    required this.minTapHeight,
    required this.foldHeight,
  });

  static const comfortable = NudoDensity(
    taskRow: 10,
    sectionTop: 14,
    sectionBottom: 6,
    homeRow: 14,
    minTapHeight: 0,
    foldHeight: 48,
  );

  static const compact = NudoDensity(
    taskRow: 5,
    sectionTop: 8,
    sectionBottom: 4,
    homeRow: 8,
    minTapHeight: 44,
    foldHeight: 44,
  );

  /// Above and below a task of a list.
  final double taskRow;

  /// Above and below the header of a section.
  final double sectionTop;
  final double sectionBottom;

  /// Above and below a list of the home page.
  final double homeRow;

  /// The least height of what is tapped in those; 0 leaves it as its content.
  final double minTapHeight;

  /// The height of the button that folds subtasks.
  final double foldHeight;

  static NudoDensity of(BuildContext context) =>
      Theme.of(context).extension<NudoDensity>() ?? comfortable;

  @override
  NudoDensity copyWith({
    double? taskRow,
    double? sectionTop,
    double? sectionBottom,
    double? homeRow,
    double? minTapHeight,
    double? foldHeight,
  }) => NudoDensity(
    taskRow: taskRow ?? this.taskRow,
    sectionTop: sectionTop ?? this.sectionTop,
    sectionBottom: sectionBottom ?? this.sectionBottom,
    homeRow: homeRow ?? this.homeRow,
    minTapHeight: minTapHeight ?? this.minTapHeight,
    foldHeight: foldHeight ?? this.foldHeight,
  );

  /// The margins change at once.
  @override
  NudoDensity lerp(NudoDensity? other, double t) => other == null || t < 0.5 ? this : other;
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
