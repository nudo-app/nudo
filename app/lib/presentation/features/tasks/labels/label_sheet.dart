import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/labels_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart';

/// Opens the label selection sheet for [project]. [selected] are the names checked when it
/// opens; [onChange] is called with a name and whether it is now checked, and the box only
/// changes once it succeeds (ADR 0026: no optimistic updates). A failure is shown and the
/// box stays as it was.
Future<void> showLabelSheet(
  BuildContext context, {
  required ProjectId project,
  required Iterable<String> selected,
  required Future<void> Function(String name, bool checked) onChange,
}) {
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    showDragHandle: true,
    builder: (context) => LabelSheet(project: project, selected: selected, onChange: onChange),
  );
}

/// The labels of a project as checkboxes, most used first and, on a tie, by name. Typing
/// filters them; a name that no label has offers to create it, and the server picks its
/// color. While a change is on its way every box is disabled.
class LabelSheet extends ConsumerStatefulWidget {
  const LabelSheet({
    super.key,
    required this.project,
    required this.selected,
    required this.onChange,
  });

  final ProjectId project;
  final Iterable<String> selected;
  final Future<void> Function(String name, bool checked) onChange;

  @override
  ConsumerState<LabelSheet> createState() => _LabelSheetState();
}

class _LabelSheetState extends ConsumerState<LabelSheet> {
  final _query = TextEditingController();
  late final _checked = {...widget.selected};

  /// Names created from this sheet. The label list reloads after the write, but until it
  /// does the name has to stay in the list.
  final _created = <String>[];
  var _busy = false;

  /// Why the last change failed, shown in the sheet itself: a notice of the page would be
  /// drawn under the sheet.
  String? _failure;

  @override
  void dispose() {
    _query.dispose();
    super.dispose();
  }

  Future<void> _change(String name, bool checked) async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _failure = null;
    });
    final t = context.t;
    var saved = true;
    String? failure;
    try {
      await widget.onChange(name, checked);
    } on Object catch (error) {
      saved = false;
      failure = errorMessage(t, error);
    }
    if (!mounted) return;
    setState(() {
      _busy = false;
      _failure = failure;
      if (saved) {
        checked ? _checked.add(name) : _checked.remove(name);
      }
    });
  }

  Future<void> _create(String name) async {
    await _change(name, true);
    if (!mounted || !_checked.contains(name)) return;
    setState(() {
      _created.add(name);
      _query.clear();
    });
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final labels = ref.watch(projectLabelsProvider(widget.project));
    final typed = _query.text.trim();
    return SafeArea(
      child: Padding(
        padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
        child: ConstrainedBox(
          constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * 0.7),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
                child: TextField(
                  key: const Key('label-search'),
                  controller: _query,
                  onChanged: (_) => setState(() {}),
                  decoration: InputDecoration(hintText: t.tasks.labelSearch),
                ),
              ),
              if (_failure != null)
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
                  child: Text(
                    _failure!,
                    key: const Key('label-failure'),
                    style: TextStyle(color: Theme.of(context).colorScheme.error),
                  ),
                ),
              Flexible(
                child: labels.when(
                  data: (list) => _list(context, list, typed),
                  error: (error, _) => Padding(
                    padding: const EdgeInsets.all(24),
                    child: Text(errorMessage(t, error), textAlign: TextAlign.center),
                  ),
                  loading: () => const Padding(
                    padding: EdgeInsets.all(24),
                    child: Center(child: CircularProgressIndicator()),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _list(BuildContext context, List<LabelSummary> labels, String typed) {
    final known = {for (final label in labels) asciiLower(label.name)};
    final rows = <({String name, String? color})>[
      for (final label in labels) (name: label.name, color: label.color),
      for (final name in _created)
        if (!known.contains(asciiLower(name))) (name: name, color: null),
    ];
    final lower = asciiLower(typed);
    final shown = [
      for (final row in rows)
        if (asciiLower(row.name).contains(lower)) row,
    ];
    final exists = rows.any((row) => asciiLower(row.name) == lower);
    return ListView(
      shrinkWrap: true,
      children: [
        if (typed.isNotEmpty && !exists)
          ListTile(
            key: const Key('label-create'),
            leading: const Icon(Icons.add),
            title: Text(context.t.tasks.createLabel(name: typed)),
            enabled: !_busy,
            onTap: () => _create(typed),
          ),
        for (final row in shown)
          CheckboxListTile(
            key: Key('label-${row.name}'),
            value: _checked.contains(row.name),
            onChanged: _busy ? null : (value) => _change(row.name, value ?? false),
            title: Align(
              alignment: Alignment.centerLeft,
              child: LabelChip(name: row.name, color: row.color),
            ),
          ),
      ],
    );
  }
}
