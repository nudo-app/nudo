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
  Iterable<String> partial = const [],
  required Future<void> Function(String name, bool checked) onChange,
}) {
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    showDragHandle: true,
    builder: (context) =>
        LabelSheet(project: project, selected: selected, partial: partial, onChange: onChange),
  );
}

/// What [LabelSheet.onChange] throws when the change reached only [done] of the [total]
/// tasks it was for.
class PartlyLabeled implements Exception {
  const PartlyLabeled(this.done, this.total, this.error);

  final int done;
  final int total;
  final Object error;
}

/// The labels of a project as chips that a tap checks or unchecks: the checked ones first,
/// then the rest, most used first and, on a tie, by name, in the order they had when the
/// sheet opened. Typing filters them; a name that no label has offers to create it, and the server picks its
/// color. While a change is on its way every chip is disabled.
class LabelSheet extends ConsumerStatefulWidget {
  const LabelSheet({
    super.key,
    required this.project,
    required this.selected,
    this.partial = const [],
    required this.onChange,
  });

  final ProjectId project;
  final Iterable<String> selected;

  /// With several tasks, the labels that only some have. A tap checks one, which puts it on
  /// all, and from then on it is as any other.
  final Iterable<String> partial;
  final Future<void> Function(String name, bool checked) onChange;

  @override
  ConsumerState<LabelSheet> createState() => _LabelSheetState();
}

class _LabelSheetState extends ConsumerState<LabelSheet> {
  final _query = TextEditingController();
  late final _checked = {...widget.selected};
  late final _partial = {...widget.partial};

  /// Names created from this sheet. The label list reloads after the write, but until it
  /// does the name has to stay in the list.
  final _created = <String>[];
  var _busy = false;

  /// The order of the labels when the sheet first had them. A change reloads the list with
  /// new counts, which would move the labels around; they keep this order instead.
  List<String>? _order;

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
    var partly = false;
    String? failure;
    try {
      await widget.onChange(name, checked);
    } on PartlyLabeled catch (error) {
      saved = false;
      partly = error.done > 0;
      failure = t.tasks.selection.partial(
        done: error.done,
        total: error.total,
        reason: errorMessage(t, error.error),
      );
    } on Object catch (error) {
      saved = false;
      failure = errorMessage(t, error);
    }
    if (!mounted) return;
    setState(() {
      _busy = false;
      _failure = failure;
      if (saved) {
        _partial.remove(name);
        checked ? _checked.add(name) : _checked.remove(name);
      } else if (partly) {
        _checked.remove(name);
        _partial.add(name);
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
    final order = _order ??= [for (final label in labels) label.name];
    int rank(String name) {
      final i = order.indexOf(name);
      return i < 0 ? order.length : i;
    }

    labels = [...labels]..sort((a, b) => rank(a.name).compareTo(rank(b.name)));
    final known = {for (final label in labels) asciiLower(label.name)};
    final rows = <({String name, String? color})>[
      for (final label in labels) (name: label.name, color: label.color),
      for (final name in _created)
        if (!known.contains(asciiLower(name))) (name: name, color: null),
    ];
    final lower = asciiLower(typed);
    final matching = [
      for (final row in rows)
        if (asciiLower(row.name).contains(lower)) row,
    ];
    // The checked labels first, also those only some have; the rest keep the order of the
    // list.
    bool on(String name) => _checked.contains(name) || _partial.contains(name);
    final shown = [
      ...matching.where((row) => on(row.name)),
      ...matching.where((row) => !on(row.name)),
    ];
    final exists = rows.any((row) => asciiLower(row.name) == lower);
    return SingleChildScrollView(
      padding: const EdgeInsets.fromLTRB(16, 4, 16, 16),
      child: Align(
        alignment: Alignment.topLeft,
        child: Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            if (typed.isNotEmpty && !exists)
              _CreateChip(
                key: const Key('label-create'),
                text: context.t.tasks.createLabel(name: typed),
                onTap: _busy ? null : () => _create(typed),
              ),
            for (final row in shown)
              LabelToggleChip(
                key: Key('label-${row.name}'),
                name: row.name,
                color: row.color,
                checked: _checked.contains(row.name),
                partial: _partial.contains(row.name),
                onTap: _busy ? null : () => _change(row.name, !_checked.contains(row.name)),
              ),
          ],
        ),
      ),
    );
  }
}

/// A label of a sheet that a tap checks or unchecks: filled with its colour and with a
/// check when [checked], only outlined in its colour when not, with a dash when [partial].
class LabelToggleChip extends StatelessWidget {
  const LabelToggleChip({
    super.key,
    required this.name,
    required this.color,
    required this.checked,
    this.partial = false,
    required this.onTap,
  });

  final String name;
  final String? color;
  final bool checked;

  /// Only some of several tasks have it.
  final bool partial;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;
    final own = parseLabelColor(color);
    final fill = own ?? scheme.surfaceContainerHighest;
    final border = own ?? scheme.outline;
    final text = checked
        ? (own == null ? scheme.onSurface : labelTextColor(own))
        : scheme.onSurfaceVariant;
    final shape = RoundedRectangleBorder(
      borderRadius: BorderRadius.circular(12),
      side: BorderSide(color: border, width: 1.5),
    );
    return Semantics(
      checked: partial ? null : checked,
      mixed: partial ? true : null,
      // Not every screen reader tells a mixed state.
      hint: partial ? context.t.tasks.selection.onSome : null,
      child: Material(
        color: checked ? fill : Colors.transparent,
        shape: shape,
        child: InkWell(
          customBorder: shape,
          onTap: onTap,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                if (checked || partial) ...[
                  Icon(partial ? Icons.remove : Icons.check, size: 16, color: text),
                  const SizedBox(width: 4),
                ],
                Text(name, style: theme.textTheme.labelLarge?.copyWith(color: text)),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// The chip that creates the label typed and checks it.
class _CreateChip extends StatelessWidget {
  const _CreateChip({super.key, required this.text, required this.onTap});

  final String text;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final shape = RoundedRectangleBorder(
      borderRadius: BorderRadius.circular(12),
      side: BorderSide(color: theme.colorScheme.outline, width: 1.5),
    );
    return Material(
      color: Colors.transparent,
      shape: shape,
      child: InkWell(
        customBorder: shape,
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(Icons.add, size: 16, color: theme.colorScheme.primary),
              const SizedBox(width: 4),
              Text(
                text,
                style: theme.textTheme.labelLarge?.copyWith(color: theme.colorScheme.primary),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
