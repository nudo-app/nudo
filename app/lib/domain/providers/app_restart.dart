import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'app_restart.g.dart';

/// Counts the times the app has been asked to start again from new providers, which
/// `AppRoot` does: nothing of what these hold survives.
@Riverpod(keepAlive: true)
class AppRestart extends _$AppRestart {
  @override
  int build() => 0;

  void ask() => state++;
}
