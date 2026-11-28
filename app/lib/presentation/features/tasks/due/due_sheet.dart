import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/due_patch.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/due/due_chips.dart';
import 'package:nudo/presentation/l10n/dates.dart';
import 'package:nudo_api/nudo_api.dart';

/// Opens the due sheet for a task that is due [date] at [time] (either may be null) and
/// returns what the person chose, or null if the sheet was dismissed. Each choice closes it.
Future<DueChange?> showDueSheet(
  BuildContext context, {
  required LocalDate today,
  required LocalDate? date,
  required LocalTime? time,
}) {
  return showModalBottomSheet<DueChange>(
    context: context,
    isScrollControlled: true,
    showDragHandle: true,
    builder: (context) => DueSheet(today: today, date: date, time: time),
  );
}

/// The choices of a task's due date and time: the chips, a date picker, and a time that is
/// optional (it needs a date). Everything is wall-clock (ADR 0054): dates and times are
/// `LocalDate` and `LocalTime`, and the pickers' `DateTime` is read only for its fields.
class DueSheet extends StatelessWidget {
  const DueSheet({super.key, required this.today, required this.date, required this.time});

  final LocalDate today;
  final LocalDate? date;
  final LocalTime? time;

  Future<void> _pickDate(BuildContext context) async {
    final from = date ?? today;
    final initial = DateTime(from.year, from.month, from.day);
    // The window always holds the task's own date, however far from today it is.
    final earliest = DateTime(today.year - 1, today.month, today.day);
    final latest = DateTime(today.year + 10, 12, 31);
    final picked = await showDatePicker(
      context: context,
      initialDate: initial,
      firstDate: initial.isBefore(earliest) ? initial : earliest,
      lastDate: initial.isAfter(latest) ? initial : latest,
    );
    if (picked != null && context.mounted) {
      Navigator.of(context).pop(DueChange.date(LocalDate.fromDateTime(picked)));
    }
  }

  Future<void> _pickTime(BuildContext context) async {
    final picked = await showTimePicker(
      context: context,
      initialTime: TimeOfDay(hour: time?.hour ?? 9, minute: time?.minute ?? 0),
    );
    if (picked != null && context.mounted) {
      Navigator.of(context).pop(DueChange.time(LocalTime(picked.hour, picked.minute)));
    }
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.tasks;
    final locale = Localizations.localeOf(context).toString();
    final time = this.time;
    return SafeArea(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(20, 0, 20, 16),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(t.dueSheet, style: Theme.of(context).textTheme.titleMedium),
            const SizedBox(height: 12),
            DueChips(
              today: today,
              selected: date,
              onSelected: (picked) => Navigator.of(context).pop(DueChange.date(picked)),
            ),
            const SizedBox(height: 8),
            ListTile(
              key: const Key('due-pick-date'),
              contentPadding: EdgeInsets.zero,
              leading: const Icon(Icons.calendar_month_outlined),
              title: Text(t.pickDate),
              onTap: () => _pickDate(context),
            ),
            ListTile(
              key: const Key('due-pick-time'),
              contentPadding: EdgeInsets.zero,
              leading: const Icon(Icons.schedule),
              title: Text(time == null ? t.setTime : t.changeTime),
              subtitle: time == null ? null : Text(formatTime(locale, time.hour, time.minute)),
              enabled: date != null,
              onTap: () => _pickTime(context),
            ),
            if (time != null)
              ListTile(
                key: const Key('due-remove-time'),
                contentPadding: EdgeInsets.zero,
                leading: const Icon(Icons.timer_off_outlined),
                title: Text(t.removeTime),
                onTap: () => Navigator.of(context).pop(DueChange.removeTime()),
              ),
          ],
        ),
      ),
    );
  }
}
