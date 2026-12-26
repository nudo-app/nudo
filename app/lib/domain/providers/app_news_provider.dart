import 'package:flutter/foundation.dart';
import 'package:nudo/domain/app_news.dart';
import 'package:nudo/domain/app_version.dart';
import 'package:nudo/services/storage.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'app_news_provider.g.dart';

/// What there is to tell about this build of the app. The tests give their own.
class AppNews {
  const AppNews({
    this.releases = appReleases,
    this.current = appVersion,
    this.opensByItself = !kDebugMode,
  });

  final List<AppRelease> releases;
  final String current;

  /// Whether the news open on their own after an update: not in a debug build.
  final bool opensByItself;

  /// Every release to read again, newest first.
  List<AppRelease> get all => releasesUpTo(releases, current);
}

@Riverpod(keepAlive: true)
AppNews appNews(Ref ref) => const AppNews();

/// Tells the news of an update, once per run of the app. It remembers in the preferences the
/// last version whose news were seen, which belongs to the device: unpairing keeps it.
class NewsAtStart {
  NewsAtStart(this._news, this._storage);

  final AppNews _news;
  final StorageService _storage;
  bool _taken = false;

  /// The releases to tell now: those after the last one seen, only on the first call. On a
  /// first run, or if there is nothing to tell, this version counts as seen right away;
  /// otherwise [seen] is called once they have been shown.
  Future<List<AppRelease>> take() async {
    if (_taken || !_news.opensByItself) return const [];
    _taken = true;
    try {
      final last = await _storage.lastNewsSeen();
      // An older app after a newer one tells nothing and keeps the newer version.
      if (isSeen(last, _news.current)) return const [];
      final unseen = last == null
          ? const <AppRelease>[]
          : releasesUpTo(_news.releases, _news.current, after: last);
      if (unseen.isEmpty) await seen();
      return unseen;
    } on Object {
      // Preferences that fail tell nothing: the next run tries again.
      return const [];
    }
  }

  /// Remembers that the news of this version have been seen.
  Future<void> seen() async {
    try {
      await _storage.setLastNewsSeen(_news.current);
    } on Object {
      // They are told again the next run.
    }
  }
}

@Riverpod(keepAlive: true)
NewsAtStart newsAtStart(Ref ref) =>
    NewsAtStart(ref.watch(appNewsProvider), ref.watch(storageServiceProvider));
