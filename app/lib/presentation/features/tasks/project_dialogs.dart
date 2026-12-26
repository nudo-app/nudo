import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/project_writer.dart';
import 'package:nudo/i18n/strings.g.dart';

/// The longest name the server takes (`MAX_PROJECT_NAME_CHARS`).
const maxProjectNameChars = 180;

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

  /// The server counts code points, not what the field calls characters.
  bool get _valid => _name.isNotEmpty && _name.runes.length <= maxProjectNameChars;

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
