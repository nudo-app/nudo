# `nudo` の日本語インターフェース文言（機械翻訳。ネイティブスピーカーによる確認はまだです）。ここにないメッセージは英語で表示されます。
# 用語の固定：タスク、サブタスク、プロジェクト、受信箱 (inbox)、完了 / 未完了、期限、期限切れ、バックアップ、メモ。
# 画面下部のキー表示は短くしています。ターミナルの幅を取り合うためです。
# 日本語に単数・複数の区別はないので、数を含むメッセージでは選択式を使いません。

## Shared

inbox-name = 受信箱

## CLI: task output

cli-no-tasks = タスクはありません。
cli-due-overdue = 期限切れ { $date }
cli-due-today = 今日
cli-due-tomorrow = 明日
cli-due-with-time = { $due } { $time }
cli-detail-id = id
cli-detail-project = プロジェクト
cli-detail-due = 期限
cli-detail-done = 完了日時
cli-detail-stage = ステージ
cli-deleted = 削除しました：{ $id } { $title }
cli-comments-heading = コメント
cli-no-comments = コメントはありません。
cli-no-notes-history = メモの以前のバージョンはありません。
cli-notes-chars = { $count } 文字
cli-notes-no-version = タスク { $task } のメモにはバージョン { $seq } がありません
cli-notes-restored = バージョン { $seq } のメモを復元しました。置き換えられたメモも 1 つのバージョンになります
cli-hint-notes-restore-changed = 復元中にメモが変更されました。`nudo notes history <タスク>` を確認して、もう一度実行してください
cli-invalid-notes-version = 無効なバージョン '{ $version }'：`3` や `v3` のように番号を指定してください
cli-commented = コメント { $id } を { $task } { $title } に追加しました
cli-comment-deleted = コメント { $id } を削除しました
cli-comment-edited = コメント { $id } を編集しました
# Under a reply's header in `nudo comment ls` and `nudo show`: the comment it answers.
# `$id` is its short ID, `$author` who wrote it, `$excerpt` the start of its text.
cli-reply-to = ↳ #{ $id } への返信：「{ $excerpt }」
cli-reply-to-author = ↳ #{ $id } への返信 · { $author }：「{ $excerpt }」
cli-reply-to-missing = ↳ #{ $id } への返信
# Last line of a question: whether it still waits. `$answer` is the start of the reply.
cli-question-open = 質問 · 未回答
cli-question-answered = 質問 · 回答済み 「{ $answer }」
cli-question-withdrawn = 質問 · 取り下げ済み
# Notice in `nudo show`: `$count` questions of the task have no answer.
cli-open-questions = 未回答の質問が { $count } 件あります
# `nudo comment withdraw`: `$id` is the question as the user named it.
cli-comment-withdrawn = 質問 { $id } を取り下げました
# `nudo edit --stage` on a task with open questions: `$questions` lists their short IDs.
error-open-questions = タスク { $task } には未解決の質問があります（{ $questions }）
cli-hint-open-questions = `nudo comment add <タスク> --reply-to <質問>` で回答するか、`nudo comment withdraw <質問>` で取り下げてください
cli-nothing-to-change = 変更する内容がありません。--title、--due、--no-due、--notes、--append-notes、--prepend-notes、--parent、--no-parent、--project、--stage、--no-stage、--label、--unlabel のいずれかを指定してください
cli-parent-unsupported = サーバーが古いため、親タスクを変更できません。nudod を更新してください
cli-subtask-moves-with-parent = サブタスクは親タスクと一緒に移動します
cli-hint-move-parent = 代わりに最上位のタスクを移動してください：`nudo edit { $parent } --project <プロジェクト>`
cli-task-moved = { $project } に移動しました
cli-labels-unsupported = サーバーが古いため、ラベルを使えません。nudod を更新してください
cli-standup-yesterday = 昨日
cli-standup-friday = 金曜日
cli-standup-weekend = 週末
cli-standup-today = 今日
cli-standup-tomorrow = 明日
cli-standup-overdue-marker = [期限切れ]
cli-hint-no-project-add = `nudo init` でこのディレクトリをプロジェクトにするか、`--inbox` を使ってください
cli-hint-no-project-ls = `nudo init` でこのディレクトリをプロジェクトにするか、`nudo ls --all` を使ってください
cli-hint-no-project-search = `nudo init` でこのディレクトリをプロジェクトにするか、`--here` を付けずに検索してください
cli-hint-no-project-labels = `nudo init` でこのディレクトリをプロジェクトにするか、`--project` を使ってください

## CLI: projects

cli-no-projects = プロジェクトはありません。
cli-no-labels = ラベルはありません。
cli-project-path-missing = （パスが存在しません。`nudo link` を参照）
cli-project-no-folder = フォルダーなし
cli-project-git = { $name } は git リポジトリです。すでにプロジェクトになっています。
cli-project-at = プロジェクト { $name }（{ $path }）
cli-project-now-also-at = プロジェクト { $name } は { $path } にも置かれるようになりました
cli-project-now-at = プロジェクト { $name } は { $path } に置かれるようになりました
cli-project-renamed = { $old } を { $new } に名前変更しました
cli-project-deleted = プロジェクト { $name } を削除しました
cli-label-renamed = ラベル { $old } を { $new } に名前変更しました
cli-label-recolored = ラベル { $name } の色を { $color } にしました
cli-label-deleted = ラベル { $name } を削除しました
cli-project-delete-inbox = 受信箱は削除できません
cli-confirm-delete-project = プロジェクト { $name } と{ $tasks }を削除しますか？ [y/N]
cli-confirm-required = プロジェクト { $name } の削除には確認が必要です
cli-hint-confirm-yes = 確認なしで削除するには `--yes` を付けてください
cli-cancelled = キャンセルしました
cli-project-inside = プロジェクト { $parent } の内側にあります。そのタスクは引き続きそこに残ります。
cli-project-took-over = リポジトリが次のプロジェクトを引き継ぎました。それらのタスクは全体ビューにのみ表示されます：
cli-project-keeps-nested = 内側にある次のプロジェクトは、それぞれのタスクを保持します：
cli-project-moved = '{ $path }' は移動されたプロジェクトのようです
cli-project-has-remote = '{ $path }' のリモートはプロジェクト { $name } のものです。どのプロジェクトか自動で判別できます
cli-project-rekeyed = { $linked }
    { $key } を追跡するようになりました
cli-project-link-inbox = 受信箱にはディレクトリがないため、ディレクトリにリンクできません
cli-project-not-found = '{ $name }' というプロジェクトはありません
cli-label-not-found = '{ $name }' というラベルはありません
cli-project-ambiguous = '{ $name }' というプロジェクトが複数あります
cli-hint-see-projects = `nudo projects` を参照してください
cli-hint-see-labels = `nudo labels` を参照してください
cli-hint-use-id =
    id を使ってください：
      { $ids }
cli-hint-link-holder = ここでそのプロジェクトを使うには `nudo link { $name }` を実行してください
cli-hint-moved = プロジェクトをここに移動したなら { $commands } を、新しいプロジェクトなら `nudo init --new` を実行してください
cli-or = { $left } または { $right }
cli-path-still-exists = '{ $path }' はまだ存在します
cli-path-not-of-project = '{ $path }' はプロジェクト '{ $name }' のパスではありません
cli-project-no-missing-path = プロジェクト '{ $name }' には、このマシンで見つからないパスはありません
cli-project-several-missing-paths = プロジェクト '{ $name }' には見つからないパスが複数あります
cli-hint-choose-from =
    --from でいずれかを選んでください：
      { $paths }

## CLI: remote links

cli-links-heading = リンク
cli-no-links = リンクはありません。
cli-link-kind-issue = issue
cli-link-kind-pull-request = プルリクエスト
cli-link-kind-link = Webページ
cli-link-state-open = オープン
cli-link-state-closed = クローズ
cli-link-state-merged = マージ済み
cli-link-state-deleted = 削除済み
cli-linked = { $task } { $title } を { $url } にリンクしました
# `nudo remote find` when no task links the item.
cli-remote-find-none = この項目にリンクしているタスクはありません。
# `nudo remote add`: heading of the list of the other tasks that link the item.
cli-linked-also = ほかにリンクしているタスク：
cli-link-detached = { $id } のリンクを解除しました
error-ambiguous-link = 接頭辞 '{ $prefix }' に複数のリンクが一致します

## CLI: dependencies

cli-depends-on-heading = 依存先
cli-blocks-heading = ブロック先
# After the title of a blocked task in `nudo ls`.
cli-blocked-mark = （待機中）
# `nudo dep add` and `nudo dep rm`: `$task`/`$title` wait for `$on`/`$on_title`.
cli-dep-added = { $task } { $title } は { $on } { $on_title } に依存するようになりました
cli-dep-exists = { $task } { $title } はすでに { $on } { $on_title } に依存しています
cli-dep-removed = { $task } { $title } は { $on } { $on_title } に依存しなくなりました
cli-reordered-before = { $task } { $title } を { $other } { $other_title } の前に移動しました
cli-reordered-after = { $task } { $title } を { $other } { $other_title } の後ろに移動しました
error-dependency-self = タスク { $task } 自身には依存できません
error-dependency-cycle = タスク { $task } はタスク { $on } に依存できません：循環になります
error-dependency-missing = タスク { $task } はタスク { $on } に依存していません
error-reorder-self = タスク { $task } を自分自身の隣に置くことはできません
error-reorder-not-sibling = タスク { $task } と { $other } は兄弟ではありません。同じプロジェクトと同じ親が必要です

## CLI: devices

cli-no-devices = 有効なデバイスはありません。
# `nudo device ls`: `$when` is a local date and time.
cli-device-created = 作成 { $when }
cli-device-last-used = 最終使用 { $when }
cli-device-never-used = 未使用
# The mark on the device that made the request.
cli-device-current = このデバイス
# `nudo device revoke`: `$name` is the device name and `$id` the end of its ID.
cli-device-revoked = デバイス { $name } を取り消しました（{ $id }）
# Same, for a device that was not in the list, named as the user named it.
cli-device-revoked-as-named = デバイス { $id } を取り消しました
cli-device-revoked-current = 使用中のデバイスでした。再びアクセスするには、サーバーで `nudod device add` によりコードを作成し、このデバイスをペアリングしてください。
# `nudo device add`: `$name` is the device name and `$when` the local date and time the code stops working.
cli-pairing-code = { $name } のペアリングコード（{ $when } まで 1 回だけ有効）：
# `nudo user invite`: `$name` is the name of the new user and `$when` the local date and time the code stops working.
cli-invitation-code = { $name } への招待（{ $when } まで 1 回だけ有効）：
# `nudo user ls`: the mark on the admin.
cli-user-admin = 管理者
# `nudo project share`: `$project` is the project, `$user` the user it was shared with and `$role` what they are on it.
cli-project-shared = { $project } を { $user } と { $role } として共有しました
# `nudo project share` for a user who was a member already: `$user` is the user and `$project` the project.
cli-project-already-shared = { $user } はすでに { $project } のメンバーです
# `nudo project unshare`: `$user` is no longer a member of `$project`.
cli-project-unshared = { $project } から { $user } を外しました
# `nudo project share`: `$user` was invited to `$project` and will be `$role` once they accept.
cli-project-invited = { $user } を { $project } に{ $role }として招待しました。承認するには: nudo project accept
# `nudo project share` for a user who was invited already and has not accepted: `$user` is the user and `$project` the project.
cli-project-already-invited = { $user } はすでに { $project } に招待されていますが、まだ承認していません
# `nudo project members`: in place of the role of a user who was invited and has not accepted.
cli-member-invited = 招待中
# `nudo project invitations`: one line per project; `$project` is its name, `$user` shares it and `$keys` are the repo keys that will use it.
cli-project-invitation = { $project } ({ $user } から、キー: { $keys })
cli-project-invitation-no-folder = { $project } ({ $user } から、フォルダーなし)
# `nudo project invitations` when there are none.
cli-no-project-invitations = 招待はありません
# `nudo project accept`: the user is now `$role` on `$project`; their repos with one of `$keys` use it.
cli-project-joined = { $project } の{ $role }になりました。次のキーのリポジトリで使われます: { $keys }
cli-project-joined-no-folder = { $project } の{ $role }になりました。フォルダーがないため、--project で指定してください
# `nudo project accept` asks before accepting: `$user` shares `$project`, and `$keys` are the repo keys that will use it. Ends in the [y/N] of the answer.
cli-project-accept-question = { $user } が { $project } を共有しようとしています。次のキーのリポジトリで使われます: { $keys }。承認しますか? [y/N]
cli-project-accept-question-no-folder = { $user } が { $project } を共有しようとしています。フォルダーはありません。承認しますか? [y/N]
# Error of `nudo project accept` when there is nobody to ask: `$project` is the project and `$keys` the repo keys that would use it.
cli-project-accept-unconfirmed = 次のキーのリポジトリで { $project } が使われることになります: { $keys }
cli-project-accept-unconfirmed-no-folder = { $project } への招待を承認するには確認が必要です
# Hint after the error above.
cli-hint-accept-yes = 承認するには --yes を付けてください。
cli-hint-accept-yes-no-folder = 承認するには --yes を付けてください。
# `nudo project decline`: `$project` is the project they will not join.
cli-project-declined = { $project } への招待を辞退しました
# Error: `$name` is what was typed for `nudo project accept` or `decline`.
cli-project-invitation-not-found = プロジェクト「{ $name }」への招待はありません
# Error: several invitations are to projects with the same name: `$name` is what was typed.
cli-project-invitation-ambiguous = 「{ $name }」という名前のプロジェクトへの招待が複数あります
# `nudo projects`: the mark on a project with more than one member.
cli-project-shared-mark = 共有
# `nudo user rm`: `$user` is the user that was removed.
cli-user-removed = ユーザー { $user } を削除しました。共有プロジェクトは最も古い他のメンバーに引き継がれ、残りは後で完全に削除されます
# A user named on the command line (`nudo project share`) that the server does not have: `$name` is what was typed.
cli-user-not-found = '{ $name }' というユーザーはいません
# A fragment of an ID on the command line that fits several users: `$name` is what was typed.
cli-user-ambiguous = '{ $name }' に一致するユーザーが複数います
# Hint after a user that was not found: where to see the users.
cli-hint-see-users = `nudo user ls` を参照してください
# What a user is on a project that they made (`nudo project members`, `nudo project share`).
cli-role-owner = オーナー
# What a user is on a project that was shared with them.
cli-role-editor = 編集者
# `nudo device ls` on a server with several users: heads the list; `$name` is the user of the session that asks.
cli-devices-of = { $name } のセッション：
cli-pairing-login = 新しいデバイスで次を実行してください：
cli-pairing-scan = または nudo アプリでこの QR コードを読み取ってください：
# `$server` is the URL this client uses for the server.
cli-pairing-loopback = このサーバーは { $server } にあり、他のデバイスからは届かないため、QR コードはありません。このクライアントをサーバーの公開アドレスに向け（`nudo config set server <url>`）、コマンドをもう一度実行してください。
# `nudo login`
cli-login-code-prompt = ペアリングコード：
cli-login-no-code = ペアリングコードが指定されていません
cli-login-bad-url = サーバーのアドレスではありません（http:// または https:// で始まり、クエリやフラグメントは付けられません）：{ $url }
# `$device` is the name the device was given when its code was created.
cli-login-done = { $server } に { $device } としてログインしました
# `$variable` is the name of an environment variable.
cli-login-env-overrides = 警告：環境に { $variable } が設定されており、設定ファイルに今保存した値より優先されます
cli-hint-login-invalid-code = コードが誤っているか、期限切れか、使用済みです。`nudo device add` または `nudod device add` で新しく作成してください
cli-hint-login-unsaved = コードは使用済みで、何も保存されませんでした。新しく作成してもう一度お試しください
# `$name` is what the user typed.
cli-device-ambiguous = '{ $name }' に複数のデバイスが一致します
# Hint: `$devices` is a list of devices, one per line, already indented.
cli-hint-device-choose =
    ID で 1 つを取り消してください：
      { $devices }
# Same as `error-ambiguous`, for a device ID prefix (`nudo device revoke`).
error-ambiguous-device = 接頭辞 '{ $prefix }' に複数のデバイスが一致します
# `$device` is what the user typed: no active device has that name or ID.
error-no-such-device = '{ $device }' という名前または ID の有効なデバイスはありません

## CLI: server

cli-stopped = { $server } の nudod を停止しました
cli-not-running = { $server } で nudod は動いていません
cli-usage-all-alone = --all は単独か `tui` と一緒にのみ使えます。タスクを一覧するには `nudo ls --all` を使ってください
cli-no-project-at = '{ $path }' にプロジェクトはありません
cli-offer-init =
    { $path } にプロジェクトはありません。
    このフォルダーにプロジェクトを作成しますか? [y/N]
## Errors nudod reports by code
error-not-found = 見つかりません：{ $what }
error-not-found-task = タスクが見つかりません：{ $reference }
error-not-found-project = プロジェクトが見つかりません：{ $reference }
error-not-found-comment = コメントが見つかりません：{ $reference }
error-not-found-link = リンクが見つかりません：{ $reference }
error-not-found-device = デバイスが見つかりません：{ $reference }
error-not-found-label = ラベルが見つかりません：'{ $reference }'
error-not-found-project-path = プロジェクトのパスが見つかりません：'{ $reference }'
error-not-found-dependency = 依存関係が見つかりません：{ $reference }
error-ambiguous = 接頭辞 '{ $prefix }' に複数のタスクが一致します
error-id-too-short = ID '{ $id }' が短すぎます。{ $min } 文字以上を指定してください
error-invalid-id = 無効な ID：'{ $id }'
error-title-empty = タスクにはタイトルが必要です
error-title-too-long = タスクのタイトルは { $max } 文字までです（このタイトルは { $chars } 文字）。詳細はメモに書いてください
error-parent-other-project = サブタスクは親タスクと同じプロジェクトに置く必要があります
error-subtask-too-deep = サブタスクは 1 階層までです
error-own-parent = タスクを自分自身の親にすることはできません
error-under-own-subtask = タスクを自分自身のサブタスクの下に置くことはできません
error-parent-has-subtasks = サブタスクを持つタスクをサブタスクにすることはできません
error-comment-empty = コメントを空にすることはできません
error-label-added-and-removed = 同じラベルを追加と削除の両方に指定することはできません
error-unrecognized-date = 日付を認識できません：'{ $input }'
error-unrecognized-time = 時刻を認識できません：'{ $input }'
error-ambiguous-comment = 接頭辞 '{ $prefix }' に複数のコメントが一致します
error-no-project = '{ $path }' は git リポジトリの中でも、初期化済みのプロジェクトの中でもありません
error-control-character-title = タスクのタイトルに制御文字は使えません（{ $char } が含まれています）
error-control-character-notes = タスクのメモには改行とタブ以外の制御文字は使えません（{ $char } が含まれています）
error-control-character-project-name = プロジェクト名に制御文字は使えません（{ $char } が含まれています）
error-control-character-label = ラベル名に制御文字は使えません（{ $char } が含まれています）
error-control-character-comment = コメントには改行とタブ以外の制御文字は使えません（{ $char } が含まれています）
error-control-character-author = コメントの作成者名に制御文字は使えません（{ $char } が含まれています）
error-control-character-device-name = デバイス名に制御文字は使えません（{ $char } が含まれています）
error-control-character-stage-name = ステージ名に制御文字は使えません（{ $char } が含まれています）
error-control-character-user-name = ユーザー名に制御文字は使えません（{ $char } が含まれています）
error-unauthorized = このデバイスには有効なセッションがありません。トークンがないか不明です（`nudo login` を実行してください）
error-session-revoked = このデバイスのセッションは取り消されました（`nudo login` を実行して再度ペアリングしてください）
error-invalid-code = このペアリングコードは無効です。誤っているか、期限切れか、使用済みの可能性があります
error-auth-disabled = このサーバーはセッションを必要としないため、ペアリングや一覧表示するデバイスがありません（サーバーで NUDO_TOKEN を設定してください）
error-too-many-attempts = このアドレスからの失敗が多すぎます。数分待ってからもう一度お試しください
error-payload-too-large = リクエストがサーバーの上限（1 MiB）を超えています
error-request-timeout = リクエストがサーバーに届くまでに時間がかかりすぎました。何も変更されていません。もう一度お試しください

cli-err-no-log-dir = nudod のログ用ディレクトリが見つかりません。HOME を設定してください
cli-err-create = { $path } を作成できません：{ $reason }
cli-err-open = { $path } を開けません：{ $reason }
cli-err-current-dir-gone = 現在のディレクトリはもう存在しません。別のディレクトリに移動するか --dir を使ってください
cli-err-current-dir = 現在のディレクトリを読み取れません：{ $reason }
cli-err-write-output = 出力を書き込めません：{ $reason }
cli-err-read-code = ログインコードを読み取れません：{ $reason }
cli-err-notes-create = メモのファイルを作成できません：{ $reason }
cli-err-notes-read = メモのファイル { $path } を読み取れません：{ $reason }
cli-err-themes-dir = テーマのフォルダ { $path } を読み取れません：{ $reason }
cli-err-skill-no-dir = スキルの書き込み先となるデータフォルダが見つかりません
cli-err-skill-write = スキルを { $path } に書き込めません：{ $reason }
cli-err-start-not-found = { $server } で nudod が動いておらず、起動もできません。nudo の隣にも PATH にも `{ $path }` が見つかりません
cli-err-start = { $path } を起動できません：{ $reason }
cli-err-not-answering = nudod は起動しましたが、{ $server } で応答しません。{ $log } を参照してください
cli-err-foreign-server = { $error }。別のプログラムが { $server } を使っている可能性があります
cli-err-stop-remote = { $server } の nudod はこのマシン上にありません。動いている場所で停止してください
cli-err-stop-container = { $message }。コンテナで動いている場合は `docker compose stop` で停止してください
cli-err-stop-timeout = { $server } の nudod が時間内に停止しませんでした
# 新しいものがないときの `nudo upgrade` と、`nudo upgrade --check`。`$current` は nudo のバージョンで、`X.Y.Z` の形です。
cli-upgrade-up-to-date = nudo v{ $current } は最新です
# 新しいリリースがあるときの `nudo upgrade --check` の最初の行。続いて実行されるコマンドが 1 行に 1 つ並びます。`$current` と `$latest` は `X.Y.Z`、`$channel` は `homebrew`、`crates`、`installer`、`unknown` のいずれかで、そのままにします。
cli-upgrade-check-available = nudo v{ $latest } が利用できます (現在は v{ $current }、{ $channel } でインストール)
# `nudo upgrade` が確認の前に表示する文。続いて実行されるコマンドが 1 行に 1 つ並びます。変数は `cli-upgrade-check-available` と同じです。
cli-upgrade-confirm = nudo を v{ $current } から v{ $latest } に更新します ({ $channel } でインストール)。次を実行します:
# コマンドの後の質問。どの言語でも受け付ける答えは `y` と `yes` なので、`[y/N]` はそのままにします。
cli-upgrade-prompt = 続けますか? [y/N]
# その質問への答えが「はい」ではなかった場合。
cli-upgrade-cancelled = 何も変更していません。
# `nudo upgrade` の最後: インストールされた nudo のバージョンと、いま動いている nudod のバージョン (どちらも `X.Y.Z`)。
cli-upgrade-done = nudo v{ $nudo } · nudod v{ $nudod } 実行中
# `nudo upgrade` の最後で、応答する nudod がインストールされたバージョンと違う場合。`nudo stop` はコマンドなのでそのままにします。
cli-upgrade-done-stale-server = nudo v{ $nudo } はインストール済みですが、動いている nudod は v{ $nudod } です。`nudo stop` で止め、任意のコマンドを実行して新しい方を起動してください
# `nudo upgrade` の最後で、nudod が動いていなかった場合。
cli-upgrade-done-not-running = nudo v{ $nudo } はインストール済みです。nudod は動いておらず、次のコマンドで新しい方が起動します
# `nudo upgrade` の最後で、自動起動がオフの場合。`nudo stop` はコマンドなのでそのままにします。
cli-upgrade-done-restart-yourself = nudo v{ $nudo } はインストール済みです。自動起動がオフのため古い nudod が動き続けています。`nudo stop` で止め、新しい方は自分で起動してください
# `nudo upgrade` の最後で、サーバーが別のマシンにある場合。`$server` はそのアドレスです。
cli-upgrade-done-remote = nudo v{ $nudo } はインストール済みです。{ $server } のサーバーはこのマシンにありません。更新が必要かどうかはリリースノートを確認してください。更新は動いている場所で行います
# GitHub が最新リリースを返さないときの `nudo upgrade` のエラー。
cli-err-upgrade-no-latest = nudo の最新リリースを確認できませんでした。ネットワーク接続を確認してください
# どのチャネルでもインストールされていないビルド (開発ビルド、手でダウンロードしたアーカイブ) での `nudo upgrade` のエラー。
cli-err-upgrade-unknown-channel = nudo は自分がどうインストールされたか (Homebrew、crates.io、インストーラースクリプトのいずれでもない) を知らないため、自分を更新できません
# 端末がないときの `nudo upgrade` の使い方のエラー。`nudo upgrade -y` はコマンドなのでそのままにします。
cli-err-upgrade-needs-yes = 確認できる端末がありません。確認なしで更新するには `nudo upgrade -y` を実行してください
# コマンドが失敗したときの `nudo upgrade` のエラー。`$command` はコマンドでそのままにし、`$code` はその終了コードです。
cli-err-upgrade-step-failed = `{ $command }` が終了コード { $code } で失敗しました。ほかは何も実行しておらず、nudod は元のままです
# `nudo upgrade` のエラー: `$command` を起動できませんでした。`$reason` はシステムの説明です。
cli-err-upgrade-spawn = `{ $command }` を実行できませんでした: { $reason }
# `nudo upgrade` のエラー: `$url` はインストーラーのアドレス、`$reason` は説明です。
cli-err-upgrade-download = { $url } をダウンロードできませんでした: { $reason }
# Windows での `nudo upgrade` のエラー: `$path` は nudo 自身のファイルで、新しいものを書き込むために名前を変える必要があります。
cli-err-upgrade-rename = 更新のために { $path } を退避できませんでした: { $reason }
cli-uninstall-dry-run = nudo uninstall は次を実行します:
cli-uninstall-confirm = nudo を削除し、次を実行します:
cli-uninstall-confirm-purge = --purge はタスク、設定、バックアップも削除します。先にコピーを残すには `nudo export > nudo.json` を実行してください。
cli-uninstall-prompt = アンインストールしますか? [y/N]
cli-uninstall-cancelled = 何も削除しませんでした。
cli-uninstall-kept = タスクと設定は次のフォルダーに残ります (`--purge` で削除されます):
cli-uninstall-left = そのまま残します。必要なら自分で削除してください:
cli-uninstall-done = nudo をアンインストールしました。
cli-uninstall-deferred = このコマンドの終了後に `{ $command }` が実行されます。先にほかの nudo を閉じてください。
cli-uninstall-remote = { $server } のサーバーはこのマシン上になく、触れていません。別のデバイスから `nudo device revoke` でこのデバイスを取り消してください。
cli-uninstall-container = サーバーはコンテナーで動いているため停止していません。`docker compose stop` で停止してください。
cli-uninstall-server-still-running = { $server } でまだサーバーが応答しています (ほかの nudo が起動した可能性があります)。自分で停止してください。
cli-uninstall-skill-elsewhere = nudo のスキルをほかのエージェントのフォルダーにリンクした場合は、そのリンクも削除してください。
cli-err-uninstall-needs-yes = ここでは質問に答えられません。確認なしでアンインストールするには `nudo uninstall -y` を実行してください
cli-err-uninstall-remove = { $path } を削除できませんでした: { $reason }
cli-err-uninstall-defer = `{ $command }` を予約できませんでした: { $reason }
cli-err-uninstall-step-failed = `{ $command }` が終了コード { $code } で失敗しました。ほかには何も削除していません
cli-error-label = エラー
cli-error-line = { $label }：{ $message }
cli-hint-label = ヒント
cli-hint-line = { $label }：{ $hint }
cli-err-unreachable = { $server } の nudod に接続できません：{ $reason }
cli-err-server-url = サーバー URL にはクエリもフラグメントも付けられません：{ $url }
cli-err-server-too-old = { $server } のサーバーはこのコマンドには古すぎます（API レベル { $have }、必要なのは { $need }）。nudod を更新してください
cli-err-no-valid-answer = { $server } の nudod から有効な応答がありません：{ $reason }
cli-err-gave-up = { $server } の nudod が { $seconds } 秒たっても復帰しませんでした：{ $reason }
cli-err-bad-response = nudod の応答が不正です：{ $reason }
cli-err-unexpected-response = nudod の応答が想定外です：{ $reason }
cli-err-answered = nudod の応答：{ $status }

## CLI: backup

cli-backup-disabled = バックアップは無効です。`nudo config set backup.enabled true` で有効にしてください。
cli-backup-folder = フォルダ
cli-backup-kept = 保持
cli-backup-latest = 最新
cli-backup-saved = { $path } を保存しました（{ $size }）
cli-backup-kept-value = { $count }（直近 { $keep } 件 + その後 { $days } 日間は 1 日 1 件）
cli-backup-last-error = 前回のエラー：{ $error }
cli-backup-index-rebuilt = 検索インデックスは、チェックに失敗したため { $when } に再構築されました
cli-backup-only-here-no-folders =
    これらのコピーはこのディスクにしかありません。別の場所にも保存するには、
    backup.dir を同期またはバックアップ済みのフォルダに向けてください：
cli-backup-only-here-folders = これらのコピーはこのディスクにしかありません。クラウドと同期済みのフォルダ：
cli-backup-use-one = いずれかを使うには：nudo config set backup.dir "<フォルダ>/nudo"
cli-hint-backup-enable = `nudo config set backup.enabled true` で有効にしてください
cli-size-bytes = { $size } B
cli-size-kb = { $size } KB
cli-size-mb = { $size } MB

## CLI: config

cli-config-empty = { $path } は空か、存在しません。使えるキー：
cli-config-not-set = （未設定）
cli-config-not-set-backup-dir = （未設定。nudod はデータベースの隣の backups/ を使います）
cli-config-from-env = { $value }（{ $env } から）
cli-config-default = { $value }（デフォルト）
cli-config-saved = { $key } を保存しました。
cli-config-restarted = 反映のため、ローカルの nudod を再起動しました。
cli-config-note-restart-yourself = 注：{ $key } は nudod が読み込みますが、自動起動はオフです。反映するにはローカルの nudod を自分で再起動してください。
cli-config-saved-not-applied = { $key } は設定ファイルに保存されましたが、ローカルの nudod には反映されていません。
cli-config-unknown-keys-ignored = { $keys }：未知のキーは無視されました（別のバージョンの nudo が書き込んだものですか？）
cli-config-note-remote = 注意：{ $key } は { $server } で動く nudod が読み取ります。そちらで設定してください。
cli-config-no-location = 設定ファイルの場所が見つかりません。HOME または NUDO_CONFIG を設定してください
cli-config-remote-is-a-list = リモートサーバーはリストです。`nudo login <url>` で追加し、ダッシュボードの設定タブで切り替えや削除ができます。ファイルを直接編集することもできます
cli-config-unknown-key =
    不明なキー '{ $key }'。使えるキー：
    { $keys }
cli-config-cannot-read = { $path } を読み取れません：{ $reason }
cli-config-invalid-file = { $path } が不正です：{ $reason }
cli-config-invalid-result = 結果が不正です：{ $reason }
cli-config-cannot-create = { $path } を作成できません：{ $reason }
cli-config-cannot-write = { $path } に書き込めません：{ $reason }
cli-config-tmp-left = { $message }；一時ファイル { $path } にトークンが含まれている可能性があり、削除できませんでした（{ $reason }）：手動で削除してください
cli-config-needs-bool = '{ $key }' は true か false にしてください。'{ $value }' は指定できません
cli-config-needs-one-of = '{ $key }' は { $values } のいずれかにしてください。'{ $value }' は指定できません
cli-config-needs-number = '{ $key }' には整数が必要です。'{ $value }' は指定できません

## CLI: watch

cli-hint-no-project-watch = `nudo init` でこのディレクトリをプロジェクトにするか、`nudo watch --all` を使ってください
watch-task-created = タスク { $id } を作成しました：{ $title }
watch-task-updated = タスク { $id } を更新しました：{ $title }
watch-task-deleted = タスク { $id } を削除しました
watch-project-updated = プロジェクト { $name } を更新しました
watch-project-deleted = プロジェクト { $id } を削除しました
watch-labels-changed = プロジェクト { $id } のラベルが変わりました
watch-comment = { $id } への { $author } のコメント：{ $body }
watch-resync = resync：イベントを取りこぼした可能性があります
watch-lost = 接続が切れました（{ $reason }）。再試行します
watch-since-unsupported = サーバーはカーソルからの再開に対応していません。最初からやり直すため、イベントを取りこぼした可能性があります
watch-err-connect = イベントを追跡できません：{ $reason }

## TUI: views and sections

tui-view-today = 今日
tui-view-upcoming = 今後
tui-view-all = すべて
tui-view-inbox = { inbox-name }

tui-section-overdue = 期限切れ
tui-section-today = 今日
tui-section-upcoming = 今後
tui-section-no-date = 日付なし
tui-section-completed = 完了
# Section header in the task list: tasks completed today.
tui-section-completed-today = 今日完了
# Section header in the task list: tasks completed yesterday.
tui-section-yesterday = 昨日完了
tui-section-tomorrow = 明日
tui-section-more = ほか { $count } 件

## TUI: list

tui-empty-list = ここには何もありません。a でタスクを追加できます。
tui-welcome-inbox = まだタスクはありません。プロジェクトは、git リポジトリやフォルダーのタスクをまとめます。git リポジトリ内で `nudo` を開くと自動で作成されます。フォルダーでは `nudo init` を実行してください。それまでは、a で受信箱にタスクを追加できます。
tui-welcome-inbox-follow = まだタスクはありません。プロジェクトは、git リポジトリやフォルダーのタスクをまとめます。git リポジトリ内のターミナルにフォーカスすると、そのプロジェクトがここに開きます。フォルダーでは `nudo init` を実行してください。それまでは、a で受信箱にタスクを追加できます。
tui-welcome-project = ここは { $name } のプロジェクトです。このリポジトリまたはフォルダーのタスクがここに入ります。a で最初のタスクを追加しましょう。
tui-empty-factory = ファクトリーには何もありません。
tui-empty-search = 検索に一致するタスクはありません。
tui-loading = 読み込み中…
tui-start-retry = r で再試行、q で終了します。
tui-start-quit = q で終了します。
tui-saving = 保存中… 他の変更は完了を待ちます。

tui-header-labels-button = ラベル
tui-header-factory-button = ファクトリー
tui-header-done = 完了：{ $what }
tui-done-recent = 今日/昨日
tui-done-all = すべて
tui-done-none = なし
tui-done-today = 今日
tui-done-shown = 表示する完了タスク：{ $what }
tui-factory-on = ファクトリービュー：ステージ別のタスク
tui-factory-off = 通常のビュー
tui-factory-hint = このプロジェクトにはまだファクトリーがありません。p › 4 ファクトリー で設定できます。
tui-factory-hint-all = ファクトリー表示はプロジェクトごとです。プロジェクトを開いて f を押してください。
tui-factory-layout-auto = 自動
tui-factory-layout-list = リスト
tui-factory-layout-kanban = カンバン
tui-factory-layout-set = ファクトリービュー：{ $what }

## TUI: connection and header

tui-live-connecting = 接続中
tui-live-unauthorized = 未認証
tui-live-forbidden = アクセス拒否
tui-live-blocked = ブロック中
# The session was revoked: the TUI stops trying.
tui-live-revoked = セッションが取り消されました：`nudo login` を実行してください
tui-live-unreachable = サーバーに接続不可
# Header: the server answered something that is not valid HTTP.
tui-live-transport = 有効な応答なし
# `$reason` is why the connection failed, as the HTTP client words it.
live-transport-reason = 有効な応答なし：{ $reason }
tui-live-offline-http = オフライン（HTTP { $code }）
tui-live-offline = オフライン
tui-server-local = ローカル
# Header: the server speaks an older API level than this client.
tui-server-older = サーバーが古い
# Header: the server speaks a newer API level than this client.
tui-server-newer = サーバーが新しい
tui-update-available = v{ $version }
tui-update-installed = v{ $version }
tui-update-installer = インストーラーをもう一度実行: { $url }
tui-update-installers = nudo と nudod のインストーラーをもう一度実行: { $url }
tui-project-git = git

## TUI: dates

tui-weekday-mon = 月
tui-weekday-tue = 火
tui-weekday-wed = 水
tui-weekday-thu = 木
tui-weekday-fri = 金
tui-weekday-sat = 土
tui-weekday-sun = 日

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

tui-today = 今日
tui-tomorrow = 明日
tui-yesterday = 昨日
tui-in-days = { $count } 日後
tui-days-ago = { $count } 日前

## TUI: task detail

tui-field-id = id
tui-field-project = 所属
tui-field-parent = 親タスク
tui-field-due = 期限
tui-field-created = 作成
tui-field-done = 完了
tui-field-remote = リモート
tui-field-depends-on = 依存
tui-field-blocks = ブロック
tui-field-stage = ステージ
tui-field-waiting = 待機中
tui-pill-blocked = 待機中
tui-link-state-open = オープン
tui-link-state-closed = クローズ
tui-link-state-merged = マージ済み
tui-link-state-deleted = 削除済み
tui-subtasks = サブタスク
tui-notes = メモ
tui-notes-empty = まだありません。n で書けます。
tui-comments = コメント
tui-comment-button = + コメント

## TUI: footer, prompts and notices

tui-confirm-delete-project = プロジェクト { $name } と{ $tasks }を削除しますか？ y/n
tui-project-tasks = そのタスク { $total } 件（{ $parts }）
tui-confirm-delete-task = タスク { $name } を削除しますか？ y/n
tui-confirm-delete-comment = コメント { $name } を削除しますか？ y/n
# What a question without buttons says once answered, or withdrawn.
tui-question-answered = 回答済み
tui-question-withdrawn = 取り下げ済み
tui-question-send = 送信
tui-confirm-delete-dependency = { $name } への依存を削除しますか？ y/n
tui-confirm-delete-dependent = { $name } のこのタスクへの依存を削除しますか？ y/n
tui-confirm-delete-task-subtasks = タスク { $name } と{ $subtasks }を削除しますか？ y/n
tui-task-subtasks = そのサブタスク { $total } 件（{ $parts }）
tui-count-open = 未完了 { $count }
tui-count-completed = 完了 { $count }

tui-prompt-add-subtask = 新しいサブタスク
tui-prompt-add = 新しいタスク
tui-prompt-add-hint = enter で追加、esc で取消
tui-prompt-add-dates-hint = enter で追加、tab で日付、esc で取消
tui-prompt-add-labels-hint = enter で追加、tab で日付とラベル、esc で取消
tui-prompt-add-row-hint = space で適用、enter で追加、esc で入力欄へ
tui-prompt-edit-hint = enter で保存、esc で取消
tui-prompt-edit-dates-hint = enter で保存、tab で日付、esc で取消
tui-prompt-edit-labels-hint = enter で保存、tab で日付とラベル、esc で取消
tui-prompt-edit-row-hint = space で適用、enter で保存、esc で入力欄へ
tui-add-date-today = 今日
tui-add-date-tomorrow = 明日
tui-add-date-plus2d = +2d
tui-add-date-monday = 月曜日
tui-add-more =
    { $count ->
        [0] その他…
       *[other] 他 { $count } 件…
    }
tui-prompt-title = タイトル
tui-prompt-due = 期限
tui-prompt-due-hint = 今日、金曜、+3d、2026-10-20。空にすると解除
tui-prompt-notes = メモ
tui-prompt-comment = コメント
# Prompt of the input of a reply to a comment (`R` on a highlighted one).
tui-prompt-reply = 返信
tui-prompt-edit-comment = コメントを編集
tui-prompt-notes-hint = enter で保存、alt+enter または ctrl+j で改行
tui-prompt-project-name = プロジェクト名

tui-elsewhere-created = { $name } に新しいタスクが { $count } 件あります
tui-elsewhere-changed = { $name } のタスク { $count } 件が変更されました

tui-undoable = { $message }。u で取り消し
tui-undone = 取り消しました：{ $what }
tui-copied = コピーしました
tui-link-gone = そのタスクはもうありません
tui-history-empty = 戻るリンクがありません
tui-no-links = ここにはリンクがありません
tui-link-copied-ssh = リンクをコピーしました：SSH 経由では nudo はお使いのマシンで開けません
tui-link-ask-runs = { $path } を開くと何かが実行される可能性があります。開きますか？ y/n
tui-link-ask-elsewhere = { $path } は別のマシンにあります。開きますか？ y/n
tui-link-file-gone = そのファイルはもうありません
tui-link-open-failed = リンクを開けませんでした：{ $error }
tui-settings-reload-failed = 設定を再読み込みできませんでした。以前の設定のままです：{ $error }
tui-undone-more = 取り消しました：{ $what }。u でさらに取り消し
tui-undo-done = 完了
tui-undo-delete = 削除
tui-undo-move = 移動
tui-undo-reparent = 親タスクの変更
tui-undo-due = 期限
tui-undo-labels = ラベル
tui-undo-many = { $count } 件の変更
tui-nothing-to-undo = 取り消す操作はありません

tui-task-done = 完了しました：{ $title }
tui-task-reopened = 未完了に戻しました：{ $title }
tui-task-added = 追加しました：{ $id }
tui-task-moved = { $project } に移動しました
tui-selection-count = { $count } 件のタスクを選択中 · m で移動 · del で削除 · esc で解除
tui-tasks-moved-many = { $count } 件のタスクを移動しました
tui-labels-title-many = { $count } 件のタスク
tui-labels-saved-many = { $count } 件のタスクのラベルを保存しました
tui-stage-open-set-many = { $count } 件をエージェントに渡しました（オープン）
tui-stage-needs-input-set-many = { $count } 件を返答待ちに戻しました。未回答の質問があります
tui-stage-open-cleared-many = { $count } 件をエージェントから戻しました
tui-stage-skipped-many = { $count } 件はそのままです
tui-task-nested = 「{ $parent }」のサブタスクにしました
tui-task-unnested = トップレベルのタスクにしました
tui-task-deleted = 削除しました
tui-confirm-delete-tasks = { $count } 件のタスクを削除しますか？ y/n
tui-confirm-delete-tasks-subtasks = { $count } 件のタスクと{ $subtasks }を削除しますか？ y/n
tui-tasks-subtasks = それらのサブタスク { $total } 件（{ $parts }）
tui-tasks-deleted-many = { $count } 件のタスクを削除しました
tui-project-renamed = { $name } に名前変更しました
tui-project-deleted = { $name } を削除しました
tui-delete-dropped = { $name } の削除は開始されませんでした。もう一度削除を押してください
tui-due-set = 期限 { $date }
tui-due-cleared = 期限を解除しました
tui-stage-open-set = エージェントに渡しました（オープン）
tui-stage-open-set-issue = エージェントに渡しました（オープン）。issue { $issue } はフォージでまだ open です
tui-stage-open-cleared = エージェントから戻しました
tui-stage-needs-input-set = 返答待ちに戻しました。未回答の質問があります
tui-notes-saved = メモを保存しました
tui-comment-added = コメントを追加しました
tui-comment-added-ready = コメントを追加しました。タスクは準備完了です。o でオープンに戻せます
tui-comment-added-open = 返信を送信しました。未回答の質問はなくなり、タスクはオープンに戻ります
tui-comment-edited = コメントを編集しました
tui-comment-deleted = コメントを削除しました
tui-dependency-added = 依存を追加しました
tui-dependency-removed = 依存を削除しました
tui-labels-saved = ラベルを保存しました
tui-label-removed = ラベル { $name } を外しました
tui-label-filter-set = ラベル { $labels } のタスクを表示中
tui-label-filter-cleared = ラベルの絞り込みを解除しました

tui-error-inbox-rename = 受信箱の名前は変更できません
tui-error-inbox-delete = 受信箱は削除できません
tui-error-no-move-target = 移動先がありません
tui-error-no-depend-target = 依存できる未完了のタスクがありません
tui-error-open-completed = 完了したタスクはエージェントに渡せません
tui-error-open-in-stage = ステージは「{ $stage }」です。ステージなし、返答待ち、オープン、準備完了のタスクだけ切り替えられます
tui-error-parent-unsupported = この nudod は親タスクの変更に対応していません。更新してください
tui-error-has-subtasks = このタスクにはサブタスクがあるため、サブタスクにはできません
tui-add-parent-gone = 追加先のタスクがなくなったため、サブタスクは破棄されました
tui-edit-row-gone = タスクが一覧から外れたため、編集は破棄されました
tui-error-title-empty = タイトルが空です
tui-error-completed-no-order = 完了したタスクに手動の並び順はありません
tui-error-order-in-project = 並び順はプロジェクト内で設定します。先にプロジェクトを開いてください
tui-error-order-by-due = 「期限切れ」と「今後」は期限順に並びます
tui-error-order-by-stage = ステージ内のタスクはステージに入った順に並びます
tui-error-order-in-search = 検索結果は関連度順です。先に検索をクリアしてください
tui-error-task-not-found = タスクが見つかりません
tui-error-comment-not-found = コメントが見つかりません
tui-error-add-failed = 「{ $title }」を追加できませんでした：{ $error }
tui-error-unsent-text = 保存されていません：「{ $text }」
tui-error-unsent = 保存に失敗した後の操作は保存されていません
tui-error-worker = バックグラウンド処理が停止しました。nudo を再起動してください
# Printed after leaving with a second ctrl+c while a save had not ended.
tui-write-unknown = 保存の途中で終了しました。サーバーに届いたかどうかは不明です。
tui-write-no-answer = 保存の応答がありませんでした。サーバーに届いたかどうかは不明です。
tui-error-terminal = ターミナル画面を起動できません：{ $error }
tui-background-panic = nudo のバックグラウンドスレッドが失敗しました：{ $message }
tui-error-editor-exited = { $program } がステータス { $status } で終了しました。何も保存されていません
tui-error-editor-run = { $program } を実行できません：{ $error }
tui-confirm-upgrade = nudo と nudod を今すぐ更新しますか？ y/n
tui-confirm-upgrade-drafts =
    nudo と nudod を今すぐ更新しますか？{ $count ->
       *[other] 未保存の下書き { $count } 件は失われます
    }。y/n
tui-confirm-relaunch = 今すぐ nudo を再起動しますか？ y/n
tui-confirm-relaunch-drafts =
    今すぐ nudo を再起動しますか？{ $count ->
       *[other] 未保存の下書き { $count } 件は失われます
    }。y/n
tui-upgrade-press-key = 更新に失敗しました。任意のキーを押すと nudo に戻ります。
tui-error-upgrade-exited = 更新はステータス { $status } で終了しました
tui-error-upgrade-run = { $program } を実行できません：{ $error }
tui-error-upgrade-exe = 更新する nudo のプログラムが見つかりません
tui-error-relaunch = nudo は更新されましたが、{ $program } を再起動できませんでした：{ $error }

tui-editing-notes =
    「{ $title }」のメモを { $editor } で編集中です。
    ファイルを保存して閉じると nudo に戻ります。

tui-editing-comment =
    「{ $title }」のコメントを { $editor } で編集中です。
    ファイルを保存して閉じると nudo に戻ります。

## TUI: pickers and help

tui-picker-no-match = 一致なし
tui-picker-move-title = 「{ $title }」を移動
tui-picker-move-hint = enter で移動 · esc で取消
tui-picker-move-many-title = { $count } 件のタスクを移動
tui-picker-theme-title = テーマ
tui-picker-theme-hint = enter で設定 · esc で戻す
tui-picker-theme-note = ◐ ダーク · ◑ ライト · 印なし：ターミナルに従う
tui-picker-factory-layout-title = ファクトリーのレイアウト
tui-picker-factory-layout-hint = enter で適用 · esc で閉じる
tui-picker-factory-layout-note = 自動：3 列が収まるときはカンバン
# Rows of the move picker: `$title` is a task to move under, `$name` a project.
tui-picker-no-parent = 親タスクなし
tui-picker-parent = 配下：{ $title }
tui-picker-project = プロジェクト：{ $name }
tui-picker-depend-title = 「{ $title }」の依存先
tui-picker-depend-hint = enter で追加 · esc で取消
tui-labels-heading = ラベルを付ける
tui-labels-hint = space で選択 · enter で保存 · esc で取消
tui-labels-hint-typed = ↓ で選択 · enter で保存 · esc で取消
tui-labels-draft-hint = space で選択 · enter で確定 · esc で取消
tui-labels-draft-hint-typed = ↓ で選択 · enter で確定 · esc で取消
tui-labels-create = 「{ $name }」を作成
tui-labels-none = このプロジェクトにはまだラベルがありません：入力して作成
tui-label-filter-title = ラベルで絞り込む
tui-label-filter-hint = space で選択 · enter で絞り込み · esc でキャンセル
tui-label-filter-hint-typed = ↓ で選択 · enter で絞り込み · esc でキャンセル
tui-label-filter-none = 絞り込めるラベルがありません

# The `esc` at the right of a popup's heading.
tui-popup-esc = esc
# Heading of the help popup.
tui-help-heading = キー
tui-help-group-navigation = 移動
tui-help-group-views = ビュー
tui-help-group-tasks = タスク
tui-help-group-notes = メモとコメント
tui-help-group-labels = ラベルと検索
tui-help-group-screen = 画面
tui-help-group-general = 全般
# Keys at the foot of the help popup when everything fits.
tui-help-hint = esc で閉じる
# Keys at the foot of the help popup when it scrolls.
tui-help-hint-scroll = ↑↓ でスクロール · esc で閉じる
# Heading of the release notes popup after an update. $version is the version, such as 0.3.0.
tui-news-heading = v{ $version } の新機能
# Heading of the release notes popup when it tells about several versions, each under its own number.
tui-news-heading-many = 新機能
# Keys at the foot of the release notes popup when everything fits.
tui-news-hint = enter OK
# Keys at the foot of the release notes popup when it scrolls.
tui-news-hint-scroll = ↑↓ でスクロール · enter OK
# Release notes popup, opened with `w`, when no version has notes yet.
tui-news-empty = 表示できる内容はまだありません。
# Release notes of 0.3.0, shown in the news popup: a title and a line or two for each change.
news-0-3-0-1-title = `nudo upgrade` で nudo を更新
news-0-3-0-1-body = nudo と nudod を、インストールに使ったチャネル（Homebrew、cargo、インストーラー）で更新し、ローカルサーバーを再起動します。バージョンのダイアログ（`v`）の `u` なら TUI から実行でき、同じ場所で再起動します。
news-0-3-0-2-title = 開いている nudo が更新に気づく
news-0-3-0-2-body = 開いている TUI の下でバイナリが更新されると、ヘッダーに ↻ と新しいバージョンが表示されます。バージョンのダイアログ（`v`）で `r` を押すと再起動します。
news-0-3-0-3-title = ステージの色が増え、ファクトリーがすっきり
news-0-3-0-3-body = ステージの色の選択に固定色が 18 色加わり、ファクトリービューではタスクのないステージが非表示になります。
news-0-3-1-1-title = 既定のテーマが nudo の色に
news-0-3-1-1-body = アクセントはロゴのライムグリーン、メモのリンクはロゴのシアンです。`nudo config set tui.background theme` で、TUI をロゴの暗い背景の上に描くこともできます。
news-0-4-0-1-title = ファクトリーのステージがマウスと `e` に対応
news-0-4-0-1-body = ダッシュボードのファクトリタブで、ステージをクリックすると選択され、`e`（またはダブルクリック）で名前を変更できます。`open` は常に先頭です。ラベルの名前も `e` で変更できます。
news-0-4-0-2-title = ファクトリーはプロジェクトのもの
news-0-4-0-2-body = ファクトリービューとヘッダーのボタンは、プロジェクトの中でだけ表示されます。ステージはあるのにファクトリーがないプロジェクトで、ステージのないタスクを `o` でエージェントに渡すと、ファクトリーの設定を勧められます。
news-0-4-0-3-title = `-` で期限を 1 日早める
news-0-4-0-3-body = `-` は期限を 1 日早めます。`+` の逆で、タスクが期限切れになっても早めます。戻る操作は `-` から `'` に変わりました。
news-0-4-1-1-title = `nudo uninstall` で nudo を削除
news-0-4-1-1-body = `nudo uninstall` はローカルサーバーを停止し、nudo と nudod をインストールしたときと同じ方法で削除します。`--purge` を付けない限りタスクは残ります。`--dry-run` で何をするかを確認できます。
news-0-4-2-1-title = サイドパネルがプロジェクトを作成
news-0-4-2-1-body = サイドパネル（Herdr モッドのパネル、`nudo --follow`）は、まだプロジェクトがない git リポジトリのプロジェクトを作成して開くようになりました。ここでの通常の `nudo` と同じ動作です。
news-0-4-2-2-title = プロジェクト外での穏やかな起動
news-0-4-2-2-body = プロジェクトの外では、nudo は受信箱で起動します（`nudo -a` は引き続きすべてを開きます）。タスクのない新しいユーザーには、受信箱と空のプロジェクトでウェルカムが表示され、プロジェクトがないときはサイドバーに「プロジェクトなし」と表示されます。
news-0-4-3-1-title = CLI がテーマの色に
news-0-4-3-1-body = `nudo ls`、`search`、`standup`、`show` などの一覧が TUI のテーマの色で表示され、表、記号、Markdown のメモも使われます。書き込みは ✓ で確認できます。パイプ、`NO_COLOR`、`--json` では出力は変わりません。`nudo config` はトークンを表示しなくなりました。
news-0-4-3-2-title = 複数のタスクをまとめて選択
news-0-4-3-2-body = `shift+↑` と `shift+↓`（または修飾キーを押しながらのクリック）でタスクの範囲を選択できます。`m` でまとめて移動し、`del` で一度の確認と一度の取り消しでまとめて削除します。
news-0-4-3-3-title = 新しいフォルダーにプロジェクトを
news-0-4-3-3-body = どのプロジェクトにも属さないフォルダーで `nudo` を開くと、`nudo init` と同じようにそこにプロジェクトを作成するか尋ねます。
news-0-4-3-4-title = `nudo watch` は中断したところから再開
news-0-4-3-4-body = `nudo watch --json --since <cursor>` は最後に表示したイベントの後から、何も失わずに続けます。
news-0-5-0-1-title = プロジェクトをほかの人と共有
news-0-5-0-1-body = 自分のサーバーで、`nudo user invite ana` で人を招待し、`nudo project share ana` でプロジェクトを共有できます。相手は `nudo project accept` か、TUI の `I` で承諾します。各ユーザーに見えるのは自分のプロジェクトと共有されたものだけです。
news-0-5-0-2-title = ファクトリーをカンバンで
news-0-5-0-2-body = 幅の広いターミナルでは、ファクトリー表示がステージごとに 1 列を描くようになりました。`F` で自動、リスト、カンバンから選べます。
news-0-5-0-3-title = サブタスクを何階層でも
news-0-5-0-3-body = サブタスクにも、さらにサブタスクを何階層でも追加できます。TUI は一度に 3 階層を表示し、その下の未完了タスクを `+3` のように数えます。
news-0-5-0-4-title = どのプロジェクトも名前で
news-0-5-0-4-body = `nudo add --project <名前>` と `nudo ls -p <名前>` は、どのフォルダーからでもプロジェクトを操作できます。
news-0-5-0-5-title = データベースの形式が変わります
news-0-5-0-5-body = `nudod` は初回起動時にデータベースを変換し、以前のバージョンでは開けなくなります。停止時にバックアップを残すので、更新の前に停止してください。

tui-versions-heading = バージョン
tui-versions-hint = esc 閉じる
tui-versions-hint-scroll = ↑↓ スクロール · esc 閉じる
tui-versions-hint-copy = u 更新 · y コピー · esc 閉じる
tui-versions-hint-copy-scroll = ↑↓ スクロール · u 更新 · y コピー · esc 閉じる
tui-versions-hint-relaunch = r 再起動 · esc 閉じる
tui-versions-hint-relaunch-scroll = ↑↓ スクロール · r 再起動 · esc 閉じる
tui-versions-installed = nudo v{ $version } はすでにディスクにインストールされています。実行中のものはまだ古いバージョンです。再起動して新しいバージョンを使ってください。
tui-versions-command = 更新するには次を実行します:
tui-versions-not-connected = 未接続
tui-versions-copied = 更新コマンドをコピーしました
tui-versions-copied-part = 選択範囲をコピーしました
tui-versions-differs = サーバーとこの nudo はバージョンが異なりますが、同じ API レベルなので一緒に動作します。
tui-versions-older-local = このマシンのサーバーはこの nudo より古く、古い API レベルです。下のコマンドで更新してください。
tui-versions-older-local-restart = このマシンのサーバーの API レベル（{ $server }）は、この nudo（{ $nudo }）より古いです。`nudo stop` で停止し、何かコマンドを実行してインストール済みのサーバーを起動してください。それでも古い場合は、ここにインストールされている nudod を更新してください。
tui-versions-older-remote = サーバーは別のマシンで動いており、この nudo より古い API レベルです。サーバーが動く場所で更新します。nudo からはできません。
tui-versions-newer = サーバーはこの nudo より新しい API レベルです。下のコマンドで nudo を更新してください。
tui-versions-newer-unreleased = サーバーの API レベル（{ $server }）はこの nudo（{ $nudo }）より新しいですが、これより新しい nudo のリリースは確認されていません。サーバーは未リリースのビルドかもしれません。この nudo はそのまま使えます。次のリリースが出たら更新してください。
tui-versions-newer-no-command = サーバーの API レベル（{ $server }）はこの nudo（{ $nudo }）より新しいです。
tui-versions-unknown = サーバーに接続していないため、そのバージョンは不明です。

## TUI: key hints in the footer

tui-hint-navigate = 移動
tui-hint-close = 閉じる
tui-hint-clear = 解除
tui-hint-done = 完了
tui-hint-undone = 戻す
tui-hint-open = 渡す
tui-hint-take-back = 戻す
tui-hint-fold = 折りたたむ
tui-hint-unfold = 展開
tui-hint-add = 追加
tui-hint-edit = 編集
tui-hint-rename = 名前変更
tui-hint-due = 期限
tui-hint-notes = メモ
tui-hint-comment = コメント
tui-hint-delete = 削除
tui-hint-completed = 完了済み
tui-hint-search = 検索
# Footer hint on `s` with the focus on the sidebar: search the projects. Also the faint word in the field while it is empty.
tui-hint-search-projects = プロジェクトを検索
tui-search-hint = enter で保持 · esc で消去 · ↑↓ で結果を移動
# Footer hints while the sidebar's search is typed: `enter` opens the project highlighted, `esc` closes the search, the arrows choose. Items are split on " · ", and each into its key and what it does on its first space.
tui-sidebar-search-hint = enter で開く · esc で閉じる · ↑↓ で選択
tui-sidebar-no-projects = プロジェクトなし
tui-hint-help = ヘルプ
tui-hint-reply = 返信
tui-hint-reorder = 並べ替え

## TUI: help popup

tui-help-move = タスクとパネルの間を移動
tui-help-top-bottom = 先頭 / 末尾
tui-help-next-view = 次 / 前のビュー
tui-help-views = { tui-view-today }、{ tui-view-upcoming }、{ tui-view-all }、{ tui-view-inbox }
tui-help-home = 開始プロジェクト
tui-help-close = タスクを閉じる、検索を解除
tui-help-links = 次 / 前のリンク、enter でたどる
tui-help-go-back = リンクをたどる前に戻る
tui-help-done = 完了 / 未完了
tui-help-open = エージェントに渡す / 戻す
tui-help-fold = サブタスク・セクションを折りたたむ（⏵ ⏷ ⏶）
tui-help-add = タスク追加（タイトル @金曜：期限）
tui-help-edit = タイトル編集（詳細：コメント、サイドバー：名前）
tui-help-due = 期限：今日、金曜、+3d…
tui-help-due-today = 今日を期限にする
tui-help-postpone = 1 日延期
tui-help-bring-forward = 1 日前倒し
tui-help-notes = クイックメモ（複数行：$EDITOR）
tui-help-notes-editor = $EDITOR でメモを書く
tui-help-comment = コメントを追加
tui-help-reply = コメントに返信
tui-help-move-task = タスクかプロジェクトへ移動
tui-help-select-range = タスクの範囲を選択
tui-help-depend = 他のタスクに依存
tui-help-labels = ラベルを追加・削除（開いたタスク：l も）
tui-help-label-filter = ラベルで絞り込む（esc で解除）
tui-help-delete = 削除（サイドバー：プロジェクト）
tui-help-reorder = タスクを下へ / 上へ
tui-help-undo = 直前の変更を取り消す
tui-help-cycle-done = 完了済み：今日/昨日、すべて、なし…
tui-help-factory = ファクトリービュー：ステージ別にタスクをグループ化
tui-help-factory-layout = ファクトリーのレイアウト：自動、リスト、カンバン
tui-help-search = 検索（サイドバー：プロジェクト、esc で解除）
tui-help-help = ヘルプ
# Help popup: `w` shows what changed in the latest version.
tui-help-news = 新機能
tui-help-versions = バージョンと更新方法
tui-help-invitations = プロジェクトへの招待
tui-help-sidebar = サイドバーの表示 / 非表示
tui-help-maximize = パネルを全画面表示 / 戻す
tui-help-ids = タスク ID の表示 / 非表示
tui-help-quit = 終了

theme-embedded = 組み込みテーマ `{ $name }`
theme-error-name = `{ $name }` はテーマ名として使えません。英数字、`-`、`_` を使ってください
theme-error-not-found = `{ $name }` というテーマはありません。そのファイルは存在せず、組み込みテーマは { $embedded } です
theme-error-not-found-no-dir = `{ $name }` というテーマはありません。組み込みテーマは { $embedded } です
theme-error-extends-missing = `{ $name }` を拡張していますが、これはテーマフォルダーのテーマでも組み込みテーマでもありません
theme-error-read = 読み込めません：{ $error }
theme-error-invalid = テーマが正しくありません：{ $detail }
theme-error-cycle = テーマが互いに拡張し合って循環しています：{ $chain }
theme-hint-env = TUI を起動するには、`NUDO_TUI_THEME` を解除するか別のテーマを指定してください。
theme-hint-file = TUI を起動するには、`nudo config unset tui.theme` を実行するか、`tui.theme` に別のテーマを指定してください。
theme-hint-default = TUI を起動するには、そのファイルを修正するか削除してください。
theme-detail-missing-key = キー `{ $key }` がありません
theme-detail-missing-table = テーブル `{ $key }` がありません
theme-detail-colour = `{ $key }` はパレット名ではなく色にしてください
theme-detail-amount = `{ $key }` は 0 から 1 の間にしてください
theme-detail-fallback = `{ $key }` には `fallback` か `fallback_256` が必要です
theme-detail-task-link = `{ $key }` には `fg`、または `bold`・`italic`・`underlined` のいずれかが必要です
theme-error-no-file = ファイルが存在しません
cli-theme-embedded = { $name }（組み込み）
cli-theme-user = { $name }（{ $path }）
cli-theme-replaces = { $name }（{ $path }、組み込みのテーマを置き換え）
cli-theme-valid = { $path }：テーマは有効です
cli-theme-show-background = { $name }：背景 { $color }（{ $mode }）
cli-theme-mode-dark = ダーク
cli-theme-mode-light = ライト
cli-theme-show-none = { $name }：独自の背景なし

## Task stages

stage-open = オープン
stage-planning = 計画中
stage-ready = 準備完了
stage-in-progress = 作業中
stage-on-review = レビュー中
stage-needs-input = 返答待ち
stage-unknown = 不明

tui-help-dashboard = ダッシュボード（⚙）
tui-dashboard-tab-labels = ラベル
tui-dashboard-tab-stats = 統計
tui-dashboard-tab-factory = ファクトリ
tui-dashboard-tab-settings = 設定
tui-dashboard-hint-tabs = タブ
tui-dashboard-hint-close = 閉じる

# Drafts of the notes and comment inputs.
tui-draft-kept = 下書きを保存しました。開き直すと続きから書けます
tui-draft-restored = 下書きを復元しました
tui-error-draft-kept = { $error }。テキストは下書きとして保存されています
tui-notes-changed = 編集中にメモが変更されました。テキストは下書きとして保存されています。開き直すと現在のメモに続けて編集できます
tui-dashboard-hint-move = 移動
tui-dashboard-hint-change = 変更
tui-dashboard-hint-remove = 削除
tui-settings-scope = この設定はすべてのプロジェクトに適用されます。
tui-settings-theme = テーマ
tui-settings-density = 密度
tui-settings-icons = アイコン
tui-settings-icons-auto = 自動（{ $value }）
tui-settings-key-hints = キーのヒント
tui-settings-top-margin = 上部の余白
tui-settings-top-margin-auto = 自動（{ $value }）
tui-settings-density-compact = コンパクト
tui-settings-density-comfortable = ゆったり
tui-settings-on = オン
tui-settings-off = オフ
tui-settings-fixed-by-env = { $var } で固定
tui-settings-fixed-status = { $var } が環境に設定されているため、設定ファイルより優先されます。
tui-settings-no-config = 設定ファイルのパスがないため、ここでは何も変更できません。
tui-settings-help-theme = TUI の色。
tui-settings-help-density = リストの行間の広さ。
tui-settings-help-icons = Nerd Font のアイコン。下に四角が見える場合は、Nerd Font をインストールしてターミナルで選ぶか、アイコンをオフにしてください。自動では、Terminal.app のフォントが Nerd Font でない場合にオフになります。
tui-settings-help-key-hints = タスク一覧のキーを下部に表示します。オフでもその行はパネルに回り、? でヘルプを開けます。ダッシュボード、検索、ポップアップのヒントは表示されたままです。
tui-settings-help-top-margin = 上に空の行を 1 行残し、ヘッダーがターミナルのタブバーに接しないようにします。自動では Warp でオンになります。
tui-settings-icons-sample = サンプル：

tui-preview-task-normal = 通常のタスク
tui-preview-task-selected = 選択中のタスク
tui-preview-task-done = 完了したタスク
tui-preview-task-overdue = 期限切れのタスク
tui-preview-task-today = 今日が期限のタスク
tui-preview-task-label = 進行中のタスク
tui-preview-label = デザイン
tui-preview-markdown-text = **太字**、*斜体*、`コード`
tui-preview-markdown-item = リストの項目
tui-preview-markdown-quote = 引用
tui-preview-comment = 選択中のタスクのコメント
tui-preview-band = ポップアップの帯
tui-preview-pill = ピル

tui-stats-card-today = 今日
tui-stats-card-open = 未完了
tui-stats-card-week = 今週
tui-stats-card-month = 今月
tui-stats-card-active-days = 活動日
tui-stats-card-streak = 連続日数
tui-stats-overdue = 期限切れ { $count }
tui-stats-loading = 読み込み中…
tui-stats-unsupported = サーバーに統計がありません。nudod を更新してください
tui-stats-empty = 完了したタスクはまだありません
tui-prompt-server-url = サーバー URL
tui-prompt-server-url-hint = nudo サーバーのアドレス
tui-settings-server = サーバー
tui-settings-server-local = ローカル
tui-settings-server-no-remote = 保存されたリモートサーバーがありません：enter で入力します。
tui-settings-help-server = nudo のタスクの場所：ローカル（nudo が必要なときに起動するこのマシンの nudod）またはリモートサーバー。← → でローカルと各リモートサーバーを順に切り替えます。enter で追加（保存前に確認）、d で選んだものをこの端末から削除します。nudo は次の起動から使います。
tui-settings-server-saved = サーバーを保存しました。nudo を再起動すると反映されます。
tui-settings-server-not-nudo = { $url } は応答しますが、nudo サーバーではありません。
tui-settings-server-needs-pairing = このサーバーはペアリングを求めています：nudo login { $url } <コード>
tui-settings-server-remove-question = リモートサーバー { $url } とそのトークンをこの端末から削除しますか？
tui-settings-server-removed = { $url } をこの端末から削除しました。サーバー側ではペアリングされたままです。
tui-settings-server-local-not-removable = ローカルは削除できません。
tui-settings-server-not-in-use = 使用中ではありません
tui-settings-server-not-paired = 未ペアリング
tui-settings-server-added-unpaired = { $url } を追加しましたが、ペアリングが必要です：nudo login { $url } <コード>

# The Stats tab's bars of completed tasks.
tui-stats-chart-weeks = 週ごと
tui-stats-chart-months = 月ごと
tui-prompt-backup-dir = バックアップフォルダ
tui-prompt-backup-dir-hint = 絶対パス。空欄で既定値
tui-settings-backup-dir = バックアップフォルダ
tui-settings-help-backup-dir = nudod がスナップショットを保存するフォルダです。空欄にするとデータベースの隣の backups/ に戻ります。保存前にフォルダを確認し、ローカルの nudod を再起動して反映します。Enter で入力します。
tui-settings-backup-dir-default = データベースの隣の backups/
tui-settings-backup-dir-not-utf8 = { $dir } は有効な UTF-8 ではありません。
tui-settings-backup-dir-relative = { $dir } は絶対パスではありません。
tui-settings-backup-dir-create = { $dir } を作成できません：{ $error }
tui-settings-backup-dir-write = { $dir } に書き込めません：{ $error }

# Dashboard settings: language
tui-settings-language = 言語
tui-settings-language-auto = 自動
tui-settings-help-language = nudo の表示言語です。すぐに反映されます。自動ではロケール（LC_ALL、LC_MESSAGES、LANG）に従います。

# Dashboard settings: comment author and nudod autostart
tui-prompt-author = コメントの作者
tui-prompt-author-hint = コメントの作者名。空欄でシステムユーザー名
tui-settings-author = コメントの作者
tui-settings-help-author = コメントに付く名前で、すぐに反映されます。空欄にするとシステムユーザーの名前に戻ります。Enter で入力します。
tui-settings-autostart = nudod の起動
tui-settings-help-autostart = 必要なときに nudo がローカルの nudod を起動するかどうか。次に nudo を開くときから有効で、オフにしても動作中の nudod は止まりません（nudo stop）。リモートサーバーでは何もしません。

# Dashboard settings: the backup settings
tui-settings-backup-enabled = 自動バックアップ
tui-settings-backup-keep = 保持するバックアップ数
tui-settings-backup-days = 日次バックアップの日数
tui-settings-backup-delay = バックアップまでの待ち時間（秒）
tui-prompt-backup-keep = 保持するバックアップ数
tui-prompt-backup-days = 日次バックアップの日数
tui-prompt-backup-delay = バックアップまでの秒数
tui-prompt-backup-number-hint = 整数。空欄で既定値
tui-settings-help-backup-enabled = nudod が自動バックアップを取るかどうか。変更を反映するため、ローカルの nudod を再起動します。Enter で切り替えます。
tui-settings-help-backup-keep = 保持する最近のバックアップの数（既定は 10）。0 は 1 として扱います。Enter で入力します。
tui-settings-help-backup-days = この日数だけ、1 日に 1 つのバックアップも保持します（既定は 30）。0 なら日次バックアップを保持しません。Enter で入力します。
tui-settings-help-backup-delay = 変更がない状態が続いてからバックアップを取るまでの秒数（既定は 300）。0 なら変更のたびにバックアップを取ります。Enter で入力します。
tui-settings-backup-off-note = バックアップはオフ
tui-settings-background = 背景
tui-settings-background-terminal = ターミナルの背景
tui-settings-background-theme = テーマの背景
tui-settings-help-background = TUI を描く背景。ターミナルの背景（透明度、ぼかし、画像はそのまま）か、テーマ自身の背景。
tui-settings-background-no-truecolor-note = ターミナルの背景：24 ビットカラーなし
tui-settings-background-no-own-note = ターミナルの背景：テーマに背景なし
tui-settings-backup-saved = バックアップの設定を保存しました。nudod の起動時に反映されます。
tui-settings-backup-restarted = バックアップの設定を保存しました。ローカルの nudod を再起動しました。
tui-settings-backup-restart-yourself = バックアップの設定を保存しました。自動起動がオフです。ローカルの nudod を自分で再起動してください。
tui-settings-backup-not-applied = バックアップの設定は設定ファイルに保存しましたが、ローカルの nudod は読み込んでいません。

cli-invalid-stage-id = ステージ ID '{ $id }' は無効です：小文字、数字、ハイフンを使ってください（32文字まで）
cli-invalid-stage-tone = ステージのトーン '{ $tone }' は無効です：端末の色（red、bright-blue など）、混合トーン（orange、lime、teal、azure、violet、pink）か accent、success、warning、danger を使ってください
cli-hint-no-project-stage = `nudo init` でこのディレクトリをプロジェクトにするか、`--project` を使ってください
cli-stage-col-id = ID
cli-stage-col-name = 名前
cli-stage-col-color = 暗
cli-stage-col-light = 明
cli-stage-blink = 点滅
cli-stage-init-already = このプロジェクトには open と needs-input 以外のステージがすでにあります。何も書き込んでいません
cli-stage-exists = プロジェクトにはすでにステージ '{ $id }' があります
cli-stage-edit-nothing = 変更する内容がありません：--name、--color、--color-light、--blink（または --no- 形式）を指定してください
cli-stage-mv-itself = ステージを自分自身の隣に置くことはできません（'{ $id }'）
cli-stage-open-first = ステージ 'open' は常に先頭です
cli-hint-stage-not-in-project = プロジェクトのステージは `nudo stage ls` で確認できます。ファクトリーは `nudo stage init` または `nudo stage add <id>` で設定します
cli-hint-stage-in-use = タスクの移動先を `--to <ステージ>` で指定するか、`--to none` でステージなしにしてください
error-stage-not-in-project = '{ $stage }' はこのプロジェクトのステージではありません（ステージ：{ $valid }）
error-stage-in-use = ステージ '{ $stage }' にはまだ { $tasks } 件のタスクがあります
error-notes-changed = タスク { $task } のメモは読み込んだ後に変更されました
cli-hint-notes-changed = `nudo show <タスク> --json` で `notes_md` と `notes_hash` を読み直し、新しいメモに対して編集をやり直してください
error-mandatory-stage = ステージ '{ $stage }' は必須です：すべてのプロジェクトにあります
error-invalid-stage-id = ステージ ID が無効です：'{ $id }'
error-too-many-stages = プロジェクトのステージは最大 { $max } 個です

## TUI：ダッシュボードの Factory タブ

tui-factory-none = このプロジェクトにはまだファクトリーがありません。
tui-factory-about = ファクトリーはタスクをステージごとにエージェントへ渡します。タスクは計画、作業、レビューの進行に合わせて次のステージへ進みます。どのプロジェクトにもオープンと返答待ちがあり、テンプレートが残りを追加します。
tui-factory-apply = このテンプレートを適用
tui-factory-other-flows = a、del、j/k で作れるほかのフロー：
tui-factory-flow-short = Open › Planning › In progress › On review
tui-factory-flow-long = Open › Planning › In progress › Agent review › Pull request
tui-factory-unsupported = サーバーはステージを設定できません。nudod を更新してください
tui-factory-mandatory = 「{ $name }」は必須です。どのプロジェクトにもあります
tui-confirm-delete-stage = ステージ { $name } を削除しますか？ y/n
tui-confirm-delete-label = ラベル { $name } を削除しますか？ すべてのタスクから外れます（未完了 { $count } 件）。y/n
tui-prompt-label-name = ラベル名
tui-labels-tab-loading = ラベルを読み込み中…
tui-labels-tab-none = このプロジェクトにはラベルがありません。タスクに付けると作成されます
tui-label-updated = ラベル { $name } を更新しました
tui-label-deleted = ラベル { $name } を削除しました
# Asked on `i` in the Factory tab of a project with stages of its own; `$name` is the project.
tui-confirm-reset-stages = { $name } のステージをテンプレートのものに置き換えますか？なくなるステージのタスクはステージなしになります。y/n
# Asked after `o` hands a task to a project with no factory; `$name` is the project.
tui-confirm-set-up-factory = { $name } のファクトリは準備できていません。どのエージェントもこのタスクを引き受けません。今すぐ設定しますか？y/n
tui-factory-template-already = ステージはすでにテンプレートどおりです
tui-picker-no-stage = ステージなし
tui-picker-stage-title = 「{ $name }」のタスクの移動先
tui-picker-stage-hint = enter で移動して削除 · esc で取消
tui-prompt-stage-name = ステージ名
tui-prompt-stage-name-hint = 空にすると id を使います
tui-prompt-new-stage = 新しいステージ
tui-prompt-new-stage-hint = id：小文字、数字、ハイフン
tui-dashboard-hint-rename = 名前変更
tui-dashboard-hint-animate = アニメーション
tui-dashboard-hint-color = 色
# Heading of the popup that chooses the colour of a stage.
tui-color-heading = ステージの色
tui-color-heading-label = ラベルの色
# Foot of the colour popup while the keys are on the swatches: items split on " · ", key and what it does on the first space, so keep both.
tui-color-hint-swatches = ←↑↓→ で選択 · tab で hex · enter で保存 · esc で取消
# Foot of the colour popup while the keys are in the hex field.
tui-color-hint-field = tab で色見本 · enter で保存 · esc で取消
# The hex field of the colour popup holds something that is not a colour.
tui-color-invalid = 色ではありません：5fffff のような 16 進 6 桁
tui-dashboard-hint-add = 追加
tui-dashboard-hint-reorder = 並べ替え
tui-dashboard-hint-delete = 削除
tui-dashboard-hint-template = テンプレート

tui-invitations-heading = 招待
tui-invitations-hint = a 承諾 · d 辞退
tui-invitations-keys = これらのキーを持つあなたのリポジトリは、このプロジェクトを使うようになります：
tui-invitations-from = { $user } から
tui-invitation-accepted = { $name } に参加しました
tui-invitation-declined = { $name } への招待を辞退しました
tui-invitation-gone = { $name } への招待はもうありません
tui-invitation-key-taken = これらのキーのいずれかを使うプロジェクトがすでにあります
