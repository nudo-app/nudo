import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/label_filter_provider.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_filter_pills.dart';
import 'package:nudo/presentation/l10n/dates.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/l10n/stage_name.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/reorderable_task_rows.dart';
import 'package:nudo/presentation/widgets/selection_scope.dart';
import 'package:nudo/presentation/widgets/task_tree.dart';
import 'package:nudo_api/nudo_api.dart';

/// What goes under the older completed tasks: the way to load more of them, or why they
/// could not be loaded.
class OlderTasksFooter {
  const OlderTasksFooter({
    required this.left,
    required this.loading,
    required this.firstLoad,
    required this.error,
    required this.onLoadMore,
    required this.onRetry,
  });

  /// How many are still on the server.
  final int left;
  final bool loading;

  /// Loading with no answer yet: what there is to show is not known.
  final bool firstLoad;
  final Object? error;
  final VoidCallback onLoadMore;
  final VoidCallback onRetry;

  /// Whether the section shows even with no rows: there is something to do in it.
  bool get needed => left > 0 || error != null;
}

/// A list of tasks in collapsible sections, under a title, the date and the pills of the
/// label filter. The collapsed state lives only here: the completed sections start collapsed.
class TaskSections extends ConsumerStatefulWidget {
  const TaskSections({
    super.key,
    required this.title,
    this.subtitle,
    required this.sections,
    required this.data,
    required this.today,
    required this.empty,
    this.showProject = false,
    this.project,
    this.older,
    this.reorderable = false,
  });

  final String title;
  final String? subtitle;
  final List<TaskSection> sections;
  final TasksData data;
  final LocalDate today;

  /// The text when there is nothing to show and no label filter.
  final String empty;

  /// Whether each row names its project.
  final bool showProject;

  /// The project of the view, if it is one's: its stages name the stage sections.
  final ProjectId? project;

  /// Only while every completed task is shown: the foot of the older ones.
  final OlderTasksFooter? older;

  /// Whether the tasks of Today and No date can be dragged to reorder them: only a project
  /// shows its order. The other sections go by date or by when they were completed.
  final bool reorderable;

  @override
  ConsumerState<TaskSections> createState() => _TaskSectionsState();
}

class _TaskSectionsState extends ConsumerState<TaskSections> {
  final _toggled = <SectionKey, bool>{};

  /// A reorder is being saved. Not disposed: the save may end after the page is gone.
  final _saving = ValueNotifier(false);

  bool _isOpen(SectionKey key) => _toggled[key] ?? !key.completed;

  bool _reorders(SectionKey key) =>
      widget.reorderable &&
      (key == const KindSection(SectionKind.today) || key == const KindSection(SectionKind.noDate));

  /// Unmarks what the list no longer shows, because a reload took it out, its task was
  /// folded or its section collapsed: nothing that is not seen stays marked.
  void _retain(SelectionScope selection, Set<TaskId> marked, Set<TaskId> folded) {
    final shown = {
      for (final section in widget.sections)
        if (_isOpen(section.key))
          for (final row in section.rows) ...[
            row.task.id,
            for (final line in visibleSubtasks(row, folded)) line.task.id,
          ],
    };
    if (shown.containsAll(marked)) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) selection.onRetain(shown);
    });
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final locale = Localizations.localeOf(context).toString();
    final older = widget.older;
    final filtered = !ref.watch(labelFilterControllerProvider).isEmpty;
    // The factory view has all its completed tasks in one section.
    final olderKey = widget.sections.any((s) => s.key is FactoryDoneSection)
        ? const FactoryDoneSection()
        : const KindSection(SectionKind.completedOlder);
    final project = widget.project == null ? null : widget.data.project(widget.project!);
    // With a filter and no match at all there is no section to hold the older footer: it goes
    // under the text that says so.
    final noMatches = filtered && widget.sections.isEmpty;
    final sections = [
      ...widget.sections,
      // The last section, so it goes at the end when it has no rows yet.
      if (!noMatches &&
          older != null &&
          older.needed &&
          widget.sections.every((s) => s.key != olderKey))
        TaskSection(olderKey, const []),
    ];
    final selection = SelectionScope.maybeOf(context);
    final marked = selection?.marked;
    final selecting = marked != null;
    final folded = ref.watch(
      viewSettingsControllerProvider.select((settings) => settings.value?.folded),
    );
    if (marked != null) _retain(selection!, marked, folded ?? const {});
    Widget tile(SectionKey section, TaskRow row, [DragHandle? dragHandle]) => _TaskTile(
      key: ValueKey(row.task.id.value),
      row: row,
      section: section,
      data: widget.data,
      today: widget.today,
      locale: locale,
      showProject: widget.showProject,
      dragHandle: dragHandle,
    );
    return CustomScrollView(
      // Always scrollable, so that an empty list can still be pulled down.
      physics: const AlwaysScrollableScrollPhysics(),
      slivers: [
        SliverList.list(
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
            const LabelFilterPills(),
            if (sections.isEmpty && !(older?.firstLoad ?? false))
              Padding(
                padding: const EdgeInsets.all(32),
                child: Text(
                  filtered ? context.t.views.emptyLabels : widget.empty,
                  textAlign: TextAlign.center,
                  style: theme.textTheme.bodyLarge?.copyWith(
                    color: theme.colorScheme.onSurfaceVariant,
                  ),
                ),
              ),
            if (noMatches && older != null && older.needed) _OlderFooter(older),
          ],
        ),
        for (final section in sections) ...[
          SliverToBoxAdapter(
            key: ValueKey('header-${section.key.name}'),
            child: _SectionHeader(
              section: section.key,
              title: sectionTitle(context.t, locale, section.key, widget.today, project),
              count: section.count,
              open: _isOpen(section.key),
              onToggle: () => setState(() => _toggled[section.key] = !_isOpen(section.key)),
            ),
          ),
          if (_isOpen(section.key))
            if (_reorders(section.key))
              ReorderableTaskRows(
                key: ValueKey('rows-${section.key.name}'),
                rows: section.rows,
                // No date paints the newest first, against the server's order.
                reversed: section.key == const KindSection(SectionKind.noDate),
                saving: _saving,
                // A subtask whose task is not here has no siblings among these rows.
                // Nothing is dragged while selecting.
                canDrag: (row) => !selecting && row.task.parentId == null,
                itemBuilder: (row, dragHandle) => tile(section.key, row, dragHandle),
              )
            else
              SliverList.list(
                key: ValueKey('rows-${section.key.name}'),
                children: [for (final row in section.rows) tile(section.key, row)],
              ),
          if (older != null && section.key == olderKey && _isOpen(olderKey))
            SliverToBoxAdapter(child: _OlderFooter(older)),
        ],
        // Room for the add button, so that it never covers the last task.
        const SliverToBoxAdapter(child: SizedBox(height: 96)),
      ],
    );
  }
}

/// The name of a section; [project] is the one of the view, for the names of its stages.
String sectionTitle(
  Translations t,
  String locale,
  SectionKey section,
  LocalDate today, [
  ProjectSummary? project,
]) => switch (section) {
  KindSection(:final kind) => switch (kind) {
    SectionKind.overdue => t.views.sectionOverdue,
    SectionKind.today => t.views.sectionToday,
    SectionKind.upcoming => t.views.sectionUpcoming,
    SectionKind.noDate => t.views.sectionNoDate,
    SectionKind.completedToday => t.views.sectionCompletedToday,
    SectionKind.completedYesterday => t.views.sectionCompletedYesterday,
    SectionKind.completedOlder => t.views.sectionCompletedOlder,
  },
  DaySection(:final day) => _relativeDay(t, locale, day, today),
  StageSection(:final stage) => stageName(t, stage, stageDefOf(project, stage)),
  FactoryDoneSection() => t.views.sectionCompletedOlder,
};

String _relativeDay(Translations t, String locale, LocalDate day, LocalDate today) => relativeDate(
  t,
  locale,
  DateTime(day.year, day.month, day.day),
  DateTime(today.year, today.month, today.day),
);

const _overdue = KindSection(SectionKind.overdue);

class _OlderFooter extends StatelessWidget {
  const _OlderFooter(this.older);

  final OlderTasksFooter older;

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final error = older.error;
    final Widget child;
    if (older.loading) {
      child = const Center(child: CircularProgressIndicator());
    } else if (error != null) {
      child = Column(
        children: [
          Text(errorMessage(t, error), textAlign: TextAlign.center),
          TextButton(
            key: const Key('older-retry'),
            onPressed: older.onRetry,
            child: Text(t.views.retry),
          ),
        ],
      );
    } else if (older.left > 0) {
      child = Center(
        child: TextButton(
          key: const Key('load-more'),
          onPressed: older.onLoadMore,
          child: Text(t.views.loadMore(n: older.left)),
        ),
      );
    } else {
      return const SizedBox.shrink();
    }
    return Padding(padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 8), child: child);
  }
}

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
    final density = NudoDensity.of(context);
    final color = section == _overdue
        ? NudoColors.of(context).overdue
        : theme.colorScheme.onSurfaceVariant;
    return InkWell(
      key: Key('section-${section.name}'),
      onTap: onToggle,
      child: ConstrainedBox(
        constraints: BoxConstraints(minHeight: density.minTapHeight),
        child: Padding(
          padding: EdgeInsets.fromLTRB(20, density.sectionTop, 16, density.sectionBottom),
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
      ),
    );
  }
}

class _TaskTile extends ConsumerWidget {
  const _TaskTile({
    super.key,
    required this.row,
    required this.section,
    required this.data,
    required this.today,
    required this.locale,
    required this.showProject,
    this.dragHandle,
  });

  final TaskRow row;
  final SectionKey section;
  final TasksData data;
  final LocalDate today;
  final String locale;
  final bool showProject;
  final DragHandle? dragHandle;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final task = row.task;

    final meta = <String>[];
    final due = task.dueDate;
    // Only where the section does not already say the day.
    final showDay = switch (section) {
      KindSection(:final kind) => kind == SectionKind.overdue || kind == SectionKind.upcoming,
      DaySection() || FactoryDoneSection() => false,
      StageSection() => true,
    };
    // In a stage the dates are mixed: each row says whether it is late.
    final late =
        section == _overdue ||
        (section is StageSection &&
            task.completedAt == null &&
            due != null &&
            due.compareTo(today) < 0);
    if (due != null && showDay) meta.add(_relativeDay(t, locale, due, today));
    final time = task.dueTime;
    if (time != null) meta.add(formatTime(locale, time.hour, time.minute));
    if (showProject) {
      final project = data.project(task.projectId);
      if (project != null) {
        meta.add(projectName(t, isInbox: project.kind == ProjectKind.inbox, name: project.name));
      }
    }

    // With a minimum to tap, the room above and below is part of what is tapped; under a
    // task with subtasks it goes after the last one.
    final density = NudoDensity.of(context);
    final inside = density.minTapHeight > 0;
    // Folded ones are not under it.
    final folded = ref.watch(
      viewSettingsControllerProvider.select((settings) => settings.value?.folded),
    );
    final last = visibleSubtasks(row, folded ?? const {}).isEmpty;
    return Padding(
      padding: EdgeInsets.fromLTRB(
        20,
        inside ? 0 : density.taskRow,
        20,
        inside && last ? 0 : density.taskRow,
      ),
      child: TaskTree(
        headInset: inside
            ? EdgeInsets.only(top: density.taskRow, bottom: last ? density.taskRow : 0)
            : null,
        row: row,
        folds: true,
        dragHandle: dragHandle,
        meta: meta.isEmpty ? null : meta.join(' · '),
        metaColor: late
            ? NudoColors.of(context).overdue
            : Theme.of(context).colorScheme.onSurfaceVariant,
      ),
    );
  }
}
