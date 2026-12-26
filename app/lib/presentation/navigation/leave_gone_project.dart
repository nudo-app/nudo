import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/services/storage.dart';

/// For a page opened over a project that is now gone: forgets the last view and shows Today
/// over the Home, as [ProjectPage] does.
Future<void> leaveGoneProject(BuildContext context, WidgetRef ref) async {
  unawaited(
    ref.read(storageServiceProvider).setLastView(null).then<void>((_) {}, onError: (Object _) {}),
  );
  context.router.popUntilRoot();
  await context.router.push(const TodayRoute());
}
