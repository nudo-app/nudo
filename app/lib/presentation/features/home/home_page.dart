import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/me_provider.dart';
import 'package:nudo/domain/providers/members_provider.dart';
import 'package:nudo/domain/providers/project_writer.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/members/invitation_tile.dart';
import 'package:nudo/presentation/features/news/news_sheet.dart';
import 'package:nudo/presentation/features/search/search_button.dart';
import 'package:nudo/presentation/features/tasks/project_dialogs.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/server_notice.dart';
import 'package:nudo/presentation/widgets/view_frame.dart';
import 'package:nudo_api/nudo_api.dart';

/// The list of lists: Today, Upcoming, All and the projects in the server order (the inbox first),
/// each with its counter, and the overdue ones in red. Invitations to a project come first,
/// and the way to a new list last.
@RoutePage()
class HomePage extends ConsumerWidget implements AutoRouteWrapper {
  const HomePage({super.key});

  @override
  Widget wrappedRoute(BuildContext context) => NewsAtStartOpener(child: this);

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final today = ref.watch(todayProvider);
    // Only the admin invites; while `/me` loads, or if it fails, there is no button.
    final isAdmin = ref.watch(meProvider).value?.isAdmin ?? false;
    // Extra to the lists: if they fail to load, the Home is still whole.
    final invitations = ref.watch(invitationsProvider).value ?? const <ProjectInvitation>[];
    return ViewFrame(
      header: const ServerTooOldNotice(),
      actions: [
        const SearchButton(),
        IconButton(
          key: const Key('settings'),
          icon: const Icon(Icons.settings_outlined),
          tooltip: context.t.settings.title,
          onPressed: () => unawaited(context.router.push(const SettingsRoute())),
        ),
        if (isAdmin)
          IconButton(
            key: const Key('invite'),
            icon: const Icon(Icons.person_add_outlined),
            tooltip: context.t.users.invite,
            onPressed: () => unawaited(context.router.push(const InviteRoute())),
          ),
      ],
      builder: (context, data) {
        final t = context.t;
        final todayTotals = todayCounts(data, today);
        // Remembers the list without waiting for the write: a failure only means the app
        // opens on Today next time.
        void open(LastView view) {
          unawaited(ref.read(appStartupProvider.notifier).remember(view));
          unawaited(context.router.push(routeFor(view)));
        }

        return ListView(
          physics: const AlwaysScrollableScrollPhysics(),
          padding: const EdgeInsets.only(bottom: 32),
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 8, 20, 12),
              child: Text(t.views.lists, style: Theme.of(context).textTheme.displaySmall),
            ),
            for (final invitation in invitations)
              InvitationTile(
                key: ValueKey('invitation-${invitation.projectId.value}'),
                invitation: invitation,
              ),
            if (invitations.isNotEmpty) const Divider(height: 24),
            _ListTile(
              key: const Key('list-today'),
              icon: Icons.today_outlined,
              title: t.common.today,
              open: todayTotals.open,
              overdue: todayTotals.overdue,
              onTap: () => open(const TodayView()),
            ),
            _ListTile(
              key: const Key('list-upcoming'),
              icon: Icons.event_outlined,
              title: t.views.upcoming,
              open: upcomingCount(data, today),
              onTap: () => open(const UpcomingView()),
            ),
            _ListTile(
              key: const Key('list-all'),
              icon: Icons.all_inbox_outlined,
              title: t.views.all,
              open: _openTasks(data),
              onTap: () => open(const AllView()),
            ),
            const Divider(height: 24),
            for (final project in data.projects)
              _ListTile(
                key: ValueKey(project.id.value),
                icon: switch (project) {
                  ProjectSummary(kind: ProjectKind.inbox) => Icons.inbox_outlined,
                  ProjectSummary(shared: true) => Icons.folder_shared_outlined,
                  _ => Icons.folder_outlined,
                },
                title: projectName(
                  t,
                  isInbox: project.kind == ProjectKind.inbox,
                  name: project.name,
                ),
                open: project.openTasks,
                overdue: project.overdueTasks,
                onTap: () => open(ProjectView(project.id)),
              ),
            _NewListTile(
              key: const Key('new-list'),
              onCreated: (id) {
                // The reload after creating it may have failed, and its page needs it.
                if (!context.mounted) return;
                if (ref.read(tasksSnapshotProvider).value?.project(id) == null) return;
                open(ProjectView(id));
              },
            ),
          ],
        );
      },
    );
  }

  /// The server counts the open tasks of every level, subtasks included, like the TUI.
  int _openTasks(TasksData data) =>
      data.projects.fold(0, (sum, project) => sum + project.openTasks);
}

/// Creates a list, once the server is known to be able to.
class _NewListTile extends ConsumerStatefulWidget {
  const _NewListTile({super.key, required this.onCreated});

  final void Function(ProjectId id) onCreated;

  @override
  ConsumerState<_NewListTile> createState() => _NewListTileState();
}

class _NewListTileState extends ConsumerState<_NewListTile> {
  /// Set from the tap until the dialog closes, so that a second tap opens nothing.
  var _busy = false;

  Future<void> _create() async {
    if (_busy) return;
    _busy = true;
    // The row may scroll away, and be disposed, while the new list is added above it.
    final onCreated = widget.onCreated;
    final t = context.t;
    final messenger = ScaffoldMessenger.of(context);
    final writer = ref.read(projectWriterProvider.notifier);
    try {
      await writer.checkCanCreate();
      // Not over another page, if the person moved on while it was checking.
      if (!mounted || ModalRoute.of(context)?.isCurrent != true) return;
      var unanswered = false;
      final id = await showNewListDialog(context, onUnanswered: () => unanswered = true);
      if (id != null) {
        onCreated(id);
      } else if (unanswered) {
        // The list may have been made: unseen, it would be made again.
        await writer.reload();
      }
    } on Object catch (error) {
      messenger
        ..hideCurrentSnackBar()
        ..showSnackBar(SnackBar(content: Text(errorMessage(t, error))));
    } finally {
      _busy = false;
    }
  }

  @override
  Widget build(BuildContext context) => _ListTile(
    icon: Icons.add,
    title: context.t.projects.newList,
    onTap: () => unawaited(_create()),
  );
}

class _ListTile extends StatelessWidget {
  const _ListTile({
    super.key,
    required this.icon,
    required this.title,
    this.open,
    this.overdue = 0,
    required this.onTap,
  });

  final IconData icon;
  final String title;

  /// The open tasks; null for a row that is not a list.
  final int? open;
  final int overdue;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final muted = theme.colorScheme.onSurfaceVariant;
    final density = NudoDensity.of(context);
    return InkWell(
      onTap: onTap,
      child: ConstrainedBox(
        constraints: BoxConstraints(minHeight: density.minTapHeight),
        child: Padding(
          padding: EdgeInsets.symmetric(horizontal: 20, vertical: density.homeRow),
          child: Row(
            children: [
              Icon(icon, color: muted),
              const SizedBox(width: 16),
              Expanded(child: Text(title, style: theme.textTheme.titleMedium)),
              if (overdue > 0)
                Padding(
                  padding: const EdgeInsets.only(right: 12),
                  child: Text(
                    '$overdue',
                    key: const Key('overdue-count'),
                    style: theme.textTheme.titleMedium?.copyWith(
                      color: NudoColors.of(context).overdue,
                    ),
                  ),
                ),
              if (open case final open?)
                Text('$open', style: theme.textTheme.titleMedium?.copyWith(color: muted)),
            ],
          ),
        ),
      ),
    );
  }
}
