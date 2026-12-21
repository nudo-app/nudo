/// What goes before the query of a pairing link.
const _prefix = 'nudo://pair?';

/// How many characters a pairing code has, without its hyphen.
const _pairingCodeLength = 8;

// The White_Space characters of Unicode, which is what `char::is_whitespace` in Rust strips,
// and the hyphen.
final _spaces = RegExp(r'[-\t\n\v\f\r \u0085   -     　]');

// A `%` that is not followed by two hex digits.
final _brokenEscape = RegExp(r'%(?![0-9A-Fa-f]{2})');

/// A pairing code as it is compared and stored: uppercase, without hyphens or spaces, so
/// that `abcd-efgh` and `ABCD EFGH` are the code `ABCDEFGH`. The twin of
/// `normalize_pairing_code` in `nudo_core::api`.
String normalizePairingCode(String code) => code.replaceAll(_spaces, '').toUpperCase();

/// A normalised pairing code as people read it: `ABCD-EFGH`. The twin of
/// `display_pairing_code` in `nudo_core::api`.
String displayPairingCode(String code) {
  const half = _pairingCodeLength ~/ 2;
  if (code.length <= half) return code;
  return '${code.substring(0, half)}-${code.substring(half)}';
}

/// A server and a pairing code for it: what the QR of `nudo device add` encodes,
/// `nudo://pair?server=<url>&code=<code>`. An exact port of `PairLink::parse` in
/// `crates/nudo-core/src/api/pair_link.rs`, which is the contract; the app only reads it.
class PairLink {
  const PairLink({required this.server, required this.code});

  /// The server's URL as the link has it; it is not normalized here.
  final String server;

  /// The code in its normalized form, without the hyphen.
  final String code;

  /// `nudo://pair?server=<percent-encoded url>&code=<code>`: the twin of `PairLink::to_uri`,
  /// which percent-encodes every byte but the unreserved characters of RFC 3986.
  String toUri() => '${_prefix}server=${_encode(server)}&code=${_encode(code)}';

  /// The link [uri] is, or `null` if it is not a pairing link: another scheme or host, a
  /// missing or empty `server` or `code`, or a broken percent escape. Other query keys are
  /// ignored. The code is normalized.
  static PairLink? parse(String uri) {
    if (!uri.startsWith(_prefix)) return null;
    String? server;
    String? code;
    for (final pair in uri.substring(_prefix.length).split('&')) {
      final eq = pair.indexOf('=');
      final key = eq < 0 ? pair : pair.substring(0, eq);
      final value = eq < 0 ? '' : pair.substring(eq + 1);
      if (key != 'server' && key != 'code') continue;
      // The first one counts, as with any other repeated key.
      if ((key == 'server' ? server : code) != null) continue;
      final decoded = _decode(value);
      if (decoded == null) return null;
      if (key == 'server') {
        server = decoded;
      } else {
        code = decoded;
      }
    }
    if (server == null || code == null) return null;
    final normalized = normalizePairingCode(code);
    if (server.isEmpty || normalized.isEmpty) return null;
    return PairLink(server: server, code: normalized);
  }

  @override
  bool operator ==(Object other) =>
      other is PairLink && other.server == server && other.code == code;

  @override
  int get hashCode => Object.hash(server, code);

  @override
  String toString() => 'PairLink($server, $code)';
}

/// [value] with its percent escapes decoded, or `null` if one is broken or the result is
/// not UTF-8.
String? _decode(String value) {
  if (_brokenEscape.hasMatch(value)) return null;
  try {
    return Uri.decodeComponent(value);
  } on FormatException {
    return null;
  }
}

/// [Uri.encodeComponent], which also leaves `!*'()` alone, with those escaped too.
String _encode(String value) => Uri.encodeComponent(value).replaceAllMapped(
  RegExp(r"[!*'()]"),
  (m) => '%${m[0]!.codeUnitAt(0).toRadixString(16).toUpperCase()}',
);
