import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/complete/complete_action.dart';
import 'package:nudo/presentation/l10n/dates.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/round_checkbox.dart';
import 'package:nudo_api/nudo_api.dart';

/// A list of tasks in collapsible sections, under a title and the date. The collapsed state
/// lives only here: the completed sections start collapsed.
class TaskSections extends StatefulWidget {
  const TaskSections({
    super.key,
    required this.title,
    this.subtitle,
    required this.sections,
    required this.data,
    required this.today,
    required this.empty,
    this.showProject = false,
  });

  final String title;
  final String? subtitle;
  final List<TaskSection> sections;
  final TasksData data;
  final LocalDate today;

  /// The text when there is nothing to show.
  final String empty;

  /// Whether each row names its project.
  final bool showProject;

  @override
  State<TaskSections> createState() => _TaskSectionsState();
}

class _TaskSectionsState extends State<TaskSections> {
  final _toggled = <SectionKind, bool>{};

  bool _isOpen(SectionKind kind) => _toggled[kind] ?? !kind.completed;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final locale = Localizations.localeOf(context).toString();
    return ListView(
      // Always scrollable, so that an empty list can still be pulled down.
      physics: const AlwaysScrollableScrollPhysics(),
      padding: const EdgeInsets.only(bottom: 32),
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 8, 20, 12),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(widget.title, style: theme.textTheme.displaySmall),
              if (widget.subtitle != null)
                Text(
                  widget.subtitle!,
                  style: theme.textTheme.titleMedium?.copyWith(
                    color: theme.colorScheme.onSurfaceVariant,
                  ),
                ),
            ],
          ),
        ),
        if (widget.sections.isEmpty)
          Padding(
            padding: const EdgeInsets.all(32),
            child: Text(
              widget.empty,
              textAlign: TextAlign.center,
              style: theme.textTheme.bodyLarge?.copyWith(color: theme.colorScheme.onSurfaceVariant),
            ),
          ),
        for (final section in widget.sections) ...[
          _SectionHeader(
            kind: section.kind,
            count: section.rows.length,
            open: _isOpen(section.kind),
            onToggle: () => setState(() => _toggled[section.kind] = !_isOpen(section.kind)),
          ),
          if (_isOpen(section.kind))
            for (final row in section.rows)
              _TaskTile(
                key: ValueKey(row.task.id.value),
                row: row,
                kind: section.kind,
                data: widget.data,
                today: widget.today,
                locale: locale,
                showProject: widget.showProject,
              ),
        ],
      ],
    );
  }
}

String sectionTitle(Translations t, SectionKind kind) => switch (kind) {
  SectionKind.overdue => t.views.sectionOverdue,
  SectionKind.today => t.views.sectionToday,
  SectionKind.upcoming => t.views.sectionUpcoming,
  SectionKind.noDate => t.views.sectionNoDate,
  SectionKind.completedToday => t.views.sectionCompletedToday,
  SectionKind.completedYesterday => t.views.sectionCompletedYesterday,
};

class _SectionHeader extends StatelessWidget {
  const _SectionHeader({
    required this.kind,
    required this.count,
    required this.open,
    required this.onToggle,
  });

  final SectionKind kind;
  final int count;
  final bool open;
  final VoidCallback onToggle;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final color = kind == SectionKind.overdue ? overdueColor : theme.colorScheme.onSurfaceVariant;
    return InkWell(
      key: Key('section-${kind.name}'),
      onTap: onToggle,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(20, 14, 16, 6),
        child: Row(
          children: [
            Text(
              sectionTitle(context.t, kind),
              style: theme.textTheme.titleSmall?.copyWith(
                color: color,
                fontWeight: FontWeight.w700,
              ),
            ),
            const SizedBox(width: 8),
            Text('$count', style: theme.textTheme.titleSmall?.copyWith(color: color)),
            const Spacer(),
            Icon(open ? Icons.expand_less : Icons.expand_more, color: color),
          ],
        ),
      ),
    );
  }
}

class _TaskTile extends ConsumerWidget {
  const _TaskTile({
    super.key,
    required this.row,
    required this.kind,
    required this.data,
    required this.today,
    required this.locale,
    required this.showProject,
  });

  final TaskRow row;
  final SectionKind kind;
  final TasksData data;
  final LocalDate today;
  final String locale;
  final bool showProject;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    final task = row.task;
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    final done = task.completedAt != null;
    final muted = theme.colorScheme.onSurfaceVariant;

    final meta = <String>[];
    final due = task.dueDate;
    if (due != null && (kind == SectionKind.overdue || kind == SectionKind.upcoming)) {
      meta.add(
        relativeDate(
          t,
          locale,
          DateTime(due.year, due.month, due.day),
          DateTime(today.year, today.month, today.day),
        ),
      );
    }
    final time = task.dueTime;
    if (time != null) meta.add(formatTime(locale, time.hour, time.minute));
    if (showProject) {
      final project = data.project(task.projectId);
      if (project != null) {
        meta.add(projectName(t, isInbox: project.kind == ProjectKind.inbox, name: project.name));
      }
    }
    if (row.openSubtasks > 0) meta.add(t.views.subtasks(count: row.openSubtasks));

    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 10),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          RoundCheckbox(
            checked: done,
            busy: busy,
            onChanged: (_) => toggleTask(context, ref, task),
          ),
          const SizedBox(width: 14),
          Expanded(
            child: InkWell(
              key: Key('task-${task.id.value}'),
              onTap: () => context.router.push(TaskDetailRoute(taskId: task.id.value)),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    task.title,
                    style: theme.textTheme.titleMedium?.copyWith(
                      color: done ? muted : null,
                      decoration: done ? TextDecoration.lineThrough : null,
                    ),
                  ),
                  if (meta.isNotEmpty)
                    Text(
                      meta.join(' · '),
                      style: theme.textTheme.bodySmall?.copyWith(
                        color: kind == SectionKind.overdue ? overdueColor : muted,
                      ),
                    ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}
