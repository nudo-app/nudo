import 'package:nudo/domain/app_min_api_version.dart';
import 'package:nudo_api/nudo_api.dart';

/// How the API level of a server fits this app.
enum ServerFit {
  /// Below [appMinApiVersion]: nudod has to be updated.
  tooOld,

  /// Below [apiVersionLatest]: some features are missing until nudod is updated.
  missingFeatures,

  /// Nothing to say; what a newer server adds, the app ignores.
  full;

  static ServerFit of(int apiVersion) {
    if (apiVersion < appMinApiVersion) return tooOld;
    return apiVersion < apiVersionLatest ? missingFeatures : full;
  }
}
