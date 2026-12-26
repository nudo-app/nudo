import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/tasks/due_patch.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/domain/tasks/undo.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/save_failure.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/presentation/features/tasks/due/due_sheet.dart';
import 'package:nudo/presentation/l10n/dates.dart';
import 'package:nudo/presentation/widgets/undo_notice.dart';
import 'package:nudo_api/nudo_api.dart';

/// The due date and time of [task]: a row that opens the due sheet, and buttons that make it
/// due today or move it one day. What the sheet decides is compared with the date and time the
/// task had when it opened, and only a real change is sent. Row and buttons are disabled while
/// a write of this task is on its way (ADR 0026: nothing is applied before the server answers),
/// and the row shows what the task has.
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
    await _save(context, ref, change, date: date, time: time);
  }

  /// Moves the task to [date] without opening the sheet. The time stays.
  Future<void> _move(BuildContext context, WidgetRef ref, LocalDate date) =>
      _save(context, ref, DueChange.date(date), date: task.dueDate, time: task.dueTime);

  /// Saves [change], measured against [date] and [time], and offers to undo it.
  Future<void> _save(
    BuildContext context,
    WidgetRef ref,
    DueChange change, {
    required LocalDate? date,
    required LocalTime? time,
  }) async {
    final notifier = ref.read(taskDetailControllerProvider(task.id).notifier);
    // Read before the write: the page may be gone by the time of the notice or of its Undo.
    final writer = ref.read(taskWriterProvider.notifier);
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    final locale = Localizations.localeOf(context).toString();
    final today = ref.read(todayProvider);
    Task? saved;
    await saveOrShow(context, () async {
      saved = await notifier.saveDue(change, date: date, time: time);
      return true;
    });
    final after = saved;
    if (after == null) return;
    final undo = undoBetween(UndoField.due, task, after);
    if (undo == null) return;
    final due = after.dueDate;
    showUndoNotice(
      messenger,
      t,
      due == null
          ? t.tasks.dateRemoved
          : t.tasks.dueOn(date: _dueText(t, locale, today, due, after.dueTime)),
      undo: () => writer.undo(undo),
    );
  }

  static String _dueText(
    Translations t,
    String locale,
    LocalDate today,
    LocalDate date,
    LocalTime? time,
  ) {
    final day = relativeDate(
      t,
      locale,
      DateTime(date.year, date.month, date.day),
      DateTime(today.year, today.month, today.day),
    );
    return time == null ? day : '$day, ${formatTime(locale, time.hour, time.minute)}';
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
    final row = ListTile(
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
    Widget button(Key key, String label, LocalDate to) => OutlinedButton(
      key: key,
      onPressed: busy ? null : () => _move(context, ref, to),
      child: Text(label),
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        row,
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 0, 20, 8),
          child: Wrap(
            spacing: 8,
            runSpacing: 4,
            children: [
              if (date != today) button(const Key('due-quick-today'), t.tasks.dueToday, today),
              button(const Key('due-quick-postpone'), t.tasks.postpone, postponed(date, today)),
              if (date != null)
                button(const Key('due-quick-forward'), t.tasks.bringForward, broughtForward(date)),
            ],
          ),
        ),
      ],
    );
  }
}
