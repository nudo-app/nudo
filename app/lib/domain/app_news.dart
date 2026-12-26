/// The news of the app: what each version brought, as the release notes of the TUI do
/// (ADR 0162), with a table and texts of its own.
library;

/// The notes of one version of the app.
class AppRelease {
  const AppRelease(this.version, this.notes);

  /// Three numbers, as in `pubspec.yaml`.
  final String version;

  /// The keys of the notes in `assets/i18n/news_<lang>.i18n.json`, such as `v1_1_0.search`.
  final List<String> notes;
}

/// The releases with something to tell, newest first. A version adds its row here and the
/// text of each of its keys in every language.
const List<AppRelease> appReleases = [];

/// The releases of [releases] with notes, up to [current] and after [after] if it is given,
/// newest first. Empty if a version that was given cannot be read.
List<AppRelease> releasesUpTo(List<AppRelease> releases, String current, {String? after}) {
  final top = _Version.parse(current);
  final bottom = after == null ? null : _Version.parse(after);
  if (top == null || (after != null && bottom == null)) return const [];
  bool told(_Version version) =>
      version.compareTo(top) <= 0 && (bottom == null || version.compareTo(bottom) > 0);
  final found = [
    for (final release in releases)
      if (_Version.parse(release.version) case final version?
          when release.notes.isNotEmpty && told(version))
        (version, release),
  ]..sort((a, b) => b.$1.compareTo(a.$1));
  return [for (final (_, release) in found) release];
}

/// Whether the version [seen] is [current] or a later one. `false` if either cannot be read.
bool isSeen(String? seen, String current) {
  final last = seen == null ? null : _Version.parse(seen);
  final now = _Version.parse(current);
  return last != null && now != null && last.compareTo(now) >= 0;
}

/// A version compared by its numbers, without the build number.
class _Version implements Comparable<_Version> {
  const _Version(this.parts);

  final List<int> parts;

  static final _pattern = RegExp(r'^(\d{1,9})\.(\d{1,9})\.(\d{1,9})(\+.*)?$');

  static _Version? parse(String text) {
    final match = _pattern.firstMatch(text);
    if (match == null) return null;
    return _Version([for (var i = 1; i <= 3; i++) int.parse(match[i]!)]);
  }

  @override
  int compareTo(_Version other) {
    for (var i = 0; i < parts.length; i++) {
      final order = parts[i].compareTo(other.parts[i]);
      if (order != 0) return order;
    }
    return 0;
  }
}
