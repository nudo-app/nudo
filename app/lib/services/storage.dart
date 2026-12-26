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

/// The secure key: the JSON `{active, servers: [{server, token, device}]}`, written in a
/// single operation so that a server never goes with the token of another (as `nudo login`
/// does) and the active one is always among them.
const pairingsKey = 'pairings';

/// The secure key of the apps that paired with one server only: `{server, token, device}`.
/// It is moved to [pairingsKey] the first time it is read.
const pairingKey = 'pairing';

/// Set in the preferences when the app has run once. The Keychain survives uninstalling the
/// app on iOS and the preferences do not, so a missing flag with a pairing in the Keychain
/// means a reinstall: that pairing is not this install's.
const installedKey = 'installed';

/// The list the app showed last on a server, in the preferences under `last_view:<server>`:
/// see [LastView.encode]. The key alone is the one of the apps with one server.
const lastViewKey = 'last_view';

/// How the lists are shown, in the preferences: see [ViewSettings.encode].
const viewSettingsKey = 'view_settings';

/// How the app looks, in the preferences: see [AppSettings.encode].
const appSettingsKey = 'app_settings';

/// The last version of the app whose news were seen, in the preferences.
const lastNewsSeenKey = 'last_news_seen';

const _attempts = 3;
const _defaultRetryDelay = Duration(milliseconds: 150);

/// What this device keeps between runs. The pairings go in the Keychain or the Keystore;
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

  static final _turns = Expando<Future<void>>();

  /// The stored pairings; none if nothing is there, it does not parse or it is left from a
  /// previous install (which is deleted). The single pairing of an older app is moved over,
  /// also one made by going back to it: it becomes the active one.
  Future<SavedPairings> readPairings() => _inTurn(_read);

  /// Stores [pairing] as the active one, in the place of the one of its server.
  Future<SavedPairings> addPairing(Pairing pairing) => _change((saved) => saved.add(pairing));

  /// Stores the server of [pairing] as the active one.
  Future<SavedPairings> activatePairing(Pairing pairing) =>
      _change((saved) => saved.activate(pairing));

  /// Forgets the session of [pairing], and only that one.
  Future<SavedPairings> removePairing(Pairing pairing) => _change((saved) => saved.remove(pairing));

  /// One write of what [change] makes of what is stored. A read that fails writes nothing,
  /// as that would drop the servers that could not be read.
  Future<SavedPairings> _change(SavedPairings Function(SavedPairings) change) => _inTurn(() async {
    final next = change(await _read());
    // An old value that could not be deleted must not outlive its session in the list:
    // the next read would take it for a newer one, and bring it back.
    final old = await _readOld();
    if (old != null && !next.all.any((p) => p.token == old.token)) {
      await _retry(() => secure.write(key: pairingKey, value: ''));
    }
    await _write(next);
    return next;
  });

  /// One at a time, so that a change never writes over another.
  Future<T> _inTurn<T>(Future<T> Function() action) {
    final run = (_turns[secure] ?? Future<void>.value()).then((_) => action());
    _turns[secure] = run.then<void>((_) {}, onError: (Object _) {});
    return run;
  }

  Future<SavedPairings> _read() async {
    final prefs = await preferences();
    if (!(prefs.getBool(installedKey) ?? false)) {
      await _retry(() => secure.delete(key: pairingsKey));
      await _retry(() => secure.delete(key: pairingKey));
      await prefs.setBool(installedKey, true);
      return const SavedPairings();
    }
    final raw = await _retry(() => secure.read(key: pairingsKey));
    final stored = raw == null ? null : _decodePairings(raw);
    final pairing = await _readOld();
    // Nothing to move, or left if the app was closed in the middle of moving it. A session
    // that the list does not have is newer than the list: an older app paired it.
    if (pairing == null || (stored?.all.any((p) => p.token == pairing.token) ?? false)) {
      if (stored == null) return const SavedPairings();
      await _deleteOld(prefs);
      return stored;
    }
    final moved = (stored ?? const SavedPairings()).add(pairing);
    try {
      // Copied first and deleted last: closing the app at any point loses nothing.
      final view = prefs.getString(lastViewKey);
      if (view != null) await prefs.setString(_viewKey(pairing.server), view);
      await _write(moved);
      await _deleteOld(prefs);
    } on Object {
      // The old one stays, and the next start tries again.
    }
    return moved;
  }

  Future<Pairing?> _readOld() async {
    final raw = await _retry(() => secure.read(key: pairingKey));
    return raw == null ? null : _decodePairing(_json(raw));
  }

  Future<void> _deleteOld(SharedPreferences prefs) async {
    try {
      await _retry(() => secure.delete(key: pairingKey));
      await prefs.remove(lastViewKey);
    } on Object {
      // The next start tries again.
    }
  }

  Future<void> _write(SavedPairings saved) {
    final json = jsonEncode({
      'active': saved.active?.server,
      'servers': [
        for (final pairing in saved.all)
          {'server': pairing.server, 'token': pairing.token, 'device': pairing.device},
      ],
    });
    return _retry(() => secure.write(key: pairingsKey, value: json));
  }

  String _viewKey(String server) => '$lastViewKey:${serverKey(server)}';

  /// The list shown last on [server], or `null` if there is none or the stored value is not
  /// a view.
  Future<LastView?> lastView(String server) async {
    final prefs = await preferences();
    return LastView.decode(prefs.getString(_viewKey(server)));
  }

  /// Remembers [view] as the last one of [server]; `null` forgets it.
  Future<void> setLastView(String server, LastView? view) async {
    final prefs = await preferences();
    if (view == null) {
      await prefs.remove(_viewKey(server));
    } else {
      await prefs.setString(_viewKey(server), view.encode());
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

Object? _json(String raw) {
  try {
    return jsonDecode(raw);
  } on FormatException {
    return null;
  }
}

Pairing? _decodePairing(Object? json) {
  if (json is! Map<String, dynamic>) return null;
  final server = json['server'];
  final token = json['token'];
  final device = json['device'];
  if (server is! String || token is! String || device is! String) return null;
  return Pairing(server: server, token: token, device: device);
}

/// An entry that does not parse is left out; the others stay.
SavedPairings? _decodePairings(String raw) {
  final json = _json(raw);
  if (json is! Map<String, dynamic>) return null;
  final servers = json['servers'];
  if (servers is! List<dynamic>) return null;
  final all = [for (final entry in servers) ?_decodePairing(entry)];
  Pairing? active;
  for (final pairing in all) {
    if (pairing.server == json['active']) active = pairing;
  }
  return SavedPairings(all, active);
}

@Riverpod(keepAlive: true)
StorageService storageService(Ref ref) => const StorageService();
