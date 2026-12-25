import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';

/// The notice above the notes being edited when the server has others: keeping what was
/// written ([onKeepMine]) or what the server has ([onUseTheirs]).
class NotesConflict extends StatelessWidget {
  const NotesConflict({super.key, required this.onKeepMine, required this.onUseTheirs});

  final VoidCallback onKeepMine;
  final VoidCallback onUseTheirs;

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final scheme = Theme.of(context).colorScheme;
    return Container(
      key: const Key('notes-conflict'),
      margin: const EdgeInsets.only(bottom: 8),
      padding: const EdgeInsets.fromLTRB(12, 12, 12, 4),
      decoration: BoxDecoration(
        color: scheme.errorContainer,
        borderRadius: BorderRadius.circular(8),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(t.tasks.notesConflict, style: TextStyle(color: scheme.onErrorContainer)),
          OverflowBar(
            spacing: 8,
            alignment: MainAxisAlignment.end,
            children: [
              TextButton(
                key: const Key('notes-use-theirs'),
                onPressed: onUseTheirs,
                child: Text(t.tasks.notesUseTheirs),
              ),
              FilledButton(
                key: const Key('notes-keep-mine'),
                onPressed: onKeepMine,
                child: Text(t.tasks.notesKeepMine),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
