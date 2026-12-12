# 0149. A link opens the linked task itself

- Status: Accepted; amends [0097](0097-the-list-has-a-factory-view-grouped-by-stage.md)
- Date: 2026-12-13

## Context

Following a link to a task (a short id in notes or a comment, or the `parent` field) took the list to wherever the task was: it switched views, widened the completed tasks, cleared the search or the label filter, unfolded a section, and opened a subtask inside its parent with the subtask highlighted. Two things were wrong with that. The view and its filters changed under the user, who had set them. And a task the list cannot show, such as one with no stage in the factory view ([0097](0097-the-list-has-a-factory-view-grouped-by-stage.md)), could not be opened at all: the link only said so in the footer.

A double click on a subtask already follows a better rule: the task is selected if the list shows it, and otherwise it opens alone in the detail with the list left as it is.

## Decision

1. **A link opens the task it names, itself.** If the list shows the task, its row is selected (a subtask folded under its parent unfolds as it is selected). Otherwise the task opens alone in the detail. The focus goes to the detail.
2. **Nothing else changes.** The view, the completed tasks shown, the search, the label filter, the factory view and the folds stay as they are. A link no longer asks for a reload.
3. **A task opened alone stays open** while the focus is on the detail, through reloads and rebuilds of the rows, whatever the list selects. When the focus goes to the list, the detail follows the selection again. If the task is deleted, the selection opens.
4. **`-` goes back through the same rule.** A place is the open task and its highlighted subtask, with no view. Going back to a task that no longer exists says so.
5. **Unchanged.** A task that is not loaded and was not found is not drawn as a link, so the server is never asked for it; a link to a task that has gone since still says `tui-link-gone`.

## Consequences

- A link works from every view, including the factory view and tasks with no stage.
- The three notices about what a link changed (the factory view hides the task, the search cleared, the label filter cleared) are gone, with their catalog keys.
- 0097's consequence that a task with no stage cannot be revealed by a link no longer holds.

## Alternatives considered

- **Keep revealing the task in the list**: it changes what the user set up, and cannot work for a task the view hides.
- **Open a subtask in its parent, highlighted**: it shows the parent, not the task the link names.
