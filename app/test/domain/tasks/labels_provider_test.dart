import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/tasks/labels_provider.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../../support/fakes.dart';

LabelSummary aLabel(String name, int open) => LabelSummary(
  id: LabelId('l-$name'),
  projectId: const ProjectId('p1'),
  name: name,
  color: 'd93f0b',
  openTasks: open,
);

void main() {
  test('labels are most used first and, on a tie, by name', () {
    final sorted = sortLabels([
      aLabel('bug', 2),
      aLabel('urgent', 5),
      aLabel('Alpha', 2),
      aLabel('zeta', 0),
      aLabel('beta', 2),
    ]);
    expect([for (final l in sorted) l.name], ['urgent', 'Alpha', 'beta', 'bug', 'zeta']);
  });

  test('the provider asks for the project and orders what it gets', () async {
    final api = MockNudoApi();
    when(() => api.labels(const ProjectId('p1')))
        .thenAnswer((_) async => [aLabel('b', 1), aLabel('a', 1), aLabel('c', 9)]);
    final container = ProviderContainer(
      overrides: [nudoClientProvider.overrideWithValue(FakeClient(api))],
    );
    addTearDown(container.dispose);

    final labels = await container.read(projectLabelsProvider(const ProjectId('p1')).future);

    expect([for (final l in labels) l.name], ['c', 'a', 'b']);
  });
}
