import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/providers/live_sync.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/selection_provider.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/selection/selection_bar.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/widgets/add_button.dart';
import 'package:nudo/presentation/widgets/selection_scope.dart';

/// The frame every view shares: the states of the snapshot around [builder], which only
/// ever sees data. The first load shows an indicator; a reload keeps the list; a failure
/// without data shows its message with a retry; a failure with data, or no connection to
/// the server, shows the data with an offline notice. Pulling down reloads. With [adder],
/// a button centred at the foot opens it in a sheet over the list. [actions] go in the app bar.
///
/// With [selection], the view has a selection mode: while it is on, the bar counts the marked
/// tasks and leaves the mode, the actions on them are at the foot, and going back leaves the
/// mode and not the page.
class ViewFrame extends ConsumerWidget {
  const ViewFrame({
    super.key,
    required this.builder,
    this.adder,
    this.actions = const [],
    this.header,
    this.selection,
  });

  /// The list whose tasks can be selected, or `null` for a page with no selection mode.
  final LastView? selection;

  /// Shown above the list, and also while there is no list to show.
  final Widget? header;

  /// The list for [data]. It must scroll (a `ListView`), so that pulling down works.
  final Widget Function(BuildContext context, TasksData data) builder;

  /// What the add button opens once there is data: the field that adds a task.
  final Widget? adder;

  /// The buttons at the end of the app bar.
  final List<Widget> actions;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final snapshot = ref.watch(tasksSnapshotProvider);
    final offline = ref.watch(connectionStateProvider) == ServerLink.offline;
    final reload = ref.read(tasksSnapshotProvider.notifier).reloadTasks;
    final data = snapshot.value;
    final view = selection;
    final marked = view == null ? null : ref.watch(selectionProvider(view));
    Selection mode() => ref.read(selectionProvider(view!).notifier);

    final Widget body;
    if (data == null) {
      body = snapshot.hasError
          ? _Failure(message: errorMessage(context.t, snapshot.error!), onRetry: reload)
          : const Center(child: CircularProgressIndicator());
    } else {
      body = Column(
        children: [
          if (offline || snapshot.hasError) const _OfflineBanner(),
          Expanded(
            child: RefreshIndicator(onRefresh: reload, child: builder(context, data)),
          ),
        ],
      );
    }
    final adder = this.adder;
    final t = context.t.tasks.selection;
    return PopScope(
      canPop: marked == null,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) mode().leave();
      },
      child: Scaffold(
        appBar: marked == null
            ? AppBar(actions: actions)
            : AppBar(
                leading: IconButton(
                  key: const Key('selection-close'),
                  icon: const Icon(Icons.close),
                  tooltip: t.close,
                  onPressed: () => mode().leave(),
                ),
                title: Text(t.count(n: marked.length)),
              ),
        body: SafeArea(
          child: SelectionScope(
            marked: marked,
            onToggle: (id) => mode().toggle(id),
            onRetain: (ids) => mode().retain(ids),
            child: Column(
              children: [
                ?header,
                Expanded(child: body),
              ],
            ),
          ),
        ),
        floatingActionButtonLocation: FloatingActionButtonLocation.centerFloat,
        floatingActionButton: data == null || adder == null || marked != null
            ? null
            : AddButton(adder: adder),
        bottomNavigationBar: marked == null ? null : SelectionBar(view: view!),
      ),
    );
  }
}

class _OfflineBanner extends StatelessWidget {
  const _OfflineBanner();

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Container(
      key: const Key('offline-banner'),
      width: double.infinity,
      color: scheme.surfaceContainerHighest,
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
      child: Text(
        context.t.views.offline,
        style: TextStyle(color: scheme.onSurfaceVariant),
        textAlign: TextAlign.center,
      ),
    );
  }
}

class _Failure extends StatelessWidget {
  const _Failure({required this.message, required this.onRetry});

  final String message;
  final Future<void> Function() onRetry;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(message, textAlign: TextAlign.center),
            const SizedBox(height: 16),
            FilledButton(onPressed: onRetry, child: Text(context.t.views.retry)),
          ],
        ),
      ),
    );
  }
}
