# `nudo` 的简体中文界面文本。此处缺失的消息会以英文显示。
# 固定术语：任务、子任务、项目、收件箱 (inbox)、已完成 / 未完成、截止、已逾期、备份、备注。
# 底部栏的按键提示很短：它们要争夺终端的宽度。
# 中文没有单复数变化，所以带计数的消息不使用选择器。

## Shared

inbox-name = 收件箱

## CLI: task output

cli-no-tasks = 没有任务。
cli-due-overdue = 已逾期 { $date }
cli-due-today = 今天
cli-due-tomorrow = 明天
cli-due-with-time = { $due } { $time }
cli-detail-id = id
cli-detail-project = 项目
cli-detail-due = 截止
cli-detail-done = 完成于
cli-detail-stage = 阶段
cli-deleted = 已删除 { $id } { $title }
cli-comments-heading = 评论
cli-no-comments = 没有评论。
cli-no-notes-history = 备注没有更早的版本。
cli-notes-chars = { $count } 个字符
cli-notes-no-version = 任务 { $task } 的备注没有版本 { $seq }
cli-notes-restored = 已恢复版本 { $seq } 的备注；被替换的备注也会成为一个版本
cli-hint-notes-restore-changed = 恢复期间备注已更改：请查看 `nudo notes history <任务>` 后重试
cli-invalid-notes-version = 无效的版本“{ $version }”：请使用其编号，如 `3` 或 `v3`
cli-commented = 已为 { $task } { $title } 添加评论 { $id }
cli-comment-deleted = 已删除评论 { $id }
cli-comment-edited = 已编辑评论 { $id }
# Under a reply's header in `nudo comment ls` and `nudo show`: the comment it answers.
# `$id` is its short ID, `$author` who wrote it, `$excerpt` the start of its text.
cli-reply-to = ↳ 回复 #{ $id }：“{ $excerpt }”
cli-reply-to-author = ↳ 回复 #{ $id } · { $author }：“{ $excerpt }”
cli-reply-to-missing = ↳ 回复 #{ $id }
# Last line of a question: whether it still waits. `$answer` is the start of the reply.
cli-question-open = 问题 · 未回答
cli-question-answered = 问题 · 已回答“{ $answer }”
cli-question-withdrawn = 问题 · 已撤回
# Notice in `nudo show`: `$count` questions of the task have no answer.
cli-open-questions = 有 { $count } 个未回答的问题
# `nudo comment withdraw`: `$id` is the question as the user named it.
cli-comment-withdrawn = 已撤回问题 { $id }
# `nudo edit --stage` on a task with open questions: `$questions` lists their short IDs.
error-open-questions = 任务 { $task } 有未解决的问题（{ $questions }）
cli-hint-open-questions = 用 `nudo comment add <任务> --reply-to <问题>` 回答，或用 `nudo comment withdraw <问题>` 撤回
cli-nothing-to-change = 没有可修改的内容：请使用 --title、--due、--no-due、--notes、--append-notes、--prepend-notes、--parent、--no-parent、--project、--stage、--no-stage、--label 或 --unlabel
cli-parent-unsupported = 服务器版本过旧，无法更改父任务；请更新 nudod
cli-subtask-moves-with-parent = 子任务随其父任务一起移动
cli-hint-move-parent = 请改为移动顶层任务：`nudo edit { $parent } --project <项目>`
cli-task-moved = 已移至 { $project }
cli-labels-unsupported = 服务器版本过旧，不支持标签；请更新 nudod
cli-standup-yesterday = 昨天
cli-standup-friday = 星期五
cli-standup-weekend = 周末
cli-standup-today = 今天
cli-standup-tomorrow = 明天
cli-standup-overdue-marker = [已逾期]
cli-hint-no-project-add = 运行 `nudo init` 将此目录设为项目，或使用 `--inbox`
cli-hint-no-project-ls = 运行 `nudo init` 将此目录设为项目，或使用 `nudo ls --all`
cli-hint-no-project-search = 运行 `nudo init` 将此目录设为项目，或在搜索时不加 `--here`
cli-hint-no-project-labels = 运行 `nudo init` 将此目录设为项目，或使用 `--project`

## CLI: projects

cli-no-projects = 没有项目。
cli-no-labels = 没有标签。
cli-project-path-missing = （路径不存在，参见 `nudo link`）
cli-project-no-folder = 无文件夹
cli-project-git = { $name } 是一个 git 仓库：它已经是项目。
cli-project-at = 项目 { $name }，位于 { $path }
cli-project-now-also-at = 项目 { $name } 现在也位于 { $path }
cli-project-now-at = 项目 { $name } 现在位于 { $path }
cli-project-renamed = 已将 { $old } 重命名为 { $new }
cli-project-deleted = 已删除项目 { $name }
cli-label-renamed = 已将标签 { $old } 重命名为 { $new }
cli-label-recolored = 标签 { $name } 的颜色现为 { $color }
cli-label-deleted = 已删除标签 { $name }
cli-project-delete-inbox = 无法删除收件箱
cli-confirm-delete-project = 删除项目 { $name } 及{ $tasks }？[y/N]
cli-confirm-required = 删除项目 { $name } 需要确认
cli-hint-confirm-yes = 添加 `--yes` 可不经询问直接删除
cli-cancelled = 已取消
cli-project-inside = 它位于项目 { $parent } 之内，该项目的任务仍留在那里。
cli-project-took-over = 该仓库接管了这些项目；它们的任务只显示在全局视图中：
cli-project-keeps-nested = 其中包含的这些项目保留各自的任务：
cli-project-moved = “{ $path }”看起来是一个被移动过的项目
cli-project-has-remote = “{ $path }”的远程仓库属于项目 { $name }：它能自行找到所属项目
cli-project-rekeyed = { $linked }
    现在它跟随 { $key }
cli-project-link-inbox = 收件箱没有目录，无法链接到目录
cli-project-not-found = 没有名为“{ $name }”的项目
cli-label-not-found = 没有名为“{ $name }”的标签
cli-project-ambiguous = 有多个项目名为“{ $name }”
cli-hint-see-projects = 参见 `nudo projects`
cli-hint-see-labels = 参见 `nudo labels`
cli-hint-use-id =
    请使用它的 id：
      { $ids }
cli-hint-link-holder = 要在此处使用该项目，请运行 `nudo link { $name }`
cli-hint-moved = 如果项目已移到这里，请运行 { $commands }；如果是新项目，请运行 `nudo init --new`
cli-or = { $left } 或 { $right }
cli-path-still-exists = “{ $path }”仍然存在
cli-path-not-of-project = “{ $path }”不是项目“{ $name }”的路径
cli-project-no-missing-path = 项目“{ $name }”在这台机器上没有丢失的路径
cli-project-several-missing-paths = 项目“{ $name }”有多个丢失的路径
cli-hint-choose-from =
    请用 --from 选择其一：
      { $paths }

## CLI: remote links

cli-links-heading = 链接
cli-no-links = 没有链接。
cli-link-kind-issue = 议题
cli-link-kind-pull-request = 拉取请求
cli-link-kind-link = 网页
cli-link-state-open = 已打开
cli-link-state-closed = 已关闭
cli-link-state-merged = 已合并
cli-link-state-deleted = 已删除
cli-linked = 已将 { $task } { $title } 链接到 { $url }
# `nudo remote find` when no task links the item.
cli-remote-find-none = 没有任务链接该项目。
# `nudo remote add`: heading of the list of the other tasks that link the item.
cli-linked-also = 另外链接它的任务：
cli-link-detached = 已取消链接 { $id }
error-ambiguous-link = 前缀“{ $prefix }”匹配多个链接

## CLI: dependencies

cli-depends-on-heading = 依赖于
cli-blocks-heading = 阻塞
# After the title of a blocked task in `nudo ls`.
cli-blocked-mark = （等待中）
# `nudo dep add` and `nudo dep rm`: `$task`/`$title` wait for `$on`/`$on_title`.
cli-dep-added = { $task } { $title } 现在依赖于 { $on } { $on_title }
cli-dep-exists = { $task } { $title } 已经依赖于 { $on } { $on_title }
cli-dep-removed = { $task } { $title } 不再依赖于 { $on } { $on_title }
cli-reordered-before = 已将 { $task } { $title } 移到 { $other } { $other_title } 之前
cli-reordered-after = 已将 { $task } { $title } 移到 { $other } { $other_title } 之后
error-dependency-self = 任务 { $task } 不能依赖自身
error-dependency-cycle = 任务 { $task } 不能依赖任务 { $on }：这会形成循环
error-dependency-missing = 任务 { $task } 不依赖任务 { $on }
error-reorder-self = 任务 { $task } 不能放在自己旁边
error-reorder-not-sibling = 任务 { $task } 和 { $other } 不是同级：需要相同的项目和相同的父任务

## CLI: devices

cli-no-devices = 没有活动的设备。
# `nudo device ls`: `$when` is a local date and time.
cli-device-created = 创建于 { $when }
cli-device-last-used = 最后使用 { $when }
cli-device-never-used = 从未使用
# The mark on the device that made the request.
cli-device-current = 此设备
# `nudo device revoke`: `$name` is the device name and `$id` the end of its ID.
cli-device-revoked = 已撤销设备 { $name }（{ $id }）
# Same, for a device that was not in the list, named as the user named it.
cli-device-revoked-as-named = 已撤销设备 { $id }
cli-device-revoked-current = 这是你正在使用的设备。要重新获得访问权限，请在服务器上用 `nudod device add` 创建配对码，并配对此设备。
# `nudo device add`: `$name` is the device name and `$when` the local date and time the code stops working.
cli-pairing-code = { $name } 的配对码，一次有效，截止 { $when }：
# `nudo user invite`: `$name` is the name of the new user and `$when` the local date and time the code stops working.
cli-invitation-code = { $name } 的邀请，一次有效，截止 { $when }：
# `nudo user ls`: the mark on the admin.
cli-user-admin = 管理员
# `nudo project share`: `$project` is the project, `$user` the user it was shared with and `$role` what they are on it.
cli-project-shared = 已将 { $project } 以{ $role }身份共享给 { $user }
# `nudo project share` for a user who was a member already: `$user` is the user and `$project` the project.
cli-project-already-shared = { $user } 已是 { $project } 的成员
# `nudo project unshare`: `$user` is no longer a member of `$project`.
cli-project-unshared = 已将 { $user } 从 { $project } 中移除
# `nudo project share`: `$user` was invited to `$project` and will be `$role` once they accept.
cli-project-invited = 已邀请 { $user } 以{ $role }身份加入 { $project }。接受邀请：nudo project accept
# `nudo project share` for a user who was invited already and has not accepted: `$user` is the user and `$project` the project.
cli-project-already-invited = { $user } 已收到 { $project } 的邀请，尚未接受
# `nudo project members`: in place of the role of a user who was invited and has not accepted.
cli-member-invited = 已邀请
# `nudo project invitations`: one line per project; `$project` is its name, `$user` shares it and `$keys` are the repo keys that will use it.
cli-project-invitation = { $project }，来自 { $user }（键：{ $keys }）
cli-project-invitation-no-folder = { $project }，来自 { $user }（无文件夹）
# `nudo project invitations` when there are none.
cli-no-project-invitations = 没有邀请
# `nudo project accept`: the user is now `$role` on `$project`; their repos with one of `$keys` use it.
cli-project-joined = 您现在是 { $project } 的{ $role }。使用以下键的仓库会用到它：{ $keys }
cli-project-joined-no-folder = 您现在是 { $project } 的{ $role }。它没有文件夹：请用 --project 选择它
# `nudo project accept` asks before accepting: `$user` shares `$project`, and `$keys` are the repo keys that will use it. Ends in the [y/N] of the answer.
cli-project-accept-question = { $user } 想与您共享 { $project }。使用以下键的仓库会用到它：{ $keys }。接受吗？[y/N]
cli-project-accept-question-no-folder = { $user } 想与您共享 { $project }。它没有文件夹。接受吗？[y/N]
# Error of `nudo project accept` when there is nobody to ask: `$project` is the project and `$keys` the repo keys that would use it.
cli-project-accept-unconfirmed = 使用以下键的仓库会用到 { $project }：{ $keys }
cli-project-accept-unconfirmed-no-folder = 接受 { $project } 的邀请需要确认
# Hint after the error above.
cli-hint-accept-yes = 添加 --yes 以接受。
cli-hint-accept-yes-no-folder = 添加 --yes 以接受。
# `nudo project decline`: `$project` is the project they will not join.
cli-project-declined = 已拒绝加入 { $project } 的邀请
# Error: `$name` is what was typed for `nudo project accept` or `decline`.
cli-project-invitation-not-found = 没有名为“{ $name }”的项目邀请
# Error: several invitations are to projects with the same name: `$name` is what was typed.
cli-project-invitation-ambiguous = 有多个名为“{ $name }”的项目邀请
# `nudo projects`: the mark on a project with more than one member.
cli-project-shared-mark = 共享
# `nudo user rm`: `$user` is the user that was removed.
cli-user-removed = 已移除用户 { $user }：其共享项目转交给最早加入的其他成员，其余内容将被清除
# A user named on the command line (`nudo project share`) that the server does not have: `$name` is what was typed.
cli-user-not-found = 没有名为“{ $name }”的用户
# A fragment of an ID on the command line that fits several users: `$name` is what was typed.
cli-user-ambiguous = “{ $name }”匹配多个用户
# Hint after a user that was not found: where to see the users.
cli-hint-see-users = 参见 `nudo user ls`
# What a user is on a project that they made (`nudo project members`, `nudo project share`).
cli-role-owner = 所有者
# What a user is on a project that was shared with them.
cli-role-editor = 编辑者
# `nudo device ls` on a server with several users: heads the list; `$name` is the user of the session that asks.
cli-devices-of = { $name } 的会话：
cli-pairing-login = 在新设备上运行：
cli-pairing-scan = 或用 nudo 应用扫描此二维码：
# `$server` is the URL this client uses for the server.
cli-pairing-loopback = 此服务器位于 { $server }，其他设备无法访问，因此没有二维码。请让此客户端指向服务器的公开地址（`nudo config set server <url>`），然后再次运行该命令。
# `nudo login`
cli-login-code-prompt = 配对码：
cli-login-no-code = 未提供配对码
cli-login-bad-url = 不是服务器地址（必须以 http:// 或 https:// 开头，且不能带有查询或片段）：{ $url }
# `$device` is the name the device was given when its code was created.
cli-login-done = 已以 { $device } 登录 { $server }
# `$variable` is the name of an environment variable.
cli-login-env-overrides = 警告：环境中设置了 { $variable }，它优先于刚保存到配置文件的值
cli-hint-login-invalid-code = 代码错误、已过期或已被使用；请用 `nudo device add` 或 `nudod device add` 创建新的
cli-hint-login-unsaved = 代码已用掉，且未保存任何内容；请创建新的再试
# `$name` is what the user typed.
cli-device-ambiguous = 有多个设备匹配“{ $name }”
# Hint: `$devices` is a list of devices, one per line, already indented.
cli-hint-device-choose =
    按 ID 撤销其中一个：
      { $devices }
# Same as `error-ambiguous`, for a device ID prefix (`nudo device revoke`).
error-ambiguous-device = 前缀“{ $prefix }”匹配多个设备
# `$device` is what the user typed: no active device has that name or ID.
error-no-such-device = 没有名称或 ID 为“{ $device }”的活动设备

## CLI: server

cli-stopped = 已停止 { $server } 上的 nudod
cli-not-running = nudod 没有在 { $server } 上运行
cli-usage-all-alone = --all 只能单独使用或与 `tui` 一起使用；要列出任务请用 `nudo ls --all`
cli-no-project-at = “{ $path }”中没有项目
cli-offer-init =
    { $path } 中没有项目。
    要在此文件夹中创建项目吗？[y/N]
## Errors nudod reports by code
error-not-found = 未找到：{ $what }
error-not-found-task = 未找到任务：{ $reference }
error-not-found-project = 未找到项目：{ $reference }
error-not-found-comment = 未找到评论：{ $reference }
error-not-found-link = 未找到链接：{ $reference }
error-not-found-device = 未找到设备：{ $reference }
error-not-found-label = 未找到标签：“{ $reference }”
error-not-found-project-path = 未找到项目路径：“{ $reference }”
error-not-found-dependency = 未找到依赖：{ $reference }
error-ambiguous = 前缀“{ $prefix }”匹配多个任务
error-id-too-short = ID “{ $id }”太短：至少需要 { $min } 个字符
error-invalid-id = 无效的 ID：“{ $id }”
error-title-empty = 任务需要标题
error-title-too-long = 任务标题最多 { $max } 个字符（这个有 { $chars } 个）；请把详细内容写在备注里
error-parent-other-project = 子任务必须与其父任务在同一个项目中
error-subtask-too-deep = 只支持一级子任务
error-own-parent = 任务不能成为它自己的父任务
error-under-own-subtask = 任务不能移到它自己的子任务之下
error-parent-has-subtasks = 已有子任务的任务不能变成子任务
error-comment-empty = 评论不能为空
error-label-added-and-removed = 标签不能同时添加和移除
error-unrecognized-date = 无法识别的日期：“{ $input }”
error-unrecognized-time = 无法识别的时间：“{ $input }”
error-ambiguous-comment = 前缀“{ $prefix }”匹配多条评论
error-no-project = “{ $path }”不在 git 仓库内，也不在已初始化的项目内
error-control-character-title = 任务标题不能包含控制字符（发现 { $char }）
error-control-character-notes = 任务备注不能包含换行符和制表符以外的控制字符（发现 { $char }）
error-control-character-project-name = 项目名称不能包含控制字符（发现 { $char }）
error-control-character-label = 标签名称不能包含控制字符（发现 { $char }）
error-control-character-comment = 评论不能包含换行符和制表符以外的控制字符（发现 { $char }）
error-control-character-author = 评论的作者名不能包含控制字符（发现 { $char }）
error-control-character-device-name = 设备名称不能包含控制字符（发现 { $char }）
error-control-character-stage-name = 阶段名称不能包含控制字符（发现 { $char }）
error-control-character-user-name = 用户名不能包含控制字符（发现 { $char }）
error-unauthorized = 此设备没有有效会话：令牌缺失或未知（请运行 `nudo login`）
error-session-revoked = 此设备的会话已被撤销（请运行 `nudo login` 重新配对）
error-invalid-code = 此配对码无效：可能有误、已过期或已被使用
error-auth-disabled = 此服务器不要求会话，因此没有可配对或列出的设备（请在服务器上设置 NUDO_TOKEN）
error-too-many-attempts = 此地址的失败尝试次数过多：请等待几分钟后重试
error-payload-too-large = 请求对服务器来说太大（上限为 1 MiB）
error-request-timeout = 请求到达服务器耗时过长，未做任何更改：请重试

cli-err-no-log-dir = 找不到存放 nudod 日志的目录；请设置 HOME
cli-err-create = 无法创建 { $path }：{ $reason }
cli-err-open = 无法打开 { $path }：{ $reason }
cli-err-current-dir-gone = 当前目录已不存在；请切换到其他目录或使用 --dir
cli-err-current-dir = 无法读取当前目录：{ $reason }
cli-err-write-output = 无法写入输出：{ $reason }
cli-err-read-code = 无法读取登录码：{ $reason }
cli-err-notes-create = 无法创建备注文件：{ $reason }
cli-err-notes-read = 无法读取备注文件 { $path }：{ $reason }
cli-err-themes-dir = 无法读取主题文件夹 { $path }：{ $reason }
cli-err-skill-no-dir = 找不到可写入技能的数据文件夹
cli-err-skill-write = 无法将技能写入 { $path }：{ $reason }
cli-err-start-not-found = nudod 没有在 { $server } 上运行，且无法启动：在 nudo 旁边和 PATH 中都找不到 `{ $path }`
cli-err-start = 无法启动 { $path }：{ $reason }
cli-err-not-answering = nudod 已启动，但 { $server } 上没有响应；参见 { $log }
cli-err-foreign-server = { $error }；可能有其他程序占用了 { $server }
cli-err-stop-remote = { $server } 上的 nudod 不在这台机器上；请到它运行的地方停止它
cli-err-stop-container = { $message }；如果它在容器中运行，请用 `docker compose stop` 停止
cli-err-stop-timeout = { $server } 上的 nudod 没有按时停止
# 没有更新版本时的 `nudo upgrade`，以及 `nudo upgrade --check`。`$current` 是 nudo 的版本，形如 `X.Y.Z`。
cli-upgrade-up-to-date = nudo v{ $current } 已是最新
# 有更新版本时 `nudo upgrade --check` 的第一行；后面是将要执行的命令，每行一条。`$current` 和 `$latest` 形如 `X.Y.Z`；`$channel` 是 `homebrew`、`crates`、`installer` 或 `unknown`，保持原样。
cli-upgrade-check-available = nudo v{ $latest } 可用（当前 v{ $current }，通过 { $channel } 安装）
# `nudo upgrade` 在询问之前显示的内容；后面是将要执行的命令，每行一条。变量与 `cli-upgrade-check-available` 相同。
cli-upgrade-confirm = 将 nudo 从 v{ $current } 更新到 v{ $latest }（通过 { $channel } 安装）。将执行：
# 命令之后的问题。所有语言接受的回答都是 `y` 和 `yes`，所以 `[y/N]` 保持不变。
cli-upgrade-prompt = 继续？[y/N]
# 对该问题的回答不是“是”。
cli-upgrade-cancelled = 没有做任何更改。
# `nudo upgrade` 的结尾：已安装的 nudo 版本和现在运行的 nudod 版本，均为 `X.Y.Z`。
cli-upgrade-done = nudo v{ $nudo } · nudod v{ $nudod } 运行中
# `nudo upgrade` 的结尾：响应的 nudod 不是已安装的版本。`nudo stop` 是命令，保持原样。
cli-upgrade-done-stale-server = nudo v{ $nudo } 已安装，但正在运行的 nudod 是 v{ $nudod }：用 `nudo stop` 停止它，再执行任意命令来启动新的
# `nudo upgrade` 的结尾：没有 nudod 在运行。
cli-upgrade-done-not-running = nudo v{ $nudo } 已安装；nudod 没有运行，下一条命令会启动新的
# `nudo upgrade` 的结尾：自动启动已关闭。`nudo stop` 是命令，保持原样。
cli-upgrade-done-restart-yourself = nudo v{ $nudo } 已安装；自动启动已关闭，旧的 nudod 仍在运行：用 `nudo stop` 停止它，并自行启动新的
# `nudo upgrade` 的结尾：服务器在另一台机器上；`$server` 是它的地址。
cli-upgrade-done-remote = nudo v{ $nudo } 已安装。{ $server } 上的服务器不在这台机器上：是否需要更新请看发行说明；更新要在它运行的地方进行
# GitHub 没有给出最新版本时 `nudo upgrade` 的错误。
cli-err-upgrade-no-latest = 无法找到 nudo 的最新版本；请检查网络连接
# 对任何渠道都没有安装过的构建（开发构建、手动下载的压缩包），`nudo upgrade` 的错误。
cli-err-upgrade-unknown-channel = nudo 不知道自己是如何安装的（不是通过 Homebrew、crates.io 或安装脚本），所以无法更新自己
# 没有终端时 `nudo upgrade` 的用法错误。`nudo upgrade -y` 是命令，保持原样。
cli-err-upgrade-needs-yes = 没有可以询问的终端；运行 `nudo upgrade -y` 可不询问直接更新
# 某条命令失败时 `nudo upgrade` 的错误；`$command` 是命令，保持原样，`$code` 是它的退出码。
cli-err-upgrade-step-failed = `{ $command }` 以退出码 { $code } 失败；没有再运行其他命令，nudod 保持原样
# `nudo upgrade` 的错误：`$command` 无法启动；`$reason` 是系统给出的原因。
cli-err-upgrade-spawn = 无法运行 `{ $command }`：{ $reason }
# `nudo upgrade` 的错误：`$url` 是安装脚本的地址，`$reason` 是原因。
cli-err-upgrade-download = 无法下载 { $url }：{ $reason }
# Windows 上 `nudo upgrade` 的错误：`$path` 是 nudo 自己的文件，必须先重命名才能写入新的。
cli-err-upgrade-rename = 无法为更新移开 { $path }：{ $reason }
cli-uninstall-dry-run = nudo uninstall 将运行：
cli-uninstall-confirm = 这会移除 nudo 并运行：
cli-uninstall-confirm-purge = --purge 还会删除你的任务、设置和备份。要先保留一份副本，请运行 `nudo export > nudo.json`。
cli-uninstall-prompt = 卸载？[y/N]
cli-uninstall-cancelled = 没有移除任何内容。
cli-uninstall-kept = 你的任务和设置保留在这些文件夹中（`--purge` 会删除它们）：
cli-uninstall-left = 保留原处，如有需要请自行删除：
cli-uninstall-done = nudo 已卸载。
cli-uninstall-deferred = 此命令结束后将运行 `{ $command }`；请先关闭其他所有 nudo。
cli-uninstall-remote = { $server } 上的服务器不在这台机器上，未作改动；请在另一台设备上用 `nudo device revoke` 撤销此设备。
cli-uninstall-container = 服务器在容器中运行，未停止；请用 `docker compose stop` 停止它。
cli-uninstall-server-still-running = { $server } 上仍有服务器在响应（可能是另一个 nudo 启动的）；请自行停止它。
cli-uninstall-skill-elsewhere = 如果你把 nudo 技能链接到了其他代理的文件夹，也请删除那些链接。
cli-err-uninstall-needs-yes = 这里无法回答该问题；运行 `nudo uninstall -y` 可不经询问直接卸载
cli-err-uninstall-remove = 无法删除 { $path }：{ $reason }
cli-err-uninstall-defer = 无法安排 `{ $command }`：{ $reason }
cli-err-uninstall-step-failed = `{ $command }` 失败，退出码 { $code }；没有再删除其他内容
cli-error-label = 错误
cli-error-line = { $label }：{ $message }
cli-hint-label = 提示
cli-hint-line = { $label }：{ $hint }
cli-err-unreachable = 无法连接 { $server } 上的 nudod：{ $reason }
cli-err-server-url = 服务器 URL 不能带有查询或片段：{ $url }
cli-err-server-too-old = { $server } 上的服务端对此命令来说太旧（API 级别 { $have }，需要 { $need }）；请更新 nudod
cli-err-no-valid-answer = { $server } 上的 nudod 没有给出有效响应：{ $reason }
cli-err-gave-up = { $server } 上的 nudod 在 { $seconds } 秒内没有恢复：{ $reason }
cli-err-bad-response = nudod 的响应有误：{ $reason }
cli-err-unexpected-response = nudod 的响应出乎意料：{ $reason }
cli-err-answered = nudod 返回 { $status }

## CLI: backup

cli-backup-disabled = 备份已关闭。请用 `nudo config set backup.enabled true` 开启。
cli-backup-folder = 文件夹
cli-backup-kept = 保留
cli-backup-latest = 最近
cli-backup-saved = 已保存 { $path }（{ $size }）
cli-backup-kept-value = { $count }（最近 { $keep } 份 + 之后 { $days } 天内每天一份）
cli-backup-last-error = 上次错误：{ $error }
cli-backup-index-rebuilt = 搜索索引上次重建于 { $when }，原因是检查失败
cli-backup-only-here-no-folders =
    这些副本只存在于本磁盘。要保存到别处，
    请将 backup.dir 指向已同步或已备份的文件夹：
cli-backup-only-here-folders = 这些副本只存在于本磁盘。此处已与云同步的文件夹：
cli-backup-use-one = 要使用其中之一：nudo config set backup.dir "<文件夹>/nudo"
cli-hint-backup-enable = 请用 `nudo config set backup.enabled true` 开启
cli-size-bytes = { $size } B
cli-size-kb = { $size } KB
cli-size-mb = { $size } MB

## CLI: config

cli-config-empty = { $path } 为空或不存在。可用的键：
cli-config-not-set = （未设置）
cli-config-not-set-backup-dir = （未设置；nudod 使用其数据库旁的 backups/）
cli-config-from-env = { $value }（来自 { $env }）
cli-config-default = { $value }（默认）
cli-config-saved = 已保存 { $key }。
cli-config-restarted = 已重启本地 nudod 使其生效。
cli-config-note-restart-yourself = 注意：{ $key } 由 nudod 读取，且自动启动已关闭：请自行重启本地 nudod 使其生效。
cli-config-saved-not-applied = { $key } 已保存到配置文件，但本地 nudod 尚未读取。
cli-config-unknown-keys-ignored = { $keys }：未知的键，已忽略（是其他版本的 nudo 写入的吗？）
cli-config-note-remote = 注意：{ $key } 由运行在 { $server } 的 nudod 读取；请在那里设置。
cli-config-no-location = 找不到配置文件的位置；请设置 HOME 或 NUDO_CONFIG
cli-config-remote-is-a-list = 远程服务器是一个列表：`nudo login <url>` 添加一个，仪表盘的“设置”标签页可在它们之间切换并移除，也可以直接编辑文件
cli-config-unknown-key =
    未知的键“{ $key }”。已知的键：
    { $keys }
cli-config-cannot-read = 无法读取 { $path }：{ $reason }
cli-config-invalid-file = { $path } 无效：{ $reason }
cli-config-invalid-result = 结果无效：{ $reason }
cli-config-cannot-create = 无法创建 { $path }：{ $reason }
cli-config-cannot-write = 无法写入 { $path }：{ $reason }
cli-config-tmp-left = { $message }；临时文件 { $path } 可能包含令牌，且无法删除（{ $reason }）：请手动删除
cli-config-needs-bool = “{ $key }”只能是 true 或 false，不能是“{ $value }”
cli-config-needs-one-of = “{ $key }”只能是 { $values }，不能是“{ $value }”
cli-config-needs-number = “{ $key }”需要整数，不能是“{ $value }”

## CLI: watch

cli-hint-no-project-watch = 运行 `nudo init` 将此目录设为项目，或使用 `nudo watch --all`
watch-task-created = 任务 { $id } 已创建：{ $title }
watch-task-updated = 任务 { $id } 已更新：{ $title }
watch-task-deleted = 任务 { $id } 已删除
watch-project-updated = 项目 { $name } 已更新
watch-project-deleted = 项目 { $id } 已删除
watch-labels-changed = 项目 { $id } 的标签已更改
watch-comment = { $author } 对 { $id } 的评论：{ $body }
watch-resync = resync：可能错过了部分事件
watch-lost = 连接已断开（{ $reason }）；正在重试
watch-since-unsupported = 服务器无法从游标处继续；将重新开始，可能错过了部分事件
watch-err-connect = 无法跟踪事件：{ $reason }

## TUI: views and sections

tui-view-today = 今天
tui-view-upcoming = 即将到来
tui-view-all = 全部
tui-view-inbox = { inbox-name }

tui-section-overdue = 已逾期
tui-section-today = 今天
tui-section-upcoming = 即将到来
tui-section-no-date = 无日期
tui-section-completed = 已完成
# Section header in the task list: tasks completed today.
tui-section-completed-today = 今天已完成
# Section header in the task list: tasks completed yesterday.
tui-section-yesterday = 昨天已完成
tui-section-tomorrow = 明天
tui-section-more = 另有 { $count } 项

## TUI: list

tui-empty-list = 这里空空如也。按 a 添加任务。
tui-welcome-inbox = 还没有任务。项目汇集一个 git 仓库或文件夹的任务：在 git 仓库中打开 `nudo` 会自动创建项目，或在文件夹中运行 `nudo init`。在此之前，按 a 可向收件箱添加任务。
tui-welcome-inbox-follow = 还没有任务。项目汇集一个 git 仓库或文件夹的任务：把焦点移到 git 仓库中的终端，它的项目就会在这里打开，或在文件夹中运行 `nudo init`。在此之前，按 a 可向收件箱添加任务。
tui-welcome-project = 这是 { $name } 项目：这个仓库或文件夹的任务都放在这里。按 a 添加第一个任务。
tui-empty-factory = 工厂里空空如也。
tui-empty-search = 没有任务符合搜索条件。
tui-loading = 正在加载…
tui-start-retry = 按 r 重试，或按 q 退出。
tui-start-quit = 按 q 退出。
tui-saving = 正在保存…其他更改将排队等待。

tui-header-labels-button = 标签
tui-header-factory-button = 工厂
tui-header-done = 已完成：{ $what }
tui-done-recent = 今天/昨天
tui-done-all = 全部
tui-done-none = 无
tui-done-today = 今天
tui-done-shown = 显示的已完成任务：{ $what }
tui-factory-on = 工厂视图：按阶段显示任务
tui-factory-off = 常规视图
tui-factory-hint = 此项目还没有工厂。可通过 p › 4 工厂 设置。
tui-factory-hint-all = 工厂视图属于各个项目：打开一个项目后按 f。
tui-factory-layout-auto = 自动
tui-factory-layout-list = 列表
tui-factory-layout-kanban = 看板
tui-factory-layout-set = 工厂视图：{ $what }

## TUI: connection and header

tui-live-connecting = 连接中
tui-live-unauthorized = 未授权
tui-live-forbidden = 禁止访问
tui-live-blocked = 已被封锁
# The session was revoked: the TUI stops trying.
tui-live-revoked = 会话已撤销：请运行 `nudo login`
tui-live-unreachable = 无法连接服务器
# Header: the server answered something that is not valid HTTP.
tui-live-transport = 无有效响应
# `$reason` is why the connection failed, as the HTTP client words it.
live-transport-reason = 无有效响应：{ $reason }
tui-live-offline-http = 离线（HTTP { $code }）
tui-live-offline = 离线
tui-server-local = 本地
# Header: the server speaks an older API level than this client.
tui-server-older = 服务端过旧
# Header: the server speaks a newer API level than this client.
tui-server-newer = 服务端较新
tui-update-available = v{ $version }
tui-update-installed = v{ $version }
tui-update-installer = 重新运行安装程序：{ $url }
tui-update-installers = 重新运行 nudo 和 nudod 的安装程序：{ $url }
tui-project-git = git

## TUI: dates

tui-weekday-mon = 周一
tui-weekday-tue = 周二
tui-weekday-wed = 周三
tui-weekday-thu = 周四
tui-weekday-fri = 周五
tui-weekday-sat = 周六
tui-weekday-sun = 周日

tui-month-jan = 1月
tui-month-feb = 2月
tui-month-mar = 3月
tui-month-apr = 4月
tui-month-may = 5月
tui-month-jun = 6月
tui-month-jul = 7月
tui-month-aug = 8月
tui-month-sep = 9月
tui-month-oct = 10月
tui-month-nov = 11月
tui-month-dec = 12月

tui-date-short = { $month }{ $day }日
tui-date-short-year = { $year }年{ $month }{ $day }日
tui-date-weekday-short = { $month }{ $day }日 { $weekday }
tui-date-full = { $year }年{ $month }{ $day }日 { $weekday }
tui-date-time = { $date } { $time }

tui-today = 今天
tui-tomorrow = 明天
tui-yesterday = 昨天
tui-in-days = { $count } 天后
tui-days-ago = { $count } 天前

## TUI: task detail

tui-field-id = id
tui-field-project = 项目
tui-field-parent = 父任务
tui-field-due = 截止
tui-field-created = 创建
tui-field-done = 完成
tui-field-remote = 远程
tui-field-depends-on = 依赖
tui-field-blocks = 阻塞
tui-field-stage = 阶段
tui-field-waiting = 等待中
tui-pill-blocked = 等待中
tui-link-state-open = 已打开
tui-link-state-closed = 已关闭
tui-link-state-merged = 已合并
tui-link-state-deleted = 已删除
tui-subtasks = 子任务
tui-notes = 备注
tui-notes-empty = 还没有。按 n 来写。
tui-comments = 评论
tui-comment-button = + 评论

## TUI: footer, prompts and notices

tui-confirm-delete-project = 删除项目 { $name } 及{ $tasks }？y/n
tui-project-tasks = 其 { $total } 个任务（{ $parts }）
tui-confirm-delete-task = 删除任务 { $name }？y/n
tui-confirm-delete-comment = 删除评论 { $name }？y/n
# What a question without buttons says once answered, or withdrawn.
tui-question-answered = 已回答
tui-question-withdrawn = 已撤回
tui-question-send = 发送
tui-confirm-delete-dependency = 移除对 { $name } 的依赖？y/n
tui-confirm-delete-dependent = 移除 { $name } 对本任务的依赖？y/n
tui-confirm-delete-task-subtasks = 删除任务 { $name } 及{ $subtasks }？y/n
tui-task-subtasks = 其 { $total } 个子任务（{ $parts }）
tui-count-open = { $count } 个未完成
tui-count-completed = { $count } 个已完成

tui-prompt-add-subtask = 新子任务
tui-prompt-add = 新任务
tui-prompt-add-hint = enter 添加，esc 取消
tui-prompt-add-dates-hint = enter 添加，tab 日期，esc 取消
tui-prompt-add-labels-hint = enter 添加，tab 日期和标签，esc 取消
tui-prompt-add-row-hint = 空格应用，enter 添加，esc 回到文本
tui-prompt-edit-hint = enter 保存，esc 取消
tui-prompt-edit-dates-hint = enter 保存，tab 日期，esc 取消
tui-prompt-edit-labels-hint = enter 保存，tab 日期和标签，esc 取消
tui-prompt-edit-row-hint = 空格应用，enter 保存，esc 回到文本
tui-add-date-today = 今天
tui-add-date-tomorrow = 明天
tui-add-date-plus2d = +2d
tui-add-date-monday = 周一
tui-add-more =
    { $count ->
        [0] 更多…
       *[other] 另有 { $count } 个…
    }
tui-prompt-title = 标题
tui-prompt-due = 截止
tui-prompt-due-hint = 今天、周五、+3d、2026-10-20；留空清除
tui-prompt-notes = 备注
tui-prompt-comment = 评论
# Prompt of the input of a reply to a comment (`R` on a highlighted one).
tui-prompt-reply = 回复
tui-prompt-edit-comment = 编辑评论
tui-prompt-notes-hint = enter 保存，alt+enter 或 ctrl+j 换行
tui-prompt-project-name = 项目名称

tui-elsewhere-created = { $name } 中新增 { $count } 个任务
tui-elsewhere-changed = { $name } 中 { $count } 个任务有变动

tui-undoable = { $message }，u 撤销
tui-undone = 已撤销：{ $what }
tui-copied = 已复制
tui-link-gone = 该任务已不存在
tui-history-empty = 没有可返回的任务链接
tui-no-links = 这里没有链接
tui-link-copied-ssh = 已复制链接：通过 SSH 时 nudo 无法在你的电脑上打开它
tui-link-ask-runs = 打开 { $path } 可能会运行某些内容。要打开吗？y/n
tui-link-ask-elsewhere = { $path } 在另一台电脑上。要打开吗？y/n
tui-link-file-gone = 该文件已不存在
tui-link-open-failed = 无法打开链接：{ $error }
tui-settings-reload-failed = 无法重新加载设置，保留之前的设置：{ $error }
tui-undone-more = 已撤销：{ $what }，u 继续撤销
tui-undo-done = 完成
tui-undo-delete = 删除
tui-undo-move = 移动
tui-undo-reparent = 更改父任务
tui-undo-due = 截止日期
tui-undo-labels = 标签
tui-undo-many = { $count } 项更改
tui-nothing-to-undo = 没有可撤销的操作

tui-task-done = 已完成：{ $title }
tui-task-reopened = 已重新打开：{ $title }
tui-task-added = 已添加 { $id }
tui-task-moved = 已移至 { $project }
tui-selection-count = 已选 { $count } 个任务 · m 移动 · del 删除 · esc 取消
tui-tasks-moved-many = 已移动 { $count } 个任务
tui-labels-title-many = { $count } 个任务
tui-labels-saved-many = 已为 { $count } 个任务保存标签
tui-stage-open-set-many = { $count } 个已交给智能体（开放）
tui-stage-needs-input-set-many = { $count } 个已回到需要回复：仍有未解答的问题
tui-stage-open-cleared-many = { $count } 个已从智能体收回
tui-stage-skipped-many = { $count } 个保持原样
tui-task-nested = 现在是“{ $parent }”的子任务
tui-task-unnested = 现在是顶层任务
tui-task-deleted = 已删除
tui-confirm-delete-tasks = 删除 { $count } 个任务？y/n
tui-confirm-delete-tasks-subtasks = 删除 { $count } 个任务及{ $subtasks }？y/n
tui-tasks-subtasks = 它们的 { $total } 个子任务（{ $parts }）
tui-tasks-deleted-many = 已删除 { $count } 个任务
tui-project-renamed = 已重命名为 { $name }
tui-project-deleted = 已删除 { $name }
tui-delete-dropped = 未开始删除 { $name }：请再按一次删除
tui-due-set = 截止 { $date }
tui-due-cleared = 已清除截止日期
tui-stage-open-set = 已交给智能体（开放）
tui-stage-open-set-issue = 已交给智能体（开放）；其议题 { $issue } 在代码托管上仍未关闭
tui-stage-open-cleared = 已从智能体收回
tui-stage-needs-input-set = 已回到需要回复：仍有未解答的问题
tui-notes-saved = 备注已保存
tui-comment-added = 评论已添加
tui-comment-added-ready = 评论已添加。任务已就绪：按 o 可退回开放
tui-comment-added-open = 回复已发送：没有待回答的问题，任务回到开放
tui-comment-edited = 评论已编辑
tui-comment-deleted = 评论已删除
tui-dependency-added = 已添加依赖
tui-dependency-removed = 已移除依赖
tui-labels-saved = 标签已保存
tui-label-removed = 已移除标签 { $name }
tui-label-filter-set = 显示带标签 { $labels } 的任务
tui-label-filter-cleared = 已清除标签筛选

tui-error-inbox-rename = 收件箱不能重命名
tui-error-inbox-delete = 收件箱不能删除
tui-error-no-move-target = 没有可移动到的位置
tui-error-no-depend-target = 没有其他可依赖的未完成任务
tui-error-open-completed = 已完成的任务不能交给智能体
tui-error-open-in-stage = 其阶段为“{ $stage }”：只有无阶段、需要回复、开放或就绪的任务可切换
tui-error-parent-unsupported = 此 nudod 不支持更改父任务；请更新它
tui-error-has-subtasks = 该任务有子任务，因此不能成为子任务
tui-add-parent-gone = 原本要归属的任务已不在这里：子任务已丢弃
tui-edit-row-gone = 该任务已不在列表中：编辑已丢弃
tui-error-title-empty = 标题为空
tui-error-completed-no-order = 已完成的任务没有手动顺序
tui-error-order-in-project = 顺序在项目内设置；请先打开一个项目
tui-error-order-by-due = “已逾期”和“即将到来”按截止日期排序
tui-error-order-by-stage = 阶段内的任务按进入该阶段的时间排序
tui-error-order-in-search = 搜索结果按相关度排序；请先清除搜索
tui-error-task-not-found = 未找到任务
tui-error-comment-not-found = 未找到评论
tui-error-add-failed = 无法添加“{ $title }”：{ $error }
tui-error-unsent-text = 未保存：“{ $text }”
tui-error-unsent = 保存失败之后的操作没有被保存
tui-error-worker = 后台进程已停止；请重新启动 nudo
# Printed after leaving with a second ctrl+c while a save had not ended.
tui-write-unknown = 退出时仍有保存在进行中：它可能已到达服务器，也可能没有。
tui-write-no-answer = 保存未收到响应：它可能已到达服务器，也可能没有。
tui-error-terminal = 无法启动终端界面：{ $error }
tui-background-panic = nudo 的后台线程出错：{ $message }
tui-error-editor-exited = { $program } 退出，状态为 { $status }；未保存任何内容
tui-error-editor-run = 无法运行 { $program }：{ $error }
tui-confirm-upgrade = 现在更新 nudo 和 nudod 吗？y/n
tui-confirm-upgrade-drafts =
    现在更新 nudo 和 nudod 吗？{ $count ->
       *[other] { $count } 个未保存的草稿将丢失
    }。y/n
tui-confirm-relaunch = 现在重新启动 nudo 吗？y/n
tui-confirm-relaunch-drafts =
    现在重新启动 nudo 吗？{ $count ->
       *[other] { $count } 个未保存的草稿将丢失
    }。y/n
tui-upgrade-press-key = 更新失败。按任意键返回 nudo。
tui-error-upgrade-exited = 更新退出，状态为 { $status }
tui-error-upgrade-run = 无法运行 { $program }：{ $error }
tui-error-upgrade-exe = 找不到要更新的 nudo 程序
tui-error-relaunch = nudo 已更新，但 { $program } 未能重新启动：{ $error }

tui-editing-notes =
    正在 { $editor } 中编辑“{ $title }”的备注。
    保存并关闭文件即可返回 nudo。

tui-editing-comment =
    正在 { $editor } 中编辑“{ $title }”的评论。
    保存并关闭文件即可返回 nudo。

## TUI: pickers and help

tui-picker-no-match = 无匹配项
tui-picker-move-title = 移动“{ $title }”
tui-picker-move-hint = enter 移动 · esc 取消
tui-picker-move-many-title = 移动 { $count } 个任务
tui-picker-theme-title = 主题
tui-picker-theme-hint = enter 设置 · esc 还原
tui-picker-theme-note = ◐ 深色 · ◑ 浅色 · 无标记：跟随终端
tui-picker-factory-layout-title = 工厂布局
tui-picker-factory-layout-hint = enter 应用 · esc 关闭
tui-picker-factory-layout-note = 自动：能放下三列时使用看板
# Rows of the move picker: `$title` is a task to move under, `$name` a project.
tui-picker-no-parent = 无父任务
tui-picker-parent = 归入：{ $title }
tui-picker-project = 项目：{ $name }
tui-picker-depend-title = 让“{ $title }”依赖于
tui-picker-depend-hint = enter 添加 · esc 取消
tui-labels-heading = 分配标签
tui-labels-hint = 空格 勾选 · enter 保存 · esc 取消
tui-labels-hint-typed = ↓ 选择 · enter 保存 · esc 取消
tui-labels-draft-hint = 空格 勾选 · enter 确定 · esc 取消
tui-labels-draft-hint-typed = ↓ 选择 · enter 确定 · esc 取消
tui-labels-create = 创建“{ $name }”
tui-labels-none = 此项目还没有标签：输入一个
tui-label-filter-title = 按标签筛选
tui-label-filter-hint = 空格 勾选 · enter 筛选 · esc 取消
tui-label-filter-hint-typed = ↓ 选择 · enter 筛选 · esc 取消
tui-label-filter-none = 没有可筛选的标签

# The `esc` at the right of a popup's heading.
tui-popup-esc = esc
# Heading of the help popup.
tui-help-heading = 按键
tui-help-group-navigation = 导航
tui-help-group-views = 视图
tui-help-group-tasks = 任务
tui-help-group-notes = 备注和评论
tui-help-group-labels = 标签和搜索
tui-help-group-screen = 屏幕
tui-help-group-general = 通用
# Keys at the foot of the help popup when everything fits.
tui-help-hint = esc 关闭
# Keys at the foot of the help popup when it scrolls.
tui-help-hint-scroll = ↑↓ 滚动 · esc 关闭
# Heading of the release notes popup after an update. $version is the version, such as 0.3.0.
tui-news-heading = v{ $version } 的新功能
# Heading of the release notes popup when it tells about several versions, each under its own number.
tui-news-heading-many = 新功能
# Keys at the foot of the release notes popup when everything fits.
tui-news-hint = enter 确定
# Keys at the foot of the release notes popup when it scrolls.
tui-news-hint-scroll = ↑↓ 滚动 · enter 确定
# Release notes popup, opened with `w`, when no version has notes yet.
tui-news-empty = 暂无可显示的内容。
# Release notes of 0.3.0, shown in the news popup: a title and a line or two for each change.
news-0-3-0-1-title = `nudo upgrade` 更新 nudo
news-0-3-0-1-body = 它会通过安装时使用的渠道（Homebrew、cargo 或安装脚本）更新 nudo 和 nudod，并重启本地服务器。在版本对话框（`v`）中按 `u` 可直接在 TUI 中完成，并在原位置重新启动。
news-0-3-0-2-title = 已打开的 nudo 能察觉更新
news-0-3-0-2-body = 打开的 TUI 下方的程序被更新时，标题栏会显示 ↻ 和新版本。在版本对话框（`v`）中按 `r` 即可重新启动。
news-0-3-0-3-title = 更多阶段颜色，工厂更清爽
news-0-3-0-3-body = 阶段颜色选择器新增 18 种固定颜色，工厂视图会隐藏没有任务的阶段。
news-0-3-1-1-title = 默认主题采用 nudo 的配色
news-0-3-1-1-body = 强调色是标志的青柠绿，备注中的链接是标志的青色。运行 `nudo config set tui.background theme`，TUI 还会绘制在标志的深色背景上。
news-0-4-0-1-title = 工厂阶段支持鼠标和 `e`
news-0-4-0-1-body = 在仪表盘的工厂标签页中，点击阶段即可选中，按 `e`（或双击）重命名；`open` 始终排在第一位。标签也可以用 `e` 重命名。
news-0-4-0-2-title = 工厂属于项目
news-0-4-0-2-body = 工厂视图及其标题栏按钮只在项目内显示。在有阶段但没有工厂的项目中，用 `o` 把没有阶段的任务交给代理时，会提示设置工厂。
news-0-4-0-3-title = `-` 将截止日期提前一天
news-0-4-0-3-body = `-` 将截止日期提前一天，与 `+` 相反，即使任务因此逾期也一样。返回操作由 `-` 改为 `'`。
news-0-4-1-1-title = `nudo uninstall` 移除 nudo
news-0-4-1-1-body = `nudo uninstall` 会停止本地服务器，并按安装时的方式移除 nudo 和 nudod。除非加上 `--purge`，你的任务会保留；`--dry-run` 会显示它将执行的操作。
news-0-4-2-1-title = 侧边栏面板会创建项目
news-0-4-2-1-body = 侧边栏面板（`nudo --follow`，Herdr 模组的面板）现在会为尚无项目的 git 仓库创建并打开项目，与在那里直接运行 `nudo` 一样。
news-0-4-2-2-title = 在项目之外启动更从容
news-0-4-2-2-body = 在任何项目之外，nudo 会从收件箱启动（`nudo -a` 仍打开全部）。没有任务的新用户会在收件箱和空项目中看到欢迎信息；没有项目时，侧边栏显示“没有项目”。
news-0-4-3-1-title = CLI 使用你的主题颜色
news-0-4-3-1-body = `nudo ls`、`search`、`standup`、`show` 和其他列表使用 TUI 主题的颜色，带有表格、符号和 Markdown 备注，每次写入都以 ✓ 确认。在管道中、使用 `NO_COLOR` 或 `--json` 时，输出不变。`nudo config` 不再显示你的令牌。
news-0-4-3-2-title = 一次标记多个任务
news-0-4-3-2-body = `shift+↑` 和 `shift+↓`（或按住修饰键点击）可标记一段任务；`m` 一起移动它们，`del` 只需一次确认、一次撤销即可删除。
news-0-4-3-3-title = 为新文件夹创建项目
news-0-4-3-3-body = 在不属于任何项目的文件夹中打开 `nudo` 时，会像 `nudo init` 一样询问是否在此创建项目。
news-0-4-3-4-title = `nudo watch` 从上次停下的地方继续
news-0-4-3-4-body = `nudo watch --json --since <cursor>` 会从上次输出的事件之后继续，不丢失任何事件。
news-0-5-0-1-title = 与他人共享项目
news-0-5-0-1-body = 在自己的服务器上，用 `nudo user invite ana` 邀请他人，用 `nudo project share ana` 共享项目。对方用 `nudo project accept` 或在 TUI 中按 `I` 接受。每个用户只能看到自己的项目和共享给自己的项目。
news-0-5-0-2-title = 看板形式的工厂
news-0-5-0-2-body = 在较宽的终端中，工厂视图现在为每个阶段绘制一列。按 `F` 可在自动、列表和看板之间选择。
news-0-5-0-3-title = 任意层级的子任务
news-0-5-0-3-body = 子任务可以有自己的子任务，层级不限。TUI 一次显示三层，并统计其下未完成的任务，例如 `+3`。
news-0-5-0-4-title = 按名称选择任何项目
news-0-5-0-4-body = `nudo add --project <名称>` 和 `nudo ls -p <名称>` 可在任何文件夹中操作项目。
news-0-5-0-5-title = 数据库格式有变化
news-0-5-0-5-body = `nudod` 首次启动时会转换数据库，之后旧版本无法再打开它。它停止时会留下备份，因此请在更新前先停止它。

tui-versions-heading = 版本
tui-versions-hint = esc 关闭
tui-versions-hint-scroll = ↑↓ 滚动 · esc 关闭
tui-versions-hint-copy = u 更新 · y 复制 · esc 关闭
tui-versions-hint-copy-scroll = ↑↓ 滚动 · u 更新 · y 复制 · esc 关闭
tui-versions-hint-relaunch = r 重新启动 · esc 关闭
tui-versions-hint-relaunch-scroll = ↑↓ 滚动 · r 重新启动 · esc 关闭
tui-versions-installed = nudo v{ $version } 已安装在磁盘上。当前运行的仍是旧版本：重新启动即可使用新版本。
tui-versions-command = 要更新，请运行：
tui-versions-not-connected = 未连接
tui-versions-copied = 已复制更新命令
tui-versions-copied-part = 已复制所选内容
tui-versions-differs = 服务器与此 nudo 版本不同，但 API 级别相同，因此可以一起工作。
tui-versions-older-local = 本机的服务器比此 nudo 旧，API 级别较低。请用下面的命令更新它。
tui-versions-older-local-restart = 本机服务器的 API 级别（{ $server }）比此 nudo（{ $nudo }）旧。请用 `nudo stop` 停止它，然后运行任意命令来启动已安装的版本。如果它仍然较旧，请更新本机安装的 nudod。
tui-versions-older-remote = 服务器运行在另一台机器上，API 级别比此 nudo 低。需要在它运行的地方更新；nudo 无法在这里完成。
tui-versions-newer = 服务器的 API 级别比此 nudo 新。请用下面的命令更新 nudo。
tui-versions-newer-unreleased = 服务器的 API 级别（{ $server }）比此 nudo（{ $nudo }）新，但目前没有已知的更新的 nudo 发布版本。服务器可能是未发布的构建。你可以继续使用此 nudo，等下一个版本发布后再更新。
tui-versions-newer-no-command = 服务器的 API 级别（{ $server }）比此 nudo（{ $nudo }）新。
tui-versions-unknown = 未连接到服务器，因此不知道它的版本。

## TUI: key hints in the footer

tui-hint-navigate = 导航
tui-hint-close = 关闭
tui-hint-clear = 清除
tui-hint-done = 完成
tui-hint-undone = 重开
tui-hint-open = 交给
tui-hint-take-back = 收回
tui-hint-fold = 折叠
tui-hint-unfold = 展开
tui-hint-add = 添加
tui-hint-edit = 编辑
tui-hint-rename = 改名
tui-hint-due = 截止
tui-hint-notes = 备注
tui-hint-comment = 评论
tui-hint-delete = 删除
tui-hint-completed = 已完成
tui-hint-search = 搜索
# Footer hint on `s` with the focus on the sidebar: search the projects. Also the faint word in the field while it is empty.
tui-hint-search-projects = 搜索项目
tui-search-hint = enter 保留 · esc 清除 · ↑↓ 结果
# Footer hints while the sidebar's search is typed: `enter` opens the project highlighted, `esc` closes the search, the arrows choose. Items are split on " · ", and each into its key and what it does on its first space.
tui-sidebar-search-hint = enter 打开 · esc 关闭 · ↑↓ 选择
tui-sidebar-no-projects = 没有项目
tui-hint-help = 帮助
tui-hint-reply = 回复
tui-hint-reorder = 重新排序

## TUI: help popup

tui-help-move = 在任务和面板之间移动
tui-help-top-bottom = 顶部 / 底部
tui-help-next-view = 下一个 / 上一个视图
tui-help-views = { tui-view-today }、{ tui-view-upcoming }、{ tui-view-all }、{ tui-view-inbox }
tui-help-home = 起始项目
tui-help-close = 关闭任务，清除搜索
tui-help-links = 下一个 / 上一个链接；enter 跟随
tui-help-go-back = 跟随链接后返回
tui-help-done = 完成 / 重开
tui-help-open = 交给智能体 / 收回
tui-help-fold = 折叠 / 展开子任务或分区（⏵ ⏷ ⏶）
tui-help-add = 添加任务/子任务（标题 @周五：截止）
tui-help-edit = 编辑标题（详情：评论；侧栏：名称）
tui-help-due = 截止：今天、周五、+3d…
tui-help-due-today = 今天截止
tui-help-postpone = 推迟一天
tui-help-bring-forward = 提前一天
tui-help-notes = 快速备注（多行：$EDITOR）
tui-help-notes-editor = 在 $EDITOR 中写备注
tui-help-comment = 添加评论
tui-help-reply = 回复评论
tui-help-move-task = 移到其他任务或项目
tui-help-select-range = 选择一段任务
tui-help-depend = 依赖其他任务
tui-help-labels = 添加或移除标签（详情中也可用 l）
tui-help-label-filter = 按标签筛选（esc 清除）
tui-help-delete = 删除（侧栏：项目）
tui-help-reorder = 任务下移 / 上移
tui-help-undo = 撤销上一次更改
tui-help-cycle-done = 已完成：今天/昨天、全部、无…
tui-help-factory = 工厂视图：按阶段分组任务
tui-help-factory-layout = 工厂布局：自动、列表或看板
tui-help-search = 搜索（侧栏：项目；esc 清除）
tui-help-help = 帮助
# Help popup: `w` shows what changed in the latest version.
tui-help-news = 新功能
tui-help-versions = 版本及更新方法
tui-help-invitations = 项目邀请
tui-help-sidebar = 显示 / 隐藏侧栏
tui-help-maximize = 面板全屏 / 还原
tui-help-ids = 显示 / 隐藏任务 ID
tui-help-quit = 退出

theme-embedded = 内置主题 `{ $name }`
theme-error-name = `{ $name }` 不是有效的主题名：请使用字母、数字、`-` 和 `_`
theme-error-not-found = 没有名为 `{ $name }` 的主题：该文件不存在，内置主题有 { $embedded }
theme-error-not-found-no-dir = 没有名为 `{ $name }` 的主题：内置主题有 { $embedded }
theme-error-extends-missing = 它扩展了 `{ $name }`，但它既不是主题文件夹中的主题，也不是内置主题
theme-error-read = 无法读取：{ $error }
theme-error-invalid = 主题无效：{ $detail }
theme-error-cycle = 主题相互扩展形成了循环：{ $chain }
theme-hint-env = 要启动 TUI，请取消设置 `NUDO_TUI_THEME` 或将其设为其他主题。
theme-hint-file = 要启动 TUI，请运行 `nudo config unset tui.theme`，或将 `tui.theme` 设为其他主题。
theme-hint-default = 要启动 TUI，请修正该文件或删除它。
theme-detail-missing-key = 缺少键 `{ $key }`
theme-detail-missing-table = 缺少表 `{ $key }`
theme-detail-colour = `{ $key }` 必须是颜色，而不是调色板名称
theme-detail-amount = `{ $key }` 必须在 0 到 1 之间
theme-detail-fallback = `{ $key }` 需要 `fallback` 或 `fallback_256`
theme-detail-task-link = `{ $key }` 需要 `fg`，或 `bold`、`italic`、`underlined` 之一
theme-error-no-file = 文件不存在
cli-theme-embedded = { $name }（内置）
cli-theme-user = { $name }（{ $path }）
cli-theme-replaces = { $name }（{ $path }，替换内置主题）
cli-theme-valid = { $path }：主题有效
cli-theme-show-background = { $name }：背景 { $color }（{ $mode }）
cli-theme-mode-dark = 深色
cli-theme-mode-light = 浅色
cli-theme-show-none = { $name }：没有自己的背景

## Task stages

stage-open = 开放
stage-planning = 规划中
stage-ready = 就绪
stage-in-progress = 进行中
stage-on-review = 评审中
stage-needs-input = 需要回复
stage-unknown = 未知

tui-help-dashboard = 控制面板（⚙）
tui-dashboard-tab-labels = 标签
tui-dashboard-tab-stats = 统计
tui-dashboard-tab-factory = 工厂
tui-dashboard-tab-settings = 设置
tui-dashboard-hint-tabs = 标签页
tui-dashboard-hint-close = 关闭

# Drafts of the notes and comment inputs.
tui-draft-kept = 草稿已保留；再次打开即可继续
tui-draft-restored = 草稿已恢复
tui-error-draft-kept = { $error }；文本已保留为草稿
tui-notes-changed = 编辑期间备注已被更改；你的文本已保留为草稿，再次打开即可在当前备注上继续
tui-dashboard-hint-move = 导航
tui-dashboard-hint-change = 更改
tui-dashboard-hint-remove = 移除
tui-settings-scope = 这些设置适用于所有项目。
tui-settings-theme = 主题
tui-settings-density = 密度
tui-settings-icons = 图标
tui-settings-icons-auto = 自动（{ $value }）
tui-settings-key-hints = 按键提示
tui-settings-top-margin = 顶部边距
tui-settings-top-margin-auto = 自动（{ $value }）
tui-settings-density-compact = 紧凑
tui-settings-density-comfortable = 宽松
tui-settings-on = 开
tui-settings-off = 关
tui-settings-fixed-by-env = 由 { $var } 固定
tui-settings-fixed-status = { $var } 已在环境中设置，因此优先于配置文件。
tui-settings-no-config = 没有配置文件路径，因此这里无法更改任何内容。
tui-settings-help-theme = TUI 的颜色。
tui-settings-help-density = 列表行与行之间留多少空间。
tui-settings-help-icons = 图标使用 Nerd Font。如果下面显示为方框，请安装 Nerd Font 并在终端中选用，或关闭图标。自动模式下，如果 Terminal.app 的字体不是 Nerd Font，则会关闭图标。
tui-settings-help-key-hints = 在底部显示任务列表的按键；关闭后，其所在行让给面板，? 仍可打开帮助。仪表盘、搜索和弹窗仍显示各自的提示。
tui-settings-help-top-margin = 在顶部留出一个空行，让标题不贴着终端的标签栏。自动时在 Warp 中开启。
tui-settings-icons-sample = 示例：

tui-preview-task-normal = 普通任务
tui-preview-task-selected = 选中的任务
tui-preview-task-done = 已完成的任务
tui-preview-task-overdue = 已逾期的任务
tui-preview-task-today = 今天到期的任务
tui-preview-task-label = 进行中的任务
tui-preview-label = 设计
tui-preview-markdown-text = **粗体**、*斜体*和`代码`
tui-preview-markdown-item = 列表项
tui-preview-markdown-quote = 引用
tui-preview-comment = 选中任务的评论
tui-preview-band = 弹窗条
tui-preview-pill = 徽章

tui-stats-card-today = 今天
tui-stats-card-open = 未完成
tui-stats-card-week = 本周
tui-stats-card-month = 本月
tui-stats-card-active-days = 活跃天数
tui-stats-card-streak = 连续天数
tui-stats-overdue = { $count } 项逾期
tui-stats-loading = 加载中…
tui-stats-unsupported = 服务器没有统计数据；请更新 nudod
tui-stats-empty = 尚无已完成的任务
tui-prompt-server-url = 服务器 URL
tui-prompt-server-url-hint = nudo 服务器的地址
tui-settings-server = 服务器
tui-settings-server-local = 本地
tui-settings-server-no-remote = 没有保存的远程服务器：按 enter 输入一个。
tui-settings-help-server = nudo 任务所在的位置：本地（nudo 在需要时启动的本机 nudod）或远程服务器。← → 依次切换本地和每个远程服务器；enter 添加一个，保存前会先检查；d 从本设备移除所选的服务器。nudo 从下次启动起使用它。
tui-settings-server-saved = 服务器已保存。重启 nudo 后生效。
tui-settings-server-not-nudo = { $url } 有响应，但它不是 nudo 服务器。
tui-settings-server-needs-pairing = 此服务器要求配对：nudo login { $url } <代码>
tui-settings-server-remove-question = 从本设备移除远程服务器 { $url } 及其令牌？
tui-settings-server-removed = 已从本设备移除 { $url }。它在服务器上仍保持配对。
tui-settings-server-local-not-removable = 本地无法移除。
tui-settings-server-not-in-use = 未使用
tui-settings-server-not-paired = 未配对
tui-settings-server-added-unpaired = 已添加 { $url }，但它要求配对：nudo login { $url } <代码>

# The Stats tab's bars of completed tasks.
tui-stats-chart-weeks = 每周
tui-stats-chart-months = 每月
tui-prompt-backup-dir = 备份文件夹
tui-prompt-backup-dir-hint = 绝对路径；留空使用默认值
tui-settings-backup-dir = 备份文件夹
tui-settings-help-backup-dir = nudod 保存快照的文件夹。留空则回到数据库旁的 backups/。保存前会检查该文件夹，本地 nudod 会重启以使用它。按 Enter 输入。
tui-settings-backup-dir-default = 数据库旁的 backups/
tui-settings-backup-dir-not-utf8 = { $dir } 不是有效的 UTF-8。
tui-settings-backup-dir-relative = { $dir } 不是绝对路径。
tui-settings-backup-dir-create = 无法创建 { $dir }：{ $error }
tui-settings-backup-dir-write = 无法写入 { $dir }：{ $error }

# Dashboard settings: language
tui-settings-language = 语言
tui-settings-language-auto = 自动
tui-settings-help-language = nudo 文本的语言，立即生效；自动则跟随系统区域设置（LC_ALL、LC_MESSAGES、LANG）。

# Dashboard settings: comment author and nudod autostart
tui-prompt-author = 评论作者
tui-prompt-author-hint = 评论作者的名字；留空使用系统用户名
tui-settings-author = 评论作者
tui-settings-help-author = 评论使用的名字，立即生效。留空则回到系统用户名。按 Enter 输入。
tui-settings-autostart = 启动 nudod
tui-settings-help-autostart = nudo 需要时是否启动本地 nudod。下次打开 nudo 时生效；关闭不会停止正在运行的 nudod（nudo stop）。使用远程服务器时无效。

# Dashboard settings: the backup settings
tui-settings-backup-enabled = 自动备份
tui-settings-backup-keep = 保留的备份数
tui-settings-backup-days = 每日备份天数
tui-settings-backup-delay = 备份前等待（秒）
tui-prompt-backup-keep = 保留的备份数
tui-prompt-backup-days = 每日备份天数
tui-prompt-backup-delay = 备份前的秒数
tui-prompt-backup-number-hint = 整数；留空使用默认值
tui-settings-help-backup-enabled = nudod 是否自动备份。本地 nudod 会重启以应用更改。按 Enter 切换。
tui-settings-help-backup-keep = 保留最近多少份备份（默认 10）。0 按 1 计。按 Enter 输入。
tui-settings-help-backup-days = 另外在这么多天内每天保留一份备份（默认 30）。0 表示不保留每日备份。按 Enter 输入。
tui-settings-help-backup-delay = 备份前无更改的秒数（默认 300）。0 表示每次更改后都备份。按 Enter 输入。
tui-settings-backup-off-note = 备份已关闭
tui-settings-background = 背景
tui-settings-background-terminal = 终端的
tui-settings-background-theme = 主题的
tui-settings-help-background = TUI 绘制所用的背景：终端的（保留其透明、模糊或图片）或主题自带的。
tui-settings-background-no-truecolor-note = 终端的：不支持 24 位色
tui-settings-background-no-own-note = 终端的：主题没有背景
tui-settings-backup-saved = 备份设置已保存。nudod 启动时生效。
tui-settings-backup-restarted = 备份设置已保存。本地 nudod 已重启。
tui-settings-backup-restart-yourself = 备份设置已保存。自动启动已关闭：请自行重启本地 nudod。
tui-settings-backup-not-applied = 备份设置已保存在配置文件中，但本地 nudod 尚未读取。

cli-invalid-stage-id = 阶段 ID “{ $id }”无效：请使用小写字母、数字和连字符（最多 32 个字符）
cli-invalid-stage-tone = 阶段色调“{ $tone }”无效：请使用终端颜色（red、bright-blue 等）、混合色调（orange、lime、teal、azure、violet、pink）或 accent、success、warning、danger
cli-hint-no-project-stage = 运行 `nudo init` 将此目录设为项目，或使用 `--project`
cli-stage-col-id = ID
cli-stage-col-name = 名称
cli-stage-col-color = 深色终端
cli-stage-col-light = 浅色终端
cli-stage-blink = 闪烁
cli-stage-init-already = 此项目除 open 和 needs-input 外已有其他阶段；未写入任何内容
cli-stage-exists = 项目已有阶段“{ $id }”
cli-stage-edit-nothing = 没有要更改的内容：请传入 --name、--color、--color-light 或 --blink（或它们的 --no- 形式）
cli-stage-mv-itself = 阶段不能放在它自己旁边（“{ $id }”）
cli-stage-open-first = 阶段 'open' 始终排在第一位
cli-hint-stage-not-in-project = 用 `nudo stage ls` 查看项目的阶段；用 `nudo stage init` 或 `nudo stage add <id>` 设置工厂
cli-hint-stage-in-use = 用 `--to <阶段>` 指定其任务的去向，或用 `--to none` 让它们不属于任何阶段
error-stage-not-in-project = “{ $stage }”不是此项目的阶段（其阶段：{ $valid }）
error-stage-in-use = 阶段“{ $stage }”仍有 { $tasks } 个任务
error-notes-changed = 任务 { $task } 的备注在读取后已被更改
cli-hint-notes-changed = 用 `nudo show <任务> --json` 重新读取 `notes_md` 和 `notes_hash`，在新备注上重新编辑后再试
error-mandatory-stage = 阶段“{ $stage }”是必需的：每个项目都有它
error-invalid-stage-id = 阶段 ID 无效：“{ $id }”
error-too-many-stages = 一个项目最多有 { $max } 个阶段

## TUI: the dashboard's Factory tab

tui-factory-none = 此项目还没有工厂。
tui-factory-about = 工厂按阶段把任务交给智能体：任务在规划、处理和审核的过程中从一个阶段进入下一个阶段。每个项目都有开放和需要回复；模板会添加其余阶段。
tui-factory-apply = 套用此模板
tui-factory-other-flows = 还可以用 a、del 和 j/k 搭建其他流程：
tui-factory-flow-short = 开放 › 规划中 › 进行中 › 评审中
tui-factory-flow-long = 开放 › 规划中 › 进行中 › 智能体评审 › 拉取请求
tui-factory-unsupported = 服务器无法配置阶段；请更新 nudod
tui-factory-mandatory = “{ $name }”是必需的：每个项目都有它
tui-confirm-delete-stage = 删除阶段 { $name }？y/n
tui-confirm-delete-label = 删除标签 { $name }？它将从其所有任务中移除（{ $count } 个未完成）。y/n
tui-prompt-label-name = 标签名称
tui-labels-tab-loading = 正在加载标签…
tui-labels-tab-none = 此项目没有标签：给任务添加标签时会创建
tui-label-updated = 已更新标签 { $name }
tui-label-deleted = 已删除标签 { $name }
# Asked on `i` in the Factory tab of a project with stages of its own; `$name` is the project.
tui-confirm-reset-stages = 将 { $name } 的阶段替换为模板的阶段？消失的阶段中的任务将没有阶段。y/n
# Asked after `o` hands a task to a project with no factory; `$name` is the project.
tui-confirm-set-up-factory = { $name } 的工厂尚未就绪：没有智能体会接手这个任务。现在设置吗？y/n
tui-factory-template-already = 阶段已经是模板的阶段
tui-picker-no-stage = 无阶段
tui-picker-stage-title = 将“{ $name }”的任务移到
tui-picker-stage-hint = enter 移动并删除 · esc 取消
tui-prompt-stage-name = 阶段名称
tui-prompt-stage-name-hint = 留空则使用其 id
tui-prompt-new-stage = 新阶段
tui-prompt-new-stage-hint = 其 id：小写字母、数字和连字符
tui-dashboard-hint-rename = 重命名
tui-dashboard-hint-animate = 动画
tui-dashboard-hint-color = 颜色
# Heading of the popup that chooses the colour of a stage.
tui-color-heading = 阶段颜色
tui-color-heading-label = 标签颜色
# Foot of the colour popup while the keys are on the swatches: items split on " · ", key and what it does on the first space, so keep both.
tui-color-hint-swatches = ←↑↓→ 选择 · tab 十六进制 · enter 保存 · esc 取消
# Foot of the colour popup while the keys are in the hex field.
tui-color-hint-field = tab 色板 · enter 保存 · esc 取消
# The hex field of the colour popup holds something that is not a colour.
tui-color-invalid = 不是颜色：请用六位十六进制，如 5fffff
tui-dashboard-hint-add = 添加
tui-dashboard-hint-reorder = 重新排序
tui-dashboard-hint-delete = 删除
tui-dashboard-hint-template = 模板

tui-invitations-heading = 邀请
tui-invitations-hint = a 接受 · d 拒绝
tui-invitations-keys = 你的带有这些键的仓库将使用该项目：
tui-invitations-from = 来自 { $user }
tui-invitation-accepted = 你已加入 { $name }
tui-invitation-declined = 已拒绝加入 { $name } 的邀请
tui-invitation-gone = 加入 { $name } 的邀请已不存在
tui-invitation-key-taken = 你已有一个项目使用了其中某个键
