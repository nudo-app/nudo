// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'live_sync.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// Whether the app wants the `/events` stream open: not while it is in the background.

@ProviderFor(LiveActive)
final liveActiveProvider = LiveActiveProvider._();

/// Whether the app wants the `/events` stream open: not while it is in the background.
final class LiveActiveProvider extends $NotifierProvider<LiveActive, bool> {
  /// Whether the app wants the `/events` stream open: not while it is in the background.
  LiveActiveProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'liveActiveProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$liveActiveHash();

  @$internal
  @override
  LiveActive create() => LiveActive();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(bool value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<bool>(value));
  }
}

String _$liveActiveHash() => r'9b14a314dec2ed066a6c7c2889921e52412834d9';

/// Whether the app wants the `/events` stream open: not while it is in the background.

abstract class _$LiveActive extends $Notifier<bool> {
  bool build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<bool, bool>;
    final element =
        ref.element as $ClassProviderElement<AnyNotifier<bool, bool>, bool, Object?, Object?>;
    return element.handleCreate(ref, build);
  }
}

/// The live events of the server: the stream opens with the provider and closes when the
/// provider has no listener.

@ProviderFor(LiveEvents)
final liveEventsProvider = LiveEventsProvider._();

/// The live events of the server: the stream opens with the provider and closes when the
/// provider has no listener.
final class LiveEventsProvider extends $StreamNotifierProvider<LiveEvents, LiveEvent> {
  /// The live events of the server: the stream opens with the provider and closes when the
  /// provider has no listener.
  LiveEventsProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'liveEventsProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$liveEventsHash();

  @$internal
  @override
  LiveEvents create() => LiveEvents();
}

String _$liveEventsHash() => r'7c6e5215bc0e3f5ddaad0adb2ac01b85148662dd';

/// The live events of the server: the stream opens with the provider and closes when the
/// provider has no listener.

abstract class _$LiveEvents extends $StreamNotifier<LiveEvent> {
  Stream<LiveEvent> build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<AsyncValue<LiveEvent>, LiveEvent>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<AsyncValue<LiveEvent>, LiveEvent>,
              AsyncValue<LiveEvent>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}

/// Follows [liveEventsProvider]: any change reloads the snapshot (debounced), the tasks it
/// names are queued to stand out, and the connection state follows the stream. The stream
/// reconnects by itself; this closes it with [liveActiveProvider], and opening it again
/// resumes it. It reloads unless that stream is sure that nothing changed and nothing known
/// before is missing; then only what is read beside the snapshot is read again. A connection
/// that cannot resume starts with a change.

@ProviderFor(ConnectionState)
final connectionStateProvider = ConnectionStateProvider._();

/// Follows [liveEventsProvider]: any change reloads the snapshot (debounced), the tasks it
/// names are queued to stand out, and the connection state follows the stream. The stream
/// reconnects by itself; this closes it with [liveActiveProvider], and opening it again
/// resumes it. It reloads unless that stream is sure that nothing changed and nothing known
/// before is missing; then only what is read beside the snapshot is read again. A connection
/// that cannot resume starts with a change.
final class ConnectionStateProvider extends $NotifierProvider<ConnectionState, ServerLink> {
  /// Follows [liveEventsProvider]: any change reloads the snapshot (debounced), the tasks it
  /// names are queued to stand out, and the connection state follows the stream. The stream
  /// reconnects by itself; this closes it with [liveActiveProvider], and opening it again
  /// resumes it. It reloads unless that stream is sure that nothing changed and nothing known
  /// before is missing; then only what is read beside the snapshot is read again. A connection
  /// that cannot resume starts with a change.
  ConnectionStateProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'connectionStateProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$connectionStateHash();

  @$internal
  @override
  ConnectionState create() => ConnectionState();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(ServerLink value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<ServerLink>(value));
  }
}

String _$connectionStateHash() => r'50dfe6d4c586e92d9a965222e72ad48f24d633e8';

/// Follows [liveEventsProvider]: any change reloads the snapshot (debounced), the tasks it
/// names are queued to stand out, and the connection state follows the stream. The stream
/// reconnects by itself; this closes it with [liveActiveProvider], and opening it again
/// resumes it. It reloads unless that stream is sure that nothing changed and nothing known
/// before is missing; then only what is read beside the snapshot is read again. A connection
/// that cannot resume starts with a change.

abstract class _$ConnectionState extends $Notifier<ServerLink> {
  ServerLink build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<ServerLink, ServerLink>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<ServerLink, ServerLink>,
              ServerLink,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
