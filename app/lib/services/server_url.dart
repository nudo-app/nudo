/// Whether [normalizedUrl] (see `normalizeServerUrl`) is `https://`. A release build pairs
/// only with these (ADR 0049: the proxy brings the TLS); plain `http://` is for a local
/// `nudod` in a debug build.
bool isSecureServerUrl(String normalizedUrl) => normalizedUrl.startsWith('https://');
