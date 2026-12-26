# Create your own software factory with AI agents on top of nudo

This page is for people who use coding agents (any that can run shell commands and load skills) and want them to groom and implement their nudo tasks.

A software factory can be simple or extremely complex, and no two teams build it the same way. That is why nudo does not commit to automating software factories: it is the state machine for them. It keeps each task's stage, its comments and its questions, and tells you and your agents who has the task now. What happens inside each stage is up to your skills. The only skill nudo bundles is `nudo`, which teaches an agent the CLI (see [The nudo skill](#the-nudo-skill)). The two skills below are examples to adapt, not something nudo ships; change the steps to fit your agent, your forge and your habits.

## The nudo skill

The nudo skill teaches an agent to manage your tasks through the CLI ("add a task: ...", "what's pending here?"). The `nudo` binary carries it and writes it to its data folder every time it runs, so it is always the version of your binary. `nudo skill path` prints where it is; link that folder once into your agent's skills. For Claude Code on macOS and Linux:

```sh
ln -s "$(nudo skill path)" ~/.claude/skills/nudo
```

On Windows, a junction (no admin rights needed):

```powershell
New-Item -ItemType Junction -Path "$HOME\.claude\skills\nudo" -Target (nudo skill path)
```

After you update nudo, its first run leaves the new skill there and the link is up to date by itself. `nudo uninstall` removes the link at `~/.claude/skills/nudo`; remove any other link yourself.

As an alternative, [`npx skills`](https://github.com/vercel-labs/skills) installs it from this repository into every agent it detects (add `-a claude-code` for just one):

```sh
npx skills add nudo-app/nudo --skill nudo -g
```

This follows `main`, not your installed version; for the skill that matches your nudo, use `nudo skill path`.

To work on the skill itself, link the checkout instead: `ln -s "$PWD/skills/nudo" ~/.claude/skills/nudo` ([`skills/nudo/SKILL.md`](../skills/nudo/SKILL.md) is a copy of `crates/nudo-cli/skill/SKILL.md`; a test keeps them equal).

Any agent can follow the same rules: use `nudo ... --json` from the project directory and never touch the database directly.

## What nudo gives you

- **The `open` stage is your green light.** In the TUI, `o` hands a task over to agents (it sets the `open` stage) or takes it back; see [Moving, done and handing over](tui.md#moving-done-and-handing-over). Agents never set or clear `open` themselves.
- **Stages.** `open` and `needs-input` exist in every project and cannot be removed. `nudo stage init` appends `planning`, `ready`, `in-progress` and `on-review` to a project that has only the mandatory stages, and `nudo stage add` adds your own. See [docs/cli.md](cli.md) and the Factory tab of the dashboard in [docs/tui.md](tui.md#dashboard).
- **Questions.** An agent that cannot go on asks with `nudo comment add <id> --question --option "…" -- "…"`. That moves the task to `needs-input` and you answer it from the TUI.
- **Back to `open` when answered.** The reply that closes the last open question sends the task back to `open`, so `nudo ls --stage needs-input` lists only what still waits for you.
- **`nudo watch --comments`.** It prints one line per new comment, so an agent can wait for your answer instead of polling. Hide the agent's own comments with `--not-author "<its author>"`, and follow only some tasks with `--task <id>`. With `--json` each line has a `cursor`, and `--since <cursor>` starts after that event, so an agent that restarts loses nothing; when the server cannot resume from it, or the projects you reach changed since, `nudo watch` prints `resync` and the agent lists the comments again.
- **Authors.** `nudo comment add --author "…"` signs a comment, so you can tell which agent wrote what.

## Suggested simple flow

This is one example, not a rule. Stages are yours to define, and a real factory is often bigger: you could add a stage where an agent reads your app's crash reports and triages them into tasks, or build a hybrid factory in which a person approves every pull request before it merges, as many companies and teams require (see [Adapting it](#adapting-it)).

| Stage | Who sets it | What acts on it |
| --- | --- | --- |
| `open` | You (`o` in the TUI) | The grooming skill picks it up. |
| `planning` | The grooming skill | It reads the code and writes a plan. |
| `needs-input` | A question (`--question`) | You answer; the task goes back to `open`. |
| `ready` | The grooming skill | You can read the plan; the factory skill picks it up. |
| `in-progress` | The factory skill | It implements the plan on a branch. |
| `on-review` | The factory skill | A pull request is open and gets reviewed. |
| done | The factory skill (`nudo done`) | Once the change is merged. |

A task with an open question cannot take another stage, so the skills below ask first and never move it by hand while a question waits.

## A grooming skill

Grooming is a separate skill from the factory one on purpose. It does not complete the whole process: it only leaves each task ready to implement, with a plan and its questions answered. That gives you a chance to read the agents' outcome, correct the plan or reject the task before any code is written.

It triggers when you say "groom my open tasks" (or any phrase you choose) and works on the tasks in `open`:

1. `nudo ls --stage open --json` lists them.
2. For each one: `nudo edit <id> --stage planning`, then read the task with `nudo show <id> --json` (notes, comments and subtasks) and the code it touches.
3. Write the plan as a comment with `nudo comment add <id> --json -- "## Implementation plan …"`.
4. If something needs your decision, ask it instead of guessing: `nudo comment add <id> --question --option "A" --option "B" -- "Which one?"`. The task goes to `needs-input` by itself. Otherwise, `nudo edit <id> --stage ready`.
5. When it asked something, wait for the answers with `nudo watch --comments --not-author "<its author>" --task <id>` and groom the task again when you reply, since it will be back in `open`.

A skeleton:

````markdown
---
name: grooming
description: Groom the nudo tasks in the `open` stage into plans ready to implement. Use when the user asks to groom, refine or plan their open tasks.
---

# Grooming

Work only on tasks the user has handed over: those in the `open` stage. Never set or clear `open` yourself, and do not change the project's stages.

Sign every comment with `--author "<your model name>"`.

## Steps

1. List the tasks: `nudo ls --stage open --json`. Stop if there are none.
2. For each task:
   1. Move it to planning: `nudo edit <id> --stage planning`.
   2. Read it: `nudo show <id> --json`, including its comments and answered questions.
   3. Read the code it touches. Do not edit any file.
   4. Write the plan as a comment: `nudo comment add <id> --json --author "<author>" -- "<plan in Markdown>"`.
      The plan names the files to change, the steps, the tests and what is out of scope.
   5. If a decision is the user's, ask it with options, one question at a time:
      `nudo comment add <id> --question --option "<A>" --option "<B>" --author "<author>" -- "<question>"`.
      The task moves to `needs-input` by itself. Do not move it yourself.
   6. If there is nothing to ask, move it on: `nudo edit <id> --stage ready`.
3. If you asked anything, wait for the answers:
   `nudo watch --comments --not-author "<author>"`. Each line reads `comment on <short id> by <author>: <first line>`
   (`--json` prints the whole event). When an
   answer arrives, the task is back in `open`: groom it again from step 2.
4. Finish with a short summary: which tasks are `ready` and which wait for an answer.
````

## A factory skill

The factory skill invokes the grooming skill instead of repeating its instructions, then picks up where grooming stopped: the tasks in `ready`, which it implements and ships.

It triggers when you say "implement the ready tasks" and works on the tasks in `ready`. It does not depend on a forge: replace the git and pull request commands with yours.

1. `nudo ls --stage ready --json` lists them; a task that depends on another unfinished one waits (`--unblocked` leaves those out).
2. For each one: `nudo edit <id> --stage in-progress`, create a branch and implement the plan from its comment, with tests.
3. Open a pull request, link it to the task with `nudo remote add <id> <url>` and move it with `nudo edit <id> --stage on-review`.
4. Have the change reviewed, by yourself or by another agent with a fresh context, and fix what it finds until nothing is left.
5. After the merge, `nudo done <id>`.

If it cannot go on, it asks like the grooming skill does and stops on that task.

A skeleton:

````markdown
---
name: factory
description: Implement the nudo tasks in the `ready` stage, open a pull request for each and finish them once merged. Use when the user asks to implement, build or ship their ready tasks.
---

# Factory

Work only on tasks in the `ready` stage, whose plan is in a comment. Do not set or clear `open`, and do not
change the project's stages.

Sign every comment with `--author "<your model name>"`.

## Steps

1. If there are tasks in `open`, run the `grooming` skill on them first; do not copy its steps here. When it finishes, continue with what it left in `ready`.
2. List the tasks: `nudo ls --stage ready --unblocked --json`. Stop if there are none.
3. For each task:
   1. `nudo show <id> --json` and read the plan comment. If there is no plan, skip the task.
   2. `nudo edit <id> --stage in-progress`.
   3. Create a branch from the main branch and implement the plan, with tests. Run the project's checks.
   4. Push it and open a pull request whose body says what it does and how it was tested.
   5. `nudo remote add <id> <pull request url>`, then `nudo edit <id> --stage on-review`.
   6. Have the change reviewed (a second agent with no memory of the work, or the user). Fix every finding
      on the same branch and ask again until the review has none.
   7. Merge only if the user has told you to. After it is merged: `nudo done <id>`.
4. If a step needs a decision from the user, do not guess:
   `nudo comment add <id> --question --option "<A>" --option "<B>" --author "<author>" -- "<question>"`.
   Then go on with the next task.
5. Finish with a short summary: what is merged, what waits for review and what waits for an answer.
````

## Adapting it

- **More stages.** Add the ones your process needs, for example `nudo stage add to-merge --after on-review` for changes that passed review and wait for you to merge them; then make the factory skill stop there. `nudo stage ls` shows the result.
- **A human gate.** Keep it as the `open` stage you already control, or add a label of your own that the skill must find before it starts a task. For a hybrid factory, stop the agents at `on-review` and merge the pull requests yourself, or add a stage such as `to-merge` where only you approve.
- **Other sources of work.** A stage and a skill of your own can feed the factory, for example one that reads crash reports and creates a task per cause.
- **Reviewers.** One reviewer or several, the same agent or another: the skill only has to say when a change counts as reviewed.
- **Where agents run.** Run `nudo watch --comments` in the agent's background so it reacts to your answers; nothing in nudo depends on which agent or terminal you use.
- **Rules.** Whatever the skills do, agents go through the `nudo` CLI and never write to the database directly.
