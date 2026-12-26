import 'package:flutter/foundation.dart';
import 'package:nudo/domain/last_view.dart';

/// What the app keeps of a pairing: the server, the bearer token of this device's session
/// and the name the device was given when its code was created.
@immutable
class Pairing {
  const Pairing({required this.server, required this.token, required this.device});

  /// The normalized URL of the server.
  final String server;
  final String token;
  final String device;

  @override
  bool operator ==(Object other) =>
      other is Pairing && other.server == server && other.token == token && other.device == device;

  @override
  int get hashCode => Object.hash(server, token, device);

  // The token is a secret: it never goes in a log.
  @override
  String toString() => 'Pairing($server, $device)';
}

/// What tells two addresses of one server apart from two servers: the case of the scheme and
/// of the host, the default port and a trailing slash say nothing.
String serverKey(String server) =>
    (Uri.tryParse(server)?.toString() ?? server).replaceFirst(RegExp(r'/+$'), '');

/// Every server this device is paired with, one [Pairing] each, and the one the app is on.
@immutable
class SavedPairings {
  const SavedPairings([this.all = const [], this.active]);

  final List<Pairing> all;

  /// One of [all]; `null` if there is none, or the active one has just been removed.
  final Pairing? active;

  /// With [pairing] as the active one, in the place of another of its server if there is one.
  SavedPairings add(Pairing pairing) {
    final key = serverKey(pairing.server);
    final list = [...all];
    final at = list.indexWhere((p) => serverKey(p.server) == key);
    if (at < 0) {
      list.add(pairing);
    } else {
      list[at] = pairing;
    }
    return SavedPairings(list, pairing);
  }

  /// On the server of [pairing], if it is still here.
  SavedPairings activate(Pairing pairing) {
    final key = serverKey(pairing.server);
    for (final saved in all) {
      if (serverKey(saved.server) == key) return SavedPairings(all, saved);
    }
    return this;
  }

  /// Without the session of [pairing]: a newer one of its server stays.
  SavedPairings remove(Pairing pairing) => SavedPairings([
    for (final saved in all)
      if (saved.token != pairing.token) saved,
  ], active?.token == pairing.token ? null : active);
}

/// Why the app lost its session and goes back to pairing.
enum SessionLoss {
  /// 401 `session_revoked`: the device was revoked from another one.
  revoked,

  /// 401 `unauthorized` with a token: the server does not know it (a restored backup, a
  /// server that was reset).
  unknown,
}

/// The pairing the app starts with, or the reason it has none.
@immutable
class AppSession {
  const AppSession({this.pairing, this.saved = const [], this.loss, this.lastView});

  /// `null` until this device pairs.
  final Pairing? pairing;

  /// Every server this device is paired with, [pairing]'s included.
  final List<Pairing> saved;

  /// Set when [pairing] was lost in this run.
  final SessionLoss? loss;

  /// The list shown when the app was closed, read at startup; `null` opens Today.
  final LastView? lastView;
}
