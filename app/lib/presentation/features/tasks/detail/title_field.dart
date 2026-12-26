import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/result_unknown.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/autosaver.dart';
import 'package:nudo/presentation/features/tasks/detail/sent_texts.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/presentation/features/tasks/detail/title_drafts.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

/// The title of [task], edited in place and saved when typing pauses, on leaving the field and
/// when the app goes to the background. While the field has the focus it is local state: a
/// reload brings the new title only once the focus leaves. An empty title is not saved and the
/// last one comes back. A text whose save failed stays, and [TitleDrafts] keeps it when the
/// page is closed.
class TitleField extends ConsumerStatefulWidget {
  const TitleField({super.key, required this.task, this.deleting = false});

  final Task task;

  /// Whether the task is being deleted: nothing is saved meanwhile.
  final bool deleting;

  @override
  ConsumerState<TitleField> createState() => _TitleFieldState();
}

class _TitleFieldState extends ConsumerState<TitleField> {
  late final TextEditingController _text;
  late final _focus = FocusNode()..addListener(_onFocus);
  late final _saver = Autosaver(_store);
  late final AppLifecycleListener _lifecycle;

  // Read once: a save may end after the page is closed.
  late final TaskDetailController _controller;
  late final TitleDrafts _drafts;
  late final AppStartup _startup;
  late final Pairing? _pairing;
  late ScaffoldMessengerState _messenger;
  late Translations _t;

  /// What the field holds.
  late String _typed;

  /// The newest title of the task known here.
  late String _latest = widget.task.title;

  /// The title the typed text is compared with: that of the task when the field got the
  /// focus, then the last one sent. Only a difference from it is a change of the person's.
  late String _started = widget.task.title;

  final _sent = SentTexts();

  /// Whether a save failed without saying whether the server applied it: until one works,
  /// what the server has is not known.
  var _unsure = false;

  /// Whether the failure of a save has been shown and none has worked since.
  var _warned = false;

  @override
  void initState() {
    super.initState();
    final id = widget.task.id;
    _controller = ref.read(taskDetailControllerProvider(id).notifier);
    _drafts = ref.read(titleDraftsProvider.notifier);
    _startup = ref.read(appStartupProvider.notifier);
    _pairing = ref.read(appStartupProvider).value?.pairing;
    _typed = ref.read(titleDraftsProvider)[id] ?? widget.task.title;
    _text = TextEditingController(text: _typed);
    _lifecycle = AppLifecycleListener(onHide: () => unawaited(_saver.now()));
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _messenger = ScaffoldMessenger.of(context);
    _t = context.t;
  }

  @override
  void didUpdateWidget(TitleField old) {
    super.didUpdateWidget(old);
    // Only when the task's title changes: while a write is on its way the task still has the
    // old title, and the field keeps what was typed.
    if (old.task.title != widget.task.title && _sent.isChange(widget.task.title)) {
      _latest = widget.task.title;
      final unsaved = ref.read(titleDraftsProvider).containsKey(widget.task.id);
      if (!_focus.hasFocus && !unsaved) _show(_latest);
    }
    if (old.deleting == widget.deleting) return;
    // A deletion stops the countdown; if it fails, what the field still holds is pending.
    if (widget.deleting) {
      _saver.cancel();
    } else if (_focus.hasFocus) {
      _saver.poke();
    }
  }

  @override
  void dispose() {
    _lifecycle.dispose();
    _saver.cancel();
    _focus.dispose();
    _text.dispose();
    super.dispose();
  }

  /// The server of this task is not the one of the app anymore: nothing is sent, kept as a
  /// draft or said.
  bool get _orphaned => !_startup.holds(_pairing);

  bool get _unsaved {
    final typed = _typed.trim();
    return typed.isNotEmpty && (_unsure || typed != _started.trim());
  }

  void _show(String title) {
    _typed = title;
    _text.text = title;
  }

  void _onChanged(String text) {
    // The cursor moving is not a change.
    if (text == _typed) return;
    _typed = text;
    if (ref.read(titleDraftsProvider).containsKey(widget.task.id)) {
      _drafts.put(widget.task.id, text);
    }
    _saver.poke();
  }

  void _onFocus() {
    if (!_focus.hasFocus) {
      unawaited(_leave());
    } else if (!ref.read(titleDraftsProvider).containsKey(widget.task.id)) {
      _started = _latest;
    }
  }

  Future<void> _leave() async {
    if (_orphaned) return;
    final id = widget.task.id;
    // Left while the task is being deleted: the edit is discarded.
    if (_controller.deleting) {
      _drafts.drop(id);
      _show(_latest);
      return;
    }
    if (_unsaved || _saver.busy) _drafts.put(id, _typed);
    await _saver.now();
    if (_orphaned) return;
    // Back in the field, or a failed save whose text stays to be retried.
    if (mounted && _focus.hasFocus) return;
    if (_unsaved && !_controller.deleting) return;
    _drafts.drop(id);
    if (mounted) _show(_latest);
  }

  /// Sends the title typed, if it is a change.
  Future<void> _store() async {
    if (_orphaned || _controller.deleting || !_unsaved) return;
    final id = widget.task.id;
    final sent = _typed;
    final changes = _sent.changes;
    _sent.sending(sent.trim());
    try {
      if (!await _controller.save(title: sent)) return;
    } on Object catch (error) {
      if (_orphaned) return;
      _sent.failed(sent.trim());
      _unsure = _unsure || isResultUnknown(error);
      if (_controller.deleting || isTaskGone(error)) {
        _drafts.drop(id);
        _started = _typed;
        return;
      }
      _drafts.put(id, _typed);
      if (!_warned) {
        _warned = true;
        _messenger
          ..hideCurrentSnackBar()
          ..showSnackBar(SnackBar(content: Text(errorMessage(_t, error))));
      }
      return;
    }
    if (_orphaned) return;
    _warned = false;
    _unsure = false;
    _started = sent;
    _sent.confirmed(sent.trim());
    // Unless somebody else's title was read while this one was on its way.
    if (_sent.changes == changes) _latest = sent.trim();
    if (_typed == sent) {
      _drafts.drop(id);
    } else {
      _drafts.put(id, _typed);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 8, 20, 8),
      child: TextField(
        key: const Key('task-title'),
        controller: _text,
        focusNode: _focus,
        onChanged: _onChanged,
        textCapitalization: TextCapitalization.sentences,
        minLines: 1,
        maxLines: null,
        textInputAction: TextInputAction.done,
        // The title is one line; the keyboard's action leaves the field, which saves.
        onEditingComplete: _focus.unfocus,
        style: Theme.of(context).textTheme.headlineSmall,
        decoration: InputDecoration(hintText: context.t.tasks.title, border: InputBorder.none),
      ),
    );
  }
}
