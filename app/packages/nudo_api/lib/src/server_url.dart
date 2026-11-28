/// The server URL as every request is built on it: without trailing slashes, so that a
/// server published under a path (`https://host/nudo/`) gets `https://host/nudo/pair` and
/// never `https://host/nudo//pair`. A query or a fragment cannot go before a route, so they
/// are refused with a [FormatException]. The twin of `normalize_server_url` in `nudo-cli`
/// (ADR 0051); this is the only place the client normalizes it.
String normalizeServerUrl(String raw) {
  final url = raw.trim();
  if (url.contains('?') || url.contains('#')) {
    throw FormatException('The server URL cannot have a query or a fragment', raw);
  }
  final uri = Uri.tryParse(url);
  if (uri == null || !(uri.scheme == 'http' || uri.scheme == 'https') || uri.host.isEmpty) {
    throw FormatException('The server URL must be an http or https URL', raw);
  }
  return url.replaceFirst(RegExp(r'/+$'), '');
}
