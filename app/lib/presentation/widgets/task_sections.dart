import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/dates.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/task_tree.dart';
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
  final _toggled = <SectionKey, bool>{};

  bool _isOpen(SectionKey key) => _toggled[key] ?? !key.completed;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final locale = Localizations.localeOf(context).toString();
    return ListView(
      // Always scrollable, so that an empty list can still be pulled down.
      physics: const AlwaysScrollableScrollPhysics(),
      // Room for the add button, so that it never covers the last task.
      padding: const EdgeInsets.only(bottom: 96),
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
            section: section.key,
            title: sectionTitle(context.t, locale, section.key, widget.today),
            count: section.rows.length,
            open: _isOpen(section.key),
            onToggle: () => setState(() => _toggled[section.key] = !_isOpen(section.key)),
          ),
          if (_isOpen(section.key))
            for (final row in section.rows)
              _TaskTile(
                key: ValueKey(row.task.id.value),
                row: row,
                section: section.key,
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

String sectionTitle(Translations t, String locale, SectionKey section, LocalDate today) =>
    switch (section) {
      KindSection(:final kind) => switch (kind) {
        SectionKind.overdue => t.views.sectionOverdue,
        SectionKind.today => t.views.sectionToday,
        SectionKind.upcoming => t.views.sectionUpcoming,
        SectionKind.noDate => t.views.sectionNoDate,
        SectionKind.completedToday => t.views.sectionCompletedToday,
        SectionKind.completedYesterday => t.views.sectionCompletedYesterday,
      },
      DaySection(:final day) => _relativeDay(t, locale, day, today),
    };

String _relativeDay(Translations t, String locale, LocalDate day, LocalDate today) => relativeDate(
  t,
  locale,
  DateTime(day.year, day.month, day.day),
  DateTime(today.year, today.month, today.day),
);

const _overdue = KindSection(SectionKind.overdue);

class _SectionHeader extends StatelessWidget {
  const _SectionHeader({
    required this.section,
    required this.title,
    required this.count,
    required this.open,
    required this.onToggle,
  });

  final SectionKey section;
  final String title;
  final int count;
  final bool open;
  final VoidCallback onToggle;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final color = section == _overdue ? overdueColor : theme.colorScheme.onSurfaceVariant;
    return InkWell(
      key: Key('section-${section.name}'),
      onTap: onToggle,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(20, 14, 16, 6),
        child: Row(
          children: [
            Text(
              title,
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

class _TaskTile extends StatelessWidget {
  const _TaskTile({
    super.key,
    required this.row,
    required this.section,
    required this.data,
    required this.today,
    required this.locale,
    required this.showProject,
  });

  final TaskRow row;
  final SectionKey section;
  final TasksData data;
  final LocalDate today;
  final String locale;
  final bool showProject;

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final task = row.task;

    final meta = <String>[];
    final due = task.dueDate;
    // Only where the section does not already say the day.
    final showDay = switch (section) {
      KindSection(:final kind) => kind == SectionKind.overdue || kind == SectionKind.upcoming,
      DaySection() => false,
    };
    if (due != null && showDay) meta.add(_relativeDay(t, locale, due, today));
    final time = task.dueTime;
    if (time != null) meta.add(formatTime(locale, time.hour, time.minute));
    if (showProject) {
      final project = data.project(task.projectId);
      if (project != null) {
        meta.add(projectName(t, isInbox: project.kind == ProjectKind.inbox, name: project.name));
      }
    }

    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 10),
      child: TaskTree(
        row: row,
        meta: meta.isEmpty ? null : meta.join(' · '),
        metaColor: section == _overdue
            ? overdueColor
            : Theme.of(context).colorScheme.onSurfaceVariant,
      ),
    );
  }
}
