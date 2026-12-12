# User-visible text of `nudo`. English is the fallback language: a message missing
# from another language shows in English. Ids are prefixed by area (`cli-`, `tui-`).
# Messages are grouped by area under `##` headings; add new ones to their area.

## Shared

# Display name of the inbox project. Its stored name stays `Inbox`.
inbox-name = Inbox

## CLI: task output

cli-no-tasks = No tasks.
# Due date in a task line: the task is overdue; `$date` is its due date (`2026-10-07`).
cli-due-overdue = overdue { $date }
# Due date in a task line.
cli-due-today = today
# Due date in a task line.
cli-due-tomorrow = tomorrow
# Due date with a time in a task line or in the detail: the day, then `HH:MM`.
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
cli-deleted = Deleted { $id } { $title }
# Heading of the comments at the end of `nudo show`.
cli-comments-heading = Comments
# Shown by `nudo comment ls` when the task has no comments.
cli-no-comments = No comments.
# Shown by `nudo notes history` when no change has replaced the notes yet.
cli-no-notes-history = No earlier versions of the notes.
# The size of a version of the notes in `nudo notes history`.
cli-notes-chars = { $count ->
        [one] 1 character
       *[other] { $count } characters
    }
# `nudo notes history`: `$task` is what the user typed, `$seq` the version number.
cli-notes-no-version = task { $task } has no version { $seq } of its notes
# `nudo notes restore`: `$seq` is the version put back.
cli-notes-restored = Restored the notes of version { $seq }; the notes it replaced are a version too
cli-hint-notes-restore-changed = the notes changed while they were being restored: look at `nudo notes history <task>` and retry
cli-invalid-notes-version = invalid version '{ $version }': use its number, as in `3` or `v3`
# `nudo comment add`: `$id` is the new comment's short id; `$task` and `$title` are
# the task's short id and title.
cli-commented = Added comment { $id } to { $task } { $title }
# `nudo comment rm`: `$id` is the comment as the user named it.
cli-comment-deleted = Deleted comment { $id }
cli-comment-edited = Edited comment { $id }
# Under a reply's header in `nudo comment ls` and `nudo show`: the comment it answers.
# `$id` is its short ID, `$author` who wrote it, `$excerpt` the start of its text.
cli-reply-to = ↳ to #{ $id }: «{ $excerpt }»
cli-reply-to-author = ↳ to #{ $id } · { $author }: «{ $excerpt }»
cli-reply-to-missing = ↳ to #{ $id }
# Last line of a question: whether it still waits. `$answer` is the start of the reply.
cli-question-open = question · unanswered
cli-question-answered = question · answered with «{ $answer }»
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
error-open-questions = task { $task } has open questions ({ $questions })
cli-hint-open-questions = answer with `nudo comment add <task> --reply-to <question>` or withdraw with `nudo comment withdraw <question>`
cli-nothing-to-change = nothing to change: use --title, --due, --no-due, --notes, --append-notes, --prepend-notes, --parent, --no-parent, --project, --stage, --no-stage, --label or --unlabel
# Error from `nudo edit --parent` or `--no-parent` when nudod ignored the change.
cli-parent-unsupported = the server is too old to change a task's parent; update nudod
# Error from `nudo edit --project` on a subtask, which moves with its parent.
cli-subtask-moves-with-parent = a subtask moves with its parent
# Hint after it; `$parent` is the short id of the task's parent.
cli-hint-move-parent = move the parent instead: `nudo edit { $parent } --project <project>`
# Line after `nudo edit --project` moved a task; `$project` is the project's name.
cli-task-moved = moved to { $project }
# Error from `nudo add` or `nudo edit` with `--label` or `--unlabel` when nudod ignored the
# labels: it is older than labels.
cli-labels-unsupported = the server is too old for labels; update nudod
# Section titles of `nudo standup`, each followed by its date (`2026-11-07`).
cli-standup-yesterday = Yesterday
# On a Monday the standup shows Friday and the weekend instead of Yesterday.
cli-standup-friday = Friday
cli-standup-weekend = Weekend
cli-standup-today = Today
cli-standup-tomorrow = Tomorrow
# Before an overdue task in the Today section of `nudo standup`.
cli-standup-overdue-marker = [overdue]
# Hint after a failure: no project here. Names commands the user can type.
cli-hint-no-project-add = run `nudo init` to make this directory a project, or use `--inbox`
cli-hint-no-project-ls = run `nudo init` to make this directory a project, or use `nudo ls --all`
cli-hint-no-project-search = run `nudo init` to make this directory a project, or search without `--here`
# Hint after `nudo labels` fails outside a project. `--project` names another project.
cli-hint-no-project-labels = run `nudo init` to make this directory a project, or use `--project`

## CLI: projects

cli-no-projects = No projects.
# Shown by `nudo labels` when the project has no labels.
cli-no-labels = No labels.
# Line of a project in `nudo projects`: its path no longer exists on this machine.
cli-project-path-missing = (path missing, see `nudo link`)
# `$name` is a project name.
cli-project-git = { $name } is a git repo: it is a project already.
# `$name` is a project name and `$path` a directory.
cli-project-at = Project { $name } at { $path }
cli-project-now-also-at = Project { $name } is now also at { $path }
cli-project-now-at = Project { $name } is now at { $path }
cli-project-renamed = Renamed { $old } to { $new }
# `$name` is a project name.
cli-project-deleted = Deleted project { $name }
cli-project-delete-inbox = the inbox can't be deleted
# Asked on the terminal before `nudo projects rm`; `$name` is the project and `$tasks` the `tui-project-tasks` message.
cli-confirm-delete-project = Delete project { $name } and { $tasks }? [y/N]
# Error of `nudo projects rm` without a terminal or with `--json`, when `--yes` is missing.
cli-confirm-required = deleting project { $name } needs confirmation
cli-hint-confirm-yes = add `--yes` to delete it without asking
# The answer to a confirmation was no.
cli-cancelled = Cancelled
cli-project-inside = It is inside project { $parent }, whose tasks stay there.
cli-project-took-over = The repo took over these projects; their tasks only show in global views:
cli-project-keeps-nested = These projects inside it keep their own tasks:
cli-project-moved = '{ $path }' looks like a project that moved
cli-project-has-remote = '{ $path }' has a remote that belongs to project { $name }: it finds its project on its own
cli-project-rekeyed = { $linked }
    It now follows { $key }
cli-project-link-inbox = the inbox has no directory and can't be linked to one
cli-project-not-found = no project named '{ $name }'
cli-project-ambiguous = several projects are named '{ $name }'
cli-hint-see-projects = see `nudo projects`
# Hint: `$ids` is a list of project ids, one per line, already indented.
cli-hint-use-id =
    use its id:
      { $ids }
cli-hint-link-holder = to use that project here, run `nudo link { $name }`
# Hint: `$commands` is one or more commands joined with `cli-or`.
cli-hint-moved = if the project moved here, run { $commands }; if it is new, run `nudo init --new`
# Joins two alternatives, as in "`a` or `b`".
cli-or = { $left } or { $right }
cli-path-still-exists = '{ $path }' still exists
cli-path-not-of-project = '{ $path }' is not a path of project '{ $name }'
cli-project-no-missing-path = project '{ $name }' has no missing path on this machine
cli-project-several-missing-paths = project '{ $name }' has several missing paths
# Hint: `$paths` is a list of paths, one per line, already indented.
cli-hint-choose-from =
    choose one with --from:
      { $paths }

## CLI: remote links

cli-links-heading = Links
cli-no-links = No links.
# What a link is, in `nudo remote ls` and `nudo show`.
cli-link-kind-issue = issue
cli-link-kind-pull-request = pull request
cli-link-kind-link = web page
# The state of a link's item, when it is known.
cli-link-state-open = open
cli-link-state-closed = closed
cli-link-state-merged = merged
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
error-ambiguous-link = prefix '{ $prefix }' matches more than one link

## CLI: dependencies

cli-depends-on-heading = Depends on
cli-blocks-heading = Blocks
# After the title of a blocked task in `nudo ls`.
cli-blocked-mark = (waiting)
# `nudo dep add` and `nudo dep rm`: `$task`/`$title` wait for `$on`/`$on_title`.
cli-dep-added = { $task } { $title } now depends on { $on } { $on_title }
cli-dep-exists = { $task } { $title } already depends on { $on } { $on_title }
cli-dep-removed = { $task } { $title } no longer depends on { $on } { $on_title }
cli-reordered-before = Moved { $task } { $title } before { $other } { $other_title }
cli-reordered-after = Moved { $task } { $title } after { $other } { $other_title }
error-dependency-self = task { $task } cannot depend on itself
error-dependency-cycle = task { $task } cannot depend on task { $on }: that would be a cycle
error-dependency-missing = task { $task } does not depend on task { $on }
error-reorder-self = task { $task } cannot be placed next to itself
error-reorder-not-sibling = tasks { $task } and { $other } are not siblings: they need the same project and the same parent

## CLI: devices

cli-no-devices = No active devices.
# `nudo device ls`: `$when` is a local date and time.
cli-device-created = created { $when }
cli-device-last-used = last used { $when }
cli-device-never-used = never used
# The mark on the device that made the request.
cli-device-current = this device
# `nudo device revoke`: `$name` is the device name and `$id` the end of its ID.
cli-device-revoked = Revoked device { $name } ({ $id })
# Same, for a device that was not in the list, named as the user named it.
cli-device-revoked-as-named = Revoked device { $id }
cli-device-revoked-current = This was the device you are using. To get access again, create a code on the server with `nudod device add` and pair this device.
# `nudo device add`: `$name` is the device name and `$when` the local date and time the code stops working.
cli-pairing-code = Pairing code for { $name }, valid once until { $when }:
cli-pairing-login = On the new device, run:
cli-pairing-scan = Or scan this QR code with the nudo app:
# `$server` is the URL this client uses for the server.
cli-pairing-loopback = This server is at { $server }, which no other device can reach, so there is no QR code. Point this client at the server's public address (`nudo config set server <url>`) and run the command again.
# `nudo login`
cli-login-code-prompt = Pairing code:
cli-login-no-code = no pairing code given
cli-login-bad-url = not a server address (it must start with http:// or https:// and have no query or fragment): { $url }
# `$device` is the name the device was given when its code was created.
cli-login-done = Logged in to { $server } as { $device }
# `$variable` is the name of an environment variable.
cli-login-env-overrides = warning: { $variable } is set in the environment and takes precedence over what was just saved in the config file
cli-hint-login-invalid-code = the code is wrong, expired or already used; create a new one with `nudo device add` or `nudod device add`
cli-hint-login-unsaved = the code is used up and nothing was saved; create a new one and try again
# `$name` is what the user typed.
cli-device-ambiguous = several devices match '{ $name }'
# Hint: `$devices` is a list of devices, one per line, already indented.
cli-hint-device-choose =
    revoke one by its ID:
      { $devices }
# Same as `error-ambiguous`, for a device ID prefix (`nudo device revoke`).
error-ambiguous-device = prefix '{ $prefix }' matches more than one device
# `$device` is what the user typed: no active device has that name or ID.
error-no-such-device = no active device is named or has the ID '{ $device }'

## CLI: server

cli-stopped = Stopped nudod at { $server }
cli-not-running = nudod is not running at { $server }
cli-usage-all-alone = --all goes alone or with `tui`; for a listing use `nudo ls --all`
cli-no-project-at = no project at '{ $path }'
## Errors nudod reports by code
# Same wording as nudod's English text. `$what` is the missing thing, such as `task 1a2b`.
error-not-found = not found: { $what }
# `$reference` is what the lookup named: an ID or a prefix of one, a label name, a URL, a path.
# A message per entity, as the noun's gender and the grammar around it change by language.
error-not-found-task = not found: task { $reference }
error-not-found-project = not found: project { $reference }
error-not-found-comment = not found: comment { $reference }
error-not-found-link = not found: link { $reference }
error-not-found-device = not found: device { $reference }
error-not-found-label = not found: label '{ $reference }'
error-not-found-project-path = not found: project path '{ $reference }'
error-not-found-dependency = not found: dependency { $reference }
# `$prefix` is the ID prefix the user typed.
error-ambiguous = prefix '{ $prefix }' matches more than one task
error-id-too-short = ID '{ $id }' is too short: use at least { $min } characters
error-invalid-id = invalid ID: '{ $id }'
# Why an `invalid` request was refused; `nudod` names the reason (ADR 0063).
error-title-empty = a task needs a title
error-title-too-long = a task title can have at most { $max } characters (this one has { $chars }); put the details in the notes
error-parent-other-project = a subtask must be in the same project as its parent
error-subtask-too-deep = only one level of subtasks is supported
error-own-parent = a task cannot be its own parent
error-parent-has-subtasks = a task with subtasks cannot become a subtask
error-comment-empty = a comment can't be empty
error-label-added-and-removed = a label can't be added and removed at once
error-unrecognized-date = unrecognized date: '{ $input }'
error-unrecognized-time = unrecognized time: '{ $input }'
# Same, for a comment ID prefix (`nudo comment rm`).
error-ambiguous-comment = prefix '{ $prefix }' matches more than one comment
# `$path` is the directory that is in no project.
error-no-project = '{ $path }' is not inside a git repo or an initialized project
# `$char` is the character found, as its code point, such as `U+001B`.
error-control-character-title = a task title can't contain control characters (found { $char })
error-control-character-notes = task notes can't contain control characters other than line breaks and tabs (found { $char })
error-control-character-project-name = a project name can't contain control characters (found { $char })
error-control-character-label = a label name can't contain control characters (found { $char })
error-control-character-comment = a comment can't contain control characters other than line breaks and tabs (found { $char })
error-control-character-author = a comment author can't contain control characters (found { $char })
error-control-character-device-name = a device name can't contain control characters (found { $char })
error-control-character-stage-name = a stage name can't contain control characters (found { $char })
error-unauthorized = this device has no valid session: the token is missing or unknown (run `nudo login`)
error-session-revoked = this device's session was revoked (run `nudo login` to pair it again)
error-invalid-code = this pairing code is not valid: it may be wrong, expired or already used
error-auth-disabled = this server requires no session, so it has no devices to pair or list (set NUDO_TOKEN on the server)
error-too-many-attempts = too many failed attempts from this address: wait a few minutes and try again
error-payload-too-large = the request is too large for the server (the limit is 1 MiB)

cli-err-no-log-dir = cannot find a directory for the nudod log; set HOME
cli-err-create = cannot create { $path }: { $reason }
cli-err-open = cannot open { $path }: { $reason }
cli-err-current-dir-gone = the current directory does not exist any more; move to another one or use --dir
cli-err-current-dir = cannot read the current directory: { $reason }
cli-err-write-output = cannot write the output: { $reason }
cli-err-read-code = cannot read the login code: { $reason }
cli-err-notes-create = cannot create the notes file: { $reason }
cli-err-notes-read = cannot read the notes file { $path }: { $reason }
cli-err-themes-dir = cannot read the themes folder { $path }: { $reason }
cli-err-start-not-found = nudod is not running at { $server } and could not be started: `{ $path }` not found next to nudo or on PATH
cli-err-start = cannot start { $path }: { $reason }
cli-err-not-answering = started nudod but it is not answering at { $server }; see { $log }
# `$error` is the reason, already worded.
cli-err-foreign-server = { $error }; another program may be using { $server }
cli-err-stop-remote = nudod at { $server } is not on this machine; stop it where it runs
cli-err-stop-container = { $message }; if it runs in a container, stop it with `docker compose stop`
cli-err-stop-timeout = nudod at { $server } did not stop in time
# First line of a failure on stderr; `$message` is the error.
cli-error-line = error: { $message }
# Second line of a failure on stderr; `$hint` says how to fix it.
cli-hint-line = hint: { $hint }
cli-err-unreachable = cannot reach nudod at { $server }: { $reason }
cli-err-server-url = the server URL cannot have a query or a fragment: { $url }
cli-err-server-too-old = the server at { $server } is too old for this command (API level { $have }, needs { $need }); update nudod
cli-err-no-valid-answer = no valid answer from nudod at { $server }: { $reason }
cli-err-bad-response = bad response from nudod: { $reason }
cli-err-unexpected-response = unexpected response from nudod: { $reason }
# `$status` is an HTTP status such as `404 Not Found`.
cli-err-answered = nudod answered { $status }

## CLI: backup

cli-backup-disabled = Backups are disabled. Turn them on with `nudo config set backup.enabled true`.
# Labels of the backup report, shown aligned in a column before their value.
cli-backup-folder = Folder
cli-backup-kept = Kept
cli-backup-latest = Latest
# `$path` is a file and `$size` its size, such as `2 KB`.
cli-backup-saved = Saved { $path } ({ $size })
# `$count` snapshots are kept: the `$keep` most recent and one a day for `$days` days.
cli-backup-kept-value =
    { $count } (the { $keep } most recent + one a day for { $days } { $days ->
        [one] day
       *[other] days
    })
cli-backup-last-error = Last error: { $error }
# `$when` is a date and time.
cli-backup-index-rebuilt = Search index last rebuilt { $when }, after a failed check
cli-backup-only-here-no-folders =
    These copies are only on this disk. To keep them elsewhere, point
    backup.dir at a folder that is synced or backed up:
cli-backup-only-here-folders = These copies are only on this disk. Folders synced to the cloud here:
cli-backup-use-one = To use one: nudo config set backup.dir "<folder>/nudo"
cli-hint-backup-enable = enable them with `nudo config set backup.enabled true`
# File sizes: `$size` is a number.
cli-size-bytes = { $size } B
cli-size-kb = { $size } KB
cli-size-mb = { $size } MB

## CLI: config

# `$path` is the config file.
cli-config-empty = { $path } is empty or missing. Keys:
cli-config-not-set = (not set)
cli-config-not-set-backup-dir = (not set; nudod uses backups/ next to its database)
# `$value` is a setting and `$env` the name of an environment variable.
cli-config-from-env = { $value } (from { $env })
cli-config-default = { $value } (default)
cli-config-saved = Saved { $key }.
cli-config-restarted = Restarted the local nudod to apply it.
cli-config-note-restart-yourself = Note: { $key } is read by nudod and autostart is off: restart the local nudod yourself to apply it.
cli-config-saved-not-applied = { $key } is saved in the config file, but the local nudod has not picked it up.
cli-config-unknown-keys-ignored = { $keys }: unknown keys, ignored (written by another version of nudo?)
cli-config-note-remote = Note: { $key } is read by nudod, which runs at { $server }; set it there.
cli-config-no-location = cannot find the config file location; set HOME or NUDO_CONFIG
cli-config-remote-is-a-list = The remote servers are a list: `nudo login <url>` adds one, the dashboard's Settings tab switches between them and removes them, or edit the file
cli-config-unknown-key =
    unknown key '{ $key }'. Known keys:
    { $keys }
cli-config-cannot-read = cannot read { $path }: { $reason }
cli-config-invalid-file = invalid { $path }: { $reason }
cli-config-invalid-result = invalid result: { $reason }
cli-config-cannot-create = cannot create { $path }: { $reason }
cli-config-cannot-write = cannot write { $path }: { $reason }
cli-config-tmp-left = { $message }; the temporary file { $path } may hold the token and could not be removed ({ $reason }): delete it by hand
# `$key` is a setting name and `$value` what the user typed.
cli-config-needs-bool = '{ $key }' takes true or false, not '{ $value }'
cli-config-needs-one-of = '{ $key }' takes { $values }, not '{ $value }'
cli-config-needs-number = '{ $key }' takes a whole number, not '{ $value }'

## CLI: watch

# Hint after a failure: no project here. Names commands the user can type.
cli-hint-no-project-watch = run `nudo init` to make this directory a project, or use `nudo watch --all`
# `nudo watch`: a task was created; `$id` is its short id.
watch-task-created = task { $id } created: { $title }
# `nudo watch`: a task changed.
watch-task-updated = task { $id } updated: { $title }
# `nudo watch`: a task was deleted.
watch-task-deleted = task { $id } deleted
# `nudo watch`: a project changed.
watch-project-updated = project { $name } updated
# `nudo watch`: a project was deleted; `$id` is its full id.
watch-project-deleted = project { $id } deleted
# `nudo watch`: a comment was added to the task `$id`; `$body` is its first line, with an ellipsis if it goes on.
watch-comment = comment on { $id } by { $author }: { $body }
# `nudo watch`: the line after a reconnection, and when the server says the events were missed. `resync` stays as it is.
watch-resync = resync: events may have been missed
# `nudo watch`, to stderr: the connection dropped and is retried; `$reason` says why.
watch-lost = connection lost ({ $reason }); trying again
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
tui-section-more = { $count } more

## TUI: list

tui-empty-list = Nothing here. Press a to add a task.
tui-empty-search = No tasks match the search.
tui-loading = Loading…
tui-start-retry = Press r to try again, or q to quit.
tui-start-quit = Press q to quit.
tui-saving = Saving… keys that change something wait for it.

# List's top edge, without `tui.icons`: the button that opens the label filter, and the
# one that switches the factory view (tasks grouped by stage). Each is drawn in a box.
tui-header-labels-button = labels
tui-header-factory-button = factory
# Header, among the filters: which completed tasks the list shows (see the
# `tui-done-*` messages).
tui-header-done = done: { $what }
# Which completed tasks the list shows; follows "done:" in the header.
tui-done-recent = today/yesterday
tui-done-all = all
tui-done-none = none
tui-done-today = today
# Footer notice after pressing `c`; `$what` is one of the `tui-done-*` messages.
tui-done-shown = Completed tasks shown: { $what }
tui-factory-on = Factory view: tasks by stage
tui-factory-off = Usual view
# Status line when `f` is pressed in a project that has only the stages every project has.
tui-factory-hint = This project has no factory yet. Set one up with p › 4 Factory.
# Status line when `f` is pressed in Today, Upcoming or All and no project has a factory.
tui-factory-hint-all = No project has a factory yet. Set one up in a project's dashboard, p › 4 Factory.

## TUI: connection and header

# Header: the live connection to the server is being established.
tui-live-connecting = connecting
tui-live-unauthorized = unauthorized
tui-live-forbidden = forbidden
tui-live-blocked = blocked
# The session was revoked: the TUI stops trying.
tui-live-revoked = session revoked: run `nudo login`
tui-live-unreachable = server unreachable
# `$code` is the HTTP status code.
tui-live-offline-http = offline (HTTP { $code })
tui-live-offline = offline
# Header, where the server's name goes: the server runs on this same machine.
tui-server-local = local
# Header: the server speaks an older API level than this client.
tui-server-older = server outdated
# Header: the server speaks a newer API level than this client.
tui-server-newer = server newer
# Header: tag after the name of a project that is a git repo.
tui-project-git = git

## TUI: dates

tui-weekday-mon = Mon
tui-weekday-tue = Tue
tui-weekday-wed = Wed
tui-weekday-thu = Thu
tui-weekday-fri = Fri
tui-weekday-sat = Sat
tui-weekday-sun = Sun

tui-month-jan = Jan
tui-month-feb = Feb
tui-month-mar = Mar
tui-month-apr = Apr
tui-month-may = May
tui-month-jun = Jun
tui-month-jul = Jul
tui-month-aug = Aug
tui-month-sep = Sep
tui-month-oct = Oct
tui-month-nov = Nov
tui-month-dec = Dec

# A date without its year, e.g. `7 Oct`; `$day` is the day of the month and `$month`
# one of the `tui-month-*` messages.
tui-date-short = { $day } { $month }
# A date with its year but not its weekday, e.g. `7 Oct 2027`.
tui-date-short-year = { $day } { $month } { $year }
# A date with its weekday, e.g. `Wed 7 Oct`.
tui-date-weekday-short = { $weekday } { $day } { $month }
# A date in full, e.g. `Wed 7 Oct 2026`.
tui-date-full = { $weekday } { $day } { $month } { $year }
# A date and a time of day, e.g. `today 14:32` or `7 Oct 09:10`; `$date` is a
# relative day (`tui-today`, `tui-yesterday`) or a date, `$time` is `HH:MM`.
tui-date-time = { $date } { $time }

# Due date in a task row, and relative date in the task detail.
tui-today = today
tui-tomorrow = tomorrow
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
tui-field-id = id
# Label of a field in the task detail: the project the task belongs to.
tui-field-project = project
# Label of a field in the task detail: the parent task of a subtask.
tui-field-parent = parent
# Label of a field in the task detail: the due date.
tui-field-due = due
# Label of a field in the task detail: when the task was created.
tui-field-created = created
# Label of a field in the task detail: when the task was completed.
tui-field-done = done
# Label of a field in the task detail: the task's links to issues and pull requests on a forge.
tui-field-remote = remote
# Label of a field in the task detail: the tasks this one depends on.
tui-field-depends-on = depends
# Label of a field in the task detail: the tasks that depend on this one.
tui-field-blocks = blocks
# Label of a field in the task detail: the stage of the task.
tui-field-stage = stage
tui-field-waiting = waiting
# Pill of a task row that waits for another task.
tui-pill-blocked = waiting
# State of a remote link in the task detail, shown after its title.
tui-link-state-open = open
tui-link-state-closed = closed
tui-link-state-merged = merged
tui-link-state-deleted = deleted
# Heading in the task detail, above the subtasks.
tui-subtasks = Subtasks
# Heading in the task detail, above the notes.
tui-notes = Notes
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
tui-question-withdrawn = withdrawn
tui-question-send = Send
# Asked before removing a dependency of the open task; `$name` is the title of the task it depends on.
tui-confirm-delete-dependency = Remove the dependency on { $name }? y/n
# Asked before removing a task that depends on the open one; `$name` is its title.
tui-confirm-delete-dependent = Stop { $name } depending on this task? y/n
# The same question for a task with subtasks; `$subtasks` is the `tui-task-subtasks`
# message.
tui-confirm-delete-task-subtasks = Delete task { $name } and { $subtasks }? y/n
# What goes with a task in the question above, e.g. `its 3 subtasks (1 open, 2
# completed)`; `$parts` lists the counts as `tui-count-open` and `tui-count-completed`.
tui-task-subtasks =
    its { $total } { $total ->
        [one] subtask
       *[other] subtasks
    } ({ $parts })
# Part of `tui-project-tasks`: tasks that are not done.
tui-count-open = { $count } open
# Part of `tui-project-tasks`: tasks that are done.
tui-count-completed = { $count } completed

# Prompts of the footer input. The hint, when there is one, goes in parentheses after
# the prompt, and is dropped when the terminal is narrow.
tui-prompt-add-subtask = New subtask
tui-prompt-add-subtask-hint = enter adds another, esc closes
tui-prompt-add = New task
tui-prompt-add-hint = enter adds, esc cancels
tui-prompt-add-dates-hint = enter adds, tab dates, esc cancels
tui-prompt-add-subtask-dates-hint = enter adds another, tab dates, esc closes
tui-prompt-add-labels-hint = enter adds, tab dates and labels, esc cancels
tui-prompt-add-subtask-labels-hint = enter adds another, tab dates and labels, esc closes
tui-prompt-add-row-hint = space applies, enter adds, esc text
tui-add-date-today = today
tui-add-date-tomorrow = tomorrow
tui-add-date-plus2d = +2d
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
tui-prompt-due = Due
tui-prompt-due-hint = today, friday, +3d, 2026-10-20; empty clears
tui-prompt-notes = Notes
# Prompt of the input of a new comment (`C`).
tui-prompt-comment = Comment
# Prompt of the input of a reply to a comment (`r` on a highlighted one).
tui-prompt-reply = Reply
# Prompt of the input that edits a comment (`e` on a highlighted one).
tui-prompt-edit-comment = Edit comment
tui-prompt-notes-hint = enter saves, alt+enter or ctrl+j for a new line
tui-prompt-project-name = Project name

# Footer notice about changes made elsewhere (another client); several are joined with
# commas. `$count` tasks were created in project `$name`.
tui-elsewhere-created =
    +{ $count } { $count ->
        [one] task
       *[other] tasks
    } in { $name }
# Footer notice about changes made elsewhere: tasks changed or deleted in project `$name`.
tui-elsewhere-changed =
    { $count } { $count ->
        [one] task
       *[other] tasks
    } changed in { $name }

# Footer notice after a change that `u` can take back.
tui-undoable = { $message }, u to undo
# Footer notice after pressing `u`; `$what` is one of the `tui-undo-*` messages.
tui-undone = Undone: { $what }
# Same, when more changes can be taken back.
tui-undone-more = Undone: { $what }, u to undo more
# Footer notice after selecting text in the task detail with the mouse.
tui-copied = Copied
# Footer error when a link (or `-`) leads to a task that is no longer loaded.
tui-link-gone = That task is no longer here
# Footer notice when `-` has nowhere to go back to.
tui-history-empty = No task link to go back from
tui-no-links = No links here
# Footer notice when a link is clicked or chosen over SSH: its address is copied instead.
tui-link-copied-ssh = Link copied: over SSH, nudo cannot open it on your machine
# Footer error when the system's opener (open, xdg-open) cannot start.
tui-link-open-failed = Could not open the link: { $error }
# Footer error when the config file changed while the TUI was open and could not be
# loaded; the previous settings stay.
tui-settings-reload-failed = Could not reload the settings, the previous ones stay: { $error }
# Footer notices when following a link to a task drops what hid it.
tui-link-search-cleared = Search cleared to show the task
tui-link-labels-cleared = Label filter cleared to show the task
# What `u` took back: the completion of a task.
tui-undo-done = done
tui-undo-delete = delete
tui-undo-move = move
tui-undo-reparent = parent change
tui-undo-due = due date
tui-undo-labels = labels
tui-nothing-to-undo = Nothing to undo

# Footer notice after marking a task done; `$title` is the task's title.
tui-task-done = Done: { $title }
tui-task-reopened = Reopened: { $title }
tui-task-added = Added { $id }
tui-task-moved = Moved to { $project }
tui-task-nested = Now a subtask of “{ $parent }”
tui-task-unnested = Now a top-level task
tui-task-deleted = Deleted
tui-project-renamed = Renamed to { $name }
tui-project-deleted = Deleted { $name }
# The question before deleting a project or a task could not open, as the user moved
# on; `$name` is its name or title.
tui-delete-dropped = Delete of { $name } not started: press Delete again
tui-due-set = Due { $date }
tui-due-cleared = Due date cleared
tui-stage-open-set = Handed to agents (open)
tui-stage-open-set-issue = Handed to agents (open); its issue { $issue } is still open on the forge
tui-stage-open-cleared = Taken back from agents
tui-stage-needs-input-set = Back in needs-input: it has open questions
tui-notes-saved = Notes saved
tui-comment-added = Comment added
tui-comment-added-ready = Comment added. The task is ready: press o to send it back to open
tui-comment-added-open = Reply sent: no questions left, the task goes back to open
tui-comment-edited = Comment edited
tui-comment-deleted = Comment deleted
tui-dependency-added = Dependency added
tui-dependency-removed = Dependency removed
# Footer notice after saving a task's labels in the label picker.
tui-labels-saved = Labels saved
# Footer notice after clicking a label's pill in the task detail, which takes
# the label off the task; `$name` is the label's name.
tui-label-removed = Removed label { $name }
# Footer notice after choosing the labels to filter the list by; `$labels` are
# their names, separated by commas.
tui-label-filter-set = Showing tasks labelled { $labels }
tui-label-filter-cleared = Label filter cleared

tui-error-inbox-rename = The inbox can't be renamed
tui-error-inbox-delete = The inbox can't be deleted
tui-error-no-move-target = There is nowhere to move it to
tui-error-no-depend-target = There is no other open task to depend on
tui-error-open-completed = A completed task can't be opened for agents
tui-error-open-in-stage = Its stage is “{ $stage }”: only a task with no stage, one in needs-input, an open one or a ready one can be toggled
tui-error-parent-unsupported = This nudod does not support changing the parent; update it
tui-error-has-subtasks = That task has subtasks, so it cannot become one
tui-error-subtask-has-no-subtasks = A subtask can't have subtasks
tui-error-title-empty = the title is empty
tui-error-completed-no-order = Completed tasks have no manual order
tui-error-order-in-project = Order is set within a project; open one
tui-error-order-by-due = Overdue and Upcoming are sorted by due date
tui-error-order-by-stage = Tasks in a stage are ordered by when they entered it
tui-error-order-in-search = Results are ranked, not ordered; clear the search first
tui-error-task-not-found = task not found
tui-error-comment-not-found = comment not found
tui-error-add-failed = Could not add "{ $title }": { $error }
tui-error-unsent-text = Not saved: "{ $text }"
tui-error-unsent = What you did after the failed save was not saved
tui-error-worker = the background worker stopped; restart nudo
# Printed after leaving with a second ctrl+c while a save had not ended.
tui-write-unknown = Left while a save was still on its way: it may or may not have reached the server.
tui-write-no-answer = The save got no answer: it may or may not have reached the server.
# Shown when the terminal UI cannot start; `$error` is the system's explanation.
tui-error-terminal = cannot start the terminal UI: { $error }
# Printed after the screen is restored when a background thread panicked; `$message` is the panic.
tui-background-panic = a background thread of nudo failed: { $message }
# `$program` is the editor's command and `$status` how it ended.
tui-error-editor-exited = { $program } exited with { $status }; nothing saved
# `$error` is the system's explanation.
tui-error-editor-run = cannot run { $program }: { $error }

# Printed on the plain terminal while the notes are edited in the editor.
tui-editing-notes =
    Editing the notes of “{ $title }” in { $editor }.
    Save and close the file to return to nudo.

# Printed on the plain terminal while a comment is edited in the editor.
tui-editing-comment =
    Editing a comment on “{ $title }” in { $editor }.
    Save and close the file to return to nudo.

## TUI: pickers and help

# Destination picker: nothing matches what is typed.
tui-picker-no-match = No match
# Title of the picker that moves a task; `$title` is the task's title.
tui-picker-move-title = Move “{ $title }”
tui-picker-move-hint = enter move · esc cancel
tui-picker-theme-title = Theme
tui-picker-theme-hint = enter set · esc restore
tui-picker-theme-note = ◐ dark · ◑ light · no mark: follows the terminal
# Rows of the move picker: `$title` is a task to move under, `$name` a project.
tui-picker-no-parent = No parent task
tui-picker-has-subtasks = Has subtasks, so it cannot go under another task
tui-picker-parent = Under: { $title }
tui-picker-project = Project: { $name }
# Title of the picker that adds a dependency; `$title` is the task that will depend on the one chosen.
tui-picker-depend-title = Make “{ $title }” depend on
tui-picker-depend-hint = enter add · esc cancel
# Heading of the label picker, above the task's title.
tui-labels-heading = Labels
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
tui-help-group-navigation = Navigation
tui-help-group-views = Views
tui-help-group-tasks = Tasks
tui-help-group-notes = Notes and comments
tui-help-group-labels = Labels and search
tui-help-group-screen = Screen
tui-help-group-general = General
# Keys at the foot of the help popup when everything fits.
tui-help-hint = esc close
# Keys at the foot of the help popup when it scrolls.
tui-help-hint-scroll = ↑↓ scroll · esc close

## TUI: key hints in the footer

# Each hint is a short label next to its key. The key names are not translated.
# Footer hint on `↑↓ ←→`, first in every footer: the arrows move through the panels and between them.
tui-hint-navigate = navigate
# Footer hint on `esc`: close the open task.
tui-hint-close = close
# Footer hint on `esc` in the list: clear the search filter.
tui-hint-clear = clear
# Footer hint on `x`: mark the task done.
tui-hint-done = done
# Footer hint on `x` for a completed task: mark it not done.
tui-hint-undone = undone
# Footer hint on `space` for a section header: collapse the section.
tui-hint-fold = fold
# Footer hint on `space` for a collapsed section header: expand it.
tui-hint-unfold = unfold
# Footer hint on `a`: add a task.
tui-hint-add = add
# Footer hint on `e`: edit the title.
tui-hint-edit = edit
# Footer hint on `e` in the sidebar: rename the project.
tui-hint-rename = rename
# Footer hint on `d`: set the due date.
tui-hint-due = due
# Footer hint on `n`: edit the notes.
tui-hint-notes = notes
# Footer hint on `C` in the open task: comment on it.
tui-hint-comment = comment
# Footer hint on `del`: delete the task.
tui-hint-delete = delete
# Footer hint on `c`: choose which completed tasks to show.
tui-hint-completed = completed
# Footer hint on `s`: search the tasks.
tui-hint-search = search
# Footer hint on `s` with the focus on the sidebar: search the projects. Also the faint word in the field while it is empty.
tui-hint-search-projects = search projects
# Footer hints while the search is typed in the header: `enter` keeps what is searched for, `esc` clears it, the arrows move through the results. Items are split on " · ", and each into its key and what it does on its first space.
tui-search-hint = enter keep · esc clear · ↑↓ results
# Footer hints while the sidebar's search is typed: `enter` opens the project highlighted, `esc` closes the search, the arrows choose. Items are split on " · ", and each into its key and what it does on its first space.
tui-sidebar-search-hint = enter open · esc close · ↑↓ choose
# Footer hint on `?`: open the help popup.
tui-hint-help = help
# Footer hint on `r` with a comment highlighted: reply to it.
tui-hint-reply = reply
# Footer hint on `j k` in the list: move the task down or up.
tui-hint-reorder = reorder

## TUI: help popup

# Each message describes the keys listed beside it in the popup.
tui-help-move = Move between tasks and panels
tui-help-top-bottom = Top / bottom
tui-help-next-view = Next / prev view
# Keys 1 to 4 jump to a view.
tui-help-views = { tui-view-today }, { tui-view-upcoming }, { tui-view-all }, { tui-view-inbox }
tui-help-home = Starting project
tui-help-close = Close task, clear search
tui-help-links = Next / previous link; enter follows it
tui-help-go-back = Back after following a link
tui-help-done = Complete / reopen
tui-help-open = Hand to agents / take back
tui-help-fold = Fold subtasks or section (click ⏵ ⏷ ⏶)
tui-help-add = Add task or subtask (title @fri: due)
tui-help-edit = Edit title (detail: comment; sidebar: name)
tui-help-due = Due: today, fri, +3d…
tui-help-due-today = Due today
tui-help-postpone = Postpone one day
tui-help-notes = Quick notes (several lines: $EDITOR)
tui-help-notes-editor = Notes in $EDITOR
tui-help-comment = Add a comment
tui-help-reply = Reply to a comment
tui-help-move-task = Move to a task or project
tui-help-depend = Depend on another task
tui-help-labels = Add or remove labels (open task: also l)
tui-help-label-filter = Filter by labels (esc clears)
tui-help-delete = Delete (sidebar: project)
tui-help-reorder = Move task down / up
tui-help-undo = Undo last change
# Key `c`: which completed tasks to show.
tui-help-cycle-done = Done: today/yesterday, all, none…
tui-help-factory = Factory view: tasks grouped by stage
tui-help-search = Search (sidebar: projects; esc clears)
tui-help-help = Help
tui-help-sidebar = Show / hide sidebar
tui-help-maximize = Panel full screen / back
tui-help-ids = Show / hide task IDs
tui-help-quit = Quit

# How a load error names an embedded theme; `$name` is its name.
theme-embedded = embedded theme `{ $name }`
# A theme name with characters a file name should not have; `$name` is the name.
theme-error-name = `{ $name }` is not a valid theme name: use letters, digits, `-` and `_`
# A theme nobody provides; `$embedded` lists the embedded themes.
theme-error-not-found = there is no theme named `{ $name }`: that file does not exist and the embedded themes are { $embedded }
# The same, when there is no themes folder.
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
theme-detail-missing-table = missing table `{ $key }`
# A key that names a palette entry where only a colour fits.
theme-detail-colour = `{ $key }` must be a colour, not a palette name
# A surface `amount` out of range.
theme-detail-amount = `{ $key }` must be between 0 and 1
# A surface that has nothing to show without a background.
theme-detail-fallback = `{ $key }` needs a `fallback` or a `fallback_256`
# `markdown.task_link` would match every span of text.
theme-detail-task-link = `{ $key }` needs a `fg` or one of `bold`, `italic` and `underlined`
# A theme file given by path does not exist.
theme-error-no-file = the file does not exist
# `nudo theme list`: an embedded theme; `$name` is its name.
cli-theme-embedded = { $name } (embedded)
# A theme of the user's themes folder; `$path` is its file.
cli-theme-user = { $name } ({ $path })
# A theme of the user's that replaces the embedded one of its name.
cli-theme-replaces = { $name } ({ $path }, replaces the embedded one)
# `nudo theme check` on a theme that loads; `$path` is the file.
cli-theme-valid = { $path }: the theme is valid

## Task stages

# Name of a task stage, shown by the CLI and the TUI.
stage-open = open
stage-planning = planning
stage-ready = ready
stage-in-progress = in progress
stage-on-review = in review
stage-needs-input = needs input
stage-unknown = unknown

tui-help-dashboard = Dashboard (⚙)
tui-dashboard-tab-labels = Labels
tui-dashboard-tab-stats = Stats
tui-dashboard-tab-factory = Factory
tui-dashboard-tab-settings = Settings
tui-dashboard-tab-about = About
tui-dashboard-empty = Pending
tui-dashboard-hint-tabs = tabs
tui-dashboard-hint-close = close

# Drafts of the notes and comment inputs.
tui-draft-kept = Draft kept; open it again to continue
tui-draft-restored = Draft restored
tui-error-draft-kept = { $error }; the text is kept as a draft
tui-notes-changed = The notes changed while you were editing them; your text is kept as a draft, open it again to continue over the current notes
tui-dashboard-hint-move = navigate
tui-dashboard-hint-change = change
tui-dashboard-hint-remove = remove
tui-settings-scope = These settings apply to every project.
tui-settings-theme = Theme
tui-settings-density = Density
tui-settings-icons = Icons
tui-settings-icons-auto = Automatic ({ $value })
tui-settings-key-hints = Key hints
tui-settings-density-compact = compact
tui-settings-density-comfortable = comfortable
tui-settings-on = on
tui-settings-off = off
tui-settings-fixed-by-env = fixed by { $var }
tui-settings-fixed-status = { $var } is set in the environment, so it wins over the config file.
tui-settings-no-config = There is no config file path, so nothing can be changed here.
tui-settings-help-theme = The colors of the TUI.
tui-settings-help-density = How much room the list leaves between rows.
tui-settings-help-icons = Nerd Font icons. If you see boxes below, install a Nerd Font and pick it in your terminal, or turn icons off. Automatic turns them off in Terminal.app when its font is not a Nerd Font.
tui-settings-help-key-hints = Shows at the bottom the keys of the task list; off, their row goes to the panels and ? still opens the help. The dashboard, the search and the popups keep theirs.
tui-settings-icons-sample = Sample:

tui-preview-task-normal = A normal task
tui-preview-task-selected = The selected task
tui-preview-task-done = A done task
tui-preview-task-overdue = An overdue task
tui-preview-task-today = A task due today
tui-preview-task-label = A task in progress
tui-preview-label = design
tui-preview-markdown-text = **Bold**, *italic* and `code`
tui-preview-markdown-item = A list item
tui-preview-markdown-quote = A quote
tui-preview-comment = A comment on the selected task
tui-preview-band = A popup band
tui-preview-pill = pill

tui-stats-card-today = Today
tui-stats-card-open = Open
tui-stats-card-week = This week
tui-stats-card-month = This month
tui-stats-card-active-days = Active days
tui-stats-card-streak = Streak
tui-stats-overdue = { $count } overdue
tui-stats-loading = Loading…
tui-stats-unsupported = The server has no stats; update nudod
tui-stats-empty = No tasks completed yet
tui-prompt-server-url = Server URL
tui-prompt-server-url-hint = address of the nudo server
tui-settings-server = Server
tui-settings-server-local = Local
tui-settings-server-no-remote = There is no remote server kept: enter to type one.
tui-settings-help-server = Where nudo’s tasks are: Local, a nudod on this machine that nudo starts when it needs it, or a remote server. ← → go through Local and each remote server; enter adds one, checked before it is saved; d removes the chosen one from this device. nudo uses it from its next start.
tui-settings-server-saved = Server saved. It applies when you restart nudo.
tui-settings-server-not-nudo = { $url } answers, but it is not a nudo server.
tui-settings-server-needs-pairing = This server asks for pairing: nudo login { $url } <code>
tui-settings-server-remove-question = Remove the remote server { $url } and its token from this device?
tui-settings-server-removed = Removed { $url } from this device. It stays paired on the server.
tui-settings-server-local-not-removable = Local cannot be removed.
tui-settings-server-not-in-use = not in use
tui-settings-server-not-paired = not paired
tui-settings-server-added-unpaired = Added { $url }, but it asks for pairing: nudo login { $url } <code>

# The Stats tab's bars of completed tasks.
tui-stats-chart-weeks = Per week
tui-stats-chart-months = Per month
tui-prompt-backup-dir = Backups folder
tui-prompt-backup-dir-hint = absolute path; empty for the default
tui-settings-backup-dir = Backups folder
tui-settings-help-backup-dir = The folder where nudod keeps its snapshots. Empty goes back to backups/ next to the database. The folder is checked before saving, and the local nudod restarts to use it. Enter to type it.
tui-settings-backup-dir-default = backups/ next to the database
tui-settings-backup-dir-not-utf8 = { $dir } is not valid UTF-8.
tui-settings-backup-dir-relative = { $dir } is not an absolute path.
tui-settings-backup-dir-create = Cannot create { $dir }: { $error }
tui-settings-backup-dir-write = Cannot write in { $dir }: { $error }

# Dashboard settings: language
tui-settings-language = Language
tui-settings-language-auto = Automatic
tui-settings-help-language = Language of nudo's text, applied at once; automatic follows the locale (LC_ALL, LC_MESSAGES, LANG).

# Dashboard settings: comment author and nudod autostart
tui-prompt-author = Comment author
tui-prompt-author-hint = name of the author of your comments; empty for your system name
tui-settings-author = Comment author
tui-settings-help-author = The name your comments are written under, applied at once. Empty goes back to your system user's name. Enter to type it.
tui-settings-autostart = Start nudod
tui-settings-help-autostart = Whether nudo starts a local nudod when it needs one. It counts the next time you open nudo; turning it off does not stop the nudod that is running (nudo stop). With a remote server it does nothing.

# Dashboard settings: the backup settings
tui-settings-backup-enabled = Automatic backups
tui-settings-backup-keep = Backups to keep
tui-settings-backup-days = Daily backups for (days)
tui-settings-backup-delay = Wait before a backup (s)
tui-prompt-backup-keep = Backups to keep
tui-prompt-backup-days = Days of daily backups
tui-prompt-backup-delay = Seconds before a backup
tui-prompt-backup-number-hint = a whole number; empty for the default
tui-settings-help-backup-enabled = Whether nudod takes automatic backups. The local nudod restarts to apply a change. Enter to switch it.
tui-settings-help-backup-keep = How many recent backups to keep (10 by default). 0 counts as 1. Enter to type it.
tui-settings-help-backup-days = Also keep one backup a day for this many days (30 by default). 0 keeps no daily backups. Enter to type it.
tui-settings-help-backup-delay = Seconds without changes before a backup (300 by default). 0 makes a backup after every change. Enter to type it.
tui-settings-backup-off-note = backups off
tui-settings-background = Background
tui-settings-background-terminal = terminal's
tui-settings-background-theme = theme's
tui-settings-help-background = The background the TUI is drawn on: the terminal's (keeps its transparency, blur or image) or the theme's own.
tui-settings-background-no-truecolor-note = terminal's: no 24-bit colour
tui-settings-background-no-own-note = terminal's: the theme has none
tui-settings-backup-saved = Backup settings saved. They apply when nudod starts.
tui-settings-backup-restarted = Backup settings saved. The local nudod restarted to use them.
tui-settings-backup-restart-yourself = Backup settings saved. Autostart is off: restart the local nudod yourself to apply them.
tui-settings-backup-not-applied = The backup settings are saved in the config file, but the local nudod has not picked them up.

cli-invalid-stage-id = invalid stage id '{ $id }': use lowercase letters, digits and hyphens (up to 32 characters)
cli-invalid-stage-tone = invalid stage tone '{ $tone }': use a colour of the terminal (red, bright-blue...) or accent, success, warning or danger
cli-hint-no-project-stage = run `nudo init` to make this directory a project, or use `--project`
cli-stage-col-id = id
cli-stage-col-name = name
cli-stage-col-color = dark
cli-stage-col-light = light
cli-stage-blink = blinks
cli-stage-init-already = this project already has stages besides open and needs-input; nothing was written
cli-stage-exists = the project already has a stage '{ $id }'
cli-stage-edit-nothing = nothing to change: pass --name, --color, --color-light or --blink (or their --no- forms)
cli-stage-mv-itself = a stage can't be placed next to itself ('{ $id }')
cli-hint-stage-not-in-project = see the project's stages with `nudo stage ls`; set up a factory with `nudo stage init` or `nudo stage add <id>`
cli-hint-stage-in-use = say where its tasks go with `--to <stage>`, or `--to none` to leave them without a stage
error-stage-not-in-project = '{ $stage }' is not a stage of this project (its stages: { $valid })
error-stage-in-use = stage '{ $stage }' still has { $tasks } task(s)
error-notes-changed = the notes of task { $task } changed since you read them
cli-hint-notes-changed = read `notes_md` and `notes_hash` again with `nudo show <task> --json`, redo the edit on the new notes and retry
error-mandatory-stage = the stage '{ $stage }' is mandatory: every project has it
error-invalid-stage-id = invalid stage id: '{ $id }'
error-too-many-stages = a project has at most { $max } stages

## TUI: the dashboard's Factory tab

# Heading of the Factory tab of a project that has only the stages every project has.
tui-factory-none = This project has no factory yet.
tui-factory-about = The factory hands tasks to agents by stage: a task moves from one stage to the next as it is planned, worked on and reviewed. Every project has open and needs input; the template adds the rest.
# After the key `i`.
tui-factory-apply = set up this template
tui-factory-other-flows = Other flows you could build with a, del and j/k:
tui-factory-flow-short = Open › Planning › In progress › On review
tui-factory-flow-long = Open › Planning › In progress › Agent review › Pull request
tui-factory-unsupported = The server cannot configure stages; update nudod
# Said after the name of a stage whose mark blinks.
tui-factory-blink = blinks
tui-factory-mandatory = “{ $name }” is mandatory: every project has it
tui-confirm-delete-stage = Delete the stage { $name }? y/n
# Asked on `i` in the Factory tab of a project with stages of its own; `$name` is the project.
tui-confirm-reset-stages = Replace the stages of { $name } with the template? The tasks of the stages that go are left with no stage. y/n
tui-factory-template-already = The stages are the template already
# Picker that says where the tasks of a deleted stage go; `$name` is the stage.
tui-picker-no-stage = No stage
tui-picker-stage-title = Move the tasks of “{ $name }” to
tui-picker-stage-hint = enter move and delete · esc cancel
tui-prompt-stage-name = Stage name
tui-prompt-stage-name-hint = empty to use its id
tui-prompt-new-stage = New stage
tui-prompt-new-stage-hint = its id: lowercase letters, digits and hyphens
# Keys in the footer of the Factory tab.
tui-dashboard-hint-rename = rename
tui-dashboard-hint-blink = blink
tui-dashboard-hint-color = colour
# Heading of the popup that chooses the colour of a stage.
tui-color-heading = Stage colour
# Foot of the colour popup while the keys are on the swatches: items split on " · ", key and what it does on the first space, so keep both.
tui-color-hint-swatches = ←↑↓→ choose · tab hex · enter save · esc cancel
# Foot of the colour popup while the keys are in the hex field.
tui-color-hint-field = tab swatches · enter save · esc cancel
# The hex field of the colour popup holds something that is not a colour.
tui-color-invalid = Not a colour: use six hex digits such as 5fffff
# Preview of a swatch in the colour popup: its colour on a dark background and on a light one, in hex.
tui-color-both = dark #{ $dark } · light #{ $light }
tui-dashboard-hint-add = add
tui-dashboard-hint-reorder = reorder
tui-dashboard-hint-delete = delete
tui-dashboard-hint-template = template
