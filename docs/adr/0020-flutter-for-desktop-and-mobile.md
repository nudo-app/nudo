# 0020. Flutter for desktop and mobile

- Status: Accepted; supersedes [0003](0003-tauri-for-the-apps.md); amended by [0067](0067-the-dart-wire-types-are-generated-from-nudo-core.md)
- Date: 2026-11-02

## Context

The apps were to be built with Tauri ([0003](0003-tauri-for-the-apps.md)), and the mobile apps will need push notifications ([0013](0013-push-notifications-through-own-gateway.md)).

## Decision

**Flutter for desktop and mobile, from a single codebase. Tauri is definitively discarded.** This replaces what was decided about Tauri on 2026-10-19.

- **Why:** the mobile app is the most important one, so the technology is chosen for it. Tauri uses a WebView on mobile and has no official remote push plugin, which notifications need. With Flutter, the apps share code and no third technology is needed just for the desktop. I also have a lot of experience with Flutter.
- **Design:** its own, in the style of Superlist, without trying to imitate system controls. Flutter draws its own widgets and Cupertino does not include Liquid Glass.
- **Open:** how the `nudo_core::api` types reach Dart. The preferred option is to generate them from Rust so they are not maintained by hand.

## Consequences

- The apps connect to `nudod` with a Dart HTTP/SSE client.
- The PWA is discarded because it reused Tauri's web UI.
- Not implemented as of 2026-11-09.

## Alternatives considered

- Tauri for desktop and mobile ([0003](0003-tauri-for-the-apps.md)), including the PWA.
