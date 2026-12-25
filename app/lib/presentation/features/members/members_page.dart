import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/me_provider.dart';
import 'package:nudo/domain/providers/members_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/widgets/view_frame.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart';

/// The people a project is shared with, and the invited ones. The owner invites people from the instance and removes
/// editors; an editor can leave the project. Removing and leaving ask first.
@RoutePage()
class MembersPage extends ConsumerWidget {
  const MembersPage({super.key, @PathParam('projectId') required this.projectId});

  final String projectId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final id = ProjectId(projectId);
    return ViewFrame(
      builder: (context, data) {
        final project = data.project(id);
        if (project == null) {
          // Lost while the page was open (removed by the owner, or deleted): there is
          // nothing left to show. Only with data, so offline never gets here.
          WidgetsBinding.instance.addPostFrameCallback((_) {
            if (context.mounted) unawaited(_goToToday(context, ref));
          });
          return ListView();
        }
        return _Members(project: project);
      },
    );
  }
}

/// Forgets the last view and shows Today over the Home, as [ProjectPage] does for a project
/// that is gone.
Future<void> _goToToday(BuildContext context, WidgetRef ref) async {
  unawaited(
    ref.read(storageServiceProvider).setLastView(null).then<void>((_) {}, onError: (Object _) {}),
  );
  context.router.popUntilRoot();
  await context.router.push(const TodayRoute());
}

class _Members extends ConsumerWidget {
  const _Members({required this.project});

  final ProjectSummary project;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.members;
    final theme = Theme.of(context);
    final members = ref.watch(membersProvider(project.id));
    final me = ref.watch(meProvider).value;
    final isOwner = project.role == Role.owner;
    return ListView(
      physics: const AlwaysScrollableScrollPhysics(),
      padding: const EdgeInsets.only(bottom: 32),
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 8, 20, 4),
          child: Text(t.title, style: theme.textTheme.displaySmall),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 0, 20, 12),
          child: Text(project.name, style: theme.textTheme.titleMedium),
        ),
        if (members.hasError && !members.hasValue)
          ListTile(
            key: const Key('members-error'),
            title: Text(errorMessage(context.t, members.error!)),
          ),
        if (members.value case final list?)
          for (final member in list)
            ListTile(
              key: ValueKey('member-${member.userId}'),
              leading: Icon(
                member.role == Role.owner ? Icons.shield_outlined : Icons.person_outline,
              ),
              title: Text(member.name),
              subtitle: _subtitle(context, member, me),
              trailing: isOwner && member.role == Role.editor
                  ? IconButton(
                      key: ValueKey('remove-${member.userId}'),
                      icon: const Icon(Icons.person_remove_outlined),
                      tooltip: t.remove(name: member.name),
                      onPressed: () => unawaited(_remove(context, ref, member)),
                    )
                  : null,
            )
        else if (!members.hasError)
          const Padding(
            padding: EdgeInsets.all(24),
            child: Center(child: CircularProgressIndicator()),
          ),
        const SizedBox(height: 16),
        if (isOwner)
          Center(
            child: FilledButton.tonalIcon(
              key: const Key('add-member'),
              icon: const Icon(Icons.person_add_outlined),
              label: Text(t.add),
              onPressed: () => unawaited(_add(context, ref)),
            ),
          )
        else if (me != null)
          Center(
            child: OutlinedButton.icon(
              key: const Key('leave-project'),
              icon: const Icon(Icons.logout),
              label: Text(t.leave),
              onPressed: () => unawaited(_leave(context, ref, me)),
            ),
          ),
      ],
    );
  }

  Widget? _subtitle(BuildContext context, ProjectMember member, User? me) {
    final t = context.t.members;
    final marks = [
      if (member.role == Role.owner) t.owner,
      if (member.pending) t.invited,
      if (member.userId == me?.id) t.you,
    ];
    return marks.isEmpty ? null : Text(marks.join(' · '));
  }

  Future<void> _add(BuildContext context, WidgetRef ref) async {
    final user = await showModalBottomSheet<User>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (_) => _AddSheet(project: project.id),
    );
    if (user == null || !context.mounted) return;
    await _write(
      context,
      () => ref.read(memberWriterProvider.notifier).add(project.id, user.id),
      keyTakenBy: user.name,
    );
  }

  Future<void> _remove(BuildContext context, WidgetRef ref, ProjectMember member) async {
    final t = context.t.members;
    final sure = await _confirm(
      context,
      title: member.pending ? t.takeBackTitle(name: member.name) : t.removeTitle(name: member.name),
      body: member.pending ? t.takeBackBody(name: member.name) : t.removeBody(name: member.name),
      action: member.pending ? t.takeBackConfirm : t.removeConfirm,
    );
    if (!sure || !context.mounted) return;
    await _write(
      context,
      () => ref.read(memberWriterProvider.notifier).remove(project.id, member.userId),
    );
  }

  Future<void> _leave(BuildContext context, WidgetRef ref, User me) async {
    final t = context.t.members;
    final sure = await _confirm(
      context,
      title: t.leaveTitle,
      body: t.leaveBody,
      action: t.leaveConfirm,
    );
    if (!sure || !context.mounted) return;
    final writer = ref.read(memberWriterProvider.notifier);
    try {
      await writer.leave(project.id, me.id);
    } on Object catch (error) {
      if (context.mounted) _say(context, errorMessage(context.t, error));
      return;
    }
    // Already gone if the live stream got there first.
    if (context.mounted) await _goToToday(context, ref);
    unawaited(writer.reload().then<void>((_) {}, onError: (Object _) {}));
  }

  /// Runs a write and says why it failed; [keyTakenBy] is the person a `key_taken` is about.
  Future<void> _write(
    BuildContext context,
    Future<void> Function() write, {
    String? keyTakenBy,
  }) async {
    try {
      await write();
    } on Object catch (error) {
      if (!context.mounted) return;
      final taken = error is NudoApiException && ErrorCode.parse(error.code) == ErrorCode.keyTaken;
      _say(
        context,
        taken && keyTakenBy != null
            ? context.t.members.keyTaken(name: keyTakenBy, key: project.key)
            : errorMessage(context.t, error),
      );
    }
  }
}

void _say(BuildContext context, String text) {
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(text)));
}

Future<bool> _confirm(
  BuildContext context, {
  required String title,
  required String body,
  required String action,
}) async {
  final t = context.t.members;
  final sure = await showDialog<bool>(
    context: context,
    builder: (context) => AlertDialog(
      title: Text(title),
      content: Text(body),
      actions: [
        TextButton(onPressed: () => Navigator.of(context).pop(false), child: Text(t.cancel)),
        FilledButton(
          key: const Key('confirm'),
          onPressed: () => Navigator.of(context).pop(true),
          child: Text(action),
        ),
      ],
    ),
  );
  return sure ?? false;
}

/// The people of the instance who are not on the project yet; a tap picks one.
class _AddSheet extends ConsumerWidget {
  const _AddSheet({required this.project});

  final ProjectId project;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.members;
    final users = ref.watch(usersProvider);
    final members = ref.watch(membersProvider(project)).value ?? const <ProjectMember>[];
    final me = ref.watch(meProvider).value;
    final Widget body;
    if (users.value case final all?) {
      final taken = {for (final m in members) m.userId};
      final candidates = [
        for (final user in all)
          if (!taken.contains(user.id)) user,
      ];
      body = candidates.isEmpty
          ? Padding(
              padding: const EdgeInsets.all(24),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(t.nobody, key: const Key('nobody'), textAlign: TextAlign.center),
                  if (me?.isAdmin ?? false)
                    TextButton(
                      key: const Key('nobody-invite'),
                      onPressed: () {
                        Navigator.of(context).pop();
                        unawaited(context.router.push(const InviteRoute()));
                      },
                      child: Text(t.invite),
                    ),
                ],
              ),
            )
          : Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                for (final user in candidates)
                  ListTile(
                    key: ValueKey('candidate-${user.id}'),
                    leading: const Icon(Icons.person_outline),
                    title: Text(user.name),
                    onTap: () => Navigator.of(context).pop(user),
                  ),
              ],
            );
    } else if (users.hasError) {
      body = Padding(
        padding: const EdgeInsets.all(24),
        child: Text(errorMessage(context.t, users.error!)),
      );
    } else {
      body = const Padding(
        padding: EdgeInsets.all(24),
        child: Center(child: CircularProgressIndicator()),
      );
    }
    return SafeArea(
      child: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(24, 0, 24, 8),
              child: Text(t.addTitle, style: Theme.of(context).textTheme.titleLarge),
            ),
            body,
          ],
        ),
      ),
    );
  }
}
