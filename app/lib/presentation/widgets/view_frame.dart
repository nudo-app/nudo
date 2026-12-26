import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/live_sync.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/widgets/add_button.dart';

/// The frame every view shares: the states of the snapshot around [builder], which only
/// ever sees data. The first load shows an indicator; a reload keeps the list; a failure
/// without data shows its message with a retry; a failure with data, or no connection to
/// the server, shows the data with an offline notice. Pulling down reloads. With [adder],
/// a button centred at the foot opens it in a sheet over the list. [actions] go in the app bar.
class ViewFrame extends ConsumerWidget {
  const ViewFrame({
    super.key,
    required this.builder,
    this.adder,
    this.actions = const [],
    this.header,
  });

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
    return Scaffold(
      appBar: AppBar(actions: actions),
      body: SafeArea(
        child: Column(
          children: [
            ?header,
            Expanded(child: body),
          ],
        ),
      ),
      floatingActionButtonLocation: FloatingActionButtonLocation.centerFloat,
      floatingActionButton: data == null || adder == null ? null : AddButton(adder: adder),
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
