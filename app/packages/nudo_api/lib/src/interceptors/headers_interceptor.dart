import 'package:dio/dio.dart';

import '../settings.dart';

/// The header that names the client; without it a server with no token refuses writes
/// (403 `cross_site`).
const clientHeader = 'nudo-client';

/// The header that names this run of the app (ADR 0026).
const sessionHeader = 'nudo-session-id';

/// The value of [clientHeader]: `nudo-app/` and the version, keeping only what a header value
/// can hold.
String clientId(String version) => 'nudo-app/$version'.replaceAll(RegExp(r'[^\x21-\x7e]'), '');

/// Adds what every request carries: [clientHeader], [sessionHeader] and the bearer token, if
/// there is one.
class HeadersInterceptor extends Interceptor {
  HeadersInterceptor(this._settings);

  final NudoApiSettings _settings;

  @override
  Future<void> onRequest(RequestOptions options, RequestInterceptorHandler handler) async {
    options.headers[clientHeader] = clientId(_settings.clientVersion);
    options.headers[sessionHeader] = _settings.sessionId;
    final token = await _settings.tokenProvider();
    if (token != null && token.isNotEmpty) {
      options.headers['Authorization'] = 'Bearer $token';
    }
    handler.next(options);
  }
}
