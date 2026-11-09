# Rust libraries for desktop apps

Comparison as of 2026-11-05. No single one is best for everything; it depends on the kind of app.

## Summary

| Library | How the UI is built | Maturity | Good fit for |
|---|---|---|---|
| **Tauri** | HTML/CSS/JS in the system webview; the logic, in Rust | The most mature and widely used; 2.x stable | Most "regular" apps (forms, lists, settings), especially if you know web development |
| **Slint** | Its own declarative UI language (`.slint`) plus Rust | 1.x stable, a company behind it and good cross-platform support | Native UI with a stable API |
| **GPUI / gpui-kit** | Pure Rust, on the GPU | 0.x, changes a lot, but there are real apps built with it | Developer-tool-style apps, with lots of text or data, that need to be fast |
| **Iced** | Pure Rust, Elm style | 0.x; System76 uses it in the COSMIC desktop | Mid-sized native apps; easier to understand than GPUI |
| **egui** | Pure Rust, immediate mode | Widely used and stable in practice | Internal tools, debuggers, editors; the result looks more like a tool than a product |
| **Dioxus** | React-style components, in Rust | 0.x; on desktop it uses a webview | If you like React and want everything in Rust |
| **Qt (via cxx-qt)** | QML plus Rust through a bridge to C++ | Qt is the most mature, but the Rust bridge adds work | Only if you already know Qt or need something only Qt has |

## Recommendation

- **Default: Tauri.** It is the most mature, has the largest ecosystem and also lets you ship to web and mobile. In exchange, the UI is not native and the frontend is written in JS or TS.
- **UI in Rust, without a webview:**
  - **Slint**, if you want stability. Licensed GPLv3, free with attribution, or commercial.
  - **gpui-kit**, if you need performance and powerful components and accept that the API will change.
  - **Iced**, as a middle ground.

## Notes on Qt

Qt is C++, not Rust. From Rust it is used through **cxx-qt** (by KDAB): the UI goes in QML, the build depends on having Qt installed, and you have to manage the boundary between Rust and C++. LGPL or commercial license.

## gpui-kit in detail

Made by Longbridge (https://gpui-kit.com, https://github.com/longbridge/gpui-kit) on top of GPUI, Zed's framework. Real apps built with it: Zed (GPUI directly), Longbridge Pro and Herdr.

**Pros**

- **The foundation is proven in real use.** GPUI is what Zed uses daily on macOS, Linux and Windows.
- **It is an active project.** Created in June 2024, it has about 19,000 stars and daily commits.
- **A lot comes included.** More than 75 components: code editor (rope + Tree-sitter), DataTable virtualized by rows and columns, VirtualList, Dock, charts and TextView (Markdown and HTML).
- **It has real accessibility.** On desktop it uses AccessKit, so native screen readers see roles, names and states.
- **The documentation is good.** Guides that point out the limitations of each piece, API on docs.rs, a gallery and `llms-full.txt`.
- **Binaries are native and small.** They do not bundle Chromium, use Metal on macOS and start fast.

**Cons**

- **It is still at 0.x and moves very fast.** Five weeks passed between 0.7.0 and 0.9.0; expect every upgrade to force code changes.
- **GPUI has no stable releases of its own.** gpui-kit depends on `gpui-pre`, a copy of GPUI taken from a Zed commit and pinned to an exact version (`=0.3.11`). GPUI cannot be upgraded separately, and Zed changes GPUI according to what its editor needs.
- **Some pieces are experimental.** The WebView (Wry) does not work on native Wayland (it does with X11 or XWayland). The `gpui-fast` backend and iOS support are experimental too.
- **Linux and Windows lag somewhat behind macOS.** IME, clipboard and drag and drop have to be tested on each platform.
- **The ecosystem is small.** Few people have GPUI experience, the model of entities, contexts and elements has a learning curve, and there is no visual designer.
- **There are about 150 open issues.**

**Recommendation:** it is a reasonable bet for apps that are mostly macOS, with lots of text or data, and that need to be native and fast. Pin the version and upgrade on purpose, when you decide.

**Web (WASM):** according to its own documentation, it is meant for showcasing components, not as a mature way to distribute an app. Everything is painted on a single canvas (WebGPU or WebGL2), with a single window, fonts bundled in the `.wasm`, no semantics for screen readers and no SEO.
