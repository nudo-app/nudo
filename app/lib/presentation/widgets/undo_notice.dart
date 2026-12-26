import 'dart:async';

import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo_api/nudo_api.dart';

/// The one notice of the app for a change that can be taken back: shows [text] for 4 seconds,
/// with an Undo action when [undo] is given. It replaces the previous one, so only the last
/// thing is undone. If [undo] fails, a notice says why and offers it again, unless the task
/// no longer exists. [messenger], [t] and whatever [undo] uses must be read before the write,
/// because the page may be gone by the time of the notice.
void showUndoNotice(
  ScaffoldMessengerState messenger,
  Translations t,
  String text, {
  Future<void> Function()? undo,
}) {
  Future<void> run(Future<void> Function() undo) async {
    try {
      await undo();
    } on Object catch (error) {
      final gone =
          error is NudoApiException && ErrorCode.parse(error.body?.code) == ErrorCode.notFound;
      showUndoNotice(messenger, t, errorMessage(t, error), undo: gone ? null : undo);
    }
  }

  messenger
    ..hideCurrentSnackBar()
    ..showSnackBar(
      SnackBar(
        content: Text(text),
        action: undo == null
            ? null
            : SnackBarAction(label: t.tasks.undo, onPressed: () => unawaited(run(undo))),
        duration: const Duration(seconds: 4),
        // A notice with an action would otherwise stay until dismissed.
        persist: false,
      ),
    );
}
