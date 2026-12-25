# 0141. What the TUI's state may ask the system

- Status: Accepted; amends [0035](0035-tui-role-folders-are-layers.md) §2; amended by [2026-12-25-the-tui-asks-before-opening-a-file-that-can-run](2026-12-25-the-tui-asks-before-opening-a-file-that-can-run.md) (§3)
- Date: 2026-12-12

## Context

[0035](0035-tui-role-folders-are-layers.md) §2 says that only `runtime/` talks to the outside world, and lists what that is: `crate::client`, `ureq`, `std::fs`, `std::process` and `std::net`. The list left out two things the TUI did from outside `runtime/`:

- It read the environment (`std::env`) and asked the terminal for its colours (`terminal_colorsaurus`) from `shared/theme.rs`, a leaf of the layers.
- It asked the disk about a path with methods (`canonicalize`, `exists`, `metadata`…) that need no `std::fs` path in the source, so the scanner did not see them: `App::resolve_local_paths` (0080 (pruned) §5) calls `canonicalize` from `app/`.

So the rule said something the layer test could not hold to.

## Decision

1. **`std::env` and `terminal_colorsaurus` are the outside world.** Asking the terminal for its colours and reading `COLORTERM` moved from `shared/theme.rs` to `runtime/terminal_colours.rs`; `TerminalAnswer` is data and stays in `shared/`.
2. **The methods that ask the disk about a path are too:** `canonicalize`, `exists`, `try_exists`, `metadata`, `symlink_metadata`, `is_file`, `is_dir`, `is_symlink`, `read_dir` and `read_link`. The layer test looks for them as `.name(` outside `runtime/` and the root.
3. **Written exception:** `App::resolve_local_paths` (`app/local_paths.rs`) keeps looking up the local paths of notes on the main thread (amends 0080 §5, which says drawing never touches the disk; that still holds). It caches each project and path pair, and a reload forgets them. On a local disk it costs microseconds. The layer test names the file as `DISK_EXCEPTIONS`.
4. **Limit:** what `nudo_core` does inside (`expand_tilde` reads `HOME`) is not seen by the scanner, which reads the TUI's own source.

## Discarded alternatives

- **A runtime thread of its own for the paths.** It adds asynchrony and a `BgMsg`, and the links would flicker on each reload unless the old answers were kept. The worker does not fit either: it is one line from its budget, and a hung mount would block the writes.
- **Leaving them alone.** The rule would say something false that the test cannot see.

## Consequences

- A new use of the environment, the terminal or a disk method in `shared/`, `components/`, `app/`, `update/` or `view/` fails the layer test.
- One file outside `runtime/` is allowed to ask the disk, by name; adding another takes a new ADR.
