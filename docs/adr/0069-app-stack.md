# 0069. The stack of the Flutter app

- Status: Accepted; builds on [0020](0020-flutter-for-desktop-and-mobile.md)
- Date: 2026-11-28

## Context

[0020](0020-flutter-for-desktop-and-mobile.md) chose Flutter for the apps, and phase 2 of the plan starts with a single-user mobile app for iOS and Android. Before any screen exists, the project needs its libraries, its layers, its layout in the repo and its CI. The stack follows one the maintainer already knows from other Flutter work, minus what does not apply here (Firebase, tracking, envied, dio_smart_retry and flavors).

## Decision

The app lives in `app/` (`flutter create --org sh --project-name nudo --platforms ios,android`; bundle id and Android `applicationId` `sh.nudo`). `app/packages/nudo_api/` is a pure Dart package, without Flutter, linked with `path:`, that holds the wire types ([0067](0067-the-dart-wire-types-are-generated-from-nudo-core.md)), the typed client and the SSE stream. Everything Flutter is under `app/`.

| Piece | Decision |
|---|---|
| State and DI | Riverpod 3 + riverpod_generator |
| Navigation | auto_route 11, with the router as a provider; an `appStartupProvider` will send to pairing or to the home page depending on whether there is a token |
| Models | freezed + json_serializable |
| HTTP | Dio 5 + Retrofit 4 in `nudo_api`; `native_dio_adapter` in the app, because it pulls Flutter plugins that a pure Dart package cannot depend on |
| Storage | flutter_secure_storage for the token, shared_preferences for the rest |
| Texts | slang with JSON ([0021](0021-languages-fluent-slang-none-in-nudod.md)) |
| Layers | `presentation` / `domain` / `services` / `infrastructure` under `app/lib/` |
| Tests | mocktail + patrol_finders for widget tests; patrol integration tests are out of phase 2 |
| Generated code | committed (`*.g.dart`, `*.freezed.dart`, `*.gr.dart`) and checked in CI |

Toolchain:

- **Flutter 3.50.1** (Dart 3.14), pinned in `app/flutter_version.txt` without a version manager. `environment: sdk: ^3.14.0` in both `pubspec.yaml`.
- **Lints:** `flutter_lints` in the app and `lints/recommended` in the package, `formatter: page_width: 100` in both, `invalid_annotation_target: ignore`, and generated files excluded from analysis.
- **iOS uses Swift Package Manager** (on by default in Flutter 3.50, `enable-swift-package-manager`), not CocoaPods: there is no `Podfile` and no CocoaPods step in any instruction. Known risk: a plugin without SPM support would need CocoaPods or a replacement, so every plugin added later is checked for SPM support first. The plugins chosen here (flutter_secure_storage, shared_preferences, native_dio_adapter through cupertino_http) are to be confirmed on the first iOS build, which this change does not do.
- **Android** keeps the Android Gradle Plugin (9.3.1) and Gradle (9.5.0) that the Flutter 3.50.1 template generates. Flutter supports AGP up to 9.4. They are not bumped here.

CI (`.forgejo/workflows/ci.yml`) runs by changes:

- A `changes` job decides. `rust` (the former `check`) runs unless every changed file is under `app/`; the generated wire types and their fixtures under `app/packages/nudo_api/` count as Rust, because a Rust test compares them with `nudo_core`. `flutter` runs if `app/` or `ci.yml` changes. Pushes to `arch` and manual runs run both.
- The `flutter` job installs the pinned Flutter by cloning its tag (the Linux tarball is x86_64 only and the runners may be aarch64) and checks the commit against a hash written in the workflow, so a moved tag fails; the SDK is cached by version and architecture. It checks formatting, that regenerating the code changes nothing, `analyze --fatal-infos` and the tests of the app and of the package. It builds no iOS or Android binary.
- `check` is the gate: it always runs, fails if `changes`, `rust` or `flutter` failed or were cancelled and accepts skipped. The branch protection of `main` ("ci / check", "ci / deny") does not change.

## Consequences

- A pull request that only touches `app/` does not build or test Rust, and one that touches no `app/` file does not run Flutter. Both run when `ci.yml` changes.
- Bumping Flutter means changing `app/flutter_version.txt` and `FLUTTER_COMMIT` in the workflow together.
- Generated code in the diff is noisy but reviewable, and the app builds without running generators.
- The Dart wire types, the client, pairing and the views are separate changes on top of this skeleton.

## Alternatives considered

- **go_router and `package:http`.** Simpler, but they are not what the maintainer knows; auto_route and Dio + Retrofit are.
- **CocoaPods.** The plugin ecosystem is wider, but it needs Ruby tooling that is not installed and Flutter is moving away from it.
- **fvm or the Flutter tarball in CI.** One more tool, and no tarball for aarch64.
- **Generated code outside git.** Every checkout and every CI job would have to run build_runner before analysis.
