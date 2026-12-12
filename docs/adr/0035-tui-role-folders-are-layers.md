# 0035. The TUI's role folders are layers

- Status: Accepted; amended by [0141](0141-what-the-tui-state-may-ask-the-system.md) §1 to §3
- Date: 2026-11-15

## Context

#471 put each module of the TUI in the folder of its role: `shared/` (the leaves), `components/` (the widgets with state of their own), `app/` (the state), `update/` (what a message does to the state), `view/` (drawing) and `runtime/` (the event loop, the worker and the threads that talk to the outside world), with only `mod.rs` and `app.rs` at the top. The architecture tests kept two rules: the state does not import the view, and `shared/` imports nothing from the rest of the TUI. Everything outside `view/` counted as "state", so the folders said nothing about who may call whom, and two cycles grew through `runtime/`:

- **State → runtime → state.** Eight modules of `app/` imported `Effect`, `Search`, `TaskChange`/`ChangeKind` or `Offline` from `runtime/`, which imports `App` back.
- **Update → runtime → update.** `update/` imported `Effect`, `Msg` and `delete_question` from `runtime/`, whose worker calls `update`.

The vocabulary those modules share (what the TUI asks of the server, what a message is, what the live stream announced) lived next to the code that runs it. One of them also brought the network into the state: `Undo::revert` in `app/undo.rs` made the HTTP calls through `Client`, so the state could talk to the server even though only the worker ever ran it.

## Decision

1. **The role folders are layers.** A module may import from its own folder and from the folders its row allows, and from nothing else in the TUI:

   | folder | may import |
   |---|---|
   | `shared/` | nothing |
   | `components/` | `shared` |
   | `app/` (and `app.rs`) | `shared`, `components` |
   | `update/` | `shared`, `components`, `app` |
   | `view/` | `shared`, `components`, `app` |
   | `runtime/` | everything but `view` |
   | `tui/mod.rs` | everything: it is the only one that draws |

   The runtime does not draw: the event loop gets the frame through `Io`, which `tui/mod.rs` implements with the view.
2. **Only the runtime talks to the outside world.** Outside `runtime/` and `tui/mod.rs`, no module names `crate::client`, `ureq`, `std::fs`, `std::process` or `std::net`.
3. **The shared vocabulary is a leaf.** `Effect` (with `Effect::writes`), `Undo`/`Field`, the data of a `Search`, `Msg`/`Read`/`read` and `TaskChange`/`ChangeKind`/`Offline` live in `shared/` (`effect.rs`, `undo.rs`, `msg.rs`, `live.rs`). Their behaviour lives where its layer allows it, as inherent `impl` blocks of the same type: the constructors that read `&App` (`Effect::set_done(app, …)` and the like, `Search::of`) in `app/`, and what calls the server (`Effect::run`, `Search::run`, reverting an `Undo`) in `runtime/effect.rs`. There is one `Effect` type, not one per layer. `delete_question`, which builds a `Confirm<Effect>` for the update handlers and the runtime, moves to `update/`.
4. **A test enforces it, not the compiler.** `tests/architecture/tui_layers.rs` reads every `use` and every `crate::tui::…` path of the TUI's modules, resolves `super::` from each file's module path, and checks the table and the names of point 2. It replaces the state → view check and the `shared/` check, which are rows of the table.

## Why a test

Rust's visibility cannot say this. `pub(in path)` makes an item visible to `path` *and everything under it*, so an item of `app/` that `update/` must see is visible to all of `crate::tui`, `view/` and `runtime/` included; there is no "visible to these siblings but not that one". Separate crates would make the compiler enforce the layers, but the TUI is one module of the `nudo` binary, its layers share the CLI's `client.rs`, `error.rs` and `fl!` catalog, and its tests reach into every layer; that split is not worth it for one module's folders. A text scan over the files, read as rustfmt lays them out (as the other architecture tests do), is enough to keep the direction, and its self-tests make sure it still catches a forbidden import.

## Alternatives

- **A parallel `Effect` per layer** (a request type in `app/` that the runtime maps to its own). Two enums to keep in step for every new effect, with nothing gained: the variants are plain data either way.
- **Leaving `Undo::revert` in `app/` and allowing `Client` there.** The state would keep a way to reach the network that nothing needs, and a later change could call it from a key handler.

## Consequences

- No cycle between role folders: `shared ← components ← app ← {update, view}`, and `runtime` over all but `view`.
- A new module is checked from the day it is added, by the folder it sits in; a new role folder needs a row in the test's table.
- `Search`'s fields are `pub(in crate::tui)`, since the blocks that build and run it live in other modules.
- The scan is textual: a path built by a macro, or an item reached through a re-export, is not seen. The TUI uses neither for its own modules. What a glob or an alias would hide is refused instead: outside `tui/mod.rs`, a `use` may not bring in `crate`, `crate::tui` or `std` whole (`use super::super::*;`, `use crate::tui as t;`, `use std as s;`). A `super::` inside an inline module that is not a test is resolved one level too high; outside `tui/mod.rs` the TUI has none.
