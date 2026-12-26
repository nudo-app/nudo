import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/stats_provider.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/stats.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/stats/heat_map.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/navigation/leave_gone_project.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/view_frame.dart';
import 'package:nudo_api/nudo_api.dart';

/// The statistics of every project.
@RoutePage()
class StatsPage extends StatelessWidget {
  const StatsPage({super.key});

  @override
  Widget build(BuildContext context) => const _StatsView();
}

/// The statistics of one project.
@RoutePage()
class ProjectStatsPage extends StatelessWidget {
  const ProjectStatsPage({super.key, @PathParam('projectId') required this.projectId});

  final String projectId;

  @override
  Widget build(BuildContext context) => _StatsView(project: ProjectId(projectId));
}

class _StatsView extends ConsumerWidget {
  const _StatsView({this.project});

  /// Every project when null.
  final ProjectId? project;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return ViewFrame(
      builder: (context, data) {
        final id = project;
        if (id != null && data.project(id) == null) {
          // Lost while the page was open (removed from it, or deleted).
          WidgetsBinding.instance.addPostFrameCallback((_) {
            if (context.mounted) unawaited(leaveGoneProject(context, ref));
          });
          return ListView();
        }
        return _Stats(data: data, project: id);
      },
    );
  }
}

class _Stats extends ConsumerWidget {
  const _Stats({required this.data, required this.project});

  final TasksData data;
  final ProjectId? project;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.stats;
    final theme = Theme.of(context);
    final stats = ref.watch(statsProvider(project));
    final summary = project == null ? null : data.project(project!);
    return ListView(
      physics: const AlwaysScrollableScrollPhysics(),
      padding: const EdgeInsets.fromLTRB(20, 0, 20, 32),
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(vertical: 4),
          child: Text(t.title, style: theme.textTheme.displaySmall),
        ),
        Padding(
          padding: const EdgeInsets.only(bottom: 16),
          child: Text(
            summary == null
                ? context.t.views.all
                : projectName(
                    context.t,
                    isInbox: summary.kind == ProjectKind.inbox,
                    name: summary.name,
                  ),
            style: theme.textTheme.titleMedium,
          ),
        ),
        // What is already shown stays while a later read runs or fails.
        if (stats.value case final value?)
          ..._figures(context, ref, value, summary)
        else if (stats.isLoading)
          const Padding(
            padding: EdgeInsets.all(24),
            child: Center(child: CircularProgressIndicator()),
          )
        else if (stats.error case NudoApiException(kind: NudoApiExceptionKind.serverTooOld))
          Text(t.unsupported, textAlign: TextAlign.center)
        else ...[
          Text(errorMessage(context.t, stats.error!), textAlign: TextAlign.center),
          const SizedBox(height: 16),
          Center(
            child: FilledButton(
              onPressed: () => ref.invalidate(statsProvider(project)),
              child: Text(context.t.views.retry),
            ),
          ),
        ],
      ],
    );
  }

  List<Widget> _figures(BuildContext context, WidgetRef ref, Stats stats, ProjectSummary? summary) {
    final t = context.t.stats;
    final today = ref.watch(todayProvider);
    final month = monthStart(today);
    // The counts of the lists: of the project, or of every project.
    final counted = summary == null ? data.projects : [summary];
    final open = counted.fold(0, (sum, project) => sum + project.openTasks);
    final overdue = counted.fold(0, (sum, project) => sum + project.overdueTasks);
    final cards = [
      _Card(
        figure: _Figure.today,
        title: context.t.common.today,
        value: '${stats.completedOn(today)}',
      ),
      _Card(
        figure: _Figure.open,
        title: t.open,
        value: '$open',
        alert: overdue > 0 ? t.overdue(n: overdue) : null,
      ),
      _Card(
        figure: _Figure.week,
        title: t.week,
        value: '${stats.completedBetween(weekStart(today), today)}',
      ),
      _Card(
        figure: _Figure.month,
        title: t.month,
        value: '${stats.completedBetween(month, today)}',
      ),
      _Card(
        figure: _Figure.active,
        title: t.activeDays,
        value: '${stats.activeDays(month, today)}/${today.day}',
      ),
      _Card(figure: _Figure.streak, title: t.streak, value: '${stats.streak(today)}'),
    ];
    return [
      for (var i = 0; i < cards.length; i += 2)
        Padding(
          padding: const EdgeInsets.only(bottom: 8),
          child: IntrinsicHeight(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Expanded(child: cards[i]),
                const SizedBox(width: 8),
                Expanded(child: cards[i + 1]),
              ],
            ),
          ),
        ),
      const SizedBox(height: 16),
      HeatMap(stats: stats, today: today),
      if (stats.isEmpty)
        Padding(
          padding: const EdgeInsets.only(top: 16),
          child: Text(
            t.empty,
            textAlign: TextAlign.center,
            style: TextStyle(color: Theme.of(context).colorScheme.onSurfaceVariant),
          ),
        ),
    ];
  }
}

/// What the cards count; their names are the keys of the tests.
enum _Figure { today, open, week, month, active, streak }

/// A figure with its name, and what is wrong with it in [alert].
class _Card extends StatelessWidget {
  _Card({required this.figure, required this.title, required this.value, this.alert})
    : super(key: ValueKey('stat-${figure.name}'));

  final _Figure figure;
  final String title;
  final String value;
  final String? alert;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return MergeSemantics(
      child: Container(
        padding: const EdgeInsets.all(12),
        decoration: BoxDecoration(
          color: theme.colorScheme.surfaceContainerHighest,
          borderRadius: BorderRadius.circular(12),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              title,
              style: theme.textTheme.labelLarge?.copyWith(
                color: theme.colorScheme.onSurfaceVariant,
              ),
            ),
            Text(value, style: theme.textTheme.headlineMedium),
            if (alert case final alert?)
              Text(alert, style: TextStyle(color: NudoColors.of(context).overdue)),
          ],
        ),
      ),
    );
  }
}
