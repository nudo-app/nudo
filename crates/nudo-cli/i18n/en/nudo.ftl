# User-visible text of `nudo`. English is the fallback language: a message missing
# from another language shows in English. Ids are prefixed by area (`cli-`, `tui-`).
# Messages are grouped by area under `##` headings; add new ones to their area.
#
# Every message has a `#` comment saying where it appears and what each `$variable` is
# (the test `every_english_message_says_where_it_appears` checks it). A line `# Fits: N cells.`
# is a width every language keeps, in terminal cells (the test
# `every_language_fits_the_cells_its_english_comment_gives` checks it). The widths come from:
# - detail labels (`tui-field-*`): `LABEL_WIDTH` is 9 (`view/detail.rs`), and a label must be
#   narrower, so 8 cells;
# - dashboard tabs (`tui-dashboard-tab-*`): each tab takes its name and `TAB_PAD` (4) columns
#   (`view/dashboard.rs`), and the five tabs share one row of an 80-column terminal, so 11 cells;
# - Stats cards (`tui-stats-card-*`): a card is at least `CARD_MIN` (14) columns wide
#   (`view/dashboard/stats.rs`) and its title sits in the top border with a space on each side,
#   so 10 cells;
# - date buttons (`tui-add-date-*`): a button is ` @word ` and must fit a row of the footer
#   at the narrowest width the tests draw (20 columns, 19 after the margin; `place` in
#   `view/footer_chips.rs`), so 15 cells for the word;
# - footer hints (`tui-hint-*`, `tui-dashboard-hint-*`): a hint takes its key, a space, its label
#   and 3 more columns (`cells` in `view/hints.rs`) of a 19-column row, so 16 less the key's
#   cells; the sidebar search's faint word (`tui-hint-search-projects`) must fit the 30 columns
#   inside the sidebar after the `/`, so 28 cells.

## Shared

# Display name of the inbox project. Its stored name stays `Inbox`.
inbox-name = Inbox

## CLI: task output

# Shown by `nudo ls`, `nudo search` and the standup when there are no tasks to list.
cli-no-tasks = No tasks.
# Due date in a task line: the task is overdue; `$date` is its due date (`2026-10-07`).
cli-due-overdue = overdue { $date }
# Due date in a task line.
cli-due-today = today
# Due date in a task line.
cli-due-tomorrow = tomorrow
# Due date with a time in a task line or in the detail: the day, then `HH:MM`.
# `$due` is the day (`2026-10-07`, `today`, `overdue 2026-10-07`) and `$time` the time,
# `HH:MM`.
cli-due-with-time = { $due } { $time }
# Labels in the task detail, shown aligned in a column before their value.
# Label in the task detail: the task's full id.
cli-detail-id = id
# Label in the task detail: the project the task belongs to.
cli-detail-project = project
# Label in the task detail: the task's due date.
cli-detail-due = due
# Label in the task detail: when the task was completed.
cli-detail-done = done
# Label in the task detail: the task's stage.
cli-detail-stage = stage
# `nudo rm`: `$id` is the deleted task's short id and `$title` its title.
cli-deleted = Deleted { $id } { $title }
# Heading of the comments at the end of `nudo show`.
cli-comments-heading = Comments
# Shown by `nudo comment ls` when the task has no comments.
cli-no-comments = No comments.
# Shown by `nudo notes history` when no change has replaced the notes yet.
cli-no-notes-history = No earlier versions of the notes.
# The size of a version of the notes in `nudo notes history`.
# `$count` is the number of characters of that version.
cli-notes-chars = { $count ->
        [one] 1 character
       *[other] { $count } characters
    }
# `nudo notes history` and `nudo notes restore`: `$task` is what the user typed, `$seq` the
# version number.
cli-notes-no-version = task { $task } has no version { $seq } of its notes
# `nudo notes restore`: `$seq` is the version put back.
cli-notes-restored = Restored the notes of version { $seq }; the notes it replaced are a version too
# Hint after `nudo notes restore` failed because the notes changed meanwhile. Names commands
# the user can type; keep `nudo notes history <task>` as it is.
cli-hint-notes-restore-changed = the notes changed while they were being restored: look at `nudo notes history <task>` and retry
# Error of `nudo notes history` and `nudo notes restore`: `$version` is the version text the
# user typed. `3` and `v3` are examples of what to type, so they stay.
cli-invalid-notes-version = invalid version '{ $version }': use its number, as in `3` or `v3`
# `nudo comment add`: `$id` is the new comment's short id; `$task` and `$title` are
# the task's short id and title.
cli-commented = Added comment { $id } to { $task } { $title }
# `nudo comment rm`: `$id` is the comment as the user named it.
cli-comment-deleted = Deleted comment { $id }
# `nudo comment edit`: `$id` is the comment's short id.
cli-comment-edited = Edited comment { $id }
# Under a reply's header in `nudo comment ls` and `nudo show`: the comment it answers.
# `$id` is its short ID, `$author` who wrote it, `$excerpt` the start of its text.
cli-reply-to = ↳ to #{ $id }: «{ $excerpt }»
# Same as `cli-reply-to`, for a reply whose parent has an author: `$id` is the parent's short
# ID, `$author` who wrote it, `$excerpt` the start of its text.
cli-reply-to-author = ↳ to #{ $id } · { $author }: «{ $excerpt }»
# Same, when the comment it answers is gone and there is no excerpt; `$id` is its short ID.
cli-reply-to-missing = ↳ to #{ $id }
# Last line of a question: whether it still waits. `$answer` is the start of the reply.
cli-question-open = question · unanswered
# Last line of a question in `nudo comment ls` and `nudo show`: it was answered; `$answer` is
# the start of the reply.
cli-question-answered = question · answered with «{ $answer }»
# Last line of a question in `nudo comment ls` and `nudo show`: its author withdrew it.
cli-question-withdrawn = question · withdrawn
# Notice in `nudo show`: `$count` questions of the task have no answer.
cli-open-questions =
    { $count ->
        [one] 1 unanswered question
       *[other] { $count } unanswered questions
    }
# `nudo comment withdraw`: `$id` is the question as the user named it.
cli-comment-withdrawn = Withdrew question { $id }
# `nudo edit --stage` on a task with open questions: `$questions` lists their short IDs.
# `$task` is the task's short id.
error-open-questions = task { $task } has open questions ({ $questions })
# Hint after `error-open-questions`. Names commands the user can type, so they stay as they
# are.
cli-hint-open-questions = answer with `nudo comment add <task> --reply-to <question>` or withdraw with `nudo comment withdraw <question>`
# Error of `nudo edit` with no change asked for. Lists the options by name; the `--` options
# are not translated.
cli-nothing-to-change = nothing to change: use --title, --due, --no-due, --notes, --append-notes, --prepend-notes, --parent, --no-parent, --project, --stage, --no-stage, --label or --unlabel
# Error from `nudo edit --parent` or `--no-parent` when nudod ignored the change.
cli-parent-unsupported = the server is too old to change a task's parent; update nudod
# Error from `nudo edit --project` on a subtask, which moves with its parent.
cli-subtask-moves-with-parent = a subtask moves with its parent
# Hint after it; `$parent` is the short id of the task's parent.
cli-hint-move-parent = move its top-level task instead: `nudo edit { $parent } --project <project>`
# Line after `nudo edit --project` moved a task; `$project` is the project's name.
cli-task-moved = moved to { $project }
# Error from `nudo add` or `nudo edit` with `--label` or `--unlabel` when nudod ignored the
# labels: it is older than labels.
cli-labels-unsupported = the server is too old for labels; update nudod
# Section titles of `nudo standup`, each followed by its date (`2026-11-07`).
cli-standup-yesterday = Yesterday
# On a Monday the standup shows Friday and the weekend instead of Yesterday.
cli-standup-friday = Friday
# Section title of `nudo standup` on a Monday, with Friday: the two days of the weekend,
# followed by their dates.
cli-standup-weekend = Weekend
# Section title of `nudo standup`, followed by today's date.
cli-standup-today = Today
# Section title of `nudo standup`, followed by tomorrow's date.
cli-standup-tomorrow = Tomorrow
# Before an overdue task in the Today section of `nudo standup`.
cli-standup-overdue-marker = [overdue]
# Hint after a failure: no project here. Names commands the user can type.
cli-hint-no-project-add = run `nudo init` to make this directory a project, or use `--inbox`
# Hint after `nudo ls` fails outside a project. Names commands the user can type.
cli-hint-no-project-ls = run `nudo init` to make this directory a project, or use `nudo ls --all`
# Hint after `nudo search --here` fails outside a project. Names commands the user can type.
cli-hint-no-project-search = run `nudo init` to make this directory a project, or search without `--here`
# Hint after `nudo labels` fails outside a project. `--project` names another project.
cli-hint-no-project-labels = run `nudo init` to make this directory a project, or use `--project`

## CLI: projects

# Shown by `nudo projects` when there are no projects.
cli-no-projects = No projects.
# Shown by `nudo labels` when the project has no labels.
cli-no-labels = No labels.
# Line of a project in `nudo projects`: its path no longer exists on this machine.
cli-project-path-missing = (path missing, see `nudo link`)
# Line of a project in `nudo projects`, and in the list of ids of projects with the same name: it has no repo or directory. In place of its key.
cli-project-no-folder = no folder
# `$name` is a project name.
cli-project-git = { $name } is a git repo: it is a project already.
# `$name` is a project name and `$path` a directory.
cli-project-at = Project { $name } at { $path }
# `nudo link` for a project with no path on this machine: the directory is attached as one
# more of its paths; `$name` is the project and `$path` the directory.
cli-project-now-also-at = Project { $name } is now also at { $path }
# `nudo link` for a project whose path moved: the project now lives at the directory; `$name`
# is the project and `$path` the directory.
cli-project-now-at = Project { $name } is now at { $path }
# `nudo projects rename`: `$old` and `$new` are the project's names.
cli-project-renamed = Renamed { $old } to { $new }
# `$name` is a project name.
cli-project-deleted = Deleted project { $name }
# `nudo labels rename`: `$old` and `$new` are the label's names.
cli-label-renamed = Renamed label { $old } to { $new }
# `nudo labels color`: `$name` is the label, `$color` six hex digits.
cli-label-recolored = Label { $name } is now { $color }
# `nudo labels rm`: `$name` is the label.
cli-label-deleted = Deleted label { $name }
# Error of `nudo projects rm` on the inbox.
cli-project-delete-inbox = the inbox can't be deleted
# Asked on the terminal before `nudo projects rm`; `$name` is the project and `$tasks` the `tui-project-tasks` message.
cli-confirm-delete-project = Delete project { $name } and { $tasks }? [y/N]
# Error of `nudo projects rm` without a terminal or with `--json`, when `--yes` is missing.
# `$name` is the project's name.
cli-confirm-required = deleting project { $name } needs confirmation
# Hint after `cli-confirm-required`: `--yes` is an option of `nudo projects rm` and stays as
# it is.
cli-hint-confirm-yes = add `--yes` to delete it without asking
# The answer to a confirmation was no.
cli-cancelled = Cancelled
# Note of `nudo init` when the directory is inside another project; `$parent` is that
# project's name.
cli-project-inside = It is inside project { $parent }, whose tasks stay there.
# Note of `nudo init` before the list of projects (one per line) that were inside the new repo
# project.
cli-project-took-over = The repo took over these projects; their tasks only show in global views:
# Note of `nudo init` before the list of projects (one per line) inside the new project that
# keep their own tasks.
cli-project-keeps-nested = These projects inside it keep their own tasks:
# Error of `nudo init` in a directory that looks like a project that moved; `$path` is the
# directory.
cli-project-moved = '{ $path }' looks like a project that moved
# Error of `nudo link` in a git repo whose remote belongs to another project: `$path` is the
# directory and `$name` that project.
cli-project-has-remote = '{ $path }' has a remote that belongs to project { $name }: it finds its project on its own
# Result of `nudo link`: `$linked` is the `cli-project-now-at` line and the second line says
# what the project follows now; `$key` is its identity (a git remote).
cli-project-rekeyed = { $linked }
    It now follows { $key }
# Error of `nudo link` on the inbox.
cli-project-link-inbox = the inbox has no directory and can't be linked to one
# Error naming a project that does not exist; `$name` is what the user typed.
cli-project-not-found = no project named '{ $name }'
# `$name` is a label name; the hint is `cli-hint-see-labels`.
cli-label-not-found = no label named '{ $name }'
# Error: several projects share a name; `$name` is what the user typed.
cli-project-ambiguous = several projects are named '{ $name }'
# Hint after a project was not found. Names a command the user can type.
cli-hint-see-projects = see `nudo projects`
# Hint after `cli-label-not-found`.
cli-hint-see-labels = see `nudo labels`
# Hint: `$ids` is a list of project ids, one per line, already indented.
cli-hint-use-id =
    use its id:
      { $ids }
# Hint of `nudo init` when another project already has this directory's identity; `$name` is
# that project, quoted for the shell. Names a command the user can type.
cli-hint-link-holder = to use that project here, run `nudo link { $name }`
# Hint: `$commands` is one or more commands joined with `cli-or`.
cli-hint-moved = if the project moved here, run { $commands }; if it is new, run `nudo init --new`
# Joins two alternatives, as in "`a` or `b`".
# `$left` and `$right` are the two alternatives, which are commands in backticks.
cli-or = { $left } or { $right }
# Error of `nudo link --from`: `$path` still exists on this machine, so it is not a missing
# path.
cli-path-still-exists = '{ $path }' still exists
# Error of `nudo link --from`: `$path` is not a path of project `$name`.
cli-path-not-of-project = '{ $path }' is not a path of project '{ $name }'
# Error of `nudo link` when project `$name` has no path missing from this machine.
cli-project-no-missing-path = project '{ $name }' has no missing path on this machine
# Error of `nudo link` when project `$name` has several missing paths and `--from` was not
# given.
cli-project-several-missing-paths = project '{ $name }' has several missing paths
# Hint: `$paths` is a list of paths, one per line, already indented.
cli-hint-choose-from =
    choose one with --from:
      { $paths }

## CLI: remote links

# Heading of the links of a task in `nudo show` and `nudo remote ls`.
cli-links-heading = Links
# Shown by `nudo remote ls` when the task has no links.
cli-no-links = No links.
# What a link is, in `nudo remote ls` and `nudo show`.
cli-link-kind-issue = issue
# What a link is, in `nudo remote ls` and `nudo show`: a pull request on a forge.
cli-link-kind-pull-request = pull request
# What a link is, in `nudo remote ls` and `nudo show`: any other web page.
cli-link-kind-link = web page
# The state of a link's item, when it is known.
cli-link-state-open = open
# The state of a link's item: closed without being merged.
cli-link-state-closed = closed
# The state of a link's item: a pull request that was merged.
cli-link-state-merged = merged
# The state of a link's item: it no longer exists on the forge.
cli-link-state-deleted = deleted
# `nudo remote add`: `$task` is the task short id, `$title` its title and `$url` the item.
cli-linked = Linked { $task } { $title } to { $url }
# `nudo remote find` when no task links the item.
cli-remote-find-none = No task links that item.
# `nudo remote add`: heading of the list of the other tasks that link the item.
cli-linked-also = Also linked by:
# `nudo remote rm`: `$id` is the link as the user named it.
cli-link-detached = Unlinked { $id }
# Same, for a link ID prefix (`nudo remote rm`).
# `$prefix` is the link ID prefix the user typed.
error-ambiguous-link = prefix '{ $prefix }' matches more than one link

## CLI: dependencies

# Heading in `nudo show`, above the tasks this one depends on.
cli-depends-on-heading = Depends on
# Heading in `nudo show`, above the tasks that depend on this one.
cli-blocks-heading = Blocks
# After the title of a blocked task in `nudo ls`.
cli-blocked-mark = (waiting)
# `nudo dep add` and `nudo dep rm`: `$task`/`$title` wait for `$on`/`$on_title`.
cli-dep-added = { $task } { $title } now depends on { $on } { $on_title }
# `nudo dep add` when the dependency was already there: `$task`/`$title` wait for
# `$on`/`$on_title`.
cli-dep-exists = { $task } { $title } already depends on { $on } { $on_title }
# `nudo dep rm`: `$task`/`$title` no longer wait for `$on`/`$on_title`.
cli-dep-removed = { $task } { $title } no longer depends on { $on } { $on_title }
# `nudo reorder --before`: `$task`/`$title` is the task moved and `$other`/`$other_title` the
# one it now precedes.
cli-reordered-before = Moved { $task } { $title } before { $other } { $other_title }
# `nudo reorder --after`: `$task`/`$title` is the task moved and `$other`/`$other_title` the
# one it now follows.
cli-reordered-after = Moved { $task } { $title } after { $other } { $other_title }
# Error of `nudo dep add`: `$task` is the task's short id.
error-dependency-self = task { $task } cannot depend on itself
# Error of `nudo dep add`: `$task` would depend on `$on`, which already depends on it,
# directly or not.
error-dependency-cycle = task { $task } cannot depend on task { $on }: that would be a cycle
# Error of `nudo dep rm`: `$task` has no dependency on `$on`.
error-dependency-missing = task { $task } does not depend on task { $on }
# Error of `nudo reorder` with the same task twice; `$task` is its short id.
error-reorder-self = task { $task } cannot be placed next to itself
# Error of `nudo reorder --before` and `--after`: `$task` and `$other` are short ids of tasks
# that do not share project and parent.
error-reorder-not-sibling = tasks { $task } and { $other } are not siblings: they need the same project and the same parent

## CLI: devices

# Shown by `nudo device ls` when no device is paired.
cli-no-devices = No active devices.
# `nudo device ls`: `$when` is a local date and time.
cli-device-created = created { $when }
# `nudo device ls`: `$when` is a local date and time.
cli-device-last-used = last used { $when }
# `nudo device ls`: a device that was paired but never made a request.
cli-device-never-used = never used
# The mark on the device that made the request.
cli-device-current = this device
# `nudo device revoke`: `$name` is the device name and `$id` the end of its ID.
cli-device-revoked = Revoked device { $name } ({ $id })
# Same, for a device that was not in the list, named as the user named it.
# `$id` is the device as the user named it.
cli-device-revoked-as-named = Revoked device { $id }
# Warning after `nudo device revoke` on the device the user is using.
cli-device-revoked-current = This was the device you are using. To get access again, create a code on the server with `nudod device add` and pair this device.
# `nudo device add`: `$name` is the device name and `$when` the local date and time the code stops working.
cli-pairing-code = Pairing code for { $name }, valid once until { $when }:
# `nudo user invite`: `$name` is the name of the new user and `$when` the local date and time the code stops working.
cli-invitation-code = Invitation for { $name }, valid once until { $when }:
# `nudo user ls`: the mark on the admin.
cli-user-admin = admin
# `nudo project share`: `$project` is the project, `$user` the user it was shared with and `$role` what they are on it.
cli-project-shared = Shared { $project } with { $user } as { $role }
# `nudo project share` for a user who was a member already: `$user` is the user and `$project` the project.
cli-project-already-shared = { $user } is already a member of { $project }
# `nudo project unshare`: `$user` is no longer a member of `$project`.
cli-project-unshared = Removed { $user } from { $project }
# `nudo project share`: `$user` was invited to `$project` and will be `$role` once they accept.
cli-project-invited = Invited { $user } to { $project } as { $role }. They accept it with: nudo project accept
# `nudo project share` for a user who was invited already and has not accepted: `$user` is the user and `$project` the project.
cli-project-already-invited = { $user } is already invited to { $project } and has not accepted yet
# `nudo project members`: in place of the role of a user who was invited and has not accepted.
cli-member-invited = invited
# `nudo project invitations`: one line per project; `$project` is its name, `$user` shares it and `$keys` are the repo keys that will use it.
cli-project-invitation = { $project } from { $user } (keys: { $keys })
# As `cli-project-invitation`, for a project that no repo or directory leads to: `$project` is its name and `$user` shares it.
cli-project-invitation-no-folder = { $project } from { $user } (no folder)
# `nudo project invitations` when there are none.
cli-no-project-invitations = No invitations
# `nudo project accept`: the user is now `$role` on `$project`; their repos with one of `$keys` use it.
cli-project-joined = You are now { $role } of { $project }. Your repos with these keys use it: { $keys }
# As `cli-project-joined`, for a project with no folder: the user is now `$role` on `$project`; `--project` is the option of `nudo add` and `ls`.
cli-project-joined-no-folder = You are now { $role } of { $project }. It has no folder: choose it with --project
# `nudo project accept` asks before accepting: `$user` shares `$project`, and `$keys` are the repo keys that will use it. Ends in the [y/N] of the answer.
cli-project-accept-question = { $user } shares { $project } with you. Your repos with these keys will use it: { $keys }. Accept? [y/N]
# As `cli-project-accept-question`, for a project with no folder: `$user` shares `$project`.
cli-project-accept-question-no-folder = { $user } shares { $project } with you. It has no folder. Accept? [y/N]
# Error of `nudo project accept` when there is nobody to ask: `$project` is the project and `$keys` the repo keys that would use it.
cli-project-accept-unconfirmed = your repos with these keys would use { $project }: { $keys }
# As `cli-project-accept-unconfirmed`, for a project with no folder: `$project` is its name.
cli-project-accept-unconfirmed-no-folder = accepting the invitation to { $project } needs confirmation
# Hint after the error above.
cli-hint-accept-yes = Add --yes to accept them.
# Hint after `cli-project-accept-unconfirmed-no-folder`.
cli-hint-accept-yes-no-folder = Add --yes to accept it.
# `nudo project decline`: `$project` is the project they will not join.
cli-project-declined = Declined the invitation to { $project }
# Error: `$name` is what was typed for `nudo project accept` or `decline`.
cli-project-invitation-not-found = no invitation to a project '{ $name }'
# Error: several invitations are to projects with the same name: `$name` is what was typed.
cli-project-invitation-ambiguous = several invitations are to a project named '{ $name }'
# `nudo projects`: the mark on a project with more than one member.
cli-project-shared-mark = shared
# `nudo user rm`: `$user` is the user that was removed.
cli-user-removed = Removed the user { $user }: their shared projects went to the oldest other member, and the rest will be purged
# A user named on the command line (`nudo project share`) that the server does not have: `$name` is what was typed.
cli-user-not-found = no user named '{ $name }'
# A fragment of an ID on the command line that fits several users: `$name` is what was typed.
cli-user-ambiguous = '{ $name }' matches several users
# Hint after a user that was not found: where to see the users.
cli-hint-see-users = see `nudo user ls`
# What a user is on a project that they made (`nudo project members`, `nudo project share`).
cli-role-owner = owner
# What a user is on a project that was shared with them.
cli-role-editor = editor
# `nudo device ls` on a server with several users: heads the list; `$name` is the user of the session that asks.
cli-devices-of = Sessions of { $name }:
# `nudo device add`: heading of the command to type on the new device, printed on the next
# line.
cli-pairing-login = On the new device, run:
# `nudo device add`: heading of the QR code printed below.
cli-pairing-scan = Or scan this QR code with the nudo app:
# `$server` is the URL this client uses for the server.
cli-pairing-loopback = This server is at { $server }, which no other device can reach, so there is no QR code. Point this client at the server's public address (`nudo config set server <url>`) and run the command again.
# `nudo login`
cli-login-code-prompt = Pairing code:
# Error of `nudo login` when no pairing code was typed or given.
cli-login-no-code = no pairing code given
# Error of `nudo login`: `$url` is what the user typed. `http://` and `https://` are literal.
cli-login-bad-url = not a server address (it must start with http:// or https:// and have no query or fragment): { $url }
# `$device` is the name the device was given when its code was created.
# `$server` is the server's address.
cli-login-done = Logged in to { $server } as { $device }
# `$variable` is the name of an environment variable.
cli-login-env-overrides = warning: { $variable } is set in the environment and takes precedence over what was just saved in the config file
# Hint of `nudo login` after a rejected code. Names commands the user can type.
cli-hint-login-invalid-code = the code is wrong, expired or already used; create a new one with `nudo device add` or `nudod device add`
# Hint of `nudo login` when the code was used up but saving the login failed.
cli-hint-login-unsaved = the code is used up and nothing was saved; create a new one and try again
# `$name` is what the user typed.
cli-device-ambiguous = several devices match '{ $name }'
# Hint: `$devices` is a list of devices, one per line, already indented.
cli-hint-device-choose =
    revoke one by its ID:
      { $devices }
# Same as `error-ambiguous`, for a device ID prefix (`nudo device revoke`).
# `$prefix` is the device ID prefix the user typed.
error-ambiguous-device = prefix '{ $prefix }' matches more than one device
# `$device` is what the user typed: no active device has that name or ID.
error-no-such-device = no active device is named or has the ID '{ $device }'

## CLI: server

# `nudo stop`: `$server` is the address nudod was listening on.
cli-stopped = Stopped nudod at { $server }
# `nudo stop` when nothing runs; `$server` is the address looked at.
cli-not-running = nudod is not running at { $server }
# Usage error of `nudo --all` combined with other arguments. Names commands the user can type.
cli-usage-all-alone = --all goes alone or with `tui`; for a listing use `nudo ls --all`
# Error of `--dir`: `$path` is the directory given, which is in no project.
cli-no-project-at = no project at '{ $path }'
# Asked on stderr before the TUI opens in a plain directory that is in no project; `$path` is that
# directory. The answers taken are `y` and `yes` in every language, so `[y/N]` stays.
cli-offer-init =
    There is no project in { $path }.
    Create a project in this folder? [y/N]
## Errors nudod reports by code
# Same wording as nudod's English text. `$what` is the missing thing, such as `task 1a2b`.
error-not-found = not found: { $what }
# `$reference` is what the lookup named: an ID or a prefix of one, a label name, a URL, a path.
# A message per entity, as the noun's gender and the grammar around it change by language.
error-not-found-task = not found: task { $reference }
# Error: no such project; `$reference` is what the lookup named, as in `error-not-found-task`.
error-not-found-project = not found: project { $reference }
# Error: no such comment; `$reference` is what the lookup named, as in `error-not-found-task`.
error-not-found-comment = not found: comment { $reference }
# Error: no such link; `$reference` is what the lookup named, as in `error-not-found-task`.
error-not-found-link = not found: link { $reference }
# Error: no such device; `$reference` is what the lookup named, as in `error-not-found-task`.
error-not-found-device = not found: device { $reference }
# Error: no such label; `$reference` is the label's name, shown quoted.
error-not-found-label = not found: label '{ $reference }'
# Error: no such project path; `$reference` is the path, shown quoted.
error-not-found-project-path = not found: project path '{ $reference }'
# Error: no such dependency; `$reference` is the task id it was looked up by.
error-not-found-dependency = not found: dependency { $reference }
# `$prefix` is the ID prefix the user typed.
error-ambiguous = prefix '{ $prefix }' matches more than one task
# Error: `$id` is the ID prefix typed and `$min` the least characters that identify something.
error-id-too-short = ID '{ $id }' is too short: use at least { $min } characters
# Error: `$id` is a text that cannot be an ID, shown quoted.
error-invalid-id = invalid ID: '{ $id }'
# Why an `invalid` request was refused; `nudod` names the reason (ADR 0063).
error-title-empty = a task needs a title
# Error: `$max` is the longest title allowed and `$chars` the length of the one given, both in
# characters.
error-title-too-long = a task title can have at most { $max } characters (this one has { $chars }); put the details in the notes
# Error when a task is made a subtask of one in another project.
error-parent-other-project = a subtask must be in the same project as its parent
# Error when a subtask would be given subtasks.
error-subtask-too-deep = only one level of subtasks is supported
# Error when a task is made its own parent.
error-own-parent = a task cannot be its own parent
# Error when a task is made a subtask of one that is under it.
error-under-own-subtask = a task cannot go under one of its own subtasks
# Error when a task that has subtasks is made a subtask.
error-parent-has-subtasks = a task with subtasks cannot become a subtask
# Error when a comment has no text.
error-comment-empty = a comment can't be empty
# Error of `nudo edit` when a label is in both `--label` and `--unlabel`.
error-label-added-and-removed = a label can't be added and removed at once
# Error: `$input` is the text typed as a due date, shown quoted.
error-unrecognized-date = unrecognized date: '{ $input }'
# Error: `$input` is the text typed as a time of day, shown quoted.
error-unrecognized-time = unrecognized time: '{ $input }'
# Same, for a comment ID prefix (`nudo comment rm`).
# `$prefix` is the comment ID prefix the user typed.
error-ambiguous-comment = prefix '{ $prefix }' matches more than one comment
# `$path` is the directory that is in no project.
error-no-project = '{ $path }' is not inside a git repo or an initialized project
# `$char` is the character found, as its code point, such as `U+001B`.
error-control-character-title = a task title can't contain control characters (found { $char })
# Error: a control character in a task's notes; `$char` is the character, as in
# `error-control-character-title`.
error-control-character-notes = task notes can't contain control characters other than line breaks and tabs (found { $char })
# Error: a control character in a project name; `$char` is the character, as in
# `error-control-character-title`.
error-control-character-project-name = a project name can't contain control characters (found { $char })
# Error: a control character in a label name; `$char` is the character, as in
# `error-control-character-title`.
error-control-character-label = a label name can't contain control characters (found { $char })
# Error: a control character in a comment; `$char` is the character, as in
# `error-control-character-title`.
error-control-character-comment = a comment can't contain control characters other than line breaks and tabs (found { $char })
# Error: a control character in a comment author; `$char` is the character, as in
# `error-control-character-title`.
error-control-character-author = a comment author can't contain control characters (found { $char })
# Error: a control character in a device name; `$char` is the character, as in
# `error-control-character-title`.
error-control-character-device-name = a device name can't contain control characters (found { $char })
# Error: a control character in a stage name; `$char` is the character, as in
# `error-control-character-title`.
error-control-character-stage-name = a stage name can't contain control characters (found { $char })
# Error: a control character in a user name; `$char` is the character, as in
# `error-control-character-title`.
error-control-character-user-name = a user name can't contain control characters (found { $char })
# Error: the device has no valid session. Names a command the user can type.
error-unauthorized = this device has no valid session: the token is missing or unknown (run `nudo login`)
# Error: the device's session was revoked. Names a command the user can type.
error-session-revoked = this device's session was revoked (run `nudo login` to pair it again)
# Error of `nudo login` for a pairing code the server rejects.
error-invalid-code = this pairing code is not valid: it may be wrong, expired or already used
# Error of `nudo device` against a server that needs no login. `NUDO_TOKEN` is an environment
# variable and stays.
error-auth-disabled = this server requires no session, so it has no devices to pair or list (set NUDO_TOKEN on the server)
# Error of the server when too many pairing attempts failed.
error-too-many-attempts = too many failed attempts from this address: wait a few minutes and try again
# Error of the server for a request over its size limit. `1 MiB` is the limit.
error-payload-too-large = the request is too large for the server (the limit is 1 MiB)
# Error of the server for a request whose body did not arrive in time.
error-request-timeout = the request took too long to reach the server and nothing changed: try again

# Error of the autostart of nudod. `HOME` is an environment variable and stays.
cli-err-no-log-dir = cannot find a directory for the nudod log; set HOME
# Error: `$path` is a file or folder and `$reason` the system's explanation.
cli-err-create = cannot create { $path }: { $reason }
# Error: `$path` is a file or folder and `$reason` the system's explanation.
cli-err-open = cannot open { $path }: { $reason }
# Error when the directory nudo runs in was deleted. `--dir` is an option and stays.
cli-err-current-dir-gone = the current directory does not exist any more; move to another one or use --dir
# Error: `$reason` is the system's explanation.
cli-err-current-dir = cannot read the current directory: { $reason }
# Error when nudo cannot write to its output (a closed pipe, a full disk); `$reason` is the
# system's explanation.
cli-err-write-output = cannot write the output: { $reason }
# Error of `nudo login` when the pairing code cannot be read from the terminal; `$reason` is
# the system's explanation.
cli-err-read-code = cannot read the login code: { $reason }
# Error of the notes editor: the temporary file cannot be created; `$reason` is the system's
# explanation.
cli-err-notes-create = cannot create the notes file: { $reason }
# Error of the notes editor: `$path` is the temporary file and `$reason` the system's
# explanation.
cli-err-notes-read = cannot read the notes file { $path }: { $reason }
# Error of `nudo theme list`: `$path` is the themes folder and `$reason` the system's
# explanation.
cli-err-themes-dir = cannot read the themes folder { $path }: { $reason }
# Error of `nudo skill path`: the system has no data folder to write the skill to.
cli-err-skill-no-dir = cannot find a data folder to write the skill to
# Error of `nudo skill path`: `$path` is the skill's folder and `$reason` the system's
# explanation.
cli-err-skill-write = cannot write the skill to { $path }: { $reason }
# Error of the autostart: `$server` is the address nudo wanted nudod at and `$path` the
# program it looked for; `PATH` is an environment variable.
cli-err-start-not-found = nudod is not running at { $server } and could not be started: `{ $path }` not found next to nudo or on PATH
# Error of the autostart: `$path` is the program and `$reason` the system's explanation.
cli-err-start = cannot start { $path }: { $reason }
# Error of the autostart: `$server` is the address and `$log` the path of nudod's log file.
cli-err-not-answering = started nudod but it is not answering at { $server }; see { $log }
# `$error` is the reason, already worded.
# `$server` is the address that another program answers at.
cli-err-foreign-server = { $error }; another program may be using { $server }
# Error of `nudo stop` when the server is not local; `$server` is its address.
cli-err-stop-remote = nudod at { $server } is not on this machine; stop it where it runs
# Error of `nudo stop`: `$message` is the first part, already worded. `docker compose stop` is
# a command and stays.
cli-err-stop-container = { $message }; if it runs in a container, stop it with `docker compose stop`
# Error of `nudo stop`: `$server` is the address that kept answering.
cli-err-stop-timeout = nudod at { $server } did not stop in time
# `nudo upgrade` when nothing is newer, and `nudo upgrade --check` too. `$current` is the version of nudo, as `X.Y.Z`.
cli-upgrade-up-to-date = nudo v{ $current } is up to date
# First line of `nudo upgrade --check` when there is a newer release; the commands that would run follow, one per line. `$current` and `$latest` are `X.Y.Z`; `$channel` is `homebrew`, `crates`, `installer` or `unknown` and stays as it is.
cli-upgrade-check-available = nudo v{ $latest } is available (you have v{ $current }, installed through { $channel })
# What `nudo upgrade` says before it asks; the commands that will run follow, one per line. `$current` and `$latest` are `X.Y.Z`; `$channel` is `homebrew`, `crates`, `installer` or `unknown` and stays as it is.
cli-upgrade-confirm = Update nudo from v{ $current } to v{ $latest } (installed through { $channel }). This runs:
# The question after the commands. The answers taken are `y` and `yes` in every language, so `[y/N]` stays.
cli-upgrade-prompt = Continue? [y/N]
# The answer to that question was not a yes.
cli-upgrade-cancelled = Nothing was changed.
# End of `nudo upgrade`: `$nudo` is the version of nudo installed and `$nudod` the one of the nudod now running, both `X.Y.Z`.
cli-upgrade-done = nudo v{ $nudo } · nudod v{ $nudod } running
# End of `nudo upgrade` when the nudod that answers (`$nudod`) is not the version installed (`$nudo`). `nudo stop` is a command and stays.
cli-upgrade-done-stale-server = nudo v{ $nudo } is installed, but the nudod that runs is v{ $nudod }: stop it with `nudo stop` and run any command to start the new one
# End of `nudo upgrade` when no nudod was running; `$nudo` is the version installed.
cli-upgrade-done-not-running = nudo v{ $nudo } is installed; nudod is not running, and the next command starts the new one
# End of `nudo upgrade` when autostart is off; `$nudo` is the version installed. `nudo stop` is a command and stays.
cli-upgrade-done-restart-yourself = nudo v{ $nudo } is installed; autostart is off, so the old nudod keeps running: stop it with `nudo stop` and start the new one yourself
# End of `nudo upgrade` with a server on another machine; `$nudo` is the version installed and `$server` the server's address.
cli-upgrade-done-remote = nudo v{ $nudo } is installed. The server at { $server } is not on this machine: the release notes say whether it needs an update, which is done where it runs
# Error of `nudo upgrade` when GitHub does not tell the latest release.
cli-err-upgrade-no-latest = could not find the latest release of nudo; check the network connection
# Error of `nudo upgrade` for a build that no channel installed (a development build, an archive downloaded by hand).
cli-err-upgrade-unknown-channel = nudo does not know how it was installed (not by Homebrew, crates.io or the installer script), so it cannot update itself
# Usage error of `nudo upgrade` with no terminal. `nudo upgrade -y` is a command and stays.
cli-err-upgrade-needs-yes = there is no terminal to ask in; run `nudo upgrade -y` to update without asking
# Error of `nudo upgrade` when a command fails; `$command` is the command, which stays as it is, and `$code` its exit code.
cli-err-upgrade-step-failed = `{ $command }` failed with exit code { $code }; nothing else was run and nudod was left as it was
# Error of `nudo upgrade`: `$command` could not be started; `$reason` is the system's explanation.
cli-err-upgrade-spawn = could not run `{ $command }`: { $reason }
# Error of `nudo upgrade`: `$url` is the installer's address and `$reason` the explanation.
cli-err-upgrade-download = could not download { $url }: { $reason }
# Error of `nudo upgrade` on Windows: `$path` is nudo's own file, which has to be renamed for the new one to be written; `$reason` is the system's explanation.
cli-err-upgrade-rename = could not move { $path } out of the way to update it: { $reason }
# What `nudo uninstall --dry-run` says; the commands follow, one per line.
cli-uninstall-dry-run = nudo uninstall would run:
# What `nudo uninstall` says before it asks; the commands follow, one per line.
cli-uninstall-confirm = This removes nudo and runs:
# Added to the question with `--purge`. `nudo export > nudo.json` is a command and stays.
cli-uninstall-confirm-purge = --purge also deletes your tasks, settings and backups. To keep a copy first, run `nudo export > nudo.json`.
# The question after the commands. The answers taken are `y` and `yes` in every language, so `[y/N]` stays.
cli-uninstall-prompt = Uninstall? [y/N]
# The answer to that question was not a yes.
cli-uninstall-cancelled = Nothing was removed.
# Title of the folders that keep the user's tasks and settings without `--purge`; the paths follow, one per line.
cli-uninstall-kept = Your tasks and settings stay in these folders (`--purge` deletes them):
# Title of the paths the user chose that are never deleted; the paths follow, one per line.
cli-uninstall-left = Left in place, remove them yourself if you want:
# End of `nudo uninstall`.
cli-uninstall-done = nudo is uninstalled.
# End of `nudo uninstall` on Windows: `$command` runs once this command ends.
cli-uninstall-deferred = Once this command ends, `{ $command }` runs; close any other nudo first.
# End of `nudo uninstall` with a server on another machine, at `$server`. `nudo device revoke` is a command and stays.
cli-uninstall-remote = The server at { $server } is not on this machine and was not touched; revoke this device from another one with `nudo device revoke`.
# End of `nudo uninstall` when the local server runs in a container. `docker compose stop` is a command and stays.
cli-uninstall-container = The server runs in a container and was not stopped; stop it with `docker compose stop`.
# End of `nudo uninstall` when a local server, at `$server`, still answers.
cli-uninstall-server-still-running = A server still answers at { $server } (another nudo may have started it); stop it yourself.
# End of `nudo uninstall`: only the link in `~/.claude/skills` is removed.
cli-uninstall-skill-elsewhere = If you linked the nudo skill into other agents' folders, remove those links too.
# Usage error of `nudo uninstall` with no terminal, or with `--json`. `nudo uninstall -y` is a command and stays.
cli-err-uninstall-needs-yes = nothing can answer the question here; run `nudo uninstall -y` to uninstall without asking
# Error of `nudo uninstall`: `$path` could not be removed; `$reason` is the system's explanation.
cli-err-uninstall-remove = could not remove { $path }: { $reason }
# Error of `nudo uninstall` on Windows: `$command` could not be scheduled; `$reason` is the system's explanation.
cli-err-uninstall-defer = could not schedule `{ $command }`: { $reason }
# Error of `nudo uninstall` when a command fails; `$command` is the command, which stays as it is, and `$code` its exit code.
cli-err-uninstall-step-failed = `{ $command }` failed with exit code { $code }; nothing else was removed
# The word that starts the first line of a failure on stderr, painted when stderr is a terminal.
cli-error-label = error
# First line of a failure on stderr; `$label` is `cli-error-label` and `$message` the error.
cli-error-line = { $label }: { $message }
# The word that starts the second line of a failure on stderr, painted when stderr is a terminal.
cli-hint-label = hint
# Second line of a failure on stderr; `$label` is `cli-hint-label` and `$hint` says how to fix it.
cli-hint-line = { $label }: { $hint }
# Error: `$server` is nudod's address and `$reason` the system's explanation.
cli-err-unreachable = cannot reach nudod at { $server }: { $reason }
# Error: `$url` is the server address configured.
cli-err-server-url = the server URL cannot have a query or a fragment: { $url }
# Error: `$server` is the address, `$have` the server's API level and `$need` the one the
# command needs, both numbers.
cli-err-server-too-old = the server at { $server } is too old for this command (API level { $have }, needs { $need }); update nudod
# Error: `$server` is the address and `$reason` why the answer could not be read.
cli-err-no-valid-answer = no valid answer from nudod at { $server }: { $reason }
# Error after retrying a request for a few seconds while nudod restarts: `$server` is the address, `$seconds` how long it waited and `$reason` the last failure.
cli-err-gave-up = nudod at { $server } did not come back in { $seconds } s: { $reason }
# Error when nudod's answer cannot be understood; `$reason` says why.
cli-err-bad-response = bad response from nudod: { $reason }
# Error when nudod's answer is not the kind expected; `$reason` says why.
cli-err-unexpected-response = unexpected response from nudod: { $reason }
# `$status` is an HTTP status such as `404 Not Found`.
cli-err-answered = nudod answered { $status }

## CLI: backup

# `nudo backup` when backups are off. Names a command the user can type.
cli-backup-disabled = Backups are disabled. Turn them on with `nudo config set backup.enabled true`.
# Labels of the backup report, shown aligned in a column before their value.
cli-backup-folder = Folder
# Label of the backup report: how many copies are kept. Same layout as `cli-backup-folder`.
cli-backup-kept = Kept
# Label of the backup report: when the latest copy was taken. Same layout as
# `cli-backup-folder`.
cli-backup-latest = Latest
# `$path` is a file and `$size` its size, such as `2 KB`.
cli-backup-saved = Saved { $path } ({ $size })
# `$count` snapshots are kept: the `$keep` most recent and one a day for `$days` days.
cli-backup-kept-value =
    { $count } (the { $keep } most recent + one a day for { $days } { $days ->
        [one] day
       *[other] days
    })
# Line of the backup report; `$error` is why the last backup failed.
cli-backup-last-error = Last error: { $error }
# `$when` is a date and time.
cli-backup-index-rebuilt = Search index last rebuilt { $when }, after a failed check
# Warning of the backup report: the copies share the disk of the database, and no cloud folder
# was found. `backup.dir` is a setting and stays.
cli-backup-only-here-no-folders =
    These backups are only on this disk. To keep them elsewhere, point
    backup.dir at a folder that is synced or backed up:
# Warning of the backup report: the copies share the disk of the database. Followed by a list
# of cloud-synced folders, one per line.
cli-backup-only-here-folders = These backups are only on this disk. Folders synced to the cloud here:
# Line of the backup report that says how to use one of those folders. The command stays as it
# is; `<folder>` is the user's own.
cli-backup-use-one = To use one: nudo config set backup.dir "<folder>/nudo"
# Hint after a backup command fails with backups off. Names a command the user can type.
cli-hint-backup-enable = enable them with `nudo config set backup.enabled true`
# File sizes: `$size` is a number.
cli-size-bytes = { $size } B
# File size in `nudo backup`; `$size` is a number. `KB` is the unit.
cli-size-kb = { $size } KB
# File size in `nudo backup`; `$size` is a number. `MB` is the unit.
cli-size-mb = { $size } MB

## CLI: config

# `$path` is the config file.
cli-config-empty = { $path } is empty or missing. Keys:
# `nudo config` value of a setting that has none.
cli-config-not-set = (not set)
# `nudo config` value of `backup.dir` when it has none.
cli-config-not-set-backup-dir = (not set; nudod uses backups/ next to its database)
# `$value` is a setting and `$env` the name of an environment variable.
cli-config-from-env = { $value } (from { $env })
# `nudo config` value of a setting left at its default; `$value` is that default.
cli-config-default = { $value } (default)
# `nudo config set` and `unset`: `$key` is the setting's name.
cli-config-saved = Saved { $key }.
# `nudo config set` of a setting nudod reads: the local nudod was restarted to apply it.
cli-config-restarted = Restarted the local nudod to apply it.
# `nudo config set` of a setting nudod reads, with autostart off; `$key` is the setting's
# name.
cli-config-note-restart-yourself = Note: { $key } is read by nudod and autostart is off: restart the local nudod yourself to apply it.
# Hint of `nudo config set` after the local nudod was restarted but did not pick up the
# change; `$key` is the setting's name.
cli-config-saved-not-applied = { $key } is saved in the config file, but the local nudod has not picked it up.
# Warning of `nudo config`; `$keys` lists names the file has that this version does not know.
cli-config-unknown-keys-ignored = { $keys }: unknown keys, ignored (written by another version of nudo?)
# `nudo config set` of a setting nudod reads while a remote server is used; `$key` is the
# setting and `$server` the server's address.
cli-config-note-remote = Note: { $key } is read by nudod, which runs at { $server }; set it there.
# Error when the config file's path cannot be worked out. `HOME` and `NUDO_CONFIG` are
# environment variables and stay.
cli-config-no-location = cannot find the config file location; set HOME or NUDO_CONFIG
# Error of `nudo config set remote`. `nudo login <url>` is a command and stays.
cli-config-remote-is-a-list = The remote servers are a list: `nudo login <url>` adds one, the dashboard's Settings tab switches between them and removes them, or edit the file
# Error of `nudo config`: `$key` is what the user typed and `$keys` the names that exist, one
# per line.
cli-config-unknown-key =
    unknown key '{ $key }'. Known keys:
    { $keys }
# Error: `$path` is the config file and `$reason` the system's explanation.
cli-config-cannot-read = cannot read { $path }: { $reason }
# Error: `$path` is the config file and `$reason` what is wrong in it.
cli-config-invalid-file = invalid { $path }: { $reason }
# Error when a `nudo config set` would leave the file invalid; `$reason` says why.
cli-config-invalid-result = invalid result: { $reason }
# Error: `$path` is the config folder and `$reason` the system's explanation.
cli-config-cannot-create = cannot create { $path }: { $reason }
# Error: `$path` is the config file and `$reason` the system's explanation.
cli-config-cannot-write = cannot write { $path }: { $reason }
# Error: `$message` is the first failure, already worded; `$path` the temporary file left
# behind and `$reason` why it could not be removed.
cli-config-tmp-left = { $message }; the temporary file { $path } may hold the token and could not be removed ({ $reason }): delete it by hand
# `$key` is a setting name and `$value` what the user typed.
cli-config-needs-bool = '{ $key }' takes true or false, not '{ $value }'
# Error of `nudo config set`: `$key` is a setting, `$values` the values it takes (joined by
# commas) and `$value` what the user typed.
cli-config-needs-one-of = '{ $key }' takes { $values }, not '{ $value }'
# Error of `nudo config set`: `$key` is a setting and `$value` what the user typed.
cli-config-needs-number = '{ $key }' takes a whole number, not '{ $value }'

## CLI: watch

# Hint after a failure: no project here. Names commands the user can type.
cli-hint-no-project-watch = run `nudo init` to make this directory a project, or use `nudo watch --all`
# `nudo watch`: a task was created; `$id` is its short id.
# `$title` is the task's title.
watch-task-created = task { $id } created: { $title }
# `nudo watch`: a task changed.
# `$id` is the task's short id and `$title` its title.
watch-task-updated = task { $id } updated: { $title }
# `nudo watch`: a task was deleted.
# `$id` is the task's short id.
watch-task-deleted = task { $id } deleted
# `nudo watch`: a project changed.
# `$name` is the project's name.
watch-project-updated = project { $name } updated
# `nudo watch`: a project was deleted; `$id` is its full id.
watch-project-deleted = project { $id } deleted
# `nudo watch`: the labels of a project changed; `$id` is its full id.
watch-labels-changed = labels of project { $id } changed
# `nudo watch`: a comment was added to the task `$id`; `$body` is its first line, with an ellipsis if it goes on.
# `$author` is who wrote the comment.
watch-comment = comment on { $id } by { $author }: { $body }
# `nudo watch`: the line after a reconnection, and when the server says the events were missed. `resync` stays as it is.
watch-resync = resync: events may have been missed
# `nudo watch`, to stderr: the connection dropped and is retried; `$reason` says why.
watch-lost = connection lost ({ $reason }); trying again
# `nudo watch --since`, to stderr: the server keeps no event log, so it cannot start after the cursor and the watch starts over.
watch-since-unsupported = the server cannot resume from a cursor; starting over, events may have been missed
# `nudo watch` failed to connect, or lost its session; `$reason` says why.
watch-err-connect = cannot follow the events: { $reason }

## TUI: views and sections

# Name of a view in the sidebar and the header.
tui-view-today = Today
# Name of a view in the sidebar and the header: every task with a future due date.
tui-view-upcoming = Upcoming
# Name of a view in the sidebar and the header: all open tasks of all projects.
tui-view-all = All
# Name of the inbox project, only used in the help popup (the sidebar shows the
# project's own name).
tui-view-inbox = { inbox-name }

# Section header in the task list: tasks due before today.
tui-section-overdue = Overdue
# Section header in the task list: tasks due today.
tui-section-today = Today
# Section header in the task list: tasks due after today (several dates in one section).
tui-section-upcoming = Upcoming
# Section header in the task list: tasks without a due date.
tui-section-no-date = No date
# Section header in the task list: tasks that are done.
tui-section-completed = Completed
# Section header in the task list: tasks completed today.
tui-section-completed-today = Completed today
# Section header in the task list: tasks completed yesterday.
tui-section-yesterday = Completed yesterday
# Section header in the Upcoming view for the day after today.
tui-section-tomorrow = Tomorrow
# Section header: how many more tasks of the section exist than are shown.
# `$count` is how many tasks are left out.
tui-section-more = { $count } more

## TUI: list

# Centered in the task list when the view has no tasks. `a` is the key that adds one, and
# stays.
tui-empty-list = Nothing here. Press a to add a task.
# Centered in the empty inbox when there is no open task anywhere: what a project is, how one is made, and that `a` adds to the inbox. `nudo` and `nudo init` are commands, and `a` is a key: they stay.
tui-welcome-inbox = No tasks yet. A project gathers the tasks of a git repo or a folder: open `nudo` inside a git repo and it creates one, or run `nudo init` in a folder. Meanwhile, press "a" to add tasks to the inbox.
# The same as `tui-welcome-inbox` for a TUI that follows the terminal in focus (`--follow`), where a project opens by focusing a terminal in a git repo. `nudo init` is a command and `a` is a key: they stay.
tui-welcome-inbox-follow = No tasks yet. A project gathers the tasks of a git repo or a folder: focus a terminal in a git repo and its project opens here, or run `nudo init` in a folder. Meanwhile, press "a" to add tasks to the inbox.
# Centered in an empty project when there is no open task anywhere. `$name` is the project's name. `a` is the key that adds a task, and stays.
tui-welcome-project = This is the project of { $name }: the tasks of this repo or folder go here. Press a to add the first one.
# Centered in the task list when the factory view has no tasks. It adds none, so it does
# not say to press a.
tui-empty-factory = Nothing in the factory.
# Centered in the task list when a search finds nothing.
tui-empty-search = No tasks match the search.
# Centered in the task list while the tasks load.
tui-loading = Loading…
# Under the error shown in the list when the first load failed. `r` and `q` are keys and stay.
tui-start-retry = Press r to try again, or q to quit.
# Under the error shown in the list when the connection stopped for good. `q` is a key and
# stays.
tui-start-quit = Press q to quit.
# Footer notice after a key that writes, while the write has not been answered.
tui-saving = Saving… other changes will wait.

# List's top edge, without `tui.icons`: the button that opens the label filter, and the
# one that switches the factory view (tasks grouped by stage). Each is drawn in a box.
tui-header-labels-button = labels
# Label of the button in the list's top edge that switches the factory view; key `f`.
tui-header-factory-button = factory
# Header, among the filters: which completed tasks the list shows (see the
# `tui-done-*` messages).
# `$what` is one of the `tui-done-*` messages.
tui-header-done = done: { $what }
# Which completed tasks the list shows; follows "done:" in the header.
tui-done-recent = today/yesterday
# Which completed tasks the list shows: all of them. Follows `done:` in the header.
tui-done-all = all
# Which completed tasks the list shows: none. Follows `done:` in the header.
tui-done-none = none
# Which completed tasks the list shows: those of today. Follows `done:` in the header.
tui-done-today = today
# Footer notice after pressing `c`; `$what` is one of the `tui-done-*` messages.
tui-done-shown = Completed tasks shown: { $what }
# Footer notice after `f` turns the factory view on.
tui-factory-on = Factory view: tasks by stage
# Footer notice after `f` turns the factory view off.
tui-factory-off = Usual view
# Status line when `f` is pressed in a project that has only the stages every project has.
tui-factory-hint = This project has no factory yet. Set one up with p › 4 Factory.
# Status line when `f` is pressed in Today, Upcoming or All, which have no factory view.
tui-factory-hint-all = The factory view is per project: open one and press f.
# Layout of the factory view, in its popup and on the button of the list: a kanban or a
# list depending on the width.
tui-factory-layout-auto = auto
# Layout of the factory view, as `tui-factory-layout-auto`: one list with a section per stage.
tui-factory-layout-list = list
# Layout of the factory view, as `tui-factory-layout-auto`: one column per stage.
tui-factory-layout-kanban = kanban
# Footer notice after choosing the layout of the factory view; `{ $what }` is its name.
tui-factory-layout-set = Factory view: { $what }

## TUI: connection and header

# Header: the live connection to the server is being established.
tui-live-connecting = connecting
# Header: the server refused the session (HTTP 401).
tui-live-unauthorized = unauthorized
# Header: the server refused access (HTTP 403).
tui-live-forbidden = forbidden
# Header: the server blocked this address for failing to log in too often (HTTP 429).
tui-live-blocked = blocked
# The session was revoked: the TUI stops trying.
tui-live-revoked = session revoked: run `nudo login`
# Header: the server cannot be reached.
tui-live-unreachable = server unreachable
# Header: the server answered something that is not valid HTTP.
tui-live-transport = no valid answer
# `$reason` is why the connection failed, as the HTTP client words it.
live-transport-reason = no valid answer: { $reason }
# `$code` is the HTTP status code.
tui-live-offline-http = offline (HTTP { $code })
# Header: the live connection dropped for no known reason.
tui-live-offline = offline
# Header, where the server's name goes: the server runs on this same machine.
tui-server-local = local
# Header: the server speaks an older API level than this client.
tui-server-older = server outdated
# Header: the server speaks a newer API level than this client.
tui-server-newer = server newer
# Header: a newer version of nudo exists, after an arrow; it opens the versions dialog. Also beside the version in that dialog. $version is the version, such as 0.3.0.
tui-update-available = v{ $version }
# Header: the binary on disk was replaced while nudo ran, after an arrow that goes round; it opens the versions dialog. Also beside the version in that dialog. $version is the version, such as 0.3.0.
tui-update-installed = v{ $version }
# The update command of a nudo installed with the installer script: $url is the address of the installer script.
tui-update-installer = run the installer again: { $url }
# The update command of nudo and nudod installed with the installer scripts: $url is the address of the two scripts, as a shell pattern.
tui-update-installers = run the nudo and nudod installers again: { $url }
# Header: tag after the name of a project that is a git repo.
tui-project-git = git

## TUI: dates

# Abbreviated weekday (Monday) in a date such as `Wed 7 Oct`; see `tui-date-weekday-short`.
tui-weekday-mon = Mon
# Abbreviated weekday (Tuesday) in a date such as `Wed 7 Oct`; see `tui-date-weekday-short`.
tui-weekday-tue = Tue
# Abbreviated weekday (Wednesday) in a date such as `Wed 7 Oct`; see `tui-date-weekday-short`.
tui-weekday-wed = Wed
# Abbreviated weekday (Thursday) in a date such as `Wed 7 Oct`; see `tui-date-weekday-short`.
tui-weekday-thu = Thu
# Abbreviated weekday (Friday) in a date such as `Wed 7 Oct`; see `tui-date-weekday-short`.
tui-weekday-fri = Fri
# Abbreviated weekday (Saturday) in a date such as `Wed 7 Oct`; see `tui-date-weekday-short`.
tui-weekday-sat = Sat
# Abbreviated weekday (Sunday) in a date such as `Wed 7 Oct`; see `tui-date-weekday-short`.
tui-weekday-sun = Sun

# Abbreviated month (January) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-jan = Jan
# Abbreviated month (February) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-feb = Feb
# Abbreviated month (March) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-mar = Mar
# Abbreviated month (April) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-apr = Apr
# Abbreviated month (May) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-may = May
# Abbreviated month (June) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-jun = Jun
# Abbreviated month (July) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-jul = Jul
# Abbreviated month (August) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-aug = Aug
# Abbreviated month (September) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-sep = Sep
# Abbreviated month (October) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-oct = Oct
# Abbreviated month (November) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-nov = Nov
# Abbreviated month (December) in a date such as `7 Oct`; see `tui-date-short`.
tui-month-dec = Dec

# A date without its year, e.g. `7 Oct`; `$day` is the day of the month and `$month`
# one of the `tui-month-*` messages.
tui-date-short = { $day } { $month }
# A date with its year but not its weekday, e.g. `7 Oct 2027`.
# `$day` is the day of the month, `$month` one of the `tui-month-*` messages and `$year` the
# year.
tui-date-short-year = { $day } { $month } { $year }
# A date with its weekday, e.g. `Wed 7 Oct`.
# `$weekday` is one of the `tui-weekday-*` messages, `$day` the day of the month and `$month`
# one of the `tui-month-*` messages.
tui-date-weekday-short = { $weekday } { $day } { $month }
# A date in full, e.g. `Wed 7 Oct 2026`.
# `$weekday` is one of the `tui-weekday-*` messages, `$day` the day of the month, `$month` one
# of the `tui-month-*` messages and `$year` the year.
tui-date-full = { $weekday } { $day } { $month } { $year }
# A date and a time of day, e.g. `today 14:32` or `7 Oct 09:10`; `$date` is a
# relative day (`tui-today`, `tui-yesterday`) or a date, `$time` is `HH:MM`.
tui-date-time = { $date } { $time }

# Due date in a task row, and relative date in the task detail.
tui-today = today
# Due date in a task row, and relative date in the task detail: the day after today.
tui-tomorrow = tomorrow
# Relative date in the task detail and in a comment's time: the day before today.
tui-yesterday = yesterday
# Task detail, after a date: `$count` days from today.
tui-in-days =
    in { $count } { $count ->
        [one] day
       *[other] days
    }
# Task detail, after a date: `$count` days before today.
tui-days-ago =
    { $count } { $count ->
        [one] day
       *[other] days
    } ago

## TUI: task detail

# Label of a field in the task detail: the task's short id.
# Fits: 8 cells.
tui-field-id = id
# Label of a field in the task detail: the project the task belongs to.
# Fits: 8 cells.
tui-field-project = project
# Label of a field in the task detail: the parent task of a subtask.
# Fits: 8 cells.
tui-field-parent = parent
# Label of a field in the task detail: the due date.
# Fits: 8 cells.
tui-field-due = due
# Label of a field in the task detail: when the task was created.
# Fits: 8 cells.
tui-field-created = created
# Label of a field in the task detail: when the task was completed.
# Fits: 8 cells.
tui-field-done = done
# Label of a field in the task detail: the task's links to issues and pull requests on a forge.
# Fits: 8 cells.
tui-field-remote = remote
# Label of a field in the task detail: the tasks this one depends on.
# Fits: 8 cells.
tui-field-depends-on = depends
# Label of a field in the task detail: the tasks that depend on this one.
# Fits: 8 cells.
tui-field-blocks = blocks
# Label of a field in the task detail: the stage of the task.
# Fits: 8 cells.
tui-field-stage = stage
# Label of a field in the task detail: the open tasks this one waits for, shown while it has
# an open dependency.
# Fits: 8 cells.
tui-field-waiting = waiting
# Pill of a task row that waits for another task.
tui-pill-blocked = waiting
# State of a remote link in the task detail, shown after its title.
tui-link-state-open = open
# State of a remote link in the task detail: closed without being merged.
tui-link-state-closed = closed
# State of a remote link in the task detail: a pull request that was merged.
tui-link-state-merged = merged
# State of a remote link in the task detail: the item no longer exists on the forge.
tui-link-state-deleted = deleted
# Heading in the task detail, above the subtasks.
tui-subtasks = Subtasks
# Heading in the task detail, above the notes.
tui-notes = Notes
# Task detail, under the Notes heading when the task has none. `n` is the key that writes
# them, and stays.
tui-notes-empty = None yet. Press n to write some.
# Heading in the task detail, above the comments, after the notes.
tui-comments = Comments
# Button at the right end of the comments' heading in the task detail; a click opens
# the input of a new comment, as `C` does.
tui-comment-button = + comment

## TUI: footer, prompts and notices

# Footer question before deleting a project. `$name` is the project's name, which
# stands out in the question; `$tasks` is the `tui-project-tasks` message.
tui-confirm-delete-project = Delete project { $name } and { $tasks }? y/n
# What goes with a project in the question above, e.g. `its 12 tasks (3 open, 9
# completed)`; `$parts` lists the counts as `tui-count-open` and `tui-count-completed`.
# `$total` is how many tasks the project has.
tui-project-tasks =
    its { $total } { $total ->
        [one] task
       *[other] tasks
    } ({ $parts })
# Footer question before deleting a task with no subtasks. `$name` is the task's
# title, which stands out in the question.
tui-confirm-delete-task = Delete task { $name }? y/n
# Asked before deleting the highlighted comment; `$name` is the start of its first line.
tui-confirm-delete-comment = Delete comment { $name }? y/n
# What a question without buttons says once answered, or withdrawn.
tui-question-answered = answered
# Under a question in the task detail: its author withdrew it. See `tui-question-answered`.
tui-question-withdrawn = withdrawn
# Button under the options of a question in the task detail: sends the option picked as its
# answer.
tui-question-send = Send
# Asked before removing a dependency of the open task; `$name` is the title of the task it depends on.
tui-confirm-delete-dependency = Remove the dependency on { $name }? y/n
# Asked before removing a task that depends on the open one; `$name` is its title.
tui-confirm-delete-dependent = Stop { $name } depending on this task? y/n
# The same question for a task with subtasks; `$subtasks` is the `tui-task-subtasks`
# message.
# `$name` is the task's title, which stands out in the question.
tui-confirm-delete-task-subtasks = Delete task { $name } and { $subtasks }? y/n
# What goes with a task in the question above, e.g. `its 3 subtasks (1 open, 2
# completed)`; `$parts` lists the counts as `tui-count-open` and `tui-count-completed`.
# `$total` is how many subtasks the task has.
tui-task-subtasks =
    its { $total } { $total ->
        [one] subtask
       *[other] subtasks
    } ({ $parts })
# Part of `tui-project-tasks`: tasks that are not done.
# `$count` is a number.
tui-count-open = { $count } open
# Part of `tui-project-tasks`: tasks that are done.
# `$count` is a number.
tui-count-completed = { $count } completed

# Prompts of the footer input. The hint, when there is one, goes in parentheses after
# the prompt, and is dropped when the terminal is narrow.
tui-prompt-add-subtask = New subtask
# Prompt of the footer input that adds a task (`a`).
tui-prompt-add = New task
# Hint in parentheses after `tui-prompt-add`.
tui-prompt-add-hint = enter adds, esc cancels
# Hint after `tui-prompt-add` while the date buttons show below the input; `tab` reaches them.
tui-prompt-add-dates-hint = enter adds, tab dates, esc cancels
# Hint after `tui-prompt-add` while the date and label buttons show below the input.
tui-prompt-add-labels-hint = enter adds, tab dates and labels, esc cancels
# Hint after the prompt of a new task while a button below the input has the focus: `space`
# toggles it, `esc` goes back to the text.
tui-prompt-add-row-hint = space applies, enter adds, esc text
# Hint after the title prompt of a task edited in its own row of the list.
tui-prompt-edit-hint = enter saves, esc cancels
# Hint of the edited task's row while the date buttons show below it; `tab` reaches them.
tui-prompt-edit-dates-hint = enter saves, tab dates, esc cancels
# Hint of the edited task's row while the date and label buttons show below it.
tui-prompt-edit-labels-hint = enter saves, tab dates and labels, esc cancels
# Hint of the edited task's row while a button has the focus: `space` toggles it, `esc` goes back to the text.
tui-prompt-edit-row-hint = space applies, enter saves, esc text
# Date button under the new-task input, written after `@` in the text (`@today`). The parser
# reads it in every language: use the same word as the date words of the language.
# Fits: 15 cells.
tui-add-date-today = today
# Date button under the new-task input, written after `@`: the day after today. The parser
# reads it in every language.
# Fits: 15 cells.
tui-add-date-tomorrow = tomorrow
# Date button under the new-task input, written after `@`: two days from today. The parser
# reads this exact form.
# Fits: 15 cells.
tui-add-date-plus2d = +2d
# Date button under the new-task input, written after `@`: the next Monday. The parser reads
# it in every language.
# Fits: 15 cells.
tui-add-date-monday = monday
# Button at the end of the rows below the new-task input that opens the labels popup; `$count`
# labels are not shown (0: all are).
tui-add-more =
    { $count ->
        [0] more…
       *[other] +{ $count } more…
    }
# Prompt for the title of an existing task.
tui-prompt-title = Title
# Prompt of the footer input that sets a task's due date (`d`).
tui-prompt-due = Due
# Hint after `tui-prompt-due`: examples of what can be typed, which the parser reads, and what
# an empty text does. The words and `+3d` must be ones it accepts.
tui-prompt-due-hint = today, friday, +3d, 2026-10-20; empty clears
# Prompt of the footer input that writes a task's notes (`n`).
tui-prompt-notes = Notes
# Prompt of the input of a new comment (`C`).
tui-prompt-comment = Comment
# Prompt of the input of a reply to a comment (`r` on a highlighted one).
tui-prompt-reply = Reply
# Prompt of the input that edits a comment (`e` on a highlighted one).
tui-prompt-edit-comment = Edit comment
# Hint after `tui-prompt-notes`. `alt+enter` and `ctrl+j` are keys and stay.
tui-prompt-notes-hint = enter saves, alt+enter or ctrl+j for a new line
# Prompt of the footer input that renames a project (`e` in the sidebar).
tui-prompt-project-name = Project name

# Footer notice about changes made elsewhere (another client); several are joined with
# commas. `$count` tasks were created in project `$name`.
tui-elsewhere-created =
    +{ $count } { $count ->
        [one] task
       *[other] tasks
    } in { $name }
# Footer notice about changes made elsewhere: tasks changed or deleted in project `$name`.
# `$count` is how many tasks.
tui-elsewhere-changed =
    { $count } { $count ->
        [one] task
       *[other] tasks
    } changed in { $name }

# Footer notice after a change that `u` can take back.
# `$message` is the notice of the change, such as `tui-task-done`.
tui-undoable = { $message }, u to undo
# Footer notice after pressing `u`; `$what` is one of the `tui-undo-*` messages.
tui-undone = Undone: { $what }
# Same, when more changes can be taken back.
# `$what` is one of the `tui-undo-*` messages.
tui-undone-more = Undone: { $what }, u to undo more
# Footer notice after selecting text in the task detail with the mouse.
tui-copied = Copied
# Footer error when a link (or `-`) leads to a task that is no longer loaded.
tui-link-gone = That task is no longer here
# Footer error when a link (or `-`) leads to a task the factory view hides, because it has no stage.
# Footer notice when `-` has nowhere to go back to.
tui-history-empty = No task link to go back from
# Footer notice when `]` or `[` finds no link in the task detail.
tui-no-links = No links here
# Footer notice when a link is clicked or chosen over SSH: its address is copied instead.
tui-link-copied-ssh = Link copied: over SSH, nudo cannot open it on your machine
# Question in the footer before opening a linked file that can run or install something.
# `$path` is the full path or address of the file.
tui-link-ask-runs = Opening { $path } may run something. Open it? y/n
# Question in the footer before opening a linked file that is on another computer.
# `$path` is the address or full path of the file.
tui-link-ask-elsewhere = { $path } is on another machine. Open it? y/n
# Footer error when a link to a file is opened and the file no longer exists.
tui-link-file-gone = That file is not there any more
# Footer error when the system's opener (open, xdg-open) cannot start.
# `$error` is the system's explanation.
tui-link-open-failed = Could not open the link: { $error }
# Footer error when the config file changed while the TUI was open and could not be
# loaded; the previous settings stay.
# `$error` says why it failed.
tui-settings-reload-failed = Could not reload the settings, the previous ones stay: { $error }
# Footer notices when following a link to a task drops what hid it.
# Footer notice when following a link to a task drops the label filter that hid it.
# What `u` took back: the completion of a task.
tui-undo-done = done
# What `u` took back: the deletion of a task, as in `Undone: delete`.
tui-undo-delete = delete
# What `u` took back: moving a task to another project or parent, as in `Undone: move`.
tui-undo-move = move
# What `u` took back: the change of a task's parent, as in `Undone: parent change`.
tui-undo-reparent = parent change
# What `u` took back: the change of a due date, as in `Undone: due date`.
tui-undo-due = due date
# What `u` took back: the change of a task's labels, as in `Undone: labels`.
tui-undo-labels = labels
# What `u` took back: several changes made at once, as in `Undone: 3 changes`; `$count` is how many.
tui-undo-many = { $count } changes
# Footer notice when `u` is pressed and nothing can be taken back.
tui-nothing-to-undo = Nothing to undo

# Footer notice after marking a task done; `$title` is the task's title.
tui-task-done = Done: { $title }
# Footer notice after reopening a completed task; `$title` is the task's title.
tui-task-reopened = Reopened: { $title }
# Footer notice after adding a task; `$id` is its short id.
tui-task-added = Added { $id }
# Footer notice after moving a task; `$project` is the destination project's name.
tui-task-moved = Moved to { $project }
# Footer while a range of tasks is marked; `$count` is how many. The keys are not translated.
tui-selection-count = { $count } tasks selected · m move · del delete · esc clear
# Footer notice after moving a range of tasks; `$count` is how many.
tui-tasks-moved-many = Moved { $count } tasks
# Subtitle of the label picker opened over a range of marked tasks; `$count` is how many.
tui-labels-title-many = { $count } tasks
# Footer notice after saving labels on a range of marked tasks; `$count` is how many.
tui-labels-saved-many = Labels saved on { $count } tasks
# Footer notice after `o` hands a range of tasks to agents; `$count` is how many.
tui-stage-open-set-many = { $count } handed to agents (open)
# Footer notice after `o` on a range sends tasks back to needs-input because they have open questions; `$count` is how many.
tui-stage-needs-input-set-many = { $count } back in needs-input: they have open questions
# Footer notice after `o` takes a range of tasks back from agents; `$count` is how many.
tui-stage-open-cleared-many = { $count } taken back from agents
# Footer notice after `o` on a range left tasks out (completed, or in another stage); `$count` is how many.
tui-stage-skipped-many = { $count } left as they were
# Footer notice after making a task a subtask; `$parent` is the parent's title, in quotes.
tui-task-nested = Now a subtask of “{ $parent }”
# Footer notice after making a subtask a top-level task.
tui-task-unnested = Now a top-level task
# Footer notice after deleting a task.
tui-task-deleted = Deleted
# Asked before deleting a range of marked tasks, with no subtasks to count; `$count` is
# how many tasks.
tui-confirm-delete-tasks = Delete { $count } tasks? y/n
# The same question when they have subtasks; `$count` is how many tasks and `$subtasks` is
# the `tui-tasks-subtasks` message.
tui-confirm-delete-tasks-subtasks = Delete { $count } tasks and { $subtasks }? y/n
# What goes with a range of tasks in the question above, e.g. `their 5 subtasks (2 open, 3
# completed)`; `$parts` lists the counts as `tui-count-open` and `tui-count-completed`.
# `$total` is how many subtasks they have.
tui-tasks-subtasks =
    their { $total } { $total ->
        [one] subtask
       *[other] subtasks
    } ({ $parts })
# Footer notice after deleting a range of tasks; `$count` is how many.
tui-tasks-deleted-many = Deleted { $count } tasks
# Footer notice after renaming a project; `$name` is the new name.
tui-project-renamed = Renamed to { $name }
# Footer notice after deleting a project; `$name` is its name.
tui-project-deleted = Deleted { $name }
# The question before deleting a project or a task could not open, as the user moved
# on; `$name` is its name or title.
tui-delete-dropped = Delete of { $name } not started: press del again
# Footer notice after setting a due date; `$date` is the date, in the form of `tui-date-full`
# or a relative day.
tui-due-set = Due { $date }
# Footer notice after removing a due date.
tui-due-cleared = Due date cleared
# Footer notice after `o` hands a task to agents: its stage becomes open.
tui-stage-open-set = Handed to agents (open)
# Footer notice after `o` hands a task to agents whose issue is still open; `$issue` is the
# issue's number on the forge.
tui-stage-open-set-issue = Handed to agents (open); its issue { $issue } is still open on the forge
# Footer notice after `o` takes a task back from agents.
tui-stage-open-cleared = Taken back from agents
# Footer notice when a task goes back to the needs-input stage because it still has open
# questions.
tui-stage-needs-input-set = Back in needs-input: it has open questions
# Footer notice after saving a task's notes.
tui-notes-saved = Notes saved
# Footer notice after adding a comment.
tui-comment-added = Comment added
# Footer notice after adding a comment to a task in the ready stage. `o` is the key and stays.
tui-comment-added-ready = Comment added. The task is ready: press o to send it back to open
# Footer notice after answering the last open question of a task: it goes back to the open
# stage.
tui-comment-added-open = Reply sent: no questions left, the task goes back to open
# Footer notice after editing a comment.
tui-comment-edited = Comment edited
# Footer notice after deleting a comment.
tui-comment-deleted = Comment deleted
# Footer notice after adding a dependency to a task.
tui-dependency-added = Dependency added
# Footer notice after removing a dependency from a task.
tui-dependency-removed = Dependency removed
# Footer notice after saving a task's labels in the label picker.
tui-labels-saved = Labels saved
# Footer notice after clicking a label's pill in the task detail, which takes
# the label off the task; `$name` is the label's name.
tui-label-removed = Removed label { $name }
# Footer notice after choosing the labels to filter the list by; `$labels` are
# their names, separated by commas.
tui-label-filter-set = Showing tasks labelled { $labels }
# Footer notice after clearing the label filter of the list.
tui-label-filter-cleared = Label filter cleared

# Footer error when `e` renames the inbox in the sidebar.
tui-error-inbox-rename = The inbox can't be renamed
# Footer error when deleting the inbox in the sidebar.
tui-error-inbox-delete = The inbox can't be deleted
# Footer error when `m` finds no project or task to move to.
tui-error-no-move-target = There is nowhere to move it to
# Footer error when `D` finds no other open task to depend on.
tui-error-no-depend-target = There is no other open task to depend on
# Footer error when `o` is pressed on a completed task.
tui-error-open-completed = A completed task can't be opened for agents
# Footer error when `o` is pressed on a task in another stage; `$stage` is the stage's name,
# in quotes. The stage names `needs-input`, `open` and `ready` are the ids of the stages.
tui-error-open-in-stage = Its stage is “{ $stage }”: only a task with no stage, one in needs-input, an open one or a ready one can be toggled
# Footer error when moving under a task and the server is too old to change a parent. `nudod`
# stays.
tui-error-parent-unsupported = This nudod does not support changing the parent; update it
# Footer error when a task with subtasks is moved under another task.
tui-error-has-subtasks = That task has subtasks, so it cannot become one
# Footer notice when the task a new subtask was typed in is no longer the open one, or the
# task it would go under is no longer in it.
tui-add-parent-gone = The task it was going under is no longer here: the subtask was discarded
# Footer notice when the task being edited in its row leaves the list.
tui-edit-row-gone = The task left the list: the edit was discarded
# Footer error when a title is saved empty.
tui-error-title-empty = the title is empty
# Footer error when `j`/`k` reorders a completed task.
tui-error-completed-no-order = Completed tasks have no manual order
# Footer error when `j`/`k` reorders a task outside a project's own view (Today, Upcoming or
# All).
tui-error-order-in-project = Order is set within a project; open one
# Footer error when `j`/`k` reorders a task in the Overdue or Upcoming section, which are
# sorted by due date.
tui-error-order-by-due = Overdue and Upcoming are sorted by due date
# Footer error when `j`/`k` reorders a task while the factory view groups tasks by stage.
tui-error-order-by-stage = Tasks in a stage are ordered by when they entered it
# Footer error when `j`/`k` reorders a task among search results.
tui-error-order-in-search = Results are ranked, not ordered; clear the search first
# Footer error when the task an action meant is gone (deleted elsewhere).
tui-error-task-not-found = task not found
# Error when the comment an action meant is gone (deleted elsewhere).
tui-error-comment-not-found = comment not found
# Footer error when a task could not be added; `$title` is the text typed and `$error` why it
# failed.
tui-error-add-failed = Could not add “{ $title }”: { $error }
# Printed on leaving, after a save that did not end, when the input still held text and keys
# that would have written were dropped; `$text` is that text.
tui-error-unsent-text = Not saved: “{ $text }”
# Printed on leaving, after a save that did not end: keys that would have written were dropped.
tui-error-unsent = What you did after the failed save was not saved
# Error when the thread that talks to the server stopped. `nudo` stays.
tui-error-worker = the background worker stopped; restart nudo
# Printed after leaving with a second ctrl+c while a save had not ended.
tui-write-unknown = Left while a save was still on its way: it may or may not have reached the server.
# Footer error when the server did not answer a save.
tui-write-no-answer = The save got no answer: it may or may not have reached the server.
# Shown when the terminal UI cannot start; `$error` is the system's explanation.
tui-error-terminal = cannot start the terminal UI: { $error }
# Printed after the screen is restored when a background thread panicked; `$message` is the panic.
tui-background-panic = a background thread of nudo failed: { $message }
# `$program` is the editor's command and `$status` how it ended.
tui-error-editor-exited = { $program } exited with { $status }; nothing saved
# `$error` is the system's explanation.
# `$program` is the editor's command.
tui-error-editor-run = cannot run { $program }: { $error }
# Question in the footer when `u` in the versions dialog asks to update.
tui-confirm-upgrade = Update nudo and nudod now? y/n
# Same, when `$count` unsaved drafts would be lost by relaunching.
tui-confirm-upgrade-drafts =
    Update nudo and nudod now? { $count ->
        [one] 1 unsaved draft will be lost
       *[other] { $count } unsaved drafts will be lost
    }. y/n
# Question in the footer when `r` in the versions dialog asks to start nudo again, which was updated elsewhere.
tui-confirm-relaunch = Relaunch nudo now? y/n
# Same, when `$count` unsaved drafts would be lost by relaunching.
tui-confirm-relaunch-drafts =
    Relaunch nudo now? { $count ->
        [one] 1 unsaved draft will be lost
       *[other] { $count } unsaved drafts will be lost
    }. y/n
# Printed on the plain terminal when the update from the TUI failed, before it waits for a key.
tui-upgrade-press-key = The update did not work. Press any key to go back to nudo.
# `$status` is how `nudo upgrade` ended.
tui-error-upgrade-exited = the update ended with { $status }
# `$program` is the nudo that updates; `$error` is the system's explanation.
tui-error-upgrade-run = cannot run { $program }: { $error }
# The TUI cannot tell where its own program is, so it cannot update it.
tui-error-upgrade-exe = cannot find the nudo program to update
# The update worked but starting the new nudo failed; `$program` is its path, `$error` the system's explanation.
tui-error-relaunch = nudo was updated, but { $program } did not start again: { $error }

# Printed on the plain terminal while the notes are edited in the editor.
# `$title` is the task's title and `$editor` the editor's command.
tui-editing-notes =
    Editing the notes of “{ $title }” in { $editor }.
    Save and close the file to return to nudo.

# Printed on the plain terminal while a comment is edited in the editor.
# `$title` is the task's title and `$editor` the editor's command.
tui-editing-comment =
    Editing a comment on “{ $title }” in { $editor }.
    Save and close the file to return to nudo.

## TUI: pickers and help

# Destination picker: nothing matches what is typed.
tui-picker-no-match = No match
# Title of the picker that moves a task; `$title` is the task's title.
tui-picker-move-title = Move “{ $title }”
# Foot of the move picker. Items are split on ` · `, each into its key and what it does on its
# first space, so keep both. The key names are not translated.
tui-picker-move-hint = enter move · esc cancel
# Title of the picker that moves a range of tasks; `$count` is how many.
tui-picker-move-many-title = Move { $count } tasks
# Title of the picker that sets the theme (Settings tab).
tui-picker-theme-title = Theme
# Foot of the theme picker; same format as `tui-picker-move-hint`.
tui-picker-theme-hint = enter set · esc restore
# Line under the theme picker's list: `◐` marks dark themes and `◑` light ones; the others
# follow the terminal's colours.
tui-picker-theme-note = ◐ dark · ◑ light · no mark: follows the terminal
# Title of the popup that chooses the layout of the factory view (`F`).
tui-picker-factory-layout-title = Factory layout
# Foot of that popup; same format as `tui-picker-move-hint`.
tui-picker-factory-layout-hint = enter set · esc close
# Line under that popup's list: what the `auto` layout does.
tui-picker-factory-layout-note = auto: kanban when three columns fit
# Rows of the move picker: `$title` is a task to move under, `$name` a project.
tui-picker-no-parent = No parent task
# Row of the move picker: the task `$title` that the moved task goes under.
tui-picker-parent = Under: { $title }
# Row of the move picker: the project `$name` the task moves to.
tui-picker-project = Project: { $name }
# Title of the picker that adds a dependency; `$title` is the task that will depend on the one chosen.
tui-picker-depend-title = Make “{ $title }” depend on
# Foot of the dependency picker; same format as `tui-picker-move-hint`.
tui-picker-depend-hint = enter add · esc cancel
# Heading of the label picker, above the task's title, or the new task's.
tui-labels-heading = Assign labels
# Format of the label picker's hints (this one and those below): items are split on " · ", and each into its key and what it does on its first space, so keep both.
# Label picker once an arrow chose a row: `space` (or `tab`) checks it, `enter` saves.
tui-labels-hint = space check · enter save · esc cancel
# Label picker hint before an arrow chooses a row, while `space` types a space: `↓` chooses one.
tui-labels-hint-typed = ↓ choose · enter save · esc cancel
# Label popup opened from the new-task input, once an arrow chose a row: `space` (or `tab`) checks it, `enter` takes them back.
tui-labels-draft-hint = space check · enter done · esc cancel
# Same before an arrow chooses a row, while `space` types a space.
tui-labels-draft-hint-typed = ↓ choose · enter done · esc cancel
# Label picker: the row that creates a label of the name typed, `$name`.
tui-labels-create = Create “{ $name }”
# Label picker: the task's project has no labels and nothing is typed.
tui-labels-none = No labels in this project yet: type one
# Title of the picker that chooses the labels to filter the list by.
tui-label-filter-title = Filter by labels
# Label filter picker: a task must have every label checked. Same format as the label picker's hints: items split on " · ", key and what it does on the first space.
tui-label-filter-hint = space check · enter filter · esc cancel
# Label filter picker hint before an arrow chooses a row, while `space` types a space.
tui-label-filter-hint-typed = ↓ choose · enter filter · esc cancel
# Label filter picker: no task the view can show has labels.
tui-label-filter-none = No labels to filter by

# The `esc` at the right of a popup's heading.
tui-popup-esc = esc
# Heading of the help popup.
tui-help-heading = Keys
# Heading of a group of keys in the help popup: moving.
tui-help-group-navigation = Navigation
# Heading of a group of keys in the help popup: switching views.
tui-help-group-views = Views
# Heading of a group of keys in the help popup: working on tasks.
tui-help-group-tasks = Tasks
# Heading of a group of keys in the help popup: notes and comments.
tui-help-group-notes = Notes and comments
# Heading of a group of keys in the help popup: labels and search.
tui-help-group-labels = Labels and search
# Heading of a group of keys in the help popup: the screen layout.
tui-help-group-screen = Screen
# Heading of a group of keys in the help popup: the rest.
tui-help-group-general = General
# Keys at the foot of the help popup when everything fits.
tui-help-hint = esc close
# Keys at the foot of the help popup when it scrolls.
tui-help-hint-scroll = ↑↓ scroll · esc close
# Heading of the release notes popup after an update. $version is the version, such as 0.3.0.
tui-news-heading = What's new in v{ $version }
# Heading of the release notes popup when it tells about several versions, each under its own number.
tui-news-heading-many = What's new
# Keys at the foot of the release notes popup when everything fits.
tui-news-hint = enter ok
# Keys at the foot of the release notes popup when it scrolls.
tui-news-hint-scroll = ↑↓ scroll · enter ok
# Release notes popup, opened with `w`, when no version has notes yet.
tui-news-empty = Nothing to show yet.
# Release notes popup, version 0.3.0, note 1: the bold title of the change.
news-0-3-0-1-title = `nudo upgrade` updates nudo
# Release notes popup, version 0.3.0, note 1: the line or two under its title.
news-0-3-0-1-body = It updates nudo and nudod through the channel they were installed with (Homebrew, cargo or the installer) and restarts the local server. `u` in the versions dialog (`v`) does it from the TUI and relaunches it in the same place.
# Release notes popup, version 0.3.0, note 2: the bold title of the change.
news-0-3-0-2-title = A running nudo notices updates
# Release notes popup, version 0.3.0, note 2: the line or two under its title.
news-0-3-0-2-body = When its binary is updated underneath an open TUI, the header shows ↻ and the new version. Press `r` in the versions dialog (`v`) to relaunch it.
# Release notes popup, version 0.3.0, note 3: the bold title of the change.
news-0-3-0-3-title = More stage colours, tidier factory
# Release notes popup, version 0.3.0, note 3: the line or two under its title.
news-0-3-0-3-body = The stage colour picker offers 18 more fixed colours, and the factory view hides the stages that have no tasks.
# Release notes popup, version 0.3.1, note 1: the bold title of the change.
news-0-3-1-1-title = The default theme takes nudo's colours
# Release notes popup, version 0.3.1, note 1: the line or two under its title.
news-0-3-1-1-body = The accent is the logo's lime and the links in the notes its cyan. With `nudo config set tui.background theme` the TUI is also drawn on the logo's dark background.
# Release notes popup, version 0.4.0, note 1: the bold title of the change.
news-0-4-0-1-title = Factory stages answer to the mouse and `e`
# Release notes popup, version 0.4.0, note 1: the line or two under its title.
news-0-4-0-1-body = In the dashboard's Factory tab, click a stage to select it and press `e` (or double-click) to rename it; `open` always stays first. Labels are renamed with `e` too.
# Release notes popup, version 0.4.0, note 2: the bold title of the change.
news-0-4-0-2-title = The factory belongs to projects
# Release notes popup, version 0.4.0, note 2: the line or two under its title.
news-0-4-0-2-body = The factory view and its header button only appear inside a project. Handing a task with no stage to agents with `o`, in a project that has stages but no factory, offers to set it up.
# Release notes popup, version 0.4.0, note 3: the bold title of the change.
news-0-4-0-3-title = `-` brings the due date forward
# Release notes popup, version 0.4.0, note 3: the line or two under its title.
news-0-4-0-3-body = `-` brings the due date forward one day, the counterpart of `+`, even if the task becomes overdue. Going back moves from `-` to `'`.
# Release notes popup, version 0.4.1, note 1: the bold title of the change.
news-0-4-1-1-title = `nudo uninstall` takes nudo away
# Release notes popup, version 0.4.1, note 1: the line or two under its title.
news-0-4-1-1-body = `nudo uninstall` stops the local server and removes nudo and nudod the way they were installed. Your tasks stay unless you add `--purge`; `--dry-run` shows what it would do.
# Release notes popup, version 0.4.2, note 1: the bold title of the change.
news-0-4-2-1-title = The side panel creates the project
# Release notes popup, version 0.4.2, note 1: the line or two under its title.
news-0-4-2-1-body = The side panel (`nudo --follow`, the Herdr mod's panel) now creates and opens the project of a git repo that has none yet, like plain `nudo` does there.
# Release notes popup, version 0.4.2, note 2: the bold title of the change.
news-0-4-2-2-title = A calmer start outside a project
# Release notes popup, version 0.4.2, note 2: the line or two under its title.
news-0-4-2-2-body = Outside any project, nudo starts on the inbox (`nudo -a` still opens All). A new user with no tasks gets a welcome in the inbox and in an empty project, and the sidebar says "No projects" when there are none.
# Release notes popup, version 0.4.3, note 1: the bold title of the change.
news-0-4-3-1-title = The CLI wears your theme
# Release notes popup, version 0.4.3, note 1: the line or two under its title.
news-0-4-3-1-body = `nudo ls`, `search`, `standup`, `show` and the other listings use the colours of your TUI theme, with tables, symbols and Markdown notes, and every write confirms with ✓. Piped, with `NO_COLOR` or with `--json`, the output does not change. `nudo config` no longer prints your token.
# Release notes popup, version 0.4.3, note 2: the bold title of the change.
news-0-4-3-2-title = Mark several tasks at once
# Release notes popup, version 0.4.3, note 2: the line or two under its title.
news-0-4-3-2-body = `shift+↑` and `shift+↓` (or a click with a modifier key) mark a range of tasks; `m` moves them all, and `del` deletes them with one question and one undo.
# Release notes popup, version 0.4.3, note 3: the bold title of the change.
news-0-4-3-3-title = A project for a new folder
# Release notes popup, version 0.4.3, note 3: the line or two under its title.
news-0-4-3-3-body = Opening `nudo` in a folder that is in no project asks whether to create one there, as `nudo init` does.
# Release notes popup, version 0.4.3, note 4: the bold title of the change.
news-0-4-3-4-title = `nudo watch` picks up where it left off
# Release notes popup, version 0.4.3, note 4: the line or two under its title.
news-0-4-3-4-body = `nudo watch --json --since <cursor>` carries on after the last event it printed, without losing any.
# Release notes popup, version 0.5.0, note 1: the bold title of the change.
news-0-5-0-1-title = Share a project with other people
# Release notes popup, version 0.5.0, note 1: the line or two under its title.
news-0-5-0-1-body = On your own server, invite someone with `nudo user invite ana` and share a project with `nudo project share ana`. They accept with `nudo project accept` or with `I` in the TUI. Each user sees only their own projects and the ones shared with them.
# Release notes popup, version 0.5.0, note 2: the bold title of the change.
news-0-5-0-2-title = The factory as a kanban
# Release notes popup, version 0.5.0, note 2: the line or two under its title.
news-0-5-0-2-body = On a wide terminal, the factory view now draws one column per stage. `F` chooses between auto, list and kanban.
# Release notes popup, version 0.5.0, note 3: the bold title of the change.
news-0-5-0-3-title = Subtasks as deep as you need
# Release notes popup, version 0.5.0, note 3: the line or two under its title.
news-0-5-0-3-body = A subtask can have its own subtasks, at any depth. The TUI shows three levels at a time and counts the open tasks below them, as `+3`.
# Release notes popup, version 0.5.0, note 4: the bold title of the change.
news-0-5-0-4-title = Any project by its name
# Release notes popup, version 0.5.0, note 4: the line or two under its title.
news-0-5-0-4-body = `nudo add --project <name>` and `nudo ls -p <name>` work on a project from any folder.
# Release notes popup, version 0.5.0, note 5: the bold title of the change.
news-0-5-0-5-title = The database changes format
# Release notes popup, version 0.5.0, note 5: the line or two under its title.
news-0-5-0-5-body = `nudod` converts it the first time it starts, and an earlier version cannot open it any more. It leaves a backup when it stops, so stop it before you update.

# Heading of the versions dialog, opened with `v` or from the header.
tui-versions-heading = Versions
# Keys at the foot of the versions dialog when everything fits and there is no command.
tui-versions-hint = esc close
# Keys at the foot of the versions dialog when it scrolls and there is no command.
tui-versions-hint-scroll = ↑↓ scroll · esc close
# Keys at the foot of the versions dialog when everything fits and it has a command to copy.
tui-versions-hint-copy = u update · y copy · esc close
# Keys at the foot of the versions dialog when it scrolls and it has a command to copy.
tui-versions-hint-copy-scroll = ↑↓ scroll · u update · y copy · esc close
# Keys at the foot of the versions dialog when nudo was updated on disk and everything fits.
tui-versions-hint-relaunch = r relaunch · esc close
# Keys at the foot of the versions dialog when nudo was updated on disk and it scrolls.
tui-versions-hint-relaunch-scroll = ↑↓ scroll · r relaunch · esc close
# Versions dialog: nudo was updated on disk while this one ran. $version is the new version, such as 0.3.0.
tui-versions-installed = nudo v{ $version } is already installed on disk. This one is still the old version: relaunch it to use the new one.
# Versions dialog: title above the command that updates nudo.
tui-versions-command = To update, run:
# Versions dialog: the version of the server when nudo is not connected to it.
tui-versions-not-connected = not connected
# Footer message after the update command of the versions dialog was copied.
tui-versions-copied = Copied the update command
# Footer message after text selected in the versions dialog was copied.
tui-versions-copied-part = Copied the selection
# Versions dialog: the server and nudo have different versions but the same API level.
tui-versions-differs = The server and this nudo are different versions but speak the same API level, so they work together.
# Versions dialog: the server on this machine speaks an older API level than nudo.
tui-versions-older-local = The server on this machine is older than this nudo and speaks an older API level. Update it with the command below.
# Versions dialog: the server on this machine speaks an older API level than nudo and there is no newer release to install. `$server` and `$nudo` are the API levels of each.
tui-versions-older-local-restart = The server on this machine speaks an older API level ({ $server }) than this nudo ({ $nudo }). Stop it with `nudo stop` and run any command to start the installed one. If it is still older, update the nudod installed here.
# Versions dialog: a server on another machine speaks an older API level than nudo.
tui-versions-older-remote = The server runs on another machine and speaks an older API level than this nudo. It is updated where it runs; nudo cannot do it from here.
# Versions dialog: the server speaks a newer API level than nudo.
tui-versions-newer = The server speaks a newer API level than this nudo. Update nudo with the command below.
# Versions dialog: the server speaks a newer API level than nudo and no newer release of nudo is known. `$server` and `$nudo` are the API levels of each.
tui-versions-newer-unreleased = The server speaks a newer API level ({ $server }) than this nudo ({ $nudo }), but no newer release of nudo is known. The server may be an unreleased build. You can keep using this nudo and update it when the next release is out.
# Versions dialog: the server speaks a newer API level than nudo and there is no command to offer. `$server` and `$nudo` are the API levels of each.
tui-versions-newer-no-command = The server speaks a newer API level ({ $server }) than this nudo ({ $nudo }).
# Versions dialog: nudo is not connected to the server.
tui-versions-unknown = Not connected to the server, so its version is not known.

## TUI: key hints in the footer

# Each hint is a short label next to its key. The key names are not translated.
# Footer hint on `↑↓ ←→`, first in every footer: the arrows move through the panels and between them.
# Fits: 11 cells.
tui-hint-navigate = navigate
# Footer hint on `esc`: close the open task.
# Fits: 13 cells.
tui-hint-close = close
# Footer hint on `esc` in the list: clear the search filter.
# Fits: 13 cells.
tui-hint-clear = clear
# Footer hint on `x`: mark the task done.
# Fits: 15 cells.
tui-hint-done = done
# Footer hint on `x` for a completed task: mark it not done.
# Fits: 15 cells.
tui-hint-undone = undone
# Footer hint on `o`: hand the task to the factory (stage `open`).
# Fits: 15 cells.
tui-hint-open = open
# Footer hint on `o` for a task in `open` or `needs-input`: clear its stage.
# Fits: 15 cells.
tui-hint-take-back = take back
# Footer hint on `space` for a section header: collapse the section.
# Fits: 11 cells.
tui-hint-fold = fold
# Footer hint on `space` for a collapsed section header: expand it.
# Fits: 11 cells.
tui-hint-unfold = unfold
# Footer hint on `a`: add a task.
# Fits: 15 cells.
tui-hint-add = add
# Footer hint on `e`: edit the title.
# Fits: 15 cells.
tui-hint-edit = edit
# Footer hint on `e` in the sidebar: rename the project.
# Fits: 15 cells.
tui-hint-rename = rename
# Footer hint on `d`: set the due date.
# Fits: 15 cells.
tui-hint-due = due
# Footer hint on `n`: edit the notes.
# Fits: 15 cells.
tui-hint-notes = notes
# Footer hint on `C` in the open task: comment on it.
# Fits: 15 cells.
tui-hint-comment = comment
# Footer hint on `del`: delete the task.
# Fits: 13 cells.
tui-hint-delete = delete
# Footer hint on `c`: choose which completed tasks to show.
# Fits: 15 cells.
tui-hint-completed = completed
# Footer hint on `s`: search the tasks.
# Fits: 15 cells.
tui-hint-search = search
# Footer hint on `s` with the focus on the sidebar: search the projects. Also the faint word in the field while it is empty.
# Fits: 28 cells.
tui-hint-search-projects = search projects
# Footer hints while the search is typed in the header: `enter` keeps what is searched for, `esc` clears it, the arrows move through the results. Items are split on " · ", and each into its key and what it does on its first space.
tui-search-hint = enter keep · esc clear · ↑↓ results
# Footer hints while the sidebar's search is typed: `enter` opens the project highlighted, `esc` closes the search, the arrows choose. Items are split on " · ", and each into its key and what it does on its first space.
tui-sidebar-search-hint = enter open · esc close · ↑↓ choose
# Dimmed in the sidebar, below the inbox, when there are no projects.
tui-sidebar-no-projects = No projects
# Footer hint on `?`: open the help popup.
# Fits: 15 cells.
tui-hint-help = help
# Footer hint on `r` with a comment highlighted: reply to it.
# Fits: 15 cells.
tui-hint-reply = reply
# Footer hint on `j k` in the list: move the task down or up.
# Fits: 13 cells.
tui-hint-reorder = reorder

## TUI: help popup

# Each message describes the keys listed beside it in the popup.
tui-help-move = Move between tasks and panels
# Help popup: `home` and `end`, which go to the first and the last task.
tui-help-top-bottom = Top / bottom
# Help popup: `tab` and `shift+tab` go to the next and previous view of the sidebar.
tui-help-next-view = Next / prev view
# Keys 1 to 4 jump to a view.
tui-help-views = { tui-view-today }, { tui-view-upcoming }, { tui-view-all }, { tui-view-inbox }
# Help popup: `0` goes to the project the TUI started in.
tui-help-home = Starting project
# Help popup: `esc` closes the open task and clears the search.
tui-help-close = Close task, clear search
# Help popup: `]` and `[` go to the next and previous link in the task detail.
tui-help-links = Next / previous link; enter follows it
# Help popup: `-` goes back after following a link to a task.
tui-help-go-back = Back after following a link
# Help popup: `x` completes a task or reopens a completed one.
tui-help-done = Complete / reopen
# Help popup: `o` hands a task to agents (stage open) or takes it back.
tui-help-open = Hand to agents / take back
# Help popup: `space` folds the subtasks or the section. `⏵ ⏷ ⏶` are the markers that can be
# clicked.
tui-help-fold = Fold subtasks or section (click ⏵ ⏷ ⏶)
# Help popup: `a` adds a task or, in the detail, a subtask. `@fri` is how a due date is typed
# in its title; keep `@` and use a date word the parser reads.
tui-help-add = Add task or subtask (title @fri: due)
# Help popup: `e` edits the title; in the detail it edits a comment, in the sidebar it renames
# the project.
tui-help-edit = Edit title (detail: comment; sidebar: name)
# Help popup: `d` sets the due date. The examples are what the parser reads: keep `+3d`.
tui-help-due = Due: today, fri, +3d…
# Help popup: `t` sets the due date to today.
tui-help-due-today = Due today
# Help popup: `+` moves the due date one day later.
tui-help-postpone = Postpone one day
# Help popup: `-` moves the due date one day earlier.
tui-help-bring-forward = Bring forward one day
# Help popup: `n` edits the notes in the footer; for several lines it opens `$EDITOR`, which
# stays as it is.
tui-help-notes = Quick notes (several lines: $EDITOR)
# Help popup: `N` edits the notes in the editor; `$EDITOR` is an environment variable and
# stays.
tui-help-notes-editor = Notes in $EDITOR
# Help popup: `C` adds a comment to the open task.
tui-help-comment = Add a comment
# Help popup: `r` replies to the highlighted comment.
tui-help-reply = Reply to a comment
# Help popup: `m` opens the move picker, to move a task under another task or to a project.
tui-help-move-task = Move to a task or project
# Help popup: `shift+↑` and `shift+↓` mark a range of sibling tasks, which `m` moves together.
tui-help-select-range = Mark a range of tasks
# Help popup: `D` opens the picker that adds a dependency.
tui-help-depend = Depend on another task
# Help popup: `L` opens the label picker of a task; `l` also does in the open task.
tui-help-labels = Add or remove labels (open task: also l)
# Help popup: `l` opens the label filter of the list.
tui-help-label-filter = Filter by labels (esc clears)
# Help popup: `del` deletes a task; in the sidebar it deletes the project.
tui-help-delete = Delete (sidebar: project)
# Help popup: `j` and `k` move a task down and up in its list.
tui-help-reorder = Move task down / up
# Help popup: `u` takes back the last change.
tui-help-undo = Undo last change
# Key `c`: which completed tasks to show.
tui-help-cycle-done = Done: today/yesterday, all, none…
# Help popup: `f` switches the factory view, which groups tasks by stage.
tui-help-factory = Factory view: tasks grouped by stage
# Help popup: `F` chooses the layout of the factory view.
tui-help-factory-layout = Factory layout: auto, list or kanban
# Help popup: `s` and `/` search; in the sidebar they search the projects.
tui-help-search = Search (sidebar: projects; esc clears)
# Help popup: `?` and `h` open this popup.
tui-help-help = Help
# Help popup: `w` shows what changed in the latest version.
tui-help-news = What's new
# Help popup: `v` shows the versions of nudo and nudod and how to update them.
tui-help-versions = Versions and how to update
# Help popup: `I` shows the pending invitations to projects.
tui-help-invitations = Invitations to projects
# Help popup: `b` shows or hides the sidebar.
tui-help-sidebar = Show / hide sidebar
# Help popup: `z` makes a panel take the whole screen, and back.
tui-help-maximize = Panel full screen / back
# Help popup: `i` shows or hides the short ids of the tasks.
tui-help-ids = Show / hide task IDs
# Help popup: `q` leaves the TUI.
tui-help-quit = Quit

# How a load error names an embedded theme; `$name` is its name.
theme-embedded = embedded theme `{ $name }`
# A theme name with characters a file name should not have; `$name` is the name.
theme-error-name = `{ $name }` is not a valid theme name: use letters, digits, `-` and `_`
# A theme nobody provides; `$embedded` lists the embedded themes.
# `$name` is the theme's name.
theme-error-not-found = there is no theme named `{ $name }`: that file does not exist and the embedded themes are { $embedded }
# The same, when there is no themes folder.
# `$name` is the theme's name and `$embedded` lists the embedded themes.
theme-error-not-found-no-dir = there is no theme named `{ $name }`: the embedded themes are { $embedded }
# The `extends` of a theme names none; `$name` is the missing theme.
theme-error-extends-missing = it extends `{ $name }`, which is neither a theme in the themes folder nor an embedded one
# A theme file that cannot be read; `$error` is the system's explanation.
theme-error-read = cannot read it: { $error }
# A theme that parses but is incomplete or has a value out of range; `$detail` says which.
theme-error-invalid = the theme is not valid: { $detail }
# `$chain` is the loop, as `a → b → a`.
theme-error-cycle = the themes extend each other in a loop: { $chain }
# How to get past a theme error when the theme comes from the environment.
theme-hint-env = To start the TUI, unset `NUDO_TUI_THEME` or set it to another theme.
# The same, when it comes from the config file.
theme-hint-file = To start the TUI, run `nudo config unset tui.theme` or set `tui.theme` to another theme.
# The same, when it is the default theme, which a file of the user's replaced.
theme-hint-default = To start the TUI, fix that file or remove it.
# What a theme lacks, as the `$detail` of an invalid theme; `$key` is its path, e.g. `palette.text`.
theme-detail-missing-key = missing key `{ $key }`
# A whole table is missing.
# `$key` is the table's path, e.g. `palette`.
theme-detail-missing-table = missing table `{ $key }`
# A key that names a palette entry where only a colour fits.
# `$key` is the key's path.
theme-detail-colour = `{ $key }` must be a colour, not a palette name
# A surface `amount` out of range.
# `$key` is the key's path.
theme-detail-amount = `{ $key }` must be between 0 and 1
# A surface that has nothing to show without a background.
# `$key` is the key's path.
theme-detail-fallback = `{ $key }` needs a `fallback` or a `fallback_256`
# `markdown.task_link` would match every span of text.
# `$key` is the key's path. `fg`, `bold`, `italic` and `underlined` are keys of the theme file
# and stay.
theme-detail-task-link = `{ $key }` needs a `fg` or one of `bold`, `italic` and `underlined`
# A theme file given by path does not exist.
theme-error-no-file = the file does not exist
# `nudo theme list`: an embedded theme; `$name` is its name.
cli-theme-embedded = { $name } (embedded)
# A theme of the user's themes folder; `$path` is its file.
# `$name` is the theme's name.
cli-theme-user = { $name } ({ $path })
# A theme of the user's that replaces the embedded one of its name.
# `$name` is the theme's name and `$path` its file.
cli-theme-replaces = { $name } ({ $path }, replaces the embedded one)
# `nudo theme check` on a theme that loads; `$path` is the file.
cli-theme-valid = { $path }: the theme is valid
# `nudo theme show` on a theme with a background; `$name` is the theme, `$color` the
# background as `#rrggbb` and `$mode` one of the next two.
cli-theme-show-background = { $name }: background { $color } ({ $mode })
# `nudo theme show`: the background is a dark one.
cli-theme-mode-dark = dark
# `nudo theme show`: the background is a light one.
cli-theme-mode-light = light
# `nudo theme show` on a theme without a `[background]`; `$name` is the theme.
cli-theme-show-none = { $name }: no background of its own

## Task stages

# Name of a task stage, shown by the CLI and the TUI.
stage-open = open
# Name of a task stage, shown by the CLI and the TUI (pills, sections of the factory view,
# `nudo stage ls`). A project can give its stages names of its own.
stage-planning = planning
# Name of a task stage: the plan is done and the task waits to be worked on.
stage-ready = ready
# Name of a task stage: an agent is working on it.
stage-in-progress = in progress
# Name of a task stage: the work is done and waits for review.
stage-on-review = in review
# Name of a task stage: the task is blocked until someone answers its questions.
stage-needs-input = needs input
# Name shown for a stage this version does not know, which a newer server sent.
stage-unknown = unknown

# Help popup: `p` opens the project dashboard; `⚙` is the icon of its button.
tui-help-dashboard = Dashboard (⚙)
# Name of a tab of the project dashboard, in the row of tabs under the project's title.
# Fits: 11 cells.
tui-dashboard-tab-labels = Labels
# Name of a tab of the project dashboard: the counts and charts of completed tasks.
# Fits: 11 cells.
tui-dashboard-tab-stats = Stats
# Name of a tab of the project dashboard: the stages the project hands tasks through.
# Fits: 11 cells.
tui-dashboard-tab-factory = Factory
# Name of a tab of the project dashboard: the settings of nudo.
# Fits: 11 cells.
tui-dashboard-tab-settings = Settings
# Footer hint on `tab` while the dashboard is open: go to the next tab.
# Fits: 13 cells.
tui-dashboard-hint-tabs = tabs
# Footer hint on `esc` while the dashboard is open: go back to the task list.
# Fits: 13 cells.
tui-dashboard-hint-close = close

# Drafts of the notes and comment inputs.
tui-draft-kept = Draft kept; open it again to continue
# Footer notice when an input opens with the text of a draft kept earlier.
tui-draft-restored = Draft restored
# Footer error when saving an input failed; `$error` says why. The text is kept as a draft.
tui-error-draft-kept = { $error }; the text is kept as a draft
# Footer error when the notes were changed elsewhere while being edited here; the text typed
# is kept as a draft.
tui-notes-changed = The notes changed while you were editing them; your text is kept as a draft, open it again to continue over the current notes
# Footer hint on `↑↓` in the Settings and Factory tabs: move between rows.
# Fits: 14 cells.
tui-dashboard-hint-move = navigate
# Footer hint on `←→` in the Settings tab: change the value of the row.
# Fits: 14 cells.
tui-dashboard-hint-change = change
# Footer hint on `d` in the Settings tab, on the Server row: remove the remote server.
# Fits: 15 cells.
tui-dashboard-hint-remove = remove
# Note under the title of the Settings tab.
tui-settings-scope = These settings apply to every project.
# Label of a row of the Settings tab, shown aligned in a column before its value.
tui-settings-theme = Theme
# Label of a row of the Settings tab: how much room the list leaves between rows.
tui-settings-density = Density
# Label of a row of the Settings tab: whether Nerd Font icons are drawn.
tui-settings-icons = Icons
# Value of the Icons row when it follows the terminal; `$value` is `on` or `off` as
# `tui-settings-on` and `tui-settings-off` say.
tui-settings-icons-auto = Automatic ({ $value })
# Label of a row of the Settings tab: whether the key hints show at the bottom.
tui-settings-key-hints = Key hints
# Label of a row of the Settings tab: whether an empty row is left at the top.
tui-settings-top-margin = Top margin
# Value of the Top margin row when it follows the terminal; `$value` is `on` or `off` as
# the detection says.
tui-settings-top-margin-auto = Automatic ({ $value })
# Value of the Density row: rows packed with no blank line between them.
tui-settings-density-compact = compact
# Value of the Density row: a blank line between rows.
tui-settings-density-comfortable = comfortable
# Value of a row of the Settings tab that is switched on.
tui-settings-on = on
# Value of a row of the Settings tab that is switched off.
tui-settings-off = off
# Note after a row of the Settings tab that an environment variable fixes; `$var` is its name,
# which stays.
tui-settings-fixed-by-env = fixed by { $var }
# Footer notice when a row fixed by the environment is changed; `$var` is the name of the
# variable, which stays.
tui-settings-fixed-status = { $var } is set in the environment, so it wins over the config file.
# Footer notice when a row of the Settings tab is changed and nudo has no config file to
# write.
tui-settings-no-config = There is no config file path, so nothing can be changed here.
# Help under the Settings rows, while the Theme row has the focus.
tui-settings-help-theme = The colours of the TUI.
# Help under the Settings rows, while the Density row has the focus.
tui-settings-help-density = How much room the list leaves between rows.
# Help under the Settings rows, while the Icons row has the focus; the sample below it shows
# three icons. Terminal.app is a program's name and stays.
tui-settings-help-icons = Nerd Font icons. If you see boxes below, install a Nerd Font and pick it in your terminal, or turn icons off. Automatic turns them off in Terminal.app when its font is not a Nerd Font.
# Help under the Settings rows, while the Key hints row has the focus. `?` is a key and stays.
tui-settings-help-key-hints = Shows at the bottom the keys of the task list; off, their row goes to the panels and ? still opens the help. The dashboard, the search and the popups keep theirs.
# Help under the Settings rows, while the Top margin row has the focus. «Warp» is a terminal's name and stays.
tui-settings-help-top-margin = Leaves an empty row at the top, so the header does not touch the terminal's tab bar. Automatic turns it on in Warp.
# Before the three sample icons under the help of the Icons row.
tui-settings-icons-sample = Sample:

# Title of a sample task in the theme preview: a task with no special state.
tui-preview-task-normal = A normal task
# Title of a sample task in the theme preview: the highlighted one.
tui-preview-task-selected = The selected task
# Title of a sample task in the theme preview: a completed one.
tui-preview-task-done = A done task
# Title of a sample task in the theme preview: one past its due date.
tui-preview-task-overdue = An overdue task
# Title of a sample task in the theme preview: one due today.
tui-preview-task-today = A task due today
# Title of a sample task in the theme preview: one with a label and a stage pill.
tui-preview-task-label = A task in progress
# Name of the sample label in the theme preview, drawn as a pill.
tui-preview-label = design
# Sample of Markdown in the theme preview: bold, italic and code. Keep the `**`, `*` and
# backticks.
tui-preview-markdown-text = **Bold**, *italic* and `code`
# Sample of a Markdown list item in the theme preview.
tui-preview-markdown-item = A list item
# Sample of a Markdown quote in the theme preview.
tui-preview-markdown-quote = A quote
# Sample of a comment in the theme preview.
tui-preview-comment = A comment on the selected task
# Sample of the band that popups are drawn on, in the theme preview.
tui-preview-band = A popup band
# Sample of a pill in the theme preview.
tui-preview-pill = pill

# Title of a card of the Stats tab: tasks completed today.
# Fits: 10 cells.
tui-stats-card-today = Today
# Title of a card of the Stats tab: tasks that are not done.
# Fits: 10 cells.
tui-stats-card-open = Open
# Title of a card of the Stats tab: tasks completed since Monday.
# Fits: 10 cells.
tui-stats-card-week = This week
# Title of a card of the Stats tab: tasks completed since the first of the month.
# Fits: 10 cells.
tui-stats-card-month = This month
# Title of a card of the Stats tab: days of the month with a completed task, out of the days
# so far.
# Fits: 10 cells.
tui-stats-card-active-days = Active days
# Title of a card of the Stats tab: days in a row with a completed task.
# Fits: 10 cells.
tui-stats-card-streak = Streak
# After the value of the Open card of the Stats tab; `$count` is the number of overdue tasks.
tui-stats-overdue = { $count } overdue
# Centered in the Stats tab while the statistics load.
tui-stats-loading = Loading…
# Centered in the Stats tab when the server is too old for statistics. `nudod` stays.
tui-stats-unsupported = The server has no stats; update nudod
# Under the charts of the Stats tab when no task was ever completed.
tui-stats-empty = No tasks completed yet
# Prompt of the footer input that adds a remote server (Settings tab, Server row).
tui-prompt-server-url = Server URL
# Hint after `tui-prompt-server-url`.
tui-prompt-server-url-hint = address of the nudo server
# Label of a row of the Settings tab: which server holds the tasks.
tui-settings-server = Server
# Value of the Server row: the nudod on this machine, which nudo starts when needed.
tui-settings-server-local = Local
# Footer notice when `←→` is pressed on the Server row and no remote server is kept. `enter`
# is a key and stays.
tui-settings-server-no-remote = There is no remote server kept: enter to type one.
# Help under the Settings rows, while the Server row has the focus. `nudod` and the keys `←→`,
# `enter` and `d` stay.
tui-settings-help-server = Where nudo's tasks are: Local, a nudod on this machine that nudo starts when it needs it, or a remote server. ← → go through Local and each remote server; enter adds one, checked before it is saved; d removes the chosen one from this device. nudo uses it from its next start.
# Footer notice after choosing a server.
tui-settings-server-saved = Server saved. It applies when you restart nudo.
# Footer error when the address typed answers but is not a nudo server; `$url` is that
# address.
tui-settings-server-not-nudo = { $url } answers, but it is not a nudo server.
# Footer error when the server asks for pairing; `$url` is its address. The command stays as
# it is; `<code>` is the pairing code.
tui-settings-server-needs-pairing = This server asks for pairing: nudo login { $url } <code>
# Footer question before removing a remote server from this device; `$url` is its address.
tui-settings-server-remove-question = Remove the remote server { $url } and its token from this device?
# Footer notice after removing a remote server; `$url` is its address.
tui-settings-server-removed = Removed { $url } from this device. It stays paired on the server.
# Footer notice when `d` is pressed on Local in the Server row.
tui-settings-server-local-not-removable = Local cannot be removed.
# Note after the value of the Server row: the choice is kept but is not the server in use.
tui-settings-server-not-in-use = not in use
# Note after the value of the Server row: no token is kept for that server.
tui-settings-server-not-paired = not paired
# Footer notice after adding a server that asks for pairing; `$url` is its address. The
# command stays; `<code>` is the pairing code.
tui-settings-server-added-unpaired = Added { $url }, but it asks for pairing: nudo login { $url } <code>

# The Stats tab's bars of completed tasks.
tui-stats-chart-weeks = Per week
# Title of the chart of the Stats tab that counts completed tasks per month; see
# `tui-stats-chart-weeks`.
tui-stats-chart-months = Per month
# Prompt of the footer input that sets the backups folder (Settings tab).
tui-prompt-backup-dir = Backups folder
# Hint after `tui-prompt-backup-dir`.
tui-prompt-backup-dir-hint = absolute path; empty for the default
# Label of a row of the Settings tab: the folder where backups go.
tui-settings-backup-dir = Backups folder
# Help under the Settings rows, while the Backups folder row has the focus. `backups/` is a
# folder name and stays.
tui-settings-help-backup-dir = The folder where nudod keeps its backups. Empty goes back to backups/ next to the database. The folder is checked before saving, and the local nudod restarts to use it. Enter to type it.
# Value of the Backups folder row when it is empty. `backups/` is a folder name and stays.
tui-settings-backup-dir-default = backups/ next to the database
# Footer error after typing a backups folder; `$dir` is the folder typed.
tui-settings-backup-dir-not-utf8 = { $dir } is not valid UTF-8.
# Footer error after typing a backups folder; `$dir` is the folder typed.
tui-settings-backup-dir-relative = { $dir } is not an absolute path.
# Footer error after typing a backups folder; `$dir` is the folder typed and `$error` the
# system's explanation.
tui-settings-backup-dir-create = Cannot create { $dir }: { $error }
# Footer error after typing a backups folder; `$dir` is the folder typed and `$error` the
# system's explanation.
tui-settings-backup-dir-write = Cannot write in { $dir }: { $error }

# Dashboard settings: language
tui-settings-language = Language
# Value of the Language row when it follows the locale of the terminal.
tui-settings-language-auto = Automatic
# Help under the Settings rows, while the Language row has the focus. `LC_ALL`, `LC_MESSAGES`
# and `LANG` are environment variables and stay.
tui-settings-help-language = Language of nudo's text, applied at once; automatic follows the locale (LC_ALL, LC_MESSAGES, LANG).

# Dashboard settings: comment author and nudod autostart
tui-prompt-author = Comment author
# Hint after `tui-prompt-author`.
tui-prompt-author-hint = name of the author of your comments; empty for your system name
# Label of a row of the Settings tab: the name comments are written under.
tui-settings-author = Comment author
# Help under the Settings rows, while the Comment author row has the focus. `Enter` is a key.
tui-settings-help-author = The name your comments are written under, applied at once. Empty goes back to your system user's name. Enter to type it.
# Label of a row of the Settings tab: whether nudo starts a local nudod. `nudod` stays.
tui-settings-autostart = Start nudod
# Help under the Settings rows, while the Start nudod row has the focus. `nudod` and the
# command `nudo stop` stay.
tui-settings-help-autostart = Whether nudo starts a local nudod when it needs one. It counts the next time you open nudo; turning it off does not stop the nudod that is running (nudo stop). With a remote server it does nothing.

# Dashboard settings: the backup settings
tui-settings-backup-enabled = Automatic backups
# Label of a row of the Settings tab: how many recent backups are kept.
tui-settings-backup-keep = Backups to keep
# Label of a row of the Settings tab: for how many days one backup a day is kept.
tui-settings-backup-days = Daily backups for (days)
# Label of a row of the Settings tab: seconds without changes before a backup is taken.
tui-settings-backup-delay = Wait before a backup (s)
# Prompt of the footer input that sets the number of backups to keep.
tui-prompt-backup-keep = Backups to keep
# Prompt of the footer input that sets the days of daily backups.
tui-prompt-backup-days = Days of daily backups
# Prompt of the footer input that sets the seconds to wait before a backup.
tui-prompt-backup-delay = Seconds before a backup
# Hint after the prompts of the three backup numbers.
tui-prompt-backup-number-hint = a whole number; empty for the default
# Help under the Settings rows, while the Automatic backups row has the focus. `nudod` stays.
tui-settings-help-backup-enabled = Whether nudod takes automatic backups. The local nudod restarts to apply a change. Enter to switch it.
# Help under the Settings rows, while the Backups to keep row has the focus. `10` is the
# default and `0` and `1` are values.
tui-settings-help-backup-keep = How many recent backups to keep (10 by default). 0 counts as 1. Enter to type it.
# Help under the Settings rows, while the Daily backups row has the focus. `30` is the default
# and `0` a value.
tui-settings-help-backup-days = Also keep one backup a day for this many days (30 by default). 0 keeps no daily backups. Enter to type it.
# Help under the Settings rows, while the Wait before a backup row has the focus. `300` is the
# default and `0` a value.
tui-settings-help-backup-delay = Seconds without changes before a backup (300 by default). 0 makes a backup after every change. Enter to type it.
# Note after a backup row of the Settings tab while automatic backups are off.
tui-settings-backup-off-note = backups off
# Label of a row of the Settings tab: what the TUI is drawn on.
tui-settings-background = Background
# Value of the Background row: the terminal's own background, with its transparency or image.
tui-settings-background-terminal = terminal's
# Value of the Background row: the background of the theme.
tui-settings-background-theme = theme's
# Help under the Settings rows, while the Background row has the focus.
tui-settings-help-background = The background the TUI is drawn on: the terminal's (keeps its transparency, blur or image) or the theme's own.
# Note after the Background row when the theme's background is asked for but the terminal has
# no 24-bit colour.
tui-settings-background-no-truecolor-note = terminal's: no 24-bit colour
# Note after the Background row when the theme's background is asked for but the theme has
# none.
tui-settings-background-no-own-note = terminal's: the theme has none
# Footer notice after changing a backup setting when no local nudod runs.
tui-settings-backup-saved = Backup settings saved. They apply when nudod starts.
# Footer notice after changing a backup setting: the local nudod was restarted.
tui-settings-backup-restarted = Backup settings saved. The local nudod restarted to use them.
# Footer notice after changing a backup setting when autostart is off.
tui-settings-backup-restart-yourself = Backup settings saved. Autostart is off: restart the local nudod yourself to apply them.
# Error after changing a backup setting when the local nudod did not pick it up.
tui-settings-backup-not-applied = The backup settings are saved in the config file, but the local nudod has not picked them up.

# Error of a stage id typed in the CLI or the Factory tab; `$id` is what the user typed.
cli-invalid-stage-id = invalid stage id '{ $id }': use lowercase letters, digits and hyphens (up to 32 characters)
# Error of `nudo stage add --color`; `$tone` is what the user typed. `accent`, `success`,
# `warning` and `danger` are the names of the theme's tones and stay, as do the terminal
# colour names.
cli-invalid-stage-tone = invalid stage tone '{ $tone }': use a colour of the terminal (red, bright-blue...), a mixed one (orange, lime, teal, azure, violet, pink) or accent, success, warning or danger
# Hint after `nudo stage` fails outside a project. Names commands the user can type.
cli-hint-no-project-stage = run `nudo init` to make this directory a project, or use `--project`
# Column header of `nudo stage ls`: the stage's id.
cli-stage-col-id = id
# Column header of `nudo stage ls`: the stage's name.
cli-stage-col-name = name
# Column header of `nudo stage ls`: the stage's colour on a dark terminal.
cli-stage-col-color = dark
# Column header of `nudo stage ls`: the stage's colour on a light terminal.
cli-stage-col-light = light
# Last column of `nudo stage ls` on a stage whose mark blinks.
cli-stage-blink = blinks
# `nudo stage init` when the project already has stages of its own. `open` and `needs-input`
# are stage ids and stay.
cli-stage-init-already = this project already has stages besides open and needs-input; nothing was written
# Error of `nudo stage add` and of the Factory tab; `$id` is the stage's id.
cli-stage-exists = the project already has a stage '{ $id }'
# Error of `nudo stage edit` with no change asked for. The options stay as they are.
cli-stage-edit-nothing = nothing to change: pass --name, --color, --color-light or --blink (or their --no- forms)
# Error of `nudo stage mv`; `$id` is the stage's id.
cli-stage-mv-itself = a stage can't be placed next to itself ('{ $id }')
# Error of `nudo stage mv` and `nudo stage add`: `open` can't be moved nor have a stage put before it.
cli-stage-open-first = the stage 'open' always goes first
# Hint after a stage that the project does not have. Names commands the user can type.
cli-hint-stage-not-in-project = see the project's stages with `nudo stage ls`; set up a factory with `nudo stage init` or `nudo stage add <id>`
# Hint after deleting a stage that still has tasks. `--to <stage>` and `--to none` are an
# option and stay.
cli-hint-stage-in-use = say where its tasks go with `--to <stage>`, or `--to none` to leave them without a stage
# Error: `$stage` is the id typed and `$valid` the project's stage ids, joined by commas.
error-stage-not-in-project = '{ $stage }' is not a stage of this project (its stages: { $valid })
# Error of `nudo stage rm`: `$stage` is the stage and `$tasks` how many tasks it still has.
# `task(s)` covers one or more.
error-stage-in-use = stage '{ $stage }' still has { $tasks } task(s)
# Error of `nudo edit --notes` when the notes changed since they were read; `$task` is the
# task's short id.
error-notes-changed = the notes of task { $task } changed since you read them
# Hint after `error-notes-changed`. `notes_md` and `notes_hash` are fields of the JSON output
# and stay; so does the command.
cli-hint-notes-changed = read `notes_md` and `notes_hash` again with `nudo show <task> --json`, redo the edit on the new notes and retry
# Error when a stage every project has (open or needs-input) is deleted or changed; `$stage`
# is its id.
error-mandatory-stage = the stage '{ $stage }' is mandatory: every project has it
# Error of a stage id the server refuses; `$id` is the id typed.
error-invalid-stage-id = invalid stage id: '{ $id }'
# Error when a project would have more stages than allowed; `$max` is the limit, a number.
error-too-many-stages = a project has at most { $max } stages

## TUI: the dashboard's Factory tab

# Heading of the Factory tab of a project that has only the stages every project has.
tui-factory-none = This project has no factory yet.
# Body of the Factory tab of a project with no stages of its own: what a factory is. `open`
# and `needs input` are the names of two stages, as `stage-open` and `stage-needs-input` say.
tui-factory-about = The factory hands tasks to agents by stage: a task moves from one stage to the next as it is planned, worked on and reviewed. Every project has open and needs input; the template adds the rest.
# After the key `i`.
tui-factory-apply = set up this template
# Line before `tui-factory-flow-short` and `tui-factory-flow-long` in the Factory tab. `a`,
# `del` and `j/k` are keys and stay.
tui-factory-other-flows = Other flows you could build with a, del and j/k:
# Example of a flow of stages in the Factory tab; the names are those of the stages. Keep the
# `›` between them.
tui-factory-flow-short = Open › Planning › In progress › On review
# Example of a flow of stages in the Factory tab; the names are those of the stages. Keep the
# `›` between them.
tui-factory-flow-long = Open › Planning › In progress › Agent review › Pull request
# Centered in the Factory tab when the server is too old to configure stages. `nudod` stays.
tui-factory-unsupported = The server cannot configure stages; update nudod
# Footer error when a mandatory stage is renamed or deleted in the Factory tab; `$name` is its
# name, in quotes.
tui-factory-mandatory = “{ $name }” is mandatory: every project has it
# Footer question before deleting a stage in the Factory tab; `$name` is its name.
tui-confirm-delete-stage = Delete the stage { $name }? y/n
# Footer question before deleting a label in the Labels tab; `$name` is its name, `$count` how many open tasks have it.
tui-confirm-delete-label = Delete the label { $name }? It will be removed from all its tasks ({ $count } open). y/n
# Prompt of the input that renames a label in the Labels tab.
tui-prompt-label-name = Label name
# Body of the Labels tab while the labels of the project have not come yet.
tui-labels-tab-loading = Loading labels…
# Body of the Labels tab when the project has no labels.
tui-labels-tab-none = This project has no labels: they are created by giving them to a task
# Footer after a label was renamed or recoloured in the Labels tab; `$name` is its name now.
tui-label-updated = Label { $name } updated
# Footer after a label was deleted in the Labels tab; `$name` is its name.
tui-label-deleted = Label { $name } deleted
# Asked on `i` in the Factory tab of a project with stages of its own; `$name` is the project.
tui-confirm-reset-stages = Replace the stages of { $name } with the template? The tasks of the stages that go are left with no stage. y/n
# Asked after `o` hands a task to a project with no factory; `$name` is the project.
tui-confirm-set-up-factory = The factory of { $name } is not ready: no agent will pick up the task. Set it up now? y/n
# Footer notice when `i` is pressed in the Factory tab and the stages are the template's.
tui-factory-template-already = The stages are the template already
# Picker that says where the tasks of a deleted stage go; `$name` is the stage.
tui-picker-no-stage = No stage
# Title of the picker that says where the tasks of a deleted stage go; `$name` is the stage's
# name, in quotes.
tui-picker-stage-title = Move the tasks of “{ $name }” to
# Foot of the stage picker; same format as `tui-picker-move-hint`.
tui-picker-stage-hint = enter move and delete · esc cancel
# Prompt of the footer input that renames a stage in the Factory tab.
tui-prompt-stage-name = Stage name
# Hint after `tui-prompt-stage-name`.
tui-prompt-stage-name-hint = empty to use its id
# Prompt of the footer input that adds a stage in the Factory tab.
tui-prompt-new-stage = New stage
# Hint after `tui-prompt-new-stage`.
tui-prompt-new-stage-hint = its id: lowercase letters, digits and hyphens
# Keys in the footer of the Factory tab.
# Footer hint on `enter` in the Factory tab: rename the stage.
# Fits: 11 cells.
tui-dashboard-hint-rename = rename
# Footer hint on `b` in the Factory tab: make the stage's mark blink or stop.
# Fits: 15 cells.
tui-dashboard-hint-animate = animate
# Footer hint on `c` in the Factory tab: choose the stage's colour.
# Fits: 15 cells.
tui-dashboard-hint-color = colour
# Heading of the popup that chooses the colour of a stage.
tui-color-heading = Stage colour
# Heading of the popup that chooses the colour of a label.
tui-color-heading-label = Label colour
# Foot of the colour popup while the keys are on the swatches: items split on " · ", key and what it does on the first space, so keep both.
tui-color-hint-swatches = ←↑↓→ choose · tab hex · enter save · esc cancel
# Foot of the colour popup while the keys are in the hex field.
tui-color-hint-field = tab swatches · enter save · esc cancel
# The hex field of the colour popup holds something that is not a colour.
tui-color-invalid = Not a colour: use six hex digits such as 5fffff
# Footer hint on `a` in the Factory tab: add a stage.
# Fits: 15 cells.
tui-dashboard-hint-add = add
# Footer hint on `j k` in the Factory tab: move the stage down or up.
# Fits: 13 cells.
tui-dashboard-hint-reorder = reorder
# Footer hint on `del` in the Factory tab: delete the stage.
# Fits: 13 cells.
tui-dashboard-hint-delete = delete
# Footer hint on `i` in the Factory tab: replace the stages with the template.
# Fits: 15 cells.
tui-dashboard-hint-template = template

# Popup of the pending invitations to projects (`I`): its heading.
tui-invitations-heading = Invitations
# Keys at the foot of the popup of invitations, each a key and what it does, joined by ` · `; keep `a` first and `d` second, as each is clicked by its place.
tui-invitations-hint = a accept · d decline
# Popup of invitations: above the repo keys of the selected one.
tui-invitations-keys = Your repos with these keys will use the project:
# Popup of invitations: after the project's name, `$user` is who shares it.
tui-invitations-from = from { $user }
# Footer after accepting an invitation to the project `$name`.
tui-invitation-accepted = You joined { $name }
# Footer after declining an invitation to the project `$name`.
tui-invitation-declined = Declined the invitation to { $name }
# Error when answering an invitation that was taken back: `$name` is the project.
tui-invitation-gone = The invitation to { $name } no longer exists
# Error when accepting an invitation whose repo key already leads to another project of the user; the invitation stays.
tui-invitation-key-taken = You already have a project with one of these keys
