# 0096. The detail shows the comments oldest first, the newest at the end

- Status: Accepted; amends [0077](0077-a-highlighted-comment-has-a-faint-background.md) (point 8) and [0030](0030-task-comments.md)
- Date: 2026-12-08

## Context

[0077](0077-a-highlighted-comment-has-a-faint-background.md) (point 8) made the TUI show a task's comments newest first, reversing the wire order, while `nudo show` and `nudo comment ls` print them oldest first. Read as a thread, the latest comment belongs at the end, and the two views of the same data should agree.

## Decision

1. **Wire order.** The detail shows the comments as the API returns them, oldest first, the newest at the end, like `nudo comment ls`.
2. **The arrows follow it.** `↓` and `↑` walk the comments top to bottom in that order: `↓` from the tab's button goes to the oldest.
3. **A comment added in this session** is highlighted and brought into sight: it comes in from below with the minimum scroll, or from its first line when it is taller than the screen.
4. **One arriving from outside** appears at the end without moving what is being read. `CommentAnchor` stays, for what changes above the comment at the top of the screen (a comment deleted or edited from another client, the notes growing or shrinking).
5. **The `+ comment` buttons** (points 9 and 10 of 0077) do not change: the closing one now sits right below the newest comment and stays hidden while the tab's one is in view.

## Consequences

- Removing the two `.rev()` calls, in the view and in the arrows, is the whole code change.
- Opening a task scrolled to the end, or following new comments like a chat, is out of scope.
- The CLI, the API and the Flutter app are unchanged.
