// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'task_writer.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The single point through which the app writes tasks. Every write (add and complete today;
/// edit and delete in the next tasks) is a method here, so that the offline outbox can
/// replace the implementation and nothing else. A new write is a method that calls `_write`
/// with its request, never a second path to the server.
///
/// A write waits for the server (ADR 0026): it keeps the id of the task in
/// [pendingWritesProvider] while the request is on its way, applies nothing from the response
/// and, once the server has accepted it, reloads the snapshot with `reloadTasks()`. A failure
/// is thrown as it came (a `NudoApiException`, for `errorMessage`) and reloads nothing, except
/// when the server says that what the app has is out of date (another session deleted the task,
/// or changed the notes being saved): then the snapshot is reloaded so that the view shows
/// what there is, and the failure is still thrown.

@ProviderFor(TaskWriter)
final taskWriterProvider = TaskWriterProvider._();

/// The single point through which the app writes tasks. Every write (add and complete today;
/// edit and delete in the next tasks) is a method here, so that the offline outbox can
/// replace the implementation and nothing else. A new write is a method that calls `_write`
/// with its request, never a second path to the server.
///
/// A write waits for the server (ADR 0026): it keeps the id of the task in
/// [pendingWritesProvider] while the request is on its way, applies nothing from the response
/// and, once the server has accepted it, reloads the snapshot with `reloadTasks()`. A failure
/// is thrown as it came (a `NudoApiException`, for `errorMessage`) and reloads nothing, except
/// when the server says that what the app has is out of date (another session deleted the task,
/// or changed the notes being saved): then the snapshot is reloaded so that the view shows
/// what there is, and the failure is still thrown.
final class TaskWriterProvider extends $NotifierProvider<TaskWriter, void> {
  /// The single point through which the app writes tasks. Every write (add and complete today;
  /// edit and delete in the next tasks) is a method here, so that the offline outbox can
  /// replace the implementation and nothing else. A new write is a method that calls `_write`
  /// with its request, never a second path to the server.
  ///
  /// A write waits for the server (ADR 0026): it keeps the id of the task in
  /// [pendingWritesProvider] while the request is on its way, applies nothing from the response
  /// and, once the server has accepted it, reloads the snapshot with `reloadTasks()`. A failure
  /// is thrown as it came (a `NudoApiException`, for `errorMessage`) and reloads nothing, except
  /// when the server says that what the app has is out of date (another session deleted the task,
  /// or changed the notes being saved): then the snapshot is reloaded so that the view shows
  /// what there is, and the failure is still thrown.
  TaskWriterProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'taskWriterProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$taskWriterHash();

  @$internal
  @override
  TaskWriter create() => TaskWriter();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(void value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<void>(value));
  }
}

String _$taskWriterHash() => r'5d9f65504b1748a7d9e266c7703b965ec53bbb58';

/// The single point through which the app writes tasks. Every write (add and complete today;
/// edit and delete in the next tasks) is a method here, so that the offline outbox can
/// replace the implementation and nothing else. A new write is a method that calls `_write`
/// with its request, never a second path to the server.
///
/// A write waits for the server (ADR 0026): it keeps the id of the task in
/// [pendingWritesProvider] while the request is on its way, applies nothing from the response
/// and, once the server has accepted it, reloads the snapshot with `reloadTasks()`. A failure
/// is thrown as it came (a `NudoApiException`, for `errorMessage`) and reloads nothing, except
/// when the server says that what the app has is out of date (another session deleted the task,
/// or changed the notes being saved): then the snapshot is reloaded so that the view shows
/// what there is, and the failure is still thrown.

abstract class _$TaskWriter extends $Notifier<void> {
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
