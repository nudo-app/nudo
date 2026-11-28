# nudo app

Flutter app (iOS and Android) of nudo, a client of `nudod`. Stack and decisions: [ADR 0069](../docs/adr/0069-app-stack.md). Wire types: [ADR 0067](../docs/adr/0067-the-dart-wire-types-are-generated-from-nudo-core.md).

- `lib/`: `presentation/` (pages, router), `domain/providers/`, `services/`, `infrastructure/`.
- `packages/nudo_api/`: pure Dart package (wire types, client, SSE).

## Setup

Flutter is pinned in `flutter_version.txt` (no version manager): install that version, then `flutter pub get` here and in `packages/nudo_api`. iOS uses Swift Package Manager, so CocoaPods is not needed.

## Commands

Run them in `app/` and, with `dart` instead of `flutter`, in `app/packages/nudo_api/`:

```sh
dart run build_runner build --delete-conflicting-outputs   # generated code is committed
dart run slang                                              # translations (app/ only), committed too
dart format .
flutter analyze --fatal-infos
flutter test
```

CI runs the same (see `.forgejo/workflows/ci.yml`); it builds no iOS or Android binary.
