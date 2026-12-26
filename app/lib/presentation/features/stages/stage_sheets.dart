import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/project_writer.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/stage_list.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/stage_name.dart';
import 'package:nudo/presentation/widgets/color_sheet.dart';
import 'package:nudo/presentation/widgets/undo_notice.dart';
import 'package:nudo_api/nudo_api.dart';

/// The colour [stage] is painted with on a background of [brightness], as `rrggbb`.
String paintedColor(StageDef stage, Brightness brightness) =>
    brightness == Brightness.light ? stage.colorLight ?? stage.color : stage.color;

/// Opens the sheet that renames, recolours or deletes [stage].
Future<void> showStageSheet(BuildContext context, ProjectId project, StageDef stage) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (_) => _StageSheet(project: project, stage: stage),
    );

/// Opens the sheet that adds a stage at the end.
Future<void> showAddStageSheet(BuildContext context, ProjectId project) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (_) => _AddStageSheet(project: project),
    );

/// Whether to replace the stages of the project with the template.
Future<bool> showTemplateDialog(BuildContext context) async {
  final sure = await showDialog<bool>(
    context: context,
    builder: (context) {
      final t = context.t.stages;
      return AlertDialog(
        title: Text(t.templateTitle),
        content: Text(t.templateBody),
        actions: [
          TextButton(onPressed: () => Navigator.of(context).pop(false), child: Text(t.cancel)),
          FilledButton(
            key: const Key('confirm'),
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(t.templateConfirm),
          ),
        ],
      );
    },
  );
  return sure ?? false;
}

/// Where the tasks of a deleted stage go: a stage, or none.
typedef _Destination = ({String? stage});

/// The sheet body and what both sheets do to write: one at a time, the failure said inside.
mixin _Writing<T extends ConsumerStatefulWidget> on ConsumerState<T> {
  var _busy = false;

  /// Why the last write failed, shown in the sheet: a notice of the page would be under it.
  String? _failure;

  /// Whether another edit or a reload keeps this one from being sent.
  bool _locked(ProjectId project) {
    final snapshot = ref.watch(tasksSnapshotProvider);
    return _busy ||
        ref.watch(stageEditsProvider(project)) != null ||
        snapshot.isLoading ||
        snapshot.hasError;
  }

  /// Whether what the sheet edits is no longer there.
  bool get _gone => false;

  Future<void> _write(ProjectId project, SetStages? Function(List<StageDef>) change) async {
    final t = context.t;
    // Of the page: it outlives the sheet.
    final messenger = ScaffoldMessenger.of(context);
    final edits = ref.read(stageEditsProvider(project).notifier);
    setState(() {
      _busy = true;
      _failure = null;
    });
    String? failure;
    try {
      failure = switch (await edits.apply(change)) {
        StageEdit.done => null,
        StageEdit.busy => t.stages.busy,
        StageEdit.outdated => t.stages.changed,
      };
    } on Object catch (error) {
      failure = errorMessage(t, error);
    }
    // Dismissed meanwhile, or nothing left to show it for: the page says it.
    if (failure != null && (!mounted || _gone)) {
      showUndoNotice(messenger, t, failure);
      failure = null;
    }
    if (!mounted) return;
    if (failure != null) {
      setState(() {
        _busy = false;
        _failure = failure;
      });
      // Not if the person dismissed it meanwhile: that would close the page under it.
    } else if (ModalRoute.of(context)?.isCurrent == true) {
      Navigator.of(context).pop();
    }
  }

  Widget _sheet(List<Widget> children) => SafeArea(
    child: SingleChildScrollView(
      padding: EdgeInsets.fromLTRB(16, 0, 16, 16 + MediaQuery.viewInsetsOf(context).bottom),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          ...children,
          if (_failure != null)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(
                _failure!,
                key: const Key('stage-failure'),
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ),
        ],
      ),
    ),
  );
}

class _StageSheet extends ConsumerStatefulWidget {
  const _StageSheet({required this.project, required this.stage});

  final ProjectId project;

  /// The stage as it was when the sheet opened: only what the person changes is sent.
  final StageDef stage;

  @override
  ConsumerState<_StageSheet> createState() => _StageSheetState();
}

class _StageSheetState extends ConsumerState<_StageSheet> with _Writing {
  late final _name = TextEditingController(text: widget.stage.name ?? '');

  /// The colour chosen, as what it does to a stage; null while it is the one it had.
  StageDef Function(StageDef)? _paint;

  @override
  bool get _gone {
    final project = ref.read(tasksSnapshotProvider).value?.project(widget.project);
    return !(project?.stages.any((stage) => stage.id == widget.stage.id) ?? false);
  }

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  String? get _typed {
    final name = _name.text.trim();
    return name.isEmpty ? null : name;
  }

  /// The server counts code points, not what the field calls characters.
  bool get _valid => (_typed?.runes.length ?? 0) <= maxStageNameChars;

  Future<void> _save() async {
    if (!_valid) return;
    final name = _typed;
    final renamed = name != widget.stage.name;
    final paint = _paint;
    if (!renamed && paint == null) return Navigator.of(context).pop();
    await _write(widget.project, (current) {
      if (!current.any((stage) => stage.id == widget.stage.id)) return null;
      return SetStages(
        stages: edited(current, widget.stage.id, (stage) {
          final named = renamed ? stage.copyWith(name: name) : stage;
          return paint == null ? named : paint(named);
        }),
      );
    });
  }

  Future<void> _chooseColor() async {
    final brightness = Theme.of(context).brightness;
    String painted(StageColors pair) => brightness == Brightness.light ? pair.light : pair.dark;
    final swatches = <String, StageDef Function(StageDef)>{
      for (final MapEntry(:key, :value) in toneColors.entries)
        painted(value): (stage) => withTone(stage, key),
      for (final pair in extraStageColors) painted(pair): (stage) => withPair(stage, pair),
    };
    final had = paintedColor(widget.stage, brightness);
    final current = _paint == null ? widget.stage : _paint!(widget.stage);
    final chosen = await showColorSheet(
      context,
      current: paintedColor(current, brightness),
      swatches: [...swatches.keys],
    );
    if (chosen == null || !mounted) return;
    // Choosing the colour it had keeps it as it was, with its tone or its own two colours.
    setState(() => _paint = chosen == had ? null : swatches[chosen]);
  }

  Future<void> _delete(int open, List<StageDef> stages) async {
    final stage = widget.stage;
    final name = stageName(context.t, stage.id, stage);
    final destination = await showDialog<_Destination>(
      context: context,
      builder: (context) {
        final t = context.t.stages;
        final cancel = TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(t.cancel),
        );
        if (open == 0) {
          return AlertDialog(
            title: Text(t.deleteTitle(name: name)),
            actions: [
              cancel,
              FilledButton(
                key: const Key('confirm'),
                onPressed: () => Navigator.of(context).pop((stage: null)),
                child: Text(t.delete),
              ),
            ],
          );
        }
        return AlertDialog(
          title: Text(t.deleteTitle(name: name)),
          scrollable: true,
          content: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(t.deleteBody(open: context.t.projects.openTasks(n: open))),
              const SizedBox(height: 8),
              for (final other in stages)
                if (other.id != stage.id)
                  ListTile(
                    key: ValueKey('stage-to-${other.id}'),
                    contentPadding: EdgeInsets.zero,
                    title: Text(stageName(context.t, other.id, other)),
                    onTap: () => Navigator.of(context).pop((stage: other.id)),
                  ),
              ListTile(
                key: const Key('stage-to-none'),
                contentPadding: EdgeInsets.zero,
                title: Text(t.noStage),
                onTap: () => Navigator.of(context).pop((stage: null)),
              ),
            ],
          ),
          actions: [cancel],
        );
      },
    );
    if (destination == null || !mounted) return;
    await _write(widget.project, (current) {
      bool has(String id) => current.any((other) => other.id == id);
      final to = destination.stage;
      if (!has(stage.id) || (to != null && !has(to))) return null;
      return SetStages(
        stages: without(current, stage.id),
        moves: open == 0 ? const {} : {stage.id: destination.stage},
      );
    });
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.stages;
    final stage = widget.stage;
    final data = ref.watch(tasksSnapshotProvider).value;
    final summary = data?.project(widget.project);
    final stages = summary?.stages ?? const <StageDef>[];
    // Deleted elsewhere while the sheet was open: there is nothing left to edit.
    if (summary != null && !_busy && !stages.any((other) => other.id == stage.id)) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted && ModalRoute.of(context)?.isCurrent == true) Navigator.of(context).pop();
      });
    }
    final open =
        data?.tasks
            .where(
              (task) =>
                  task.projectId == widget.project &&
                  task.stage == stage.id &&
                  task.completedAt == null,
            )
            .length ??
        0;
    final locked = _locked(widget.project);
    final brightness = Theme.of(context).brightness;
    final painted = _paint == null ? stage : _paint!(stage);
    return _sheet([
      Text(t.editTitle, style: Theme.of(context).textTheme.titleMedium),
      const SizedBox(height: 16),
      TextField(
        key: const Key('stage-name'),
        controller: _name,
        maxLength: maxStageNameChars,
        textInputAction: TextInputAction.done,
        decoration: InputDecoration(
          labelText: t.name,
          // What it is called without a name of its own.
          hintText: stageName(context.t, stage.id, null),
          floatingLabelBehavior: FloatingLabelBehavior.always,
        ),
        onChanged: (_) => setState(() {}),
        onSubmitted: (_) => locked ? null : unawaited(_save()),
      ),
      ListTile(
        key: const Key('stage-color'),
        contentPadding: EdgeInsets.zero,
        title: Text(t.color),
        trailing: ColorDot(color: paintedColor(painted, brightness), size: 32),
        onTap: _busy ? null : () => unawaited(_chooseColor()),
      ),
      Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          if (isMandatoryStage(stage.id))
            const SizedBox.shrink()
          else
            TextButton.icon(
              key: const Key('stage-delete'),
              style: TextButton.styleFrom(foregroundColor: Theme.of(context).colorScheme.error),
              icon: const Icon(Icons.delete_outline),
              label: Text(t.delete),
              onPressed: locked ? null : () => unawaited(_delete(open, stages)),
            ),
          FilledButton(
            key: const Key('stage-save'),
            onPressed: _valid && !locked ? () => unawaited(_save()) : null,
            child: Text(t.save),
          ),
        ],
      ),
    ]);
  }
}

class _AddStageSheet extends ConsumerStatefulWidget {
  const _AddStageSheet({required this.project});

  final ProjectId project;

  @override
  ConsumerState<_AddStageSheet> createState() => _AddStageSheetState();
}

class _AddStageSheetState extends ConsumerState<_AddStageSheet> with _Writing {
  final _idField = TextEditingController();

  @override
  void dispose() {
    _idField.dispose();
    super.dispose();
  }

  Future<void> _add() async {
    final id = _idField.text;
    await _write(widget.project, (current) {
      final stages = current.length < maxStages ? added(current, id) : null;
      return stages == null ? null : SetStages(stages: stages);
    });
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.stages;
    final stages =
        ref.watch(tasksSnapshotProvider).value?.project(widget.project)?.stages ??
        const <StageDef>[];
    final id = _idField.text;
    // While it is being added, the reload brings it: that is not a repeated id.
    final error = id.isEmpty || _busy
        ? null
        : !isStageId(id)
        ? t.invalidId
        : stages.any((stage) => stage.id == id)
        ? t.idTaken(id: id)
        : null;
    final ready = id.isNotEmpty && error == null && !_locked(widget.project);
    return _sheet([
      Text(t.addTitle, style: Theme.of(context).textTheme.titleMedium),
      const SizedBox(height: 16),
      TextField(
        key: const Key('stage-id'),
        controller: _idField,
        autofocus: true,
        autocorrect: false,
        enableSuggestions: false,
        inputFormatters: [LengthLimitingTextInputFormatter(maxStageIdLength)],
        textInputAction: TextInputAction.done,
        decoration: InputDecoration(
          labelText: t.id,
          helperText: t.idHelp,
          errorText: error,
          errorMaxLines: 3,
        ),
        onChanged: (_) => setState(() {}),
        onSubmitted: (_) => ready ? unawaited(_add()) : null,
      ),
      const SizedBox(height: 16),
      Align(
        alignment: Alignment.centerRight,
        child: FilledButton(
          key: const Key('stage-add-confirm'),
          onPressed: ready ? () => unawaited(_add()) : null,
          child: Text(t.addConfirm),
        ),
      ),
    ]);
  }
}
