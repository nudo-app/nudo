import 'package:nudo_api/nudo_api.dart';
import 'package:test/test.dart';

// The cases of `crates/nudo-core/src/api/pair_link.rs`: the Rust side is the contract.
void main() {
  test('the link is a contract with the app', () {
    final link = PairLink.parse(
      'nudo://pair?server=https%3A%2F%2Fnudo.example%2Fnudo&code=ABCDEFGH',
    );
    expect(link, const PairLink(server: 'https://nudo.example/nudo', code: 'ABCDEFGH'));
  });

  test('it decodes whatever the server looks like', () {
    for (final server in [
      'https://host/nudo',
      'http://127.0.0.1:7777',
      'http://[::1]:7777',
      'https://host/100%/a&b/c d/é/~x_y.z-w',
      'https://host/a?b#c',
      'https://host/a=b+c',
    ]) {
      final uri = 'nudo://pair?server=${Uri.encodeComponent(server)}&code=ABCDEFGH';
      expect(
        PairLink.parse(uri),
        PairLink(server: server, code: 'ABCDEFGH'),
        reason: server,
      );
    }
  });

  test('parsing normalizes the code and ignores other keys', () {
    final link = PairLink.parse('nudo://pair?x=1&code=abcd-efgh&server=http%3A%2F%2Fh&y')!;
    expect(link.code, 'ABCDEFGH');
    expect(link.server, 'http://h');
    expect(PairLink.parse('nudo://pair?server=a&server=b&code=c')!.server, 'a');
  });

  test('what is not a pairing link is refused', () {
    for (final uri in [
      '',
      'https://pair?server=a&code=b',
      'nudo://other?server=a&code=b',
      'nudo://pair/?server=a&code=b',
      'nudo://pair',
      'nudo://pair?server=a',
      'nudo://pair?code=b',
      'nudo://pair?server=&code=b',
      'nudo://pair?server=a&code=',
      'nudo://pair?server=a&code=-',
      'nudo://pair?server=a%zz&code=b',
      'nudo://pair?server=a%2&code=b',
      'nudo://pair?server=a%&code=b',
      'nudo://pair?server=%ff&code=b',
    ]) {
      expect(PairLink.parse(uri), isNull, reason: uri);
    }
  });

  test('only the first value of a repeated key is decoded, as in Rust', () {
    expect(PairLink.parse('nudo://pair?server=a&server=%zz&code=b')?.server, 'a');
  });

  test('a code is normalized to uppercase without hyphens or spaces', () {
    expect(normalizePairingCode('abcd-efgh'), 'ABCDEFGH');
    expect(normalizePairingCode(' ABCD EFGH '), 'ABCDEFGH');
    expect(normalizePairingCode('-'), '');
  });

  test('a code is shown as ABCD-EFGH', () {
    expect(displayPairingCode('ABCDEFGH'), 'ABCD-EFGH');
    expect(displayPairingCode('ABCD'), 'ABCD');
    expect(displayPairingCode(''), '');
  });

  test('toUri writes the contract and parse reads it back', () {
    const link = PairLink(server: 'https://nudo.example/nudo', code: 'ABCDEFGH');
    expect(link.toUri(), 'nudo://pair?server=https%3A%2F%2Fnudo.example%2Fnudo&code=ABCDEFGH');
    for (final server in [
      'https://host/nudo',
      'http://127.0.0.1:7777',
      'http://[::1]:7777',
      'https://host/100%/a&b/c d/é/~x_y.z-w',
      "https://host/a?b#c!*'()",
      'https://host/a=b+c',
    ]) {
      final link = PairLink(server: server, code: 'ABCDEFGH');
      final uri = link.toUri();
      // Rust encodes every byte but `-._~` and the alphanumerics.
      expect(uri.substring('nudo://pair?'.length), isNot(matches(RegExp(r"[?# !*'()]"))));
      expect(PairLink.parse(uri), link, reason: server);
    }
  });
}
