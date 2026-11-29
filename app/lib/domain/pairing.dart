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
  const AppSession({this.pairing, this.loss, this.lastView});

  /// `null` until this device pairs.
  final Pairing? pairing;

  /// Set when [pairing] was lost in this run.
  final SessionLoss? loss;

  /// The list shown when the app was closed, read at startup; `null` opens Today.
  final LastView? lastView;
}
