import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_riverpod/misc.dart' show Override;
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app_root.dart';
import 'package:nudo/domain/last_view.dart';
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
  AppHarness({
    List<ProjectSummary>? projects,
    List<Task>? tasks,
    this.overrides = const [],
    LastView? lastView,
    this.apiVersion = apiVersionUsers,
    User? me,
  }) : storage = FakeStorage(aPairing, lastView) {
    registerFallbackValue(const TaskFilter());
    registerFallbackValue(const ProjectsQuery());
    when(() => api.projects(any())).thenAnswer((_) async => projects ?? _defaultProjects);
    when(() => api.tasks(any())).thenAnswer((_) async => tasks ?? const []);
    when(() => api.health())
        .thenAnswer((_) async => Health(status: 'ok', version: '0.4.3', apiVersion: apiVersion));
    when(() => api.me()).thenAnswer((_) async => me ?? aUser());
    when(() => api.invitations()).thenAnswer((_) async => const []);
  }

  /// More overrides for the app, such as a provider that reaches the platform.
  final List<Override> overrides;

  /// The API level the fake server speaks.
  final int apiVersion;

  /// The storage of the app: it holds the pairing and the last view.
  final FakeStorage storage;

  final api = MockNudoApi();
  final events = StreamController<LiveEvent>.broadcast();
  late final client = FakeClient(api, stream: () => events.stream, apiVersion: apiVersion);

  static final _defaultProjects = [aProject('inbox', kind: ProjectKind.inbox)];

  /// What the providers of the app are overridden with: the fakes and [overrides].
  List<Override> get providerOverrides => [
    storageServiceProvider.overrideWithValue(storage),
    nudoClientFactoryProvider.overrideWithValue((_) => client),
    clockProvider.overrideWithValue(() => testNow),
    ...overrides,
  ];

  Widget app() => TranslationProvider(
    child: AppRoot(newContainer: () => ProviderContainer(overrides: providerOverrides)),
  );

  Future<void> pump(PatrolTester $) => $.pumpWidgetAndSettle(app());
}
