import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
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

    void open() => context.router.push(TaskDetailRoute(taskId: task.id.value));
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 10),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          IntrinsicHeight(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Column(
                  children: [
                    SizedBox(height: _checkboxTop(theme)),
                    RoundCheckbox(
                      checked: done,
                      busy: busy,
                      onChanged: (_) => toggleTask(context, ref, task),
                    ),
                    // The trunk of the subtasks' tree starts under the checkbox.
                    if (row.subtasks.isNotEmpty)
                      Expanded(
                        child: CustomPaint(
                          size: const Size(RoundCheckbox.defaultSize, 0),
                          painter: _BranchPainter(
                            color: theme.colorScheme.outline,
                            last: false,
                            branch: false,
                          ),
                        ),
                      ),
                  ],
                ),
                const SizedBox(width: _titleGap),
                Expanded(
                  child: InkWell(
                    key: Key('task-${task.id.value}'),
                    onTap: open,
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          task.title,
                          style: theme.textTheme.titleMedium?.copyWith(
                            color: done ? completedColor : null,
                          ),
                        ),
                        if (meta.isNotEmpty)
                          Text(
                            meta.join(' · '),
                            style: theme.textTheme.bodySmall?.copyWith(
                              color: kind == SectionKind.overdue ? overdueColor : muted,
                            ),
                          ),
                        TaskLabels(task: task, dimmed: done),
                        // Room between the task and its first subtask, more under labels.
                        if (row.subtasks.isNotEmpty)
                          SizedBox(height: task.labels.isNotEmpty ? 12 : 6),
                      ],
                    ),
                  ),
                ),
              ],
            ),
          ),
          // The subtasks hang from the checkbox as a tree, each with its own checkbox and
          // opening its own detail.
          for (final (i, subtask) in row.subtasks.indexed)
            _SubtaskLine(
              key: ValueKey(subtask.id.value),
              task: subtask,
              last: i == row.subtasks.length - 1,
            ),
        ],
      ),
    );
  }
}

/// How far down a task's checkbox goes to sit centred on the first line of its title.
double _checkboxTop(ThemeData theme) {
  final title = theme.textTheme.titleMedium!;
  return (title.fontSize! * (title.height ?? 1.2) - RoundCheckbox.defaultSize) / 2;
}

/// The space between a task's checkbox and its title, where the subtasks' tree is drawn.
const double _titleGap = 14;

/// How far a subtask's checkbox sits from the task's: the length of its branch, from the
/// trunk under the task's checkbox.
const double _subtaskIndent = 26;

/// The space above and below each subtask's text.
const double _subtaskPadding = 7;

/// The colour of the subtasks under a task: a little darker than its title.
const _subtaskColor = Color(0xFFB4B7C2);

/// A subtask under its task: a branch of the tree, a smaller checkbox, and its title,
/// smaller and a little darker than the task's. A tap on the title opens the subtask.
class _SubtaskLine extends ConsumerWidget {
  const _SubtaskLine({super.key, required this.task, required this.last});

  final Task task;

  /// The last subtask ends the tree's trunk at its branch.
  final bool last;

  static const double _checkboxSize = 15;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    final done = task.completedAt != null;
    return IntrinsicHeight(
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          SizedBox(
            width: _subtaskIndent,
            child: CustomPaint(
              painter: _BranchPainter(color: theme.colorScheme.outline, last: last),
            ),
          ),
          Padding(
            padding: const EdgeInsets.only(top: _BranchPainter.branchY - _checkboxSize / 2),
            child: Align(
              alignment: Alignment.topCenter,
              child: RoundCheckbox(
                checked: done,
                busy: busy,
                size: _checkboxSize,
                onChanged: (_) => toggleTask(context, ref, task),
              ),
            ),
          ),
          const SizedBox(width: 10),
          Expanded(
            child: InkWell(
              key: Key('task-${task.id.value}'),
              onTap: () => context.router.push(TaskDetailRoute(taskId: task.id.value)),
              child: Padding(
                padding: const EdgeInsets.symmetric(vertical: _subtaskPadding),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      task.title,
                      style: theme.textTheme.bodyMedium?.copyWith(
                        color: done ? completedColor : _subtaskColor,
                      ),
                    ),
                    TaskLabels(task: task, dimmed: done),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// A branch of the subtasks' tree: the trunk down from the checkbox's centre, and a line to
/// the subtask at the height of its first line of text.
class _BranchPainter extends CustomPainter {
  const _BranchPainter({required this.color, required this.last, this.branch = true});

  final Color color;
  final bool last;

  /// The height of a branch: that of the middle of a subtask's first line of text.
  static const double branchY = _subtaskPadding + 10;

  /// Without it, only the trunk: the part under the checkbox, down to the first subtask.
  final bool branch;

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = color
      ..strokeWidth = 1.5;
    final x = RoundCheckbox.defaultSize / 2;
    if (!branch) {
      canvas.drawLine(Offset(x, 0), Offset(x, size.height), paint);
      return;
    }
    if (last) {
      // The trunk ends turning into the last branch with a rounded corner.
      const radius = 8.0;
      final path = Path()
        ..moveTo(x, 0)
        ..lineTo(x, branchY - radius)
        ..arcToPoint(
          Offset(x + radius, branchY),
          radius: const Radius.circular(radius),
          clockwise: false,
        )
        ..lineTo(size.width, branchY);
      canvas.drawPath(path, paint..style = PaintingStyle.stroke);
      return;
    }
    canvas
      ..drawLine(Offset(x, 0), Offset(x, size.height), paint)
      ..drawLine(Offset(x, branchY), Offset(size.width, branchY), paint);
  }

  @override
  bool shouldRepaint(_BranchPainter old) =>
      old.color != color || old.last != last || old.branch != branch;
}
