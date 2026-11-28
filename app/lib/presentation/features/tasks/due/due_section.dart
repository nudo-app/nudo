import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/save_failure.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/presentation/features/tasks/due/due_sheet.dart';
import 'package:nudo/presentation/l10n/dates.dart';
import 'package:nudo_api/nudo_api.dart';

/// The due date and time of [task]: a row that opens the due sheet. What the sheet decides is
/// compared with the date and time the task had when it opened, and only a real change is
/// sent. The row is disabled while a write of this task is on its way (ADR 0026: nothing
/// is applied before the server answers), and shows what the task has.
class DueSection extends ConsumerWidget {
  const DueSection({super.key, required this.task});

  final Task task;

  Future<void> _open(BuildContext context, WidgetRef ref) async {
    // What the task had when the sheet opened: the change is measured against this.
    final date = task.dueDate;
    final time = task.dueTime;
    final change = await showDueSheet(
      context,
      today: ref.read(todayProvider),
      date: date,
      time: time,
    );
    if (change == null || !context.mounted) return;
    final notifier = ref.read(taskDetailControllerProvider(task.id).notifier);
    await saveOrShow(context, () => notifier.saveDue(change, date: date, time: time));
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    final today = ref.watch(todayProvider);
    final locale = Localizations.localeOf(context).toString();
    final date = task.dueDate;
    final time = task.dueTime;
    final parts = <String>[
      if (date == null)
        t.tasks.noDate
      else
        relativeDate(
          t,
          locale,
          DateTime(date.year, date.month, date.day),
          DateTime(today.year, today.month, today.day),
        ),
      if (time != null) formatTime(locale, time.hour, time.minute),
    ];
    return ListTile(
      key: const Key('task-due'),
      contentPadding: const EdgeInsets.fromLTRB(20, 0, 20, 0),
      enabled: !busy,
      leading: const Icon(Icons.event_outlined),
      title: Text(
        t.tasks.due,
        style: theme.textTheme.titleSmall?.copyWith(
          color: theme.colorScheme.onSurfaceVariant,
          fontWeight: FontWeight.w700,
        ),
      ),
      trailing: Text(parts.join(' · '), style: theme.textTheme.bodyLarge),
      onTap: () => _open(context, ref),
    );
  }
}
