import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/markdown_text.dart';
import 'package:nudo_api/nudo_api.dart';

/// The issues, pull requests and web pages [task] is linked to, each with its state.
/// Tapping one opens it outside the app. Nothing for a task without links.
class LinksSection extends ConsumerWidget {
  const LinksSection({super.key, required this.task});

  final Task task;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    if (task.links.isEmpty) return const SizedBox.shrink();
    final t = context.t;
    final theme = Theme.of(context);
    final muted = theme.colorScheme.onSurfaceVariant;
    final stateColor = _disagrees(task) ? NudoColors.of(context).warning : muted;
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 8, 20, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.symmetric(vertical: 8),
            child: Text(
              t.tasks.links,
              style: theme.textTheme.titleSmall?.copyWith(
                color: muted,
                fontWeight: FontWeight.w700,
              ),
            ),
          ),
          for (final link in task.links)
            Semantics(
              link: true,
              child: InkWell(
                key: Key('link-${link.id.value}'),
                onTap: () => openLink(context, ref, link.url),
                child: Padding(
                  padding: const EdgeInsets.symmetric(vertical: 8),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text.rich(
                        TextSpan(
                          children: [
                            TextSpan(
                              text: _reference(t, link),
                              style: TextStyle(color: theme.colorScheme.primary),
                            ),
                            if (_state(t, link.state) case final state?)
                              TextSpan(
                                text: ' · $state',
                                style: TextStyle(color: stateColor),
                              ),
                          ],
                        ),
                        style: theme.textTheme.bodyMedium,
                      ),
                      if (link.title.isNotEmpty)
                        Text(link.title, style: theme.textTheme.bodySmall?.copyWith(color: muted)),
                    ],
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}

/// The name the user gave the link, else the number of its issue or pull request, else its
/// address.
String _reference(Translations t, TaskLink link) {
  if (link.name.isNotEmpty) return link.name;
  return switch (link.kind) {
    LinkKind.issue => t.tasks.issueLink(id: link.remoteId),
    LinkKind.pullRequest => t.tasks.pullRequestLink(id: link.remoteId),
    LinkKind.link || LinkKind.unknown => link.url,
  };
}

/// The state the remote reported, or null while it is unknown.
String? _state(Translations t, LinkState state) => switch (state) {
  LinkState.open => t.tasks.linkState.open,
  LinkState.closed => t.tasks.linkState.closed,
  LinkState.merged => t.tasks.linkState.merged,
  LinkState.deleted => t.tasks.linkState.deleted,
  LinkState.unknown => null,
};

/// Whether the links to issues and pull requests say something the task does not: it is done
/// and one is still open, or it is open, every state is known, none is open and one is
/// closed or merged. The same rule as the TUI.
bool _disagrees(Task task) {
  // A web page has no state to disagree with.
  final states = [
    for (final link in task.links)
      if (link.kind != LinkKind.link) link.state,
  ];
  if (task.completedAt != null) return states.contains(LinkState.open);
  return !states.contains(LinkState.unknown) &&
      !states.contains(LinkState.open) &&
      (states.contains(LinkState.closed) || states.contains(LinkState.merged));
}
