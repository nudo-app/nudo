import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/search_results.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks/search_provider.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/text_match.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/widgets/task_tree.dart';
import 'package:nudo_api/nudo_api.dart';

/// How long the field waits for another key before it searches, as the TUI does.
const _debounce = Duration(milliseconds: 200);

/// Search: the projects that match by name and the tasks the server finds. With a
/// [projectId], only the tasks of that project.
@RoutePage()
class SearchPage extends ConsumerStatefulWidget {
  const SearchPage({super.key, @QueryParam() this.projectId});

  final String? projectId;

  @override
  ConsumerState<SearchPage> createState() => _SearchPageState();
}

class _SearchPageState extends ConsumerState<SearchPage> {
  final _field = TextEditingController();
  Timer? _timer;

  /// What is searched: the field without the spaces around it, once the typing pauses.
  var _query = '';

  /// The last answer and its query, shown while that of the next one comes.
  ({String query, List<SearchHit> hits})? _shown;

  var _completedOpen = true;

  @override
  void dispose() {
    _timer?.cancel();
    _field.dispose();
    super.dispose();
  }

  void _typed(String text) {
    _timer?.cancel();
    final query = text.trim();
    if (query.isEmpty) {
      setState(() {
        _query = '';
        _shown = null;
      });
      return;
    }
    // For the clear button.
    setState(() {});
    _timer = Timer(_debounce, () => setState(() => _query = query));
  }

  void _clear() {
    _field.clear();
    _typed('');
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.views.search;
    return Scaffold(
      appBar: AppBar(
        title: TextField(
          key: const Key('search-field'),
          controller: _field,
          autofocus: true,
          autocorrect: false,
          textInputAction: TextInputAction.search,
          decoration: InputDecoration(
            hintText: widget.projectId == null ? t.hint : t.hintProject,
            border: InputBorder.none,
          ),
          onChanged: _typed,
        ),
        actions: [
          if (_field.text.isNotEmpty)
            IconButton(
              key: const Key('search-clear'),
              icon: const Icon(Icons.close),
              tooltip: t.clear,
              onPressed: _clear,
            ),
        ],
      ),
      body: SafeArea(child: _body(context)),
    );
  }

  Widget _body(BuildContext context) {
    if (_query.isEmpty) return const SizedBox.shrink();
    final project = switch (widget.projectId) {
      final id? => ProjectId(id),
      null => null,
    };
    final provider = taskSearchProvider(_query, project);
    final search = ref.watch(provider);
    if (search.value case final hits?) {
      _shown = (query: _query, hits: hits);
    } else if (search.hasError && !search.isLoading) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(errorMessage(context.t, search.error!), textAlign: TextAlign.center),
              const SizedBox(height: 16),
              FilledButton(
                onPressed: () => ref.invalidate(provider),
                child: Text(context.t.views.retry),
              ),
            ],
          ),
        ),
      );
    }
    final shown = _shown;
    if (shown == null) return const Center(child: CircularProgressIndicator());
    return _results(context, shown.query, shown.hits);
  }

  Widget _results(BuildContext context, String query, List<SearchHit> hits) {
    final t = context.t;
    final theme = Theme.of(context);
    final muted = theme.colorScheme.onSurfaceVariant;
    final data = ref.watch(tasksSnapshotProvider).value;
    final global = widget.projectId == null;
    String nameOf(ProjectSummary project) =>
        projectName(t, isInbox: project.kind == ProjectKind.inbox, name: project.name);
    final projects = global
        ? matchingByName(data?.projects ?? const <ProjectSummary>[], query, nameOf)
        : const <ProjectSummary>[];
    final (:open, :completed) = searchResults(hits, data?.tasks ?? const []);
    // To name the parent of a result, loaded or found. The loaded one wins.
    final byId = {
      for (final task in [...open, ...completed, ...?data?.tasks]) task.id: task,
    };
    Widget tile(Task task) =>
        _tile(task, global ? data : null, nameOf, parent: byId[task.parentId]);

    if (projects.isEmpty && open.isEmpty && completed.isEmpty) {
      return Center(
        child: Text(
          t.views.search.noMatches,
          style: theme.textTheme.bodyLarge?.copyWith(color: muted),
        ),
      );
    }
    return ListView(
      keyboardDismissBehavior: ScrollViewKeyboardDismissBehavior.onDrag,
      padding: const EdgeInsets.only(bottom: 32),
      children: [
        for (final project in projects)
          ListTile(
            key: Key('result-project-${project.id.value}'),
            contentPadding: const EdgeInsets.symmetric(horizontal: 20),
            leading: Icon(
              project.kind == ProjectKind.inbox ? Icons.inbox_outlined : Icons.folder_outlined,
              color: muted,
            ),
            title: Text(nameOf(project)),
            onTap: () => unawaited(context.router.push(ProjectRoute(projectId: project.id.value))),
          ),
        for (final task in open) tile(task),
        if (completed.isNotEmpty) ...[
          InkWell(
            key: const Key('search-completed'),
            onTap: () => setState(() => _completedOpen = !_completedOpen),
            child: Padding(
              padding: const EdgeInsets.fromLTRB(20, 14, 16, 6),
              child: Row(
                children: [
                  Text(
                    t.views.search.completed,
                    style: theme.textTheme.titleSmall?.copyWith(
                      color: muted,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                  const SizedBox(width: 8),
                  Text(
                    '${completed.length}',
                    style: theme.textTheme.titleSmall?.copyWith(color: muted),
                  ),
                  const Spacer(),
                  Icon(_completedOpen ? Icons.expand_less : Icons.expand_more, color: muted),
                ],
              ),
            ),
          ),
          if (_completedOpen)
            for (final task in completed) tile(task),
        ],
      ],
    );
  }

  /// The row of a task found, which names its project when [data] is given, and its
  /// [parent]: the results are a flat list, where no parent is drawn over its subtasks.
  Widget _tile(Task task, TasksData? data, String Function(ProjectSummary) nameOf, {Task? parent}) {
    final project = data?.project(task.projectId);
    return Padding(
      key: ValueKey(task.id.value),
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 10),
      child: TaskTree(
        row: TaskRow(task, const [], parent),
        keyPrefix: 'result', // i18n-ignore: part of a widget key
        meta: project == null ? null : nameOf(project),
        metaColor: Theme.of(context).colorScheme.onSurfaceVariant,
      ),
    );
  }
}
