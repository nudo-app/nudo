# 0029. Labels belong to a project and have an RGB color

- Status: Accepted; amended by [0075](0075-pill-text-is-black-or-white-by-apca.md) and [0144](0144-labels-are-renamed-recoloured-and-deleted-by-id.md) (§6)
- Date: 2026-11-10

## Context

Tasks need labels, like the labels of Forgejo or GitHub issues (#349): any number per task, each a pill with a color, managed from the TUI, the CLI and the API so an agent can use them. Labels are also meant as the base for syncing issues from Forgejo, GitHub or Bitbucket later, where a remote label maps to a nudo label. A remote label belongs to a repo, a nudo project maps to a repo, and a remote label's color is any RGB value.

## Decision

1. **A label belongs to a project.** Table `labels(id, project_id, name, color, description, created_at, updated_at)` (`V3__labels.sql`), with names unique per `(project_id, name COLLATE NOCASE)`. The same name in two projects is two labels, each with its own color, which mirrors two repos. Global views can still show and group labels by name.
2. **Tasks name labels; nothing else creates them.** `NewTask.labels` and `TaskPatch.add_labels`/`remove_labels` are names in the task's project. A name with no label there creates one. Adding a label the task has, or removing one it doesn't have, changes nothing. Removing a name with no label in the project is `not_found`, so a typo shows. A label change is part of the task's write, so it is one `TaskUpdated` event with the labels already in the task. `GET /labels?project=<id>` lists a project's labels, by name, with their open tasks.
3. **Names are as free as possible**, so remote names sync as they are (`type/bug`, `priority: high`, `scope::x`): trimmed, not empty, at most 255 characters, no control characters (the rule of a title, [0028](0028-control-characters-refused-in-text-and-escaped-on-output.md)). A name keeps the spelling it was created with. `COLLATE NOCASE` folds ASCII only, so `Ä` and `ä` are two labels.
4. **The color is any RGB.** It is stored as `0xRRGGBB` in an `INTEGER` and sent on the wire as six lowercase hex digits (`"d93f0b"`), the form Forgejo and GitHub use; parsing also takes `#` and uppercase. The text color is never stored: `nudo_core::color::text_color` picks black or white, whichever has the higher WCAG contrast, so a synced color gets one too. Either reaches at least 4.58:1 on any color.
5. **A label created in nudo takes its color from a palette** of 12 (`nudo_core::color::PALETTE`): the first one no label of the project has, or else the one fewest have, in palette order on a tie. The server assigns it, as the single writer, so two clients never race for a color.
6. **A label with no tasks stays**, so its color stays taken. Renaming, recoloring, describing and deleting labels are later work; `description` exists for the sync and is empty until then.
7. **A moved task keeps its labels by name.** When a task moves to another project, it and its subtasks get the destination's label of the same name, ignoring ASCII case, or a new one created there with the same color and description. The labels of the source project stay. A patch that moves a task and changes its labels applies the label names in the destination project.
8. **Subtasks can have labels**, from the same table.

## Consequences

- Every task on the wire and in `--json` has a `labels` array, `[]` when it has none. A task from an older server has none, and deserializes with `[]` (`#[serde(default)]`). Older clients ignore the field.
- Reading tasks costs one more query per listing, never one per task: the labels of all listed tasks come in one statement over `json_each` (a store test counts 2 statements for 1,000 tasks).
- Deleting a project deletes its labels; the purge and project deletion remove `task_labels` rows through the cascade.
- A later migration can add links to remote labels (`label_links(label_id, source, remote_id)`) without changing this design.
- The TUI needs a 256-color fallback for terminals without truecolor, which may map two close colors to one; the name is always shown, so that is acceptable.

## Alternatives considered

- **Global labels, one set per database.** One `bug` label everywhere and no question of which project a label belongs to, but it can't mirror two repos whose labels share a name with different colors.
- **Plain strings on the task.** No table, but the color has to be stored once per label and stay stable.
- **A palette index instead of RGB.** Each client could adapt the palette, but a synced label's color is arbitrary.
- **Refusing commas or limiting names to 32 characters**, to allow `--label a,b` in the CLI. It would refuse remote names as they are; `-l` is repeatable instead.
- **Dropping a moved task's labels**, or moving the label rows with it. The first loses data; the second would take a label away from the tasks that stay.
