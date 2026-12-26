import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/project_writer.dart';
import 'package:nudo/domain/result_unknown.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart';

/// The longest name the server takes (`MAX_PROJECT_NAME_CHARS`).
const maxProjectNameChars = 180;

/// Asks for the name of a new list and creates it, staying open until the server has it.
/// Its id; null if it was dismissed. [onUnanswered] is called for a send that may have
/// been applied although it failed.
Future<ProjectId?> showNewListDialog(BuildContext context, {required VoidCallback onUnanswered}) =>
    showDialog<ProjectId>(
      context: context,
      builder: (_) => _NewListDialog(onUnanswered: onUnanswered),
    );

/// Asks for the new name of a project called [name]; null if it was dismissed.
Future<String?> showRenameProjectDialog(BuildContext context, String name) => showDialog<String>(
  context: context,
  builder: (_) => _RenameDialog(name: name),
);

/// Whether the person still wants to delete the project [name] with its [counts].
Future<bool> showDeleteProjectDialog(
  BuildContext context, {
  required String name,
  required ProjectTaskCounts counts,
  required bool shared,
}) async {
  final sure = await showDialog<bool>(
    context: context,
    builder: (context) {
      final t = context.t.projects;
      final body = t.deleteBody(
        open: t.openTasks(n: counts.open),
        completed: t.completedTasks(n: counts.completed),
      );
      return AlertDialog(
        title: Text(t.deleteTitle(name: name)),
        content: Text(shared ? '$body\n\n${t.deleteShared}' : body),
        actions: [
          TextButton(onPressed: () => Navigator.of(context).pop(false), child: Text(t.cancel)),
          FilledButton(
            key: const Key('confirm'),
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(t.deleteConfirm),
          ),
        ],
      );
    },
  );
  return sure ?? false;
}

/// Whether the server takes [name]. It counts code points, not what the field calls
/// characters.
bool _isValidName(String name) => name.isNotEmpty && name.runes.length <= maxProjectNameChars;

class _NewListDialog extends ConsumerStatefulWidget {
  const _NewListDialog({required this.onUnanswered});

  final VoidCallback onUnanswered;

  @override
  ConsumerState<_NewListDialog> createState() => _NewListDialogState();
}

class _NewListDialogState extends ConsumerState<_NewListDialog> {
  final _controller = TextEditingController();

  /// The last name sent and its id: sending that name again must not create a second list.
  ({String name, ProjectId id})? _sent;
  var _sending = false;
  Object? _error;

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  String get _name => _controller.text.trim();

  Future<void> _create() async {
    final name = _name;
    if (_sending || !_isValidName(name)) return;
    final writer = ref.read(projectWriterProvider.notifier);
    final sent = _sent;
    final id = sent != null && sent.name == name ? sent.id : writer.newId();
    _sent = (name: name, id: id);
    setState(() {
      _sending = true;
      _error = null;
    });
    try {
      await writer.create(id, name);
      if (mounted) Navigator.of(context).pop(id);
    } on Object catch (error) {
      if (!mounted) return;
      if (isResultUnknown(error)) widget.onUnanswered();
      // A deleted list keeps its id taken for good: the next attempt needs another.
      if (_isGone(error)) _sent = null;
      setState(() {
        _sending = false;
        _error = error;
      });
    }
  }

  static bool _isGone(Object error) =>
      error is NudoApiException && error.kind == NudoApiExceptionKind.notFound;

  @override
  Widget build(BuildContext context) {
    final t = context.t.projects;
    final theme = Theme.of(context);
    final error = _error;
    return PopScope(
      canPop: !_sending,
      child: AlertDialog(
        scrollable: true,
        title: Text(t.newList),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            TextField(
              key: const Key('project-name'),
              controller: _controller,
              autofocus: true,
              readOnly: _sending,
              maxLength: maxProjectNameChars,
              textCapitalization: TextCapitalization.sentences,
              textInputAction: TextInputAction.done,
              decoration: InputDecoration(labelText: t.name),
              onChanged: (_) => setState(() => _error = null),
              // Keeps the focus, to try again without tapping the field.
              onEditingComplete: () {},
              onSubmitted: (_) => unawaited(_create()),
            ),
            if (error != null)
              Text(
                _isGone(error) ? t.newListGone : errorMessage(context.t, error),
                key: const Key('new-list-error'),
                style: theme.textTheme.bodyMedium?.copyWith(color: theme.colorScheme.error),
              ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: _sending ? null : () => Navigator.of(context).pop(),
            child: Text(t.cancel),
          ),
          FilledButton(
            key: const Key('confirm'),
            onPressed: !_sending && _isValidName(_name) ? () => unawaited(_create()) : null,
            child: Text(t.create),
          ),
        ],
      ),
    );
  }
}

class _RenameDialog extends StatefulWidget {
  const _RenameDialog({required this.name});

  final String name;

  @override
  State<_RenameDialog> createState() => _RenameDialogState();
}

class _RenameDialogState extends State<_RenameDialog> {
  late final _controller = TextEditingController(text: widget.name)
    ..selection = TextSelection(baseOffset: 0, extentOffset: widget.name.length);

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  String get _name => _controller.text.trim();

  bool get _valid => _isValidName(_name);

  void _save() {
    if (_valid) Navigator.of(context).pop(_name);
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.projects;
    return AlertDialog(
      title: Text(t.renameTitle),
      content: TextField(
        key: const Key('project-name'),
        controller: _controller,
        autofocus: true,
        maxLength: maxProjectNameChars,
        textInputAction: TextInputAction.done,
        decoration: InputDecoration(labelText: t.name),
        onChanged: (_) => setState(() {}),
        onSubmitted: (_) => _save(),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.of(context).pop(), child: Text(t.cancel)),
        FilledButton(
          key: const Key('confirm'),
          onPressed: _valid ? _save : null,
          child: Text(t.save),
        ),
      ],
    );
  }
}
