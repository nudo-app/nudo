import 'package:nudo_api/nudo_api.dart';
import 'package:test/test.dart';

void main() {
  test('trailing slashes go, a path stays', () {
    expect(normalizeServerUrl('https://h'), 'https://h');
    expect(normalizeServerUrl('https://h/'), 'https://h');
    expect(normalizeServerUrl('https://h/nudo'), 'https://h/nudo');
    expect(normalizeServerUrl('https://h/nudo//'), 'https://h/nudo');
    expect(normalizeServerUrl(' http://127.0.0.1:7878/ '), 'http://127.0.0.1:7878');
  });

  test('a query or a fragment is refused', () {
    expect(() => normalizeServerUrl('https://h/?a=1'), throwsFormatException);
    expect(() => normalizeServerUrl('https://h/#x'), throwsFormatException);
  });

  test('only http and https with a host are accepted', () {
    expect(() => normalizeServerUrl('ftp://h'), throwsFormatException);
    expect(() => normalizeServerUrl('h/nudo'), throwsFormatException);
    expect(() => normalizeServerUrl(''), throwsFormatException);
  });

  test('the settings normalize the URL', () {
    final settings = NudoApiSettings(
      baseUrl: 'https://h/nudo/',
      tokenProvider: () => null,
      sessionId: 'id',
      clientVersion: '1',
    );
    expect(settings.baseUrl, 'https://h/nudo');
  });
}
