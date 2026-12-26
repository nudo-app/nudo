import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/label_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/widgets/color_sheet.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo_api/nudo_api.dart';

/// The longest label name the server takes (`MAX_LABEL_CHARS`).
const maxLabelNameChars = 255;

/// Opens the sheet that renames, recolours or deletes [label].
Future<void> showLabelEditSheet(BuildContext context, LabelSummary label) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (_) => _LabelEditSheet(label: label),
    );

class _LabelEditSheet extends ConsumerStatefulWidget {
  const _LabelEditSheet({required this.label});

  final LabelSummary label;

  @override
  ConsumerState<_LabelEditSheet> createState() => _LabelEditSheetState();
}

class _LabelEditSheetState extends ConsumerState<_LabelEditSheet> {
  late final _name = TextEditingController(text: widget.label.name);
  late var _color = widget.label.color;
  var _busy = false;

  /// Why the last write failed, shown in the sheet: a notice of the page would be under it.
  String? _failure;

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  String get _typed => _name.text.trim();

  /// The server counts code points, not what the field calls characters.
  bool get _valid => _typed.isNotEmpty && _typed.runes.length <= maxLabelNameChars;

  Future<void> _save() async {
    if (!_valid || _busy) return;
    final label = widget.label;
    final name = _typed == label.name ? null : _typed;
    final color = parseLabelColor(_color) == parseLabelColor(label.color) ? null : _color;
    if (name == null && color == null) {
      Navigator.of(context).pop();
      return;
    }
    final writer = ref.read(labelWriterProvider.notifier);
    await _write(() => writer.update(label.id, label.name, UpdateLabel(name: name, color: color)));
  }

  /// Always asks: there is no undo.
  Future<void> _delete() async {
    final writer = ref.read(labelWriterProvider.notifier);
    final label = widget.label;
    final sure = await showDialog<bool>(
      context: context,
      builder: (context) {
        final t = context.t.labels;
        return AlertDialog(
          title: Text(t.deleteTitle(name: label.name)),
          content: Text(t.deleteBody(open: context.t.projects.openTasks(n: label.openTasks))),
          actions: [
            TextButton(onPressed: () => Navigator.of(context).pop(false), child: Text(t.cancel)),
            FilledButton(
              key: const Key('confirm'),
              onPressed: () => Navigator.of(context).pop(true),
              child: Text(t.delete),
            ),
          ],
        );
      },
    );
    if (sure != true || !mounted) return;
    await _write(() => writer.delete(label.id, label.name));
  }

  /// Runs [write] and closes the sheet, or says in it why the server refused.
  Future<void> _write(Future<void> Function() write) async {
    final t = context.t;
    final name = _typed;
    setState(() {
      _busy = true;
      _failure = null;
    });
    try {
      await write();
    } on Object catch (error) {
      if (!mounted) return;
      final taken =
          error is NudoApiException && ErrorCode.parse(error.code) == ErrorCode.labelExists;
      setState(() {
        _busy = false;
        _failure = taken ? t.labels.nameTaken(name: name) : errorMessage(t, error);
      });
      return;
    }
    // Not if the person dismissed it meanwhile: that would close the page under it.
    if (mounted && ModalRoute.of(context)?.isCurrent == true) Navigator.of(context).pop();
  }

  Future<void> _chooseColor() async {
    final chosen = await showColorSheet(
      context,
      current: _color,
      swatches: const [...labelPalette, ...extraLabelColors],
      hex: true,
    );
    if (chosen != null && mounted) setState(() => _color = chosen);
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.labels;
    final theme = Theme.of(context);
    return SafeArea(
      child: SingleChildScrollView(
        padding: EdgeInsets.fromLTRB(16, 0, 16, 16 + MediaQuery.viewInsetsOf(context).bottom),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(t.editTitle, style: theme.textTheme.titleMedium),
            const SizedBox(height: 16),
            TextField(
              key: const Key('label-name'),
              controller: _name,
              maxLength: maxLabelNameChars,
              textInputAction: TextInputAction.done,
              decoration: InputDecoration(labelText: t.name),
              onChanged: (_) => setState(() {}),
              onSubmitted: (_) => unawaited(_save()),
            ),
            ListTile(
              key: const Key('label-color'),
              contentPadding: EdgeInsets.zero,
              title: Text(t.color),
              trailing: ColorDot(color: _color, size: 32),
              onTap: _busy ? null : () => unawaited(_chooseColor()),
            ),
            if (_failure != null)
              Padding(
                padding: const EdgeInsets.only(bottom: 8),
                child: Text(
                  _failure!,
                  key: const Key('label-failure'),
                  style: TextStyle(color: theme.colorScheme.error),
                ),
              ),
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                TextButton.icon(
                  key: const Key('label-delete'),
                  style: TextButton.styleFrom(foregroundColor: theme.colorScheme.error),
                  icon: const Icon(Icons.delete_outline),
                  label: Text(t.delete),
                  onPressed: _busy ? null : () => unawaited(_delete()),
                ),
                FilledButton(
                  key: const Key('label-save'),
                  onPressed: _valid && !_busy ? () => unawaited(_save()) : null,
                  child: Text(t.save),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
