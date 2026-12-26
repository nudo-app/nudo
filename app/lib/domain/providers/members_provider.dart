import 'package:nudo/domain/providers/no_retry.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/run_answer.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'members_provider.g.dart';

/// Whether the server can share projects ([apiVersionMembers]). While it is not known, or if
/// the level cannot be read, it is not offered.
@riverpod
Future<bool> membersSupported(Ref ref) async {
  try {
    await ref.watch(nudoClientProvider).requireApiVersion(apiVersionMembers);
    return true;
  } on NudoApiException catch (e) {
    if (e.kind == NudoApiExceptionKind.serverTooOld) return false;
    rethrow;
  }
}

/// Everyone on the instance (`GET /users`), read again each time a sheet needs the list.
@riverpod
Future<List<User>> users(Ref ref) => ref.watch(nudoClientProvider).api.users();

/// The members of [project] (`GET /projects/{id}/members`), the owner first. Read again
/// whenever the snapshot reloads, which is what a membership change (a write of this device
/// or an event of another) ends in.
@Riverpod(retry: noRetry)
Future<List<ProjectMember>> members(Ref ref, ProjectId project) async {
  ref.listen(tasksSnapshotProvider, (previous, next) {
    if (next.hasValue && !next.isLoading && !identical(previous?.value, next.value)) {
      ref.invalidateSelf();
    }
  });
  return ref.watch(nudoClientProvider).api.members(project);
}

/// The projects others want to share with this user (`GET /invitations`); none on a server
/// that has no invitations. Read again whenever the snapshot reloads: the server makes the
/// stream of an invited user resync.
@Riverpod(retry: noRetry)
Future<List<ProjectInvitation>> invitations(Ref ref) async {
  ref.listen(tasksSnapshotProvider, (previous, next) {
    if (next.hasValue && !next.isLoading && !identical(previous?.value, next.value)) {
      ref.invalidateSelf();
    }
  });
  final client = ref.watch(nudoClientProvider);
  try {
    await client.requireApiVersion(apiVersionProjectInvitations);
  } on NudoApiException catch (e) {
    if (e.kind == NudoApiExceptionKind.serverTooOld) return const [];
    rethrow;
  }
  return client.api.invitations();
}

/// The writes on the members of a project. A failure is thrown for the page to word.
@Riverpod(keepAlive: true)
class MemberWriter extends _$MemberWriter {
  @override
  void build() {}

  /// Invites [userId] to [project] as an editor.
  Future<void> add(ProjectId project, String userId) => answerWhileMounted(ref, () async {
    await ref
        .read(tasksSnapshotProvider.notifier)
        .noteIfUnknown(
          () => ref.read(nudoClientProvider).api.addMember(project, AddMember(userId: userId)),
        );
    await _changed(project);
  });

  /// The owner removes the editor [userId] from [project].
  Future<void> remove(ProjectId project, String userId) => answerWhileMounted(ref, () async {
    await ref
        .read(tasksSnapshotProvider.notifier)
        .noteIfUnknown(() => ref.read(nudoClientProvider).api.removeMember(project, userId));
    await _changed(project);
  });

  /// The editor [userId] leaves [project]. It does not reload: the project goes from the
  /// snapshot, and the page that asked leaves the project first, then calls [reload].
  Future<void> leave(ProjectId project, String userId) => answerWhileMounted(
    ref,
    () => ref
        .read(tasksSnapshotProvider.notifier)
        .noteIfUnknown(() => ref.read(nudoClientProvider).api.removeMember(project, userId)),
  );

  /// Accepts [invitation] with the keys it shows, and reads the project that arrives.
  Future<void> accept(ProjectInvitation invitation) => answerWhileMounted(ref, () async {
    await ref
        .read(tasksSnapshotProvider.notifier)
        .noteIfUnknown(
          () => ref
              .read(nudoClientProvider)
              .api
              .acceptInvitation(invitation.projectId, invitation.keys),
        );
    ref.invalidate(invitationsProvider);
    await reload();
  });

  Future<void> decline(ProjectInvitation invitation) => answerWhileMounted(ref, () async {
    await ref
        .read(tasksSnapshotProvider.notifier)
        .noteIfUnknown(
          () => ref.read(nudoClientProvider).api.declineInvitation(invitation.projectId),
        );
    ref.invalidate(invitationsProvider);
  });

  /// Reads the snapshot again, which is what a membership change ends in.
  Future<void> reload() => ref.read(tasksSnapshotProvider.notifier).reloadTasks();

  /// The server sends `project_updated` (or a resync for the new member), but waiting for it
  /// would show the old list meanwhile.
  Future<void> _changed(ProjectId project) async {
    ref.invalidate(membersProvider(project));
    await reload();
  }
}
