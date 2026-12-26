import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' show TaskId;

import '../support/fakes.dart';

void main() {
  ProviderContainer containerWith(FakeStorage storage) {
    final container = ProviderContainer(
      overrides: [storageServiceProvider.overrideWithValue(storage)],
    );
    addTearDown(container.dispose);
    return container;
  }

  test('each filter is read back from what it encodes', () {
    for (final completed in CompletedFilter.values) {
      final settings = ViewSettings(completed: completed);

      expect(ViewSettings.decode(settings.encode()), settings);
    }
  });

  test('the factory view is read back, and off when it was never stored', () {
    const settings = ViewSettings(completed: CompletedFilter.none, factory: true);

    expect(ViewSettings.decode(settings.encode()), settings);
    expect(ViewSettings.decode('{"completed":"all"}').factory, isFalse);
    expect(ViewSettings.decode('{"factory":"yes"}').factory, isFalse);
  });

  test('the folded tasks and the ids are read back, and none when never stored', () {
    const settings = ViewSettings(folded: {TaskId('b'), TaskId('a')}, showIds: true);

    expect(ViewSettings.decode(settings.encode()), settings);
    expect(settings.encode(), contains('"folded":["a","b"]'));
    const fallback = ViewSettings();
    expect(ViewSettings.decode('{"completed":"todayAndYesterday"}'), fallback);
    expect(ViewSettings.decode('{"folded":"a","showIds":"yes"}'), fallback);
    expect(ViewSettings.decode('{"folded":[1,"a",null]}').folded, {const TaskId('a')});
  });

  test('folding is toggled, unfolding only takes what is folded, and both are stored', () async {
    final storage = FakeStorage();
    final container = containerWith(storage);
    await container.read(viewSettingsControllerProvider.future);
    final controller = container.read(viewSettingsControllerProvider.notifier);

    await controller.toggleFolded(const TaskId('a'));
    await controller.toggleFolded(const TaskId('b'));
    await controller.toggleFolded(const TaskId('a'));
    await controller.unfold(const TaskId('a'));
    await controller.showIds(true);

    expect(storage.settings, const ViewSettings(folded: {TaskId('b')}, showIds: true));
    await controller.unfold(const TaskId('b'));
    expect(storage.settings, const ViewSettings(showIds: true));
  });

  test('choosing a view keeps the completed filter, and the other way round', () async {
    final storage = FakeStorage();
    final container = containerWith(storage);
    await container.read(viewSettingsControllerProvider.future);
    final controller = container.read(viewSettingsControllerProvider.notifier);

    await controller.showFactory(true);
    await controller.showCompleted(CompletedFilter.all);

    expect(storage.settings, const ViewSettings(completed: CompletedFilter.all, factory: true));
  });

  test('preferences that cannot be read give the default ones', () async {
    final storage = FakeStorage()
      ..settings = const ViewSettings(completed: CompletedFilter.none)
      ..failSettingsWith = Exception('unreadable');

    final settings = await containerWith(storage).read(viewSettingsControllerProvider.future);

    expect(settings, const ViewSettings());
  });

  test('a choice is in the state and stored', () async {
    final storage = FakeStorage();
    final container = containerWith(storage);
    await container.read(viewSettingsControllerProvider.future);

    await container
        .read(viewSettingsControllerProvider.notifier)
        .showCompleted(CompletedFilter.all);

    const chosen = ViewSettings(completed: CompletedFilter.all);
    expect(container.read(viewSettingsControllerProvider).value, chosen);
    expect(storage.settings, chosen);
  });
}
