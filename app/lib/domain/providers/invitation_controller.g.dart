// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'invitation_controller.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// Invites a person to the server this device is paired with (`POST /users/invitations`).

@ProviderFor(InvitationController)
final invitationControllerProvider = InvitationControllerProvider._();

/// Invites a person to the server this device is paired with (`POST /users/invitations`).
final class InvitationControllerProvider
    extends $NotifierProvider<InvitationController, InvitationState> {
  /// Invites a person to the server this device is paired with (`POST /users/invitations`).
  InvitationControllerProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'invitationControllerProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$invitationControllerHash();

  @$internal
  @override
  InvitationController create() => InvitationController();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(InvitationState value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<InvitationState>(value),
    );
  }
}

String _$invitationControllerHash() => r'0c49fd1e60ffbbfe936e32a3abdb69f0c6ff634f';

/// Invites a person to the server this device is paired with (`POST /users/invitations`).

abstract class _$InvitationController extends $Notifier<InvitationState> {
  InvitationState build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<InvitationState, InvitationState>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<InvitationState, InvitationState>,
              InvitationState,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
