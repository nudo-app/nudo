import 'package:flutter/foundation.dart' show listEquals;
import 'package:intl/intl.dart' show DateFormat;
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/stats.dart';
import 'package:nudo/domain/tasks/due_patch.dart' show addDays;
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo_api/nudo_api.dart';

/// The side of a day, and the space between two.
const heatCell = 14.0;
const heatGap = 3.0;
const _step = heatCell + heatGap;

/// The height of the row of month names over the days.
const heatHeader = 18.0;

const _gridWidth = heatWeeks * _step - heatGap;
const _height = heatHeader + 7 * _step - heatGap;

/// Calendar days, counted at midnight UTC so that a clock change is not a day.
int _daysBetween(LocalDate from, LocalDate to) => DateTime.utc(
  to.year,
  to.month,
  to.day,
).difference(DateTime.utc(from.year, from.month, from.day)).inDays;

/// The colours of the heat levels, 0 (nothing completed) to 4: four intensities of the primary
/// colour over the surface of an empty day.
List<Color> heatColors(ColorScheme scheme) => [
  scheme.surfaceContainerHighest,
  for (final strength in const [0.3, 0.53, 0.76, 1.0])
    Color.lerp(scheme.surfaceContainerHighest, scheme.primary, strength)!,
];

/// The heat map of the 53 weeks that end in the one of [today]: a column per week, Monday on
/// top, under the names of the months. It starts at the current week and scrolls back. A tap on
/// a day writes its date and its number under it, so that colour is not the only way to read it.
class HeatMap extends StatefulWidget {
  const HeatMap({super.key, required this.stats, required this.today});

  final Stats stats;
  final LocalDate today;

  @override
  State<HeatMap> createState() => _HeatMapState();
}

class _HeatMapState extends State<HeatMap> {
  LocalDate? _selected;

  void _tap(Offset at, LocalDate start) {
    final week = (at.dx / _step).floor();
    final weekday = ((at.dy - heatHeader) / _step).floor();
    if (week < 0 || week >= heatWeeks || weekday < 0 || weekday > 6) return;
    final day = addDays(start, week * 7 + weekday);
    // The days to come are not painted.
    if (day.compareTo(widget.today) > 0) return;
    setState(() => _selected = day);
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.stats;
    final theme = Theme.of(context);
    final locale = Localizations.localeOf(context).toString();
    final start = heatStart(widget.today);
    final daily = widget.stats.daily(start, widget.today);
    final cuts = heatCuts(daily);
    var selected = _selected;
    // A new day can leave the one that was tapped out of the map.
    if (selected != null && selected.compareTo(start) < 0) selected = null;
    DateTime date(LocalDate day) => DateTime(day.year, day.month, day.day);

    final labelStyle = theme.textTheme.labelSmall!.copyWith(
      color: theme.colorScheme.onSurfaceVariant,
    );
    final scaler = MediaQuery.textScalerOf(context).clamp(maxScaleFactor: 1.2);
    final months = <(int, String)>[];
    int? month;
    for (var week = 0; week < heatWeeks; week++) {
      final monday = addDays(start, week * 7);
      if (monday.month != month) months.add((week, DateFormat.MMM(locale).format(date(monday))));
      month = monday.month;
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // Monday, Wednesday and Friday, which stay while the weeks scroll.
            ExcludeSemantics(
              child: SizedBox(
                width: 32,
                height: _height,
                child: Stack(
                  children: [
                    for (final weekday in const [0, 2, 4])
                      Positioned(
                        top: heatHeader + weekday * _step,
                        left: 0,
                        height: heatCell,
                        child: Text(
                          DateFormat.E(locale).format(date(addDays(start, weekday))),
                          style: labelStyle.copyWith(height: 1.2),
                          textScaler: scaler,
                        ),
                      ),
                  ],
                ),
              ),
            ),
            Expanded(
              child: Semantics(
                key: const Key('heat-summary'),
                container: true,
                label: t.yearSummary(
                  tasks: t.tasksCompleted(n: daily.fold(0, (sum, count) => sum + count)),
                  days: t.days(n: daily.where((count) => count > 0).length),
                ),
                child: SingleChildScrollView(
                  scrollDirection: Axis.horizontal,
                  // Its start is the end: the current week.
                  reverse: true,
                  child: GestureDetector(
                    excludeFromSemantics: true,
                    onTapUp: (details) => _tap(details.localPosition, start),
                    child: CustomPaint(
                      key: const Key('heat-map'),
                      size: const Size(_gridWidth, _height),
                      painter: _HeatPainter(
                        levels: [for (final count in daily) heat(count, cuts)],
                        colors: heatColors(theme.colorScheme),
                        months: months,
                        labelStyle: labelStyle,
                        textScaler: scaler,
                        selected: selected == null ? null : _daysBetween(start, selected),
                        outline: theme.colorScheme.onSurface,
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ],
        ),
        if (selected != null)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Semantics(
              liveRegion: true,
              child: Text(
                key: const Key('heat-day'),
                t.day(
                  date: DateFormat.yMMMEd(locale).format(date(selected)),
                  tasks: t.tasksCompleted(n: widget.stats.completedOn(selected)),
                ),
                style: theme.textTheme.bodyMedium,
              ),
            ),
          ),
      ],
    );
  }
}

class _HeatPainter extends CustomPainter {
  _HeatPainter({
    required this.levels,
    required this.colors,
    required this.months,
    required this.labelStyle,
    required this.textScaler,
    required this.selected,
    required this.outline,
  });

  /// The level of each day from the first Monday to today.
  final List<int> levels;
  final List<Color> colors;

  /// The first week of each month, with its name.
  final List<(int, String)> months;
  final TextStyle labelStyle;
  final TextScaler textScaler;

  /// The index in [levels] of the tapped day.
  final int? selected;
  final Color outline;

  static RRect _cell(int index) => RRect.fromRectAndRadius(
    Rect.fromLTWH(index ~/ 7 * _step, heatHeader + index % 7 * _step, heatCell, heatCell),
    const Radius.circular(3),
  );

  @override
  void paint(Canvas canvas, Size size) {
    // The names give way to each other.
    var free = 0.0;
    for (final (week, name) in months) {
      final x = week * _step;
      if (x < free) continue;
      final text = TextPainter(
        text: TextSpan(text: name, style: labelStyle),
        textDirection: TextDirection.ltr,
        textScaler: textScaler,
      )..layout();
      if (x + text.width <= size.width) {
        text.paint(canvas, Offset(x, 0));
        free = x + text.width + 4;
      }
      text.dispose();
    }
    final fill = Paint();
    for (final (index, level) in levels.indexed) {
      canvas.drawRRect(_cell(index), fill..color = colors[level]);
    }
    if (selected case final index?) {
      canvas.drawRRect(
        _cell(index),
        Paint()
          ..style = PaintingStyle.stroke
          ..strokeWidth = 2
          ..color = outline,
      );
    }
  }

  @override
  bool shouldRepaint(_HeatPainter old) =>
      !listEquals(old.levels, levels) ||
      !listEquals(old.colors, colors) ||
      !listEquals(old.months, months) ||
      old.labelStyle != labelStyle ||
      old.textScaler != textScaler ||
      old.selected != selected ||
      old.outline != outline;
}
