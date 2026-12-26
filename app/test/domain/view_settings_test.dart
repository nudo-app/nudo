import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/services/storage.dart';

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
