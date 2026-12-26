// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'app_news_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning

@ProviderFor(appNews)
final appNewsProvider = AppNewsProvider._();

final class AppNewsProvider extends $FunctionalProvider<AppNews, AppNews, AppNews>
    with $Provider<AppNews> {
  AppNewsProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'appNewsProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$appNewsHash();

  @$internal
  @override
  $ProviderElement<AppNews> $createElement($ProviderPointer pointer) => $ProviderElement(pointer);

  @override
  AppNews create(Ref ref) {
    return appNews(ref);
  }

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(AppNews value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<AppNews>(value));
  }
}

String _$appNewsHash() => r'5e599dc8b6f78f3907f766be6182eb443100d438';

@ProviderFor(newsAtStart)
final newsAtStartProvider = NewsAtStartProvider._();

final class NewsAtStartProvider extends $FunctionalProvider<NewsAtStart, NewsAtStart, NewsAtStart>
    with $Provider<NewsAtStart> {
  NewsAtStartProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'newsAtStartProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$newsAtStartHash();

  @$internal
  @override
  $ProviderElement<NewsAtStart> $createElement($ProviderPointer pointer) =>
      $ProviderElement(pointer);

  @override
  NewsAtStart create(Ref ref) {
    return newsAtStart(ref);
  }

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(NewsAtStart value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<NewsAtStart>(value),
    );
  }
}

String _$newsAtStartHash() => r'1ab751ca198d7d5baaf866529f8643f3c60047e1';
