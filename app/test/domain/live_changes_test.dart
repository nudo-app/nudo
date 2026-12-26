import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/live_changes.dart';
import 'package:nudo_api/nudo_api.dart';

LiveTaskChanged _change(String id) =>
    LiveTaskChanged(id: TaskId(id), projectId: const ProjectId('p1'), kind: ChangeKind.updated);

void main() {
  test('a change waits for the load of its generation', () {
    final changes = LiveChanges()..queue(_change('a'), shownBy: 2);

    expect(changes.takeShown(1), isEmpty);
    expect(changes.takeShown(2).map((change) => change.id), [const TaskId('a')]);
    expect(changes.takeShown(3), isEmpty);
  });

  test('a later load takes all it shows, in order, and leaves the rest', () {
    final changes = LiveChanges()
      ..queue(_change('a'), shownBy: 2)
      ..queue(_change('b'), shownBy: 3)
      ..queue(_change('c'), shownBy: 5);

    expect(changes.takeShown(4).map((change) => change.id), [const TaskId('a'), const TaskId('b')]);
    expect(changes.takeShown(5).map((change) => change.id), [const TaskId('c')]);
  });

  test('changes of a task alike for the same load are one', () {
    final changes = LiveChanges()
      ..queue(_change('a'), shownBy: 2)
      ..queue(_change('a'), shownBy: 2)
      ..queue(_change('a'), shownBy: 3);

    expect(changes.takeShown(2), hasLength(1));
    expect(changes.takeShown(3), hasLength(1));
  });
}
