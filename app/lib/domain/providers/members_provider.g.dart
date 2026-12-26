// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'members_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// Whether the server can share projects ([apiVersionMembers]). While it is not known, or if
/// the level cannot be read, it is not offered.

@ProviderFor(membersSupported)
final membersSupportedProvider = MembersSupportedProvider._();

/// Whether the server can share projects ([apiVersionMembers]). While it is not known, or if
/// the level cannot be read, it is not offered.

final class MembersSupportedProvider
    extends $FunctionalProvider<AsyncValue<bool>, bool, FutureOr<bool>>
    with $FutureModifier<bool>, $FutureProvider<bool> {
  /// Whether the server can share projects ([apiVersionMembers]). While it is not known, or if
  /// the level cannot be read, it is not offered.
  MembersSupportedProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'membersSupportedProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$membersSupportedHash();

  @$internal
  @override
  $FutureProviderElement<bool> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<bool> create(Ref ref) {
    return membersSupported(ref);
  }
}

String _$membersSupportedHash() => r'c5c73e8bf5bdbdfc42ec78b5e2859780472f0d9d';

/// Everyone on the instance (`GET /users`), read again each time a sheet needs the list.

@ProviderFor(users)
final usersProvider = UsersProvider._();

/// Everyone on the instance (`GET /users`), read again each time a sheet needs the list.

final class UsersProvider
    extends $FunctionalProvider<AsyncValue<List<User>>, List<User>, FutureOr<List<User>>>
    with $FutureModifier<List<User>>, $FutureProvider<List<User>> {
  /// Everyone on the instance (`GET /users`), read again each time a sheet needs the list.
  UsersProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'usersProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$usersHash();

  @$internal
  @override
  $FutureProviderElement<List<User>> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<List<User>> create(Ref ref) {
    return users(ref);
  }
}

String _$usersHash() => r'f13e759b298c41cff8703b865def8840b79abc3d';

/// The members of [project] (`GET /projects/{id}/members`), the owner first. Read again
/// whenever the snapshot reloads, which is what a membership change (a write of this device
/// or an event of another) ends in.

@ProviderFor(members)
final membersProvider = MembersFamily._();

/// The members of [project] (`GET /projects/{id}/members`), the owner first. Read again
/// whenever the snapshot reloads, which is what a membership change (a write of this device
/// or an event of another) ends in.

final class MembersProvider
    extends
        $FunctionalProvider<
          AsyncValue<List<ProjectMember>>,
          List<ProjectMember>,
          FutureOr<List<ProjectMember>>
        >
    with $FutureModifier<List<ProjectMember>>, $FutureProvider<List<ProjectMember>> {
  /// The members of [project] (`GET /projects/{id}/members`), the owner first. Read again
  /// whenever the snapshot reloads, which is what a membership change (a write of this device
  /// or an event of another) ends in.
  MembersProvider._({required MembersFamily super.from, required ProjectId super.argument})
    : super(
        retry: noRetry,
        name: r'membersProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$membersHash();

  @override
  String toString() {
    return r'membersProvider'
        ''
        '($argument)';
  }

  @$internal
  @override
  $FutureProviderElement<List<ProjectMember>> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<List<ProjectMember>> create(Ref ref) {
    final argument = this.argument as ProjectId;
    return members(ref, argument);
  }

  @override
  bool operator ==(Object other) {
    return other is MembersProvider && other.argument == argument;
  }

  @override
  int get hashCode {
    return argument.hashCode;
  }
}

String _$membersHash() => r'bb8c03700b02f52e357ec34d2d088fb4cd7402f7';

/// The members of [project] (`GET /projects/{id}/members`), the owner first. Read again
/// whenever the snapshot reloads, which is what a membership change (a write of this device
/// or an event of another) ends in.

final class MembersFamily extends $Family
    with $FunctionalFamilyOverride<FutureOr<List<ProjectMember>>, ProjectId> {
  MembersFamily._()
    : super(
        retry: noRetry,
        name: r'membersProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: true,
      );

  /// The members of [project] (`GET /projects/{id}/members`), the owner first. Read again
  /// whenever the snapshot reloads, which is what a membership change (a write of this device
  /// or an event of another) ends in.

  MembersProvider call(ProjectId project) => MembersProvider._(argument: project, from: this);

  @override
  String toString() => r'membersProvider';
}

/// The projects others want to share with this user (`GET /invitations`); none on a server
/// that has no invitations. Read again whenever the snapshot reloads: the server makes the
/// stream of an invited user resync.

@ProviderFor(invitations)
final invitationsProvider = InvitationsProvider._();

/// The projects others want to share with this user (`GET /invitations`); none on a server
/// that has no invitations. Read again whenever the snapshot reloads: the server makes the
/// stream of an invited user resync.

final class InvitationsProvider
    extends
        $FunctionalProvider<
          AsyncValue<List<ProjectInvitation>>,
          List<ProjectInvitation>,
          FutureOr<List<ProjectInvitation>>
        >
    with $FutureModifier<List<ProjectInvitation>>, $FutureProvider<List<ProjectInvitation>> {
  /// The projects others want to share with this user (`GET /invitations`); none on a server
  /// that has no invitations. Read again whenever the snapshot reloads: the server makes the
  /// stream of an invited user resync.
  InvitationsProvider._()
    : super(
        from: null,
        argument: null,
        retry: noRetry,
        name: r'invitationsProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$invitationsHash();

  @$internal
  @override
  $FutureProviderElement<List<ProjectInvitation>> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<List<ProjectInvitation>> create(Ref ref) {
    return invitations(ref);
  }
}

String _$invitationsHash() => r'2c6b855abd0ba07eec5ef24fd55dff130c222b44';

/// The writes on the members of a project. A failure is thrown for the page to word.

@ProviderFor(MemberWriter)
final memberWriterProvider = MemberWriterProvider._();

/// The writes on the members of a project. A failure is thrown for the page to word.
final class MemberWriterProvider extends $NotifierProvider<MemberWriter, void> {
  /// The writes on the members of a project. A failure is thrown for the page to word.
  MemberWriterProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'memberWriterProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$memberWriterHash();

  @$internal
  @override
  MemberWriter create() => MemberWriter();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(void value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<void>(value));
  }
}

String _$memberWriterHash() => r'8c06084efcab6f5d71e1e8b84202995db9e41a64';

/// The writes on the members of a project. A failure is thrown for the page to word.

abstract class _$MemberWriter extends $Notifier<void> {
  void build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<void, void>;
    final element =
        ref.element as $ClassProviderElement<AnyNotifier<void, void>, void, Object?, Object?>;
    return element.handleCreate(ref, build);
  }
}
