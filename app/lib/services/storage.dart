import 'dart:async';
import 'dart:convert';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:shared_preferences/shared_preferences.dart';

part 'storage.g.dart';

/// The one secure key: the JSON `{server, token, device}`, written in a single operation so
/// that a new server never goes with an old token (as `nudo login` does).
const pairingKey = 'pairing';

/// Set in the preferences when the app has run once. The Keychain survives uninstalling the
/// app on iOS and the preferences do not, so a missing flag with a pairing in the Keychain
/// means a reinstall: that pairing is not this install's.
const installedKey = 'installed';

/// The list the app showed last, in the preferences: see [LastView.encode].
const lastViewKey = 'last_view';

/// How the lists are shown, in the preferences: see [ViewSettings.encode].
const viewSettingsKey = 'view_settings';

/// How the app looks, in the preferences: see [AppSettings.encode].
const appSettingsKey = 'app_settings';

/// The last version of the app whose news were seen, in the preferences.
const lastNewsSeenKey = 'last_news_seen';

const _attempts = 3;
const _defaultRetryDelay = Duration(milliseconds: 150);

/// What this device keeps between runs. The [Pairing] goes in the Keychain or the Keystore;
/// the rest of the app's state, such as the last view, in the preferences (the classic
/// `SharedPreferences` API, the one [installedKey] uses).
class StorageService {
  const StorageService({
    this.secure = const FlutterSecureStorage(
      // The token belongs to this device: it must not reach another through a backup.
      iOptions: IOSOptions(accessibility: KeychainAccessibility.first_unlock_this_device),
    ),
    this.preferences = SharedPreferences.getInstance,
    this.retryDelay = _defaultRetryDelay,
  });

  final FlutterSecureStorage secure;
  final Future<SharedPreferences> Function() preferences;
  final Duration retryDelay;

  /// The stored pairing, or `null` if there is none, it does not parse or it is left from a
  /// previous install (which is deleted).
  Future<Pairing?> readPairing() async {
    final prefs = await preferences();
    if (!(prefs.getBool(installedKey) ?? false)) {
      await _retry(() => secure.delete(key: pairingKey));
      await prefs.setBool(installedKey, true);
      return null;
    }
    final raw = await _retry(() => secure.read(key: pairingKey));
    return raw == null ? null : _decode(raw);
  }

  /// Stores [pairing] in one write.
  Future<void> writePairing(Pairing pairing) {
    final json = jsonEncode({
      'server': pairing.server,
      'token': pairing.token,
      'device': pairing.device,
    });
    return _retry(() => secure.write(key: pairingKey, value: json));
  }

  Future<void> deletePairing() => _retry(() => secure.delete(key: pairingKey));

  /// The list shown last, or `null` if there is none or the stored value is not a view.
  Future<LastView?> lastView() async {
    final prefs = await preferences();
    return LastView.decode(prefs.getString(lastViewKey));
  }

  /// Remembers [view]; `null` forgets it.
  Future<void> setLastView(LastView? view) async {
    final prefs = await preferences();
    if (view == null) {
      await prefs.remove(lastViewKey);
    } else {
      await prefs.setString(lastViewKey, view.encode());
    }
  }

  /// How the lists are shown; the default if nothing was stored.
  Future<ViewSettings> viewSettings() async {
    final prefs = await preferences();
    return ViewSettings.decode(prefs.getString(viewSettingsKey));
  }

  Future<void> setViewSettings(ViewSettings settings) async {
    final prefs = await preferences();
    await prefs.setString(viewSettingsKey, settings.encode());
  }

  /// How the app looks; the default if nothing was stored.
  Future<AppSettings> appSettings() async {
    final prefs = await preferences();
    return AppSettings.decode(prefs.getString(appSettingsKey));
  }

  Future<void> setAppSettings(AppSettings settings) async {
    final prefs = await preferences();
    await prefs.setString(appSettingsKey, settings.encode());
  }

  /// The last version whose news were seen, or `null` on a first run.
  Future<String?> lastNewsSeen() async {
    final prefs = await preferences();
    // Not `getString`, which throws on a value of another type.
    final value = prefs.get(lastNewsSeenKey);
    return value is String ? value : null;
  }

  Future<void> setLastNewsSeen(String version) async {
    final prefs = await preferences();
    await prefs.setString(lastNewsSeenKey, version);
  }

  /// The Keychain answers an error now and then right after the device unlocks or the app
  /// starts: it is tried again a few times before giving up.
  Future<T> _retry<T>(Future<T> Function() action) async {
    for (var attempt = 1; ; attempt++) {
      try {
        return await action();
      } on Object {
        if (attempt == _attempts) rethrow;
        await Future<void>.delayed(retryDelay);
      }
    }
  }
}

Pairing? _decode(String raw) {
  try {
    final json = jsonDecode(raw);
    if (json is! Map<String, dynamic>) return null;
    final server = json['server'];
    final token = json['token'];
    final device = json['device'];
    if (server is! String || token is! String || device is! String) return null;
    return Pairing(server: server, token: token, device: device);
  } on FormatException {
    return null;
  }
}

@Riverpod(keepAlive: true)
StorageService storageService(Ref ref) => const StorageService();
