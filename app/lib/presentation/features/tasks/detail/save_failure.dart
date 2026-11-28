import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';

/// Runs [save] and, if it fails, shows the reason in a notice and returns false. The sections of the detail
/// page save through this, so a failure looks the same in all of them.
Future<bool> saveOrShow(BuildContext context, Future<void> Function() save) async {
  final messenger = ScaffoldMessenger.of(context);
  final t = context.t;
  try {
    await save();
    return true;
  } on Object catch (error) {
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(errorMessage(t, error))));
    return false;
  }
}
