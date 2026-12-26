// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'selection_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The tasks marked in [view], or `null` outside the selection mode. It lives as long as the
/// page of the view. A change of what the view shows (label filter, completed tasks or factory
/// view) leaves the mode.

@ProviderFor(Selection)
final selectionProvider = SelectionFamily._();

/// The tasks marked in [view], or `null` outside the selection mode. It lives as long as the
/// page of the view. A change of what the view shows (label filter, completed tasks or factory
/// view) leaves the mode.
final class SelectionProvider extends $NotifierProvider<Selection, Set<TaskId>?> {
  /// The tasks marked in [view], or `null` outside the selection mode. It lives as long as the
  /// page of the view. A change of what the view shows (label filter, completed tasks or factory
  /// view) leaves the mode.
  SelectionProvider._({required SelectionFamily super.from, required LastView super.argument})
    : super(
        retry: null,
        name: r'selectionProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$selectionHash();

  @override
  String toString() {
    return r'selectionProvider'
        ''
        '($argument)';
  }

  @$internal
  @override
  Selection create() => Selection();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(Set<TaskId>? value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<Set<TaskId>?>(value),
    );
  }

  @override
  bool operator ==(Object other) {
    return other is SelectionProvider && other.argument == argument;
  }

  @override
  int get hashCode {
    return argument.hashCode;
  }
}

String _$selectionHash() => r'0ab518ea874fb59b9f818bcb91bb6afa12309637';

/// The tasks marked in [view], or `null` outside the selection mode. It lives as long as the
/// page of the view. A change of what the view shows (label filter, completed tasks or factory
/// view) leaves the mode.

final class SelectionFamily extends $Family
    with $ClassFamilyOverride<Selection, Set<TaskId>?, Set<TaskId>?, Set<TaskId>?, LastView> {
  SelectionFamily._()
    : super(
        retry: null,
        name: r'selectionProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: true,
      );

  /// The tasks marked in [view], or `null` outside the selection mode. It lives as long as the
  /// page of the view. A change of what the view shows (label filter, completed tasks or factory
  /// view) leaves the mode.

  SelectionProvider call(LastView view) => SelectionProvider._(argument: view, from: this);

  @override
  String toString() => r'selectionProvider';
}

/// The tasks marked in [view], or `null` outside the selection mode. It lives as long as the
/// page of the view. A change of what the view shows (label filter, completed tasks or factory
/// view) leaves the mode.

abstract class _$Selection extends $Notifier<Set<TaskId>?> {
  late final _$args = ref.$arg as LastView;
  LastView get view => _$args;

  Set<TaskId>? build(LastView view);
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<Set<TaskId>?, Set<TaskId>?>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<Set<TaskId>?, Set<TaskId>?>,
              Set<TaskId>?,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, () => build(_$args));
  }
}
