import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/app_news.dart';
import 'package:nudo/domain/providers/app_news_provider.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/settings/section_title.dart';
import 'package:nudo/presentation/navigation/app_router.dart';

/// Opens the sheet with the notes of [releases]; completes when it is closed.
Future<void> showNewsSheet(BuildContext context, List<AppRelease> releases) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      useSafeArea: true,
      builder: (_) => NewsSheet(releases: releases),
    );

/// What is new in the app: the notes of each release.
class NewsSheet extends StatelessWidget {
  const NewsSheet({super.key, required this.releases});

  final List<AppRelease> releases;

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    return SingleChildScrollView(
      padding: const EdgeInsets.only(bottom: 24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: Text(t.news.title, style: Theme.of(context).textTheme.titleLarge),
          ),
          for (final release in releases) ...[
            SectionTitle(release.version),
            for (final note in release.notes)
              Padding(
                key: Key('news-$note'),
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
                // A key without a text shows itself, which a test of the table prevents.
                child: Text(t['news.$note'] as String? ?? note), // i18n-ignore: a key
              ),
          ],
        ],
      ),
    );
  }
}

/// Opens the news of an update over the screen the app starts on. It goes around the Home,
/// which is under every screen of a paired app and never under the pairing page.
class NewsAtStartOpener extends ConsumerStatefulWidget {
  const NewsAtStartOpener({super.key, required this.child});

  final Widget child;

  @override
  ConsumerState<NewsAtStartOpener> createState() => _NewsAtStartOpenerState();
}

class _NewsAtStartOpenerState extends ConsumerState<NewsAtStartOpener> {
  /// The Home and the lists: the news do not cover anything else, such as a task or a page
  /// that a link or a notification opened.
  static const _lists = {
    HomeRoute.name,
    TodayRoute.name,
    UpcomingRoute.name,
    AllRoute.name,
    ProjectRoute.name,
  };

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) => unawaited(_open()));
  }

  Future<void> _open() async {
    if (!mounted) return;
    final news = ref.read(newsAtStartProvider);
    final releases = await news.take();
    // If something else was opened meanwhile, they wait for the next run.
    if (releases.isEmpty || !mounted || !_lists.contains(context.router.topRoute.name)) return;
    await showNewsSheet(context, releases);
    // Closed with the session, they were not read. The Home is still mounted by then, so it
    // is the session that tells.
    if (!mounted || ref.read(appStartupProvider).value?.pairing == null) return;
    await news.seen();
  }

  @override
  Widget build(BuildContext context) => widget.child;
}
