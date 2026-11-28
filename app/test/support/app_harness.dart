import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import 'fakes.dart';

/// The device's date in the widget tests: Saturday 28 November 2026, 10:00.
final testNow = DateTime(2026, 11, 28, 10);

/// A paired app over a fake server: [projects] and [tasks] are what a reload brings.
class AppHarness {
  AppHarness({List<ProjectSummary>? projects, List<Task>? tasks}) {
    registerFallbackValue(const TaskFilter());
    registerFallbackValue(const ProjectsQuery());
    when(() => api.projects(any())).thenAnswer((_) async => projects ?? _defaultProjects);
    when(() => api.tasks(any())).thenAnswer((_) async => tasks ?? const []);
  }

  final api = MockNudoApi();
  final events = StreamController<LiveEvent>.broadcast();
  late final client = FakeClient(api, stream: () => events.stream);

  static final _defaultProjects = [aProject('inbox', kind: ProjectKind.inbox)];

  Widget app() => TranslationProvider(
    child: ProviderScope(
      overrides: [
        storageServiceProvider.overrideWithValue(FakeStorage(aPairing)),
        nudoClientFactoryProvider.overrideWithValue((_) => client),
        clockProvider.overrideWithValue(() => testNow),
      ],
      child: const NudoApp(),
    ),
  );

  Future<void> pump(PatrolTester $) => $.pumpWidgetAndSettle(app());
}
