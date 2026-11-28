import 'package:flutter/services.dart' show PlatformException;
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:url_launcher/url_launcher.dart';

part 'link_opener.g.dart';

/// Opens a link of the notes outside the app. Only web and mail links are opened, and the
/// answer says whether something was. A provider so that tests can replace it.
@Riverpod(keepAlive: true)
Future<bool> Function(Uri uri) linkOpener(Ref ref) => (uri) async {
  if (!const {'http', 'https', 'mailto'}.contains(uri.scheme)) return false;
  try {
    return await launchUrl(uri, mode: LaunchMode.externalApplication);
  } on PlatformException {
    // No app on the device can open it.
    return false;
  }
};
