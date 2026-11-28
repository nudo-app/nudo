import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';

/// Runs [save] and, if it fails, shows the reason in a notice and returns false. If [save]
/// returns false (the edit was discarded, with no notice because it would cover the one of the
/// deletion) that is returned as it is. The sections of the detail page save through this, so
/// a failure looks the same in all of them.
Future<bool> saveOrShow(BuildContext context, Future<bool> Function() save) async {
  final messenger = ScaffoldMessenger.of(context);
  final t = context.t;
  try {
    return await save();
  } on Object catch (error) {
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(errorMessage(t, error))));
    return false;
  }
}
