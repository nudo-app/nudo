import 'package:nudo/i18n/strings.g.dart';

/// The name to show for a project. The inbox is stored as `Inbox` whatever the
/// language, so it is the only one translated (as the CLI does).
///
/// Takes the inbox flag and the stored name as plain parameters until the Dart
/// `Project` type exists; callers pass `kind == ProjectKind.inbox` and `name`.
String projectName(Translations t, {required bool isInbox, required String name}) {
  return isInbox ? t.common.inbox : name;
}
