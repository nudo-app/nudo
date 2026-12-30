# Видимый текст `nudo` на русском. Сообщение, которого здесь нет, показывается по-английски.
# Устойчивые термины: задача, подзадача, проект, «Входящие» (inbox), этап, выполнена /
# открыта, срок, просрочена, резервная копия, заметки. Обращение на «вы».
# Подсказки в нижней строке короткие: они борются за ширину терминала.
# Числа склоняются по правилам русского языка: one (1, 21), few (2-4, 22), many (5-20, 25).

## Shared

inbox-name = Входящие

## CLI: task output

cli-no-tasks = Нет задач.
cli-due-overdue = просрочена { $date }
cli-due-today = сегодня
cli-due-tomorrow = завтра
cli-due-with-time = { $due } { $time }
cli-detail-id = id
cli-detail-project = проект
cli-detail-due = срок
cli-detail-done = готово
cli-detail-stage = этап
cli-deleted = Удалена { $id } { $title }
cli-comments-heading = Комментарии
cli-no-comments = Нет комментариев.
cli-no-notes-history = У заметок нет прежних версий.
cli-notes-chars = { $count ->
        [one] { $count } символ
        [few] { $count } символа
        [many] { $count } символов
       *[other] { $count } символа
    }
cli-notes-no-version = у задачи { $task } нет версии { $seq } заметок
cli-notes-restored = Заметки версии { $seq } восстановлены; заменённые заметки тоже стали версией
cli-hint-notes-restore-changed = заметки изменились во время восстановления: посмотрите `nudo notes history <задача>` и повторите
cli-invalid-notes-version = неверная версия «{ $version }»: укажите её номер, например `3` или `v3`
cli-commented = Комментарий { $id } добавлен к { $task } { $title }
cli-comment-deleted = Комментарий { $id } удалён
cli-comment-edited = Комментарий { $id } изменён
# Under a reply's header in `nudo comment ls` and `nudo show`: the comment it answers.
# `$id` is its short ID, `$author` who wrote it, `$excerpt` the start of its text.
cli-reply-to = ↳ к #{ $id }: «{ $excerpt }»
cli-reply-to-author = ↳ к #{ $id } · { $author }: «{ $excerpt }»
cli-reply-to-missing = ↳ к #{ $id }
# Last line of a question: whether it still waits. `$answer` is the start of the reply.
cli-question-open = вопрос · без ответа
cli-question-answered = вопрос · ответ: «{ $answer }»
cli-question-withdrawn = вопрос · отозван
# Notice in `nudo show`: `$count` questions of the task have no answer.
cli-open-questions =
    { $count ->
        [one] { $count } вопрос без ответа
        [few] { $count } вопроса без ответа
        [many] { $count } вопросов без ответа
       *[other] { $count } вопроса без ответа
    }
# `nudo comment withdraw`: `$id` is the question as the user named it.
cli-comment-withdrawn = Вопрос { $id } отозван
# `nudo edit --stage` on a task with open questions: `$questions` lists their short IDs.
error-open-questions = у задачи { $task } есть открытые вопросы ({ $questions })
cli-hint-open-questions = ответьте командой `nudo comment add <задача> --reply-to <вопрос>` или отзовите вопрос командой `nudo comment withdraw <вопрос>`
cli-nothing-to-change = нечего менять: используйте --title, --due, --no-due, --notes, --append-notes, --prepend-notes, --parent, --no-parent, --project, --stage, --no-stage, --label или --unlabel
cli-parent-unsupported = сервер слишком старый, чтобы менять родительскую задачу; обновите nudod
cli-subtask-moves-with-parent = подзадача переезжает вместе с родительской
cli-hint-move-parent = переместите задачу верхнего уровня: `nudo edit { $parent } --project <проект>`
cli-task-moved = перемещена в { $project }
cli-labels-unsupported = сервер слишком старый для меток; обновите nudod
cli-standup-yesterday = Вчера
cli-standup-friday = Пятница
cli-standup-weekend = Выходные
cli-standup-today = Сегодня
cli-standup-tomorrow = Завтра
cli-standup-overdue-marker = [просрочена]
cli-hint-no-project-add = выполните `nudo init`, чтобы сделать этот каталог проектом, или используйте `--inbox`
cli-hint-no-project-ls = выполните `nudo init`, чтобы сделать этот каталог проектом, или используйте `nudo ls --all`
cli-hint-no-project-search = выполните `nudo init`, чтобы сделать этот каталог проектом, или ищите без `--here`
cli-hint-no-project-labels = выполните `nudo init`, чтобы сделать этот каталог проектом, или используйте `--project`

## CLI: projects

cli-no-projects = Нет проектов.
cli-no-labels = Нет меток.
cli-project-path-missing = (путь не найден, см. `nudo link`)
cli-project-no-folder = без папки
cli-project-git = { $name } — это git-репозиторий: он уже является проектом.
cli-project-at = Проект { $name } в { $path }
cli-project-now-also-at = Проект { $name } теперь также в { $path }
cli-project-now-at = Проект { $name } теперь в { $path }
cli-project-renamed = { $old } переименован в { $new }
cli-project-deleted = Проект { $name } удалён
cli-label-renamed = Метка { $old } переименована в { $new }
cli-label-recolored = Теперь метка { $name } имеет цвет { $color }
cli-label-deleted = Метка { $name } удалена
cli-project-delete-inbox = входящие нельзя удалить
cli-confirm-delete-project = Удалить проект { $name } и { $tasks }? [y/N]
cli-confirm-required = удаление проекта { $name } нужно подтвердить
cli-hint-confirm-yes = добавьте `--yes`, чтобы удалить без вопроса
cli-cancelled = Отменено
cli-project-inside = Он находится внутри проекта { $parent }, задачи которого остаются там.
cli-project-took-over = Репозиторий принял эти проекты; их задачи видны только в общих представлениях:
cli-project-keeps-nested = Эти вложенные проекты сохраняют собственные задачи:
cli-project-moved = «{ $path }» похож на перемещённый проект
cli-project-has-remote = у «{ $path }» есть удалённый репозиторий, принадлежащий проекту { $name }: он находит свой проект сам
cli-project-rekeyed = { $linked }
    Теперь он следует за { $key }
cli-project-link-inbox = у входящих нет каталога, и их нельзя привязать к каталогу
cli-project-not-found = нет проекта с именем «{ $name }»
cli-label-not-found = нет метки с именем «{ $name }»
cli-project-ambiguous = несколько проектов называются «{ $name }»
cli-hint-see-projects = см. `nudo projects`
cli-hint-see-labels = см. `nudo labels`
cli-hint-use-id =
    используйте его id:
      { $ids }
cli-hint-link-holder = чтобы использовать этот проект здесь, выполните `nudo link { $name }`
cli-hint-moved = если проект перемещён сюда, выполните { $commands }; если он новый, выполните `nudo init --new`
cli-or = { $left } или { $right }
cli-path-still-exists = «{ $path }» всё ещё существует
cli-path-not-of-project = «{ $path }» не является путём проекта «{ $name }»
cli-project-no-missing-path = у проекта «{ $name }» нет ненайденных путей на этой машине
cli-project-several-missing-paths = у проекта «{ $name }» несколько ненайденных путей
cli-hint-choose-from =
    выберите один с помощью --from:
      { $paths }

## CLI: remote links

cli-links-heading = Ссылки
cli-no-links = Нет ссылок.
cli-link-kind-issue = issue
cli-link-kind-pull-request = pull request
cli-link-kind-link = веб-страница
cli-link-state-open = открыт
cli-link-state-closed = закрыт
cli-link-state-merged = влит
cli-link-state-deleted = удалён
cli-linked = Задача { $task } { $title } связана с { $url }
# `nudo remote find` when no task links the item.
cli-remote-find-none = Ни одна задача не ссылается на этот элемент.
# `nudo remote add`: heading of the list of the other tasks that link the item.
cli-linked-also = Также ссылаются:
cli-link-detached = Ссылка { $id } удалена
error-ambiguous-link = префикс «{ $prefix }» подходит более чем одной ссылке

## CLI: dependencies

cli-depends-on-heading = Зависит от
cli-blocks-heading = Блокирует
# After the title of a blocked task in `nudo ls`.
cli-blocked-mark = (ожидает)
# `nudo dep add` and `nudo dep rm`: `$task`/`$title` wait for `$on`/`$on_title`.
cli-dep-added = { $task } { $title } теперь зависит от { $on } { $on_title }
cli-dep-exists = { $task } { $title } уже зависит от { $on } { $on_title }
cli-dep-removed = { $task } { $title } больше не зависит от { $on } { $on_title }
cli-reordered-before = { $task } { $title } перемещена перед { $other } { $other_title }
cli-reordered-after = { $task } { $title } перемещена после { $other } { $other_title }
error-dependency-self = задача { $task } не может зависеть от самой себя
error-dependency-cycle = задача { $task } не может зависеть от задачи { $on }: это был бы цикл
error-dependency-missing = задача { $task } не зависит от задачи { $on }
error-reorder-self = задачу { $task } нельзя поставить рядом с ней самой
error-reorder-not-sibling = задачи { $task } и { $other } не равноуровневые: у них должны быть один проект и один родитель

## CLI: devices

cli-no-devices = Нет активных устройств.
# `nudo device ls`: `$when` is a local date and time.
cli-device-created = создано { $when }
cli-device-last-used = последнее использование { $when }
cli-device-never-used = не использовалось
# The mark on the device that made the request.
cli-device-current = это устройство
# `nudo device revoke`: `$name` is the device name and `$id` the end of its ID.
cli-device-revoked = Устройство { $name } отозвано ({ $id })
# Same, for a device that was not in the list, named as the user named it.
cli-device-revoked-as-named = Устройство { $id } отозвано
cli-device-revoked-current = Это было устройство, которым вы пользуетесь. Чтобы снова получить доступ, создайте на сервере код командой `nudod device add` и привяжите это устройство.
# `nudo device add`: `$name` is the device name and `$when` the local date and time the code stops working.
cli-pairing-code = Код сопряжения для { $name }, действует один раз до { $when }:
# `nudo user invite`: `$name` is the name of the new user and `$when` the local date and time the code stops working.
cli-invitation-code = Приглашение для { $name }, действует один раз до { $when }:
# `nudo user ls`: the mark on the admin.
cli-user-admin = администратор
# `nudo project share`: `$project` is the project, `$user` the user it was shared with and `$role` what they are on it.
cli-project-shared = Проект { $project } открыт для { $user } как { $role }
# `nudo project share` for a user who was a member already: `$user` is the user and `$project` the project.
cli-project-already-shared = { $user } уже участник проекта { $project }
# `nudo project unshare`: `$user` is no longer a member of `$project`.
cli-project-unshared = { $user } убран из проекта { $project }
# `nudo project share`: `$user` was invited to `$project` and will be `$role` once they accept.
cli-project-invited = Для { $user } создано приглашение в проект { $project }, роль: { $role }. Принять: nudo project accept
# `nudo project share` for a user who was invited already and has not accepted: `$user` is the user and `$project` the project.
cli-project-already-invited = У { $user } уже есть приглашение в проект { $project }, оно ещё не принято
# `nudo project members`: in place of the role of a user who was invited and has not accepted.
cli-member-invited = приглашение
# `nudo project invitations`: one line per project; `$project` is its name, `$user` shares it and `$keys` are the repo keys that will use it.
cli-project-invitation = { $project } от { $user } (ключи: { $keys })
cli-project-invitation-no-folder = { $project } от { $user } (без папки)
# `nudo project invitations` when there are none.
cli-no-project-invitations = Приглашений нет
# `nudo project accept`: the user is now `$role` on `$project`; their repos with one of `$keys` use it.
cli-project-joined = Ваша роль в проекте { $project }: { $role }. Его используют ваши репозитории с ключами: { $keys }
cli-project-joined-no-folder = Ваша роль в проекте { $project }: { $role }. У него нет папки: выбирайте его через --project
# `nudo project accept` asks before accepting: `$user` shares `$project`, and `$keys` are the repo keys that will use it. Ends in the [y/N] of the answer.
cli-project-accept-question = { $user } открывает вам проект { $project }. Его будут использовать ваши репозитории с ключами: { $keys }. Принять? [y/N]
cli-project-accept-question-no-folder = { $user } открывает вам проект { $project }. У него нет папки. Принять? [y/N]
# Error of `nudo project accept` when there is nobody to ask: `$project` is the project and `$keys` the repo keys that would use it.
cli-project-accept-unconfirmed = проект { $project } использовали бы ваши репозитории с ключами: { $keys }
cli-project-accept-unconfirmed-no-folder = приглашение в проект { $project } нужно подтвердить
# Hint after the error above.
cli-hint-accept-yes = Добавьте --yes, чтобы принять их.
cli-hint-accept-yes-no-folder = Добавьте --yes, чтобы принять его.
# `nudo project decline`: `$project` is the project they will not join.
cli-project-declined = Приглашение в проект { $project } отклонено
# Error: `$name` is what was typed for `nudo project accept` or `decline`.
cli-project-invitation-not-found = нет приглашения в проект «{ $name }»
# Error: several invitations are to projects with the same name: `$name` is what was typed.
cli-project-invitation-ambiguous = несколько приглашений в проекты с именем «{ $name }»
# `nudo projects`: the mark on a project with more than one member.
cli-project-shared-mark = общий
# `nudo user rm`: `$user` is the user that was removed.
cli-user-removed = Пользователь { $user } удалён: его общие проекты перешли к самому давнему из остальных участников, остальное будет очищено
# A user named on the command line (`nudo project share`) that the server does not have: `$name` is what was typed.
cli-user-not-found = нет пользователя с именем «{ $name }»
# A fragment of an ID on the command line that fits several users: `$name` is what was typed.
cli-user-ambiguous = «{ $name }» подходит нескольким пользователям
# Hint after a user that was not found: where to see the users.
cli-hint-see-users = см. `nudo user ls`
# What a user is on a project that they made (`nudo project members`, `nudo project share`).
cli-role-owner = владелец
# What a user is on a project that was shared with them.
cli-role-editor = редактор
# `nudo device ls` on a server with several users: heads the list; `$name` is the user of the session that asks.
cli-devices-of = Сеансы { $name }:
cli-pairing-login = На новом устройстве выполните:
cli-pairing-scan = Или отсканируйте этот QR-код приложением nudo:
# `$server` is the URL this client uses for the server.
cli-pairing-loopback = Этот сервер находится по адресу { $server }, недоступному для других устройств, поэтому QR-кода нет. Укажите этому клиенту публичный адрес сервера (`nudo config set server <url>`) и выполните команду снова.
# `nudo login`
cli-login-code-prompt = Код сопряжения:
cli-login-no-code = код сопряжения не указан
cli-login-bad-url = это не адрес сервера (он должен начинаться с http:// или https:// и не иметь запроса и фрагмента): { $url }
# `$device` is the name the device was given when its code was created.
cli-login-done = Выполнен вход на { $server } как { $device }
# `$variable` is the name of an environment variable.
cli-login-env-overrides = предупреждение: { $variable } задана в окружении и имеет приоритет над только что сохранённым в файле конфигурации
cli-hint-login-invalid-code = код неверен, просрочен или уже использован; создайте новый командой `nudo device add` или `nudod device add`
cli-hint-login-unsaved = код израсходован, ничего не сохранено; создайте новый и повторите
# `$name` is what the user typed.
cli-device-ambiguous = «{ $name }» подходит нескольким устройствам
# Hint: `$devices` is a list of devices, one per line, already indented.
cli-hint-device-choose =
    отзовите одно по его ID:
      { $devices }
# Same as `error-ambiguous`, for a device ID prefix (`nudo device revoke`).
error-ambiguous-device = префикс «{ $prefix }» подходит более чем одному устройству
# `$device` is what the user typed: no active device has that name or ID.
error-no-such-device = нет активного устройства с именем или ID «{ $device }»

## CLI: server

cli-stopped = nudod остановлен на { $server }
cli-not-running = nudod не запущен на { $server }
cli-usage-all-alone = --all используется отдельно или с `tui`; для списка используйте `nudo ls --all`
cli-no-project-at = нет проекта в «{ $path }»
cli-offer-init =
    В { $path } нет проекта.
    Создать проект в этой папке? [y/N]
## Errors nudod reports by code
error-not-found = не найдено: { $what }
error-not-found-task = задача не найдена: { $reference }
error-not-found-project = проект не найден: { $reference }
error-not-found-comment = комментарий не найден: { $reference }
error-not-found-link = ссылка не найдена: { $reference }
error-not-found-device = устройство не найдено: { $reference }
error-not-found-label = метка не найдена: «{ $reference }»
error-not-found-project-path = путь проекта не найден: «{ $reference }»
error-not-found-dependency = зависимость не найдена: { $reference }
error-ambiguous = префикс «{ $prefix }» подходит более чем одной задаче
error-id-too-short = ID «{ $id }» слишком короткий: нужно не менее { $min } символов
error-invalid-id = недопустимый ID: «{ $id }»
error-title-empty = у задачи должно быть название
error-title-too-long = название задачи может содержать не более { $max } символов (в этом { $chars }); подробности пишите в заметках
error-parent-other-project = подзадача должна быть в том же проекте, что и родительская задача
error-subtask-too-deep = поддерживается только один уровень подзадач
error-own-parent = задача не может быть собственной родительской задачей
error-under-own-subtask = задачу нельзя поместить под одну из её собственных подзадач
error-parent-has-subtasks = задача с подзадачами не может стать подзадачей
error-comment-empty = комментарий не может быть пустым
error-label-added-and-removed = метку нельзя добавить и удалить одновременно
error-unrecognized-date = дата не распознана: «{ $input }»
error-unrecognized-time = время не распознано: «{ $input }»
error-ambiguous-comment = префикс «{ $prefix }» подходит более чем одному комментарию
error-no-project = «{ $path }» не находится ни в git-репозитории, ни в инициализированном проекте
error-control-character-title = название задачи не может содержать управляющие символы (найден { $char })
error-control-character-notes = заметки задачи не могут содержать управляющие символы, кроме переводов строки и табуляций (найден { $char })
error-control-character-project-name = название проекта не может содержать управляющие символы (найден { $char })
error-control-character-label = название метки не может содержать управляющие символы (найден { $char })
error-control-character-comment = комментарий не может содержать управляющие символы, кроме переводов строки и табуляций (найден { $char })
error-control-character-author = автор комментария не может содержать управляющие символы (найден { $char })
error-control-character-device-name = имя устройства не может содержать управляющие символы (найден { $char })
error-control-character-stage-name = название этапа не может содержать управляющие символы (найден { $char })
error-control-character-user-name = имя пользователя не может содержать управляющие символы (найден { $char })
error-unauthorized = у этого устройства нет действующей сессии: токен отсутствует или неизвестен (выполните `nudo login`)
error-session-revoked = сессия этого устройства отозвана (выполните `nudo login`, чтобы сопрячь его заново)
error-invalid-code = этот код сопряжения недействителен: он неверен, просрочен или уже использован
error-auth-disabled = этот сервер не требует сессии, поэтому на нём нет устройств для сопряжения и просмотра (задайте NUDO_TOKEN на сервере)
error-too-many-attempts = слишком много неудачных попыток с этого адреса: подождите несколько минут и повторите
error-payload-too-large = запрос слишком велик для сервера (предел — 1 МиБ)
error-request-timeout = запрос слишком долго шёл до сервера, ничего не изменилось: попробуйте ещё раз

cli-err-no-log-dir = не найден каталог для журнала nudod; задайте HOME
cli-err-create = не удаётся создать { $path }: { $reason }
cli-err-open = не удаётся открыть { $path }: { $reason }
cli-err-current-dir-gone = текущий каталог больше не существует; перейдите в другой или укажите --dir
cli-err-current-dir = не удаётся прочитать текущий каталог: { $reason }
cli-err-write-output = не удаётся записать вывод: { $reason }
cli-err-read-code = не удаётся прочитать код входа: { $reason }
cli-err-notes-create = не удаётся создать файл заметок: { $reason }
cli-err-notes-read = не удаётся прочитать файл заметок { $path }: { $reason }
cli-err-themes-dir = не удаётся прочитать папку тем { $path }: { $reason }
cli-err-skill-no-dir = не найдена папка данных, куда записать навык
cli-err-skill-write = не удаётся записать навык в { $path }: { $reason }
cli-err-start-not-found = nudod не запущен на { $server } и не удалось его запустить: `{ $path }` не найден рядом с nudo и в PATH
cli-err-start = не удаётся запустить { $path }: { $reason }
cli-err-not-answering = nudod запущен, но не отвечает на { $server }; см. { $log }
cli-err-foreign-server = { $error }; возможно, { $server } занят другой программой
cli-err-stop-remote = nudod на { $server } работает не на этой машине; остановите его там, где он запущен
cli-err-stop-container = { $message }; если он работает в контейнере, остановите его командой `docker compose stop`
cli-err-stop-timeout = nudod на { $server } не остановился вовремя
# `nudo upgrade`, когда новее ничего нет, и `nudo upgrade --check` тоже. `$current` — версия nudo в виде `X.Y.Z`.
cli-upgrade-up-to-date = nudo v{ $current } — последняя версия
# Первая строка `nudo upgrade --check`, когда есть более новый релиз; дальше команды, которые выполнились бы, по одной в строке. `$current` и `$latest` — `X.Y.Z`; `$channel` — `homebrew`, `crates`, `installer` или `unknown`, и остаётся как есть.
cli-upgrade-check-available = доступен nudo v{ $latest } (у вас v{ $current }, установлен через { $channel })
# Что говорит `nudo upgrade` перед вопросом; дальше команды, которые будут выполнены, по одной в строке. Те же переменные, что у `cli-upgrade-check-available`.
cli-upgrade-confirm = Обновить nudo с v{ $current } до v{ $latest } (установлен через { $channel }). Будет выполнено:
# Вопрос после команд. Во всех языках принимаются ответы `y` и `yes`, поэтому `[y/N]` остаётся.
cli-upgrade-prompt = Продолжить? [y/N]
# Ответ на этот вопрос не был «да».
cli-upgrade-cancelled = Ничего не изменено.
# Конец `nudo upgrade`: установленная версия nudo и версия запущенного сейчас nudod, обе `X.Y.Z`.
cli-upgrade-done = nudo v{ $nudo } · nudod v{ $nudod } запущен
# Конец `nudo upgrade`, когда отвечающий nudod не той версии, что установлена. `nudo stop` — команда и остаётся.
cli-upgrade-done-stale-server = nudo v{ $nudo } установлен, но запущен nudod v{ $nudod }: остановите его командой `nudo stop` и выполните любую команду, чтобы запустить новый
# Конец `nudo upgrade`, когда nudod не был запущен.
cli-upgrade-done-not-running = nudo v{ $nudo } установлен; nudod не запущен, а следующая команда запустит новый
# Конец `nudo upgrade` при выключенном автозапуске. `nudo stop` — команда и остаётся.
cli-upgrade-done-restart-yourself = nudo v{ $nudo } установлен; автозапуск выключен, поэтому старый nudod продолжает работать: остановите его командой `nudo stop` и запустите новый сами
# Конец `nudo upgrade` с сервером на другой машине; `$server` — его адрес.
cli-upgrade-done-remote = nudo v{ $nudo } установлен. Сервер на { $server } находится не на этой машине: нужно ли его обновить, сказано в примечаниях к релизу; обновляют его там, где он работает
# Ошибка `nudo upgrade`, когда GitHub не называет последний релиз.
cli-err-upgrade-no-latest = не удалось узнать последний релиз nudo; проверьте подключение к сети
# Ошибка `nudo upgrade` для сборки, которую не устанавливал ни один канал (сборка для разработки, архив, скачанный вручную).
cli-err-upgrade-unknown-channel = nudo не знает, как он был установлен (не через Homebrew, crates.io или скрипт установки), поэтому не может обновить себя
# Ошибка использования `nudo upgrade` без терминала. `nudo upgrade -y` — команда и остаётся.
cli-err-upgrade-needs-yes = нет терминала, где можно спросить; выполните `nudo upgrade -y`, чтобы обновить без вопросов
# Ошибка `nudo upgrade`, когда команда не удалась; `$command` — команда, она остаётся как есть, `$code` — её код завершения.
cli-err-upgrade-step-failed = `{ $command }` завершилась с кодом { $code }; больше ничего не выполнялось, а nudod остался как был
# Ошибка `nudo upgrade`: `$command` не удалось запустить; `$reason` — объяснение системы.
cli-err-upgrade-spawn = не удалось выполнить `{ $command }`: { $reason }
# Ошибка `nudo upgrade`: `$url` — адрес установщика, `$reason` — объяснение.
cli-err-upgrade-download = не удалось скачать { $url }: { $reason }
# Ошибка `nudo upgrade` в Windows: `$path` — собственный файл nudo, который нужно переименовать, чтобы записать новый.
cli-err-upgrade-rename = не удалось убрать { $path } с дороги для обновления: { $reason }
cli-uninstall-dry-run = nudo uninstall выполнил бы:
cli-uninstall-confirm = Это удалит nudo и выполнит:
cli-uninstall-confirm-purge = --purge также удалит ваши задачи, настройки и резервные копии. Чтобы сначала сохранить копию, выполните `nudo export > nudo.json`.
cli-uninstall-prompt = Удалить? [y/N]
cli-uninstall-cancelled = Ничего не удалено.
cli-uninstall-kept = Ваши задачи и настройки остаются в этих папках (`--purge` удаляет их):
cli-uninstall-left = Остаётся на месте, удалите сами, если хотите:
cli-uninstall-done = nudo удалён.
cli-uninstall-deferred = Когда эта команда завершится, выполнится `{ $command }`; сначала закройте все другие nudo.
cli-uninstall-remote = Сервер { $server } находится не на этой машине и не тронут; отзовите это устройство с другого командой `nudo device revoke`.
cli-uninstall-container = Сервер работает в контейнере и не остановлен; остановите его командой `docker compose stop`.
cli-uninstall-server-still-running = Сервер всё ещё отвечает на { $server } (возможно, его запустил другой nudo); остановите его сами.
cli-uninstall-skill-elsewhere = Если вы связали навык nudo с папками других агентов, удалите и эти ссылки.
cli-err-uninstall-needs-yes = здесь некому ответить на вопрос; выполните `nudo uninstall -y`, чтобы удалить без вопроса
cli-err-uninstall-remove = не удалось удалить { $path }: { $reason }
cli-err-uninstall-defer = не удалось запланировать `{ $command }`: { $reason }
cli-err-uninstall-step-failed = `{ $command }` завершилась с кодом { $code }; больше ничего не удалено
cli-error-label = ошибка
cli-error-line = { $label }: { $message }
cli-hint-label = подсказка
cli-hint-line = { $label }: { $hint }
cli-err-unreachable = не удаётся связаться с nudod на { $server }: { $reason }
cli-err-server-url = URL сервера не может содержать запрос или фрагмент: { $url }
cli-err-server-too-old = сервер на { $server } слишком старый для этой команды (уровень API { $have }, нужен { $need }); обновите nudod
cli-err-no-valid-answer = нет корректного ответа от nudod на { $server }: { $reason }
cli-err-gave-up = nudod на { $server } не вернулся за { $seconds } с: { $reason }
cli-err-bad-response = неверный ответ nudod: { $reason }
cli-err-unexpected-response = неожиданный ответ nudod: { $reason }
cli-err-answered = nudod ответил { $status }

## CLI: backup

cli-backup-disabled = Резервное копирование отключено. Включите его командой `nudo config set backup.enabled true`.
cli-backup-folder = Папка
cli-backup-kept = Хранится
cli-backup-latest = Последняя
cli-backup-saved = Сохранено { $path } ({ $size })
cli-backup-kept-value =
    { $count } ({ $keep } последних + по одной в день за { $days } { $days ->
        [one] день
        [few] дня
        [many] дней
       *[other] дня
    })
cli-backup-last-error = Последняя ошибка: { $error }
cli-backup-index-rebuilt = Поисковый индекс последний раз перестроен { $when } после неудачной проверки
cli-backup-only-here-no-folders =
    Эти копии есть только на этом диске. Чтобы хранить их в другом месте,
    укажите в backup.dir папку, которая синхронизируется или копируется:
cli-backup-only-here-folders = Эти копии есть только на этом диске. Папки, синхронизируемые с облаком, здесь:
cli-backup-use-one = Чтобы использовать одну: nudo config set backup.dir "<папка>/nudo"
cli-hint-backup-enable = включите их командой `nudo config set backup.enabled true`
cli-size-bytes = { $size } Б
cli-size-kb = { $size } КБ
cli-size-mb = { $size } МБ

## CLI: config

cli-config-empty = { $path } пуст или отсутствует. Ключи:
cli-config-not-set = (не задано)
cli-config-not-set-backup-dir = (не задано; nudod использует backups/ рядом со своей базой данных)
cli-config-from-env = { $value } (из { $env })
cli-config-default = { $value } (по умолчанию)
cli-config-saved = { $key } сохранён.
cli-config-restarted = Локальный nudod перезапущен, чтобы применить изменение.
cli-config-note-restart-yourself = Примечание: { $key } читает nudod, а автозапуск выключен: перезапустите локальный nudod сами, чтобы применить изменение.
cli-config-saved-not-applied = { $key } сохранён в файле конфигурации, но локальный nudod его не подхватил.
cli-config-unknown-keys-ignored = { $keys }: неизвестные ключи, игнорируются (записаны другой версией nudo?)
cli-config-note-remote = Примечание: { $key } читает nudod, который работает на { $server }; задайте его там.
cli-config-no-location = не найдено расположение файла конфигурации; задайте HOME или NUDO_CONFIG
cli-config-remote-is-a-list = Удалённые серверы хранятся списком: `nudo login <url>` добавляет сервер, вкладка «Настройки» панели переключает их и удаляет, либо отредактируйте файл
cli-config-unknown-key =
    неизвестный ключ «{ $key }». Известные ключи:
    { $keys }
cli-config-cannot-read = не удаётся прочитать { $path }: { $reason }
cli-config-invalid-file = { $path } некорректен: { $reason }
cli-config-invalid-result = некорректный результат: { $reason }
cli-config-cannot-create = не удаётся создать { $path }: { $reason }
cli-config-cannot-write = не удаётся записать { $path }: { $reason }
cli-config-tmp-left = { $message }; временный файл { $path } может содержать токен, и удалить его не удалось ({ $reason }): удалите его вручную
cli-config-needs-bool = «{ $key }» принимает true или false, а не «{ $value }»
cli-config-needs-one-of = «{ $key }» принимает { $values }, а не «{ $value }»
cli-config-needs-number = «{ $key }» принимает целое число, а не «{ $value }»

## CLI: watch

cli-hint-no-project-watch = выполните `nudo init`, чтобы сделать этот каталог проектом, или используйте `nudo watch --all`
watch-task-created = задача { $id } создана: { $title }
watch-task-updated = задача { $id } изменена: { $title }
watch-task-deleted = задача { $id } удалена
watch-project-updated = проект { $name } изменён
watch-project-deleted = проект { $id } удалён
watch-labels-changed = метки проекта { $id } изменены
watch-comment = комментарий к { $id } от { $author }: { $body }
watch-resync = resync: возможно, часть событий пропущена
watch-lost = соединение потеряно ({ $reason }); повторная попытка
watch-since-unsupported = сервер не может продолжить с курсора; начинаем заново, возможно, часть событий пропущена
watch-err-connect = не удаётся следить за событиями: { $reason }

## TUI: views and sections

tui-view-today = Сегодня
tui-view-upcoming = Скоро
tui-view-all = Все
tui-view-inbox = { inbox-name }

tui-section-overdue = Просрочено
tui-section-today = Сегодня
tui-section-upcoming = Скоро
tui-section-no-date = Без даты
tui-section-completed = Выполнено
# Section header in the task list: tasks completed today.
tui-section-completed-today = Выполнено сегодня
# Section header in the task list: tasks completed yesterday.
tui-section-yesterday = Выполнено вчера
tui-section-tomorrow = Завтра
tui-section-more = ещё { $count }

## TUI: list

tui-empty-list = Здесь пусто. Нажмите a, чтобы добавить задачу.
tui-welcome-inbox = Задач пока нет. Проект объединяет задачи репозитория git или папки: откройте `nudo` внутри репозитория git, и проект создастся сам, или выполните `nudo init` в папке. А пока a добавляет задачи во входящие.
tui-welcome-inbox-follow = Задач пока нет. Проект объединяет задачи репозитория git или папки: переведите фокус на терминал в репозитории git, и его проект откроется здесь, или выполните `nudo init` в папке. А пока a добавляет задачи во входящие.
tui-welcome-project = Это проект { $name }: здесь будут задачи этого репозитория или папки. Нажмите a, чтобы добавить первую.
tui-empty-factory = На фабрике ничего нет.
tui-empty-search = Нет задач, соответствующих поиску.
tui-loading = Загрузка…
tui-start-retry = Нажмите r, чтобы повторить, или q, чтобы выйти.
tui-start-quit = Нажмите q, чтобы выйти.
tui-saving = Сохранение… другие изменения подождут.

tui-header-labels-button = метки
tui-header-factory-button = фабрика
tui-header-done = выполнено: { $what }
tui-done-recent = сегодня/вчера
tui-done-all = все
tui-done-none = нет
tui-done-today = сегодня
tui-done-shown = Показаны выполненные задачи: { $what }
tui-factory-on = Вид фабрики: задачи по этапам
tui-factory-off = Обычный вид
tui-factory-hint = У этого проекта ещё нет фабрики. Настройте её через p › 4 Фабрика.
tui-factory-hint-all = Вид фабрики относится к проекту: откройте проект и нажмите f.
tui-factory-layout-auto = авто
tui-factory-layout-list = список
tui-factory-layout-kanban = канбан
tui-factory-layout-set = Вид фабрики: { $what }

## TUI: connection and header

tui-live-connecting = подключение
tui-live-unauthorized = нет доступа
tui-live-forbidden = запрещено
tui-live-blocked = заблокировано
# The session was revoked: the TUI stops trying.
tui-live-revoked = сессия отозвана: выполните `nudo login`
tui-live-unreachable = сервер недоступен
# Header: the server answered something that is not valid HTTP.
tui-live-transport = нет корректного ответа
# `$reason` is why the connection failed, as the HTTP client words it.
live-transport-reason = нет корректного ответа: { $reason }
tui-live-offline-http = офлайн (HTTP { $code })
tui-live-offline = офлайн
tui-server-local = локальный
# Header: the server speaks an older API level than this client.
tui-server-older = сервер устарел
# Header: the server speaks a newer API level than this client.
tui-server-newer = сервер новее
tui-update-available = v{ $version }
tui-update-installed = v{ $version }
tui-update-installer = запустите установщик ещё раз: { $url }
tui-update-installers = запустите установщики nudo и nudod ещё раз: { $url }
tui-project-git = git

## TUI: dates

tui-weekday-mon = пн
tui-weekday-tue = вт
tui-weekday-wed = ср
tui-weekday-thu = чт
tui-weekday-fri = пт
tui-weekday-sat = сб
tui-weekday-sun = вс

tui-month-jan = янв
tui-month-feb = фев
tui-month-mar = мар
tui-month-apr = апр
tui-month-may = мая
tui-month-jun = июн
tui-month-jul = июл
tui-month-aug = авг
tui-month-sep = сен
tui-month-oct = окт
tui-month-nov = ноя
tui-month-dec = дек

tui-date-short = { $day } { $month }
tui-date-short-year = { $day } { $month } { $year }
tui-date-weekday-short = { $weekday } { $day } { $month }
tui-date-full = { $weekday } { $day } { $month } { $year }
tui-date-time = { $date } { $time }

tui-today = сегодня
tui-tomorrow = завтра
tui-yesterday = вчера
tui-in-days =
    через { $count } { $count ->
        [one] день
        [few] дня
        [many] дней
       *[other] дня
    }
tui-days-ago =
    { $count } { $count ->
        [one] день
        [few] дня
        [many] дней
       *[other] дня
    } назад

## TUI: task detail

tui-field-id = id
tui-field-project = проект
tui-field-parent = родитель
tui-field-due = срок
tui-field-created = создана
tui-field-done = готово
tui-field-remote = ссылки
tui-field-depends-on = зависит
tui-field-blocks = ждут
tui-field-stage = этап
tui-field-waiting = ожидает
tui-pill-blocked = ожидает
tui-link-state-open = открыт
tui-link-state-closed = закрыт
tui-link-state-merged = влит
tui-link-state-deleted = удалён
tui-subtasks = Подзадачи
tui-notes = Заметки
tui-notes-empty = Пока нет. Нажмите n, чтобы написать.
tui-comments = Комментарии
tui-comment-button = + комментарий

## TUI: footer, prompts and notices

tui-confirm-delete-project = Удалить проект { $name } и { $tasks }? y/n
tui-project-tasks =
    { $total ->
        [one] его { $total } задачу
        [few] его { $total } задачи
        [many] его { $total } задач
       *[other] его { $total } задачи
    } ({ $parts })
tui-confirm-delete-task = Удалить задачу { $name }? y/n
tui-confirm-delete-comment = Удалить комментарий { $name }? y/n
# What a question without buttons says once answered, or withdrawn.
tui-question-answered = есть ответ
tui-question-withdrawn = отозван
tui-question-send = Отправить
tui-confirm-delete-dependency = Убрать зависимость от { $name }? y/n
tui-confirm-delete-dependent = Убрать зависимость { $name } от этой задачи? y/n
tui-confirm-delete-task-subtasks = Удалить задачу { $name } и { $subtasks }? y/n
tui-task-subtasks =
    { $total ->
        [one] её { $total } подзадачу
        [few] её { $total } подзадачи
        [many] её { $total } подзадач
       *[other] её { $total } подзадачи
    } ({ $parts })
tui-count-open = открыто { $count }
tui-count-completed = выполнено { $count }

tui-prompt-add-subtask = Новая подзадача
tui-prompt-add = Новая задача
tui-prompt-add-hint = enter добавляет, esc отменяет
tui-prompt-add-dates-hint = enter добавляет, tab даты, esc отменяет
tui-prompt-add-labels-hint = enter добавляет, tab даты и метки, esc отменяет
tui-prompt-add-row-hint = пробел применяет, enter добавляет, esc текст
tui-prompt-edit-hint = enter сохраняет, esc отменяет
tui-prompt-edit-dates-hint = enter сохраняет, tab даты, esc отменяет
tui-prompt-edit-labels-hint = enter сохраняет, tab даты и метки, esc отменяет
tui-prompt-edit-row-hint = пробел применяет, enter сохраняет, esc текст
tui-add-date-today = сегодня
tui-add-date-tomorrow = завтра
tui-add-date-plus2d = +2d
tui-add-date-monday = понедельник
tui-add-more =
    { $count ->
        [0] ещё…
       *[other] ещё { $count }…
    }
tui-prompt-title = Название
tui-prompt-due = Срок
tui-prompt-due-hint = сегодня, пятница, +3d, 2026-10-20; пусто сбрасывает
tui-prompt-notes = Заметки
tui-prompt-comment = Комментарий
# Prompt of the input of a reply to a comment (`R` on a highlighted one).
tui-prompt-reply = Ответить
tui-prompt-edit-comment = Изменить комментарий
tui-prompt-notes-hint = enter сохраняет, alt+enter или ctrl+j — новая строка
tui-prompt-project-name = Название проекта

tui-elsewhere-created =
    +{ $count } { $count ->
        [one] задача
        [few] задачи
        [many] задач
       *[other] задачи
    } в { $name }
tui-elsewhere-changed =
    { $count } { $count ->
        [one] задача изменена
        [few] задачи изменены
        [many] задач изменено
       *[other] задачи изменены
    } в { $name }

tui-undoable = { $message }, u — отменить
tui-undone = Отменено: { $what }
tui-copied = Скопировано
tui-link-gone = Этой задачи больше нет
tui-history-empty = Нет перехода, к которому можно вернуться
tui-no-links = Здесь нет ссылок
tui-link-copied-ssh = Ссылка скопирована: через SSH nudo не может открыть её на вашем компьютере
tui-link-ask-runs = Открытие { $path } может что-то запустить. Открыть? y/n
tui-link-ask-elsewhere = { $path } находится на другом компьютере. Открыть? y/n
tui-link-file-gone = Этого файла больше нет
tui-link-open-failed = Не удалось открыть ссылку: { $error }
tui-settings-reload-failed = Не удалось перезагрузить настройки, остаются прежние: { $error }
tui-undone-more = Отменено: { $what }, u — отменить ещё
tui-undo-done = выполнение
tui-undo-delete = удаление
tui-undo-move = перемещение
tui-undo-reparent = смена родительской задачи
tui-undo-due = срок
tui-undo-labels = метки
tui-undo-many = изменения: { $count }
tui-nothing-to-undo = Нечего отменять

tui-task-done = Выполнено: { $title }
tui-task-reopened = Возобновлено: { $title }
tui-task-added = Добавлено { $id }
tui-task-moved = Перемещено в { $project }
tui-selection-count = Выбрано задач: { $count } · m переместить · del удалить · esc снять
tui-tasks-moved-many = Перемещено задач: { $count }
tui-labels-title-many = Задач: { $count }
tui-labels-saved-many = Метки сохранены у задач: { $count }
tui-stage-open-set-many = Передано агентам (открыто): { $count }
tui-stage-needs-input-set-many = Снова нужен ответ (есть открытые вопросы): { $count }
tui-stage-open-cleared-many = Забрано у агентов: { $count }
tui-stage-skipped-many = Оставлено как есть: { $count }
tui-task-nested = Теперь подзадача «{ $parent }»
tui-task-unnested = Теперь задача верхнего уровня
tui-task-deleted = Удалено
tui-confirm-delete-tasks =
    Удалить { $count } { $count ->
        [one] задачу
        [few] задачи
        [many] задач
       *[other] задачи
    }? y/n
tui-confirm-delete-tasks-subtasks =
    Удалить { $count } { $count ->
        [one] задачу
        [few] задачи
        [many] задач
       *[other] задачи
    } и { $subtasks }? y/n
tui-tasks-subtasks =
    { $total ->
        [one] их { $total } подзадачу
        [few] их { $total } подзадачи
        [many] их { $total } подзадач
       *[other] их { $total } подзадачи
    } ({ $parts })
tui-tasks-deleted-many = Удалено задач: { $count }
tui-project-renamed = Переименовано в { $name }
tui-project-deleted = Удалён { $name }
tui-delete-dropped = Удаление { $name } не начато: нажмите del ещё раз
tui-due-set = Срок { $date }
tui-due-cleared = Срок сброшен
tui-stage-open-set = Передано агентам (открыта)
tui-stage-open-set-issue = Передано агентам (открыта); её issue { $issue } всё ещё открыт на форже
tui-stage-open-cleared = Забрано у агентов
tui-stage-needs-input-set = Снова нужен ответ: у неё есть открытые вопросы
tui-notes-saved = Заметки сохранены
tui-comment-added = Комментарий добавлен
tui-comment-added-ready = Комментарий добавлен. Задача готова: нажмите o, чтобы вернуть её на этап «открыта»
tui-comment-added-open = Ответ отправлен: вопросов не осталось, задача возвращается на этап «открыта»
tui-comment-edited = Комментарий изменён
tui-comment-deleted = Комментарий удалён
tui-dependency-added = Зависимость добавлена
tui-dependency-removed = Зависимость удалена
tui-labels-saved = Метки сохранены
tui-label-removed = Метка { $name } снята
tui-label-filter-set = Задачи с метками { $labels }
tui-label-filter-cleared = Фильтр по меткам снят

tui-error-inbox-rename = «Входящие» нельзя переименовать
tui-error-inbox-delete = «Входящие» нельзя удалить
tui-error-no-move-target = Некуда переместить
tui-error-no-depend-target = Нет другой открытой задачи, от которой можно зависеть
tui-error-open-completed = Выполненную задачу нельзя передать агентам
tui-error-open-in-stage = Её этап — «{ $stage }»: переключать можно только задачу без этапа, в «нужен ответ», «открыта» или «готова»
tui-error-parent-unsupported = Этот nudod не поддерживает смену родительской задачи; обновите его
tui-error-has-subtasks = У этой задачи есть подзадачи, поэтому она не может стать подзадачей
tui-add-parent-gone = Задачи, под которую она добавлялась, здесь больше нет: подзадача отброшена
tui-edit-row-gone = Задача пропала из списка: правка отброшена
tui-error-title-empty = название пусто
tui-error-completed-no-order = У выполненных задач нет ручного порядка
tui-error-order-in-project = Порядок задаётся внутри проекта; откройте проект
tui-error-order-by-due = «Просрочено» и «Скоро» отсортированы по сроку
tui-error-order-by-stage = Задачи этапа отсортированы по времени входа в него
tui-error-order-in-search = Результаты идут по релевантности; сначала очистите поиск
tui-error-task-not-found = задача не найдена
tui-error-comment-not-found = комментарий не найден
tui-error-add-failed = Не удалось добавить «{ $title }»: { $error }
tui-error-unsent-text = Не сохранено: «{ $text }»
tui-error-unsent = То, что вы сделали после неудачного сохранения, не сохранено
tui-error-worker = фоновый процесс остановился; перезапустите nudo
# Printed after leaving with a second ctrl+c while a save had not ended.
tui-write-unknown = Выход во время сохранения: оно могло дойти до сервера, а могло и нет.
tui-write-no-answer = Ответ на сохранение не получен: оно могло дойти до сервера, а могло и нет.
tui-error-terminal = не удаётся запустить интерфейс терминала: { $error }
tui-background-panic = фоновый поток nudo завершился с ошибкой: { $message }
tui-error-editor-exited = { $program } завершился с { $status }; ничего не сохранено
tui-error-editor-run = не удаётся запустить { $program }: { $error }
tui-confirm-upgrade = Обновить nudo и nudod сейчас? y/n
tui-confirm-upgrade-drafts =
    Обновить nudo и nudod сейчас? { $count ->
        [one] Будет потерян { $count } несохранённый черновик
        [few] Будет потеряно { $count } несохранённых черновика
        [many] Будет потеряно { $count } несохранённых черновиков
       *[other] Будет потеряно { $count } несохранённого черновика
    }. y/n
tui-confirm-relaunch = Перезапустить nudo сейчас? y/n
tui-confirm-relaunch-drafts =
    Перезапустить nudo сейчас? { $count ->
        [one] Будет потерян { $count } несохранённый черновик
        [few] Будет потеряно { $count } несохранённых черновика
        [many] Будет потеряно { $count } несохранённых черновиков
       *[other] Будет потеряно { $count } несохранённого черновика
    }. y/n
tui-upgrade-press-key = Обновление не удалось. Нажмите любую клавишу, чтобы вернуться в nudo.
tui-error-upgrade-exited = обновление завершилось с { $status }
tui-error-upgrade-run = не удаётся запустить { $program }: { $error }
tui-error-upgrade-exe = не удаётся найти программу nudo для обновления
tui-error-relaunch = nudo обновлён, но { $program } не запустился снова: { $error }

tui-editing-notes =
    Заметки задачи «{ $title }» редактируются в { $editor }.
    Сохраните и закройте файл, чтобы вернуться в nudo.

tui-editing-comment =
    Комментарий к задаче «{ $title }» редактируется в { $editor }.
    Сохраните и закройте файл, чтобы вернуться в nudo.

## TUI: pickers and help

tui-picker-no-match = Нет совпадений
tui-picker-move-title = Переместить «{ $title }»
tui-picker-move-hint = enter переместить · esc отмена
tui-picker-move-many-title = Переместить задачи: { $count }
tui-picker-theme-title = Тема
tui-picker-theme-hint = enter выбрать · esc вернуть
tui-picker-theme-note = ◐ тёмная · ◑ светлая · без значка: как терминал
tui-picker-factory-layout-title = Раскладка фабрики
tui-picker-factory-layout-hint = enter применить · esc закрыть
tui-picker-factory-layout-note = авто: канбан, если помещаются три колонки
# Rows of the move picker: `$title` is a task to move under, `$name` a project.
tui-picker-no-parent = Без родительской задачи
tui-picker-parent = Под: { $title }
tui-picker-project = Проект: { $name }
tui-picker-depend-title = «{ $title }» зависит от
tui-picker-depend-hint = enter добавить · esc отмена
tui-labels-heading = Назначить метки
tui-labels-hint = пробел отметить · enter сохранить · esc отмена
tui-labels-hint-typed = ↓ выбрать · enter сохранить · esc отмена
tui-labels-draft-hint = пробел отметить · enter готово · esc отмена
tui-labels-draft-hint-typed = ↓ выбрать · enter готово · esc отмена
tui-labels-create = Создать «{ $name }»
tui-labels-none = В этом проекте ещё нет меток: введите название
tui-label-filter-title = Фильтр по меткам
tui-label-filter-hint = пробел отметить · enter фильтр · esc отмена
tui-label-filter-hint-typed = ↓ выбрать · enter фильтр · esc отмена
tui-label-filter-none = Нет меток для фильтра

# The `esc` at the right of a popup's heading.
tui-popup-esc = esc
# Heading of the help popup.
tui-help-heading = Клавиши
tui-help-group-navigation = Навигация
tui-help-group-views = Виды
tui-help-group-tasks = Задачи
tui-help-group-notes = Заметки и комментарии
tui-help-group-labels = Метки и поиск
tui-help-group-screen = Экран
tui-help-group-general = Общее
# Keys at the foot of the help popup when everything fits.
tui-help-hint = esc закрыть
# Keys at the foot of the help popup when it scrolls.
tui-help-hint-scroll = ↑↓ прокрутка · esc закрыть
# Heading of the release notes popup after an update. $version is the version, such as 0.3.0.
tui-news-heading = Что нового в v{ $version }
# Heading of the release notes popup when it tells about several versions, each under its own number.
tui-news-heading-many = Что нового
# Keys at the foot of the release notes popup when everything fits.
tui-news-hint = enter ок
# Keys at the foot of the release notes popup when it scrolls.
tui-news-hint-scroll = ↑↓ прокрутка · enter ок
# Release notes popup, opened with `w`, when no version has notes yet.
tui-news-empty = Пока нечего показать.
# Release notes of 0.3.0, shown in the news popup: a title and a line or two for each change.
news-0-3-0-1-title = `nudo upgrade` обновляет nudo
news-0-3-0-1-body = Команда обновляет nudo и nudod тем способом, которым они были установлены (Homebrew, cargo или установочный скрипт), и перезапускает локальный сервер. Клавиша `u` в диалоге версий (`v`) делает это из TUI и открывает его заново на том же месте.
news-0-3-0-2-title = Открытый nudo замечает обновления
news-0-3-0-2-body = Если бинарный файл обновили под открытым TUI, в заголовке появится ↻ и новая версия. Нажмите `r` в диалоге версий (`v`), чтобы перезапустить его.
news-0-3-0-3-title = Больше цветов этапов и аккуратнее фабрика
news-0-3-0-3-body = Выбор цвета этапа предлагает ещё 18 фиксированных цветов, а вид фабрики скрывает этапы без задач.
news-0-3-1-1-title = Тема по умолчанию в цветах nudo
news-0-3-1-1-body = Акцентный цвет — лаймовый цвет логотипа, ссылки в заметках — его бирюзовый. С `nudo config set tui.background theme` TUI рисуется ещё и на тёмном фоне логотипа.
news-0-4-0-1-title = Этапы фабрики слушаются мыши и `e`
news-0-4-0-1-body = На вкладке «Фабрика» панели щелчок по этапу выбирает его, а `e` (или двойной щелчок) переименовывает; `open` всегда остаётся первым. Метки тоже переименовываются клавишей `e`.
news-0-4-0-2-title = Фабрика принадлежит проектам
news-0-4-0-2-body = Вид фабрики и её кнопка в заголовке появляются только внутри проекта. Если передать агентам клавишей `o` задачу без этапа в проекте с этапами, но без фабрики, nudo предложит её настроить.
news-0-4-0-3-title = `-` сдвигает срок на день раньше
news-0-4-0-3-body = `-` сдвигает срок на день раньше — обратное действие к `+` — даже если задача станет просроченной. Возврат назад теперь на `'`, а не на `-`.
news-0-4-1-1-title = `nudo uninstall` удаляет nudo
news-0-4-1-1-body = `nudo uninstall` останавливает локальный сервер и удаляет nudo и nudod тем же способом, каким они были установлены. Ваши задачи остаются, если не добавить `--purge`; `--dry-run` показывает, что будет сделано.
news-0-4-2-1-title = Боковая панель создаёт проект
news-0-4-2-1-body = Боковая панель (`nudo --follow`, панель мода Herdr) теперь создаёт и открывает проект git-репозитория, у которого его ещё нет, как и обычный `nudo`.
news-0-4-2-2-title = Более спокойный старт вне проекта
news-0-4-2-2-body = Вне любого проекта nudo запускается во входящих (`nudo -a` по-прежнему открывает «Все»). Новый пользователь без задач видит приветствие во входящих и в пустом проекте, а боковая панель пишет «Нет проектов», когда их нет.
news-0-4-3-1-title = CLI в цветах вашей темы
news-0-4-3-1-body = `nudo ls`, `search`, `standup`, `show` и другие списки используют цвета темы TUI, с таблицами, символами и заметками в Markdown, а каждое изменение подтверждается знаком ✓. В конвейере, с `NO_COLOR` или с `--json` вывод не меняется. `nudo config` больше не показывает ваш токен.
news-0-4-3-2-title = Несколько задач сразу
news-0-4-3-2-body = `shift+↑` и `shift+↓` (или щелчок с клавишей-модификатором) отмечают диапазон задач; `m` перемещает их все, а `del` удаляет одним вопросом и одной отменой.
news-0-4-3-3-title = Проект для новой папки
news-0-4-3-3-body = Если открыть `nudo` в папке, которая не входит ни в один проект, он предложит создать там проект, как это делает `nudo init`.
news-0-4-3-4-title = `nudo watch` продолжает с того же места
news-0-4-3-4-body = `nudo watch --json --since <cursor>` продолжает после последнего выведенного события, ничего не теряя.
news-0-5-0-1-title = Делитесь проектом с другими
news-0-5-0-1-body = На своём сервере пригласите человека командой `nudo user invite ana` и откройте ему проект командой `nudo project share ana`. Он принимает приглашение через `nudo project accept` или клавишей `I` в TUI. Каждый видит только свои проекты и те, которыми с ним поделились.
news-0-5-0-2-title = Фабрика в виде канбана
news-0-5-0-2-body = В широком терминале вид фабрики теперь рисует по столбцу на каждый этап. `F` выбирает между режимами: авто, список и канбан.
news-0-5-0-3-title = Подзадачи любой глубины
news-0-5-0-3-body = У подзадачи могут быть свои подзадачи, на любой глубине. TUI показывает три уровня сразу и считает открытые задачи под ними, например `+3`.
news-0-5-0-4-title = Любой проект по имени
news-0-5-0-4-body = `nudo add --project <имя>` и `nudo ls -p <имя>` работают с проектом из любой папки.
news-0-5-0-5-title = Меняется формат базы данных
news-0-5-0-5-body = `nudod` преобразует её при первом запуске, и более ранняя версия её уже не откроет. При остановке он оставляет резервную копию, поэтому остановите его перед обновлением.

tui-versions-heading = Версии
tui-versions-hint = esc закрыть
tui-versions-hint-scroll = ↑↓ прокрутка · esc закрыть
tui-versions-hint-copy = u обновить · y копировать · esc закрыть
tui-versions-hint-copy-scroll = ↑↓ прокрутка · u обновить · y копировать · esc закрыть
tui-versions-hint-relaunch = r перезапустить · esc закрыть
tui-versions-hint-relaunch-scroll = ↑↓ прокрутка · r перезапустить · esc закрыть
tui-versions-installed = nudo v{ $version } уже установлен на диске. Этот экземпляр всё ещё старой версии: перезапустите его, чтобы использовать новую.
tui-versions-command = Чтобы обновить, выполните:
tui-versions-not-connected = нет соединения
tui-versions-copied = Команда обновления скопирована
tui-versions-copied-part = Выделение скопировано
tui-versions-differs = У сервера и этого nudo разные версии, но один уровень API, поэтому они работают вместе.
tui-versions-older-local = Сервер на этой машине старше этого nudo и говорит на более старом уровне API. Обновите его командой ниже.
tui-versions-older-local-restart = Сервер на этой машине говорит на более старом уровне API ({ $server }), чем этот nudo ({ $nudo }). Остановите его командой `nudo stop` и выполните любую команду, чтобы запустить установленный. Если он всё ещё старее, обновите установленный здесь nudod.
tui-versions-older-remote = Сервер работает на другой машине и говорит на более старом уровне API, чем этот nudo. Его обновляют там, где он работает; nudo не может сделать это отсюда.
tui-versions-newer = Сервер говорит на более новом уровне API, чем этот nudo. Обновите nudo командой ниже.
tui-versions-newer-unreleased = Сервер говорит на более новом уровне API ({ $server }), чем этот nudo ({ $nudo }), но о более новом выпуске nudo ничего не известно. Возможно, сервер собран из невыпущенной версии. Можно и дальше пользоваться этим nudo и обновить его, когда выйдет следующая версия.
tui-versions-newer-no-command = Сервер говорит на более новом уровне API ({ $server }), чем этот nudo ({ $nudo }).
tui-versions-unknown = Нет соединения с сервером, поэтому его версия неизвестна.

## TUI: key hints in the footer

tui-hint-navigate = перейти
tui-hint-close = закрыть
tui-hint-clear = сброс
tui-hint-done = готово
tui-hint-undone = вернуть
tui-hint-open = передать
tui-hint-take-back = забрать
tui-hint-fold = свернуть
tui-hint-unfold = развернуть
tui-hint-add = добавить
tui-hint-edit = правка
tui-hint-rename = переименовать
tui-hint-due = срок
tui-hint-notes = заметки
tui-hint-comment = комментарий
tui-hint-delete = удалить
tui-hint-completed = готовые
tui-hint-search = поиск
# Footer hint on `s` with the focus on the sidebar: search the projects. Also the faint word in the field while it is empty.
tui-hint-search-projects = поиск проектов
tui-search-hint = enter оставить · esc очистить · ↑↓ результаты
# Footer hints while the sidebar's search is typed: `enter` opens the project highlighted, `esc` closes the search, the arrows choose. Items are split on " · ", and each into its key and what it does on its first space.
tui-sidebar-search-hint = enter открыть · esc закрыть · ↑↓ выбрать
tui-sidebar-no-projects = Нет проектов
tui-hint-help = справка
tui-hint-reply = ответить
tui-hint-reorder = упорядочить

## TUI: help popup

tui-help-move = Перемещаться между задачами и панелями
tui-help-top-bottom = Начало / конец
tui-help-next-view = Следующий / предыдущий вид
tui-help-views = { tui-view-today }, { tui-view-upcoming }, { tui-view-all }, { tui-view-inbox }
tui-help-home = Начальный проект
tui-help-close = Закрыть задачу, сбросить поиск
tui-help-links = Следующая / предыдущая ссылка; enter переходит
tui-help-go-back = Назад после перехода по ссылке
tui-help-done = Выполнить / вернуть
tui-help-open = Передать агентам / забрать
tui-help-fold = Свернуть подзадачи или раздел (⏵ ⏷ ⏶)
tui-help-add = Добавить задачу/подзадачу (@пт: срок)
tui-help-edit = Править название (в задаче: комментарий; в боковой панели: имя)
tui-help-due = Срок: сегодня, пт, +3d…
tui-help-due-today = Срок сегодня
tui-help-postpone = Отложить на день
tui-help-bring-forward = Перенести на день раньше
tui-help-notes = Быстрые заметки (несколько строк: $EDITOR)
tui-help-notes-editor = Заметки в $EDITOR
tui-help-comment = Добавить комментарий
tui-help-reply = Ответить на комментарий
tui-help-move-task = Переместить в задачу или проект
tui-help-select-range = Выделить диапазон задач
tui-help-depend = Зависеть от другой задачи
tui-help-labels = Добавить или убрать метки (открытая задача: и l)
tui-help-label-filter = Фильтр по меткам (esc снимает)
tui-help-delete = Удалить (боковая панель: проект)
tui-help-reorder = Задачу вниз / вверх
tui-help-undo = Отменить последнее изменение
tui-help-cycle-done = Выполненные: сегодня/вчера, все, нет…
tui-help-factory = Вид фабрики: задачи по этапам
tui-help-factory-layout = Раскладка фабрики: авто, список или канбан
tui-help-search = Поиск (боковая панель: проекты; esc сбрасывает)
tui-help-help = Справка
# Help popup: `w` shows what changed in the latest version.
tui-help-news = Что нового
tui-help-versions = Версии и как их обновить
tui-help-invitations = Приглашения в проекты
tui-help-sidebar = Показать / скрыть боковую панель
tui-help-maximize = Панель на весь экран / вернуть
tui-help-ids = Показать / скрыть ID задач
tui-help-quit = Выход

theme-embedded = встроенная тема `{ $name }`
theme-error-name = `{ $name }` не подходит как имя темы: используйте буквы, цифры, `-` и `_`
theme-error-not-found = темы с именем `{ $name }` нет: такого файла не существует, а встроенные темы: { $embedded }
theme-error-not-found-no-dir = темы с именем `{ $name }` нет: встроенные темы: { $embedded }
theme-error-extends-missing = она расширяет `{ $name }`, но это не тема из папки тем и не встроенная тема
theme-error-read = не удаётся прочитать: { $error }
theme-error-invalid = тема некорректна: { $detail }
theme-error-cycle = темы расширяют друг друга по кругу: { $chain }
theme-hint-env = Чтобы запустить TUI, уберите `NUDO_TUI_THEME` или задайте другую тему.
theme-hint-file = Чтобы запустить TUI, выполните `nudo config unset tui.theme` или задайте в `tui.theme` другую тему.
theme-hint-default = Чтобы запустить TUI, исправьте этот файл или удалите его.
theme-detail-missing-key = отсутствует ключ `{ $key }`
theme-detail-missing-table = отсутствует таблица `{ $key }`
theme-detail-colour = `{ $key }` должен быть цветом, а не именем из палитры
theme-detail-amount = `{ $key }` должен быть от 0 до 1
theme-detail-fallback = для `{ $key }` нужен `fallback` или `fallback_256`
theme-detail-task-link = для `{ $key }` нужен `fg` или один из `bold`, `italic` и `underlined`
theme-error-no-file = файла не существует
cli-theme-embedded = { $name } (встроенная)
cli-theme-user = { $name } ({ $path })
cli-theme-replaces = { $name } ({ $path }, заменяет встроенную)
cli-theme-valid = { $path }: тема корректна
cli-theme-show-background = { $name }: фон { $color } ({ $mode })
cli-theme-mode-dark = тёмный
cli-theme-mode-light = светлый
cli-theme-show-none = { $name }: нет собственного фона

## Task stages

stage-open = открыта
stage-planning = в планировании
stage-ready = готова
stage-in-progress = в работе
stage-on-review = на ревью
stage-needs-input = нужен ответ
stage-unknown = неизвестна

tui-help-dashboard = Панель управления (⚙)
tui-dashboard-tab-labels = Метки
tui-dashboard-tab-stats = Статистика
tui-dashboard-tab-factory = Фабрика
tui-dashboard-tab-settings = Настройки
tui-dashboard-hint-tabs = вкладки
tui-dashboard-hint-close = закрыть

# Drafts of the notes and comment inputs.
tui-draft-kept = Черновик сохранён; откройте его снова, чтобы продолжить
tui-draft-restored = Черновик восстановлен
tui-error-draft-kept = { $error }; текст сохранён как черновик
tui-notes-changed = Заметки изменились, пока вы их редактировали; ваш текст сохранён как черновик, откройте его снова, чтобы продолжить с текущими заметками
tui-dashboard-hint-move = перейти
tui-dashboard-hint-change = изменить
tui-dashboard-hint-remove = убрать
tui-settings-scope = Эти настройки действуют для всех проектов.
tui-settings-theme = Тема
tui-settings-density = Плотность
tui-settings-icons = Значки
tui-settings-icons-auto = Автоматически ({ $value })
tui-settings-key-hints = Подсказки клавиш
tui-settings-top-margin = Отступ сверху
tui-settings-top-margin-auto = Автоматически ({ $value })
tui-settings-density-compact = компактная
tui-settings-density-comfortable = свободная
tui-settings-on = вкл
tui-settings-off = выкл
tui-settings-fixed-by-env = задано через { $var }
tui-settings-fixed-status = { $var } задана в окружении, поэтому она имеет приоритет над файлом конфигурации.
tui-settings-no-config = Нет пути к файлу конфигурации, поэтому здесь ничего нельзя изменить.
tui-settings-help-theme = Цвета TUI.
tui-settings-help-density = Сколько места список оставляет между строками.
tui-settings-help-icons = Значки Nerd Font. Если ниже вы видите квадраты, установите Nerd Font и выберите её в терминале или отключите значки. В автоматическом режиме nudo отключает их в Terminal.app, если шрифт не Nerd Font.
tui-settings-help-key-hints = Показывает внизу клавиши списка задач; выключено — их строка отдаётся панелям, а ? по-прежнему открывает справку. Панель управления, поиск и всплывающие окна сохраняют свои.
tui-settings-help-top-margin = Оставляет сверху пустую строку, чтобы заголовок не касался панели вкладок терминала. В автоматическом режиме включается в Warp.
tui-settings-icons-sample = Пример:

tui-preview-task-normal = Обычная задача
tui-preview-task-selected = Выбранная задача
tui-preview-task-done = Выполненная задача
tui-preview-task-overdue = Просроченная задача
tui-preview-task-today = Задача на сегодня
tui-preview-task-label = Задача в работе
tui-preview-label = дизайн
tui-preview-markdown-text = **Жирный**, *курсив* и `код`
tui-preview-markdown-item = Элемент списка
tui-preview-markdown-quote = Цитата
tui-preview-comment = Комментарий к выбранной задаче
tui-preview-band = Полоса всплывающего окна
tui-preview-pill = метка

tui-stats-card-today = Сегодня
tui-stats-card-open = Открыто
tui-stats-card-week = Неделя
tui-stats-card-month = Месяц
tui-stats-card-active-days = Дни работы
tui-stats-card-streak = Серия
tui-stats-overdue = просрочено: { $count }
tui-stats-loading = Загрузка…
tui-stats-unsupported = На сервере нет статистики; обновите nudod
tui-stats-empty = Пока нет выполненных задач
tui-prompt-server-url = URL сервера
tui-prompt-server-url-hint = адрес сервера nudo
tui-settings-server = Сервер
tui-settings-server-local = Локальный
tui-settings-server-no-remote = Удалённый сервер не сохранён: enter, чтобы ввести его.
tui-settings-help-server = Где хранятся задачи nudo: Локальный — nudod на этой машине, который nudo запускает при необходимости, — или удалённый сервер. ← → проходят по Локальному и каждому удалённому серверу; enter добавляет сервер, который проверяется перед сохранением; d убирает выбранный с этого устройства. nudo использует его со следующего запуска.
tui-settings-server-saved = Сервер сохранён. Применится после перезапуска nudo.
tui-settings-server-not-nudo = { $url } отвечает, но это не сервер nudo.
tui-settings-server-needs-pairing = Этот сервер требует сопряжения: nudo login { $url } <код>
tui-settings-server-remove-question = Убрать с этого устройства удалённый сервер { $url } и его токен?
tui-settings-server-removed = { $url } убран с этого устройства. На сервере он остаётся сопряжённым.
tui-settings-server-local-not-removable = Локальный нельзя убрать.
tui-settings-server-not-in-use = не используется
tui-settings-server-not-paired = не сопряжён
tui-settings-server-added-unpaired = { $url } добавлен, но требует сопряжения: nudo login { $url } <код>

# The Stats tab's bars of completed tasks.
tui-stats-chart-weeks = По неделям
tui-stats-chart-months = По месяцам
tui-prompt-backup-dir = Папка резервных копий
tui-prompt-backup-dir-hint = абсолютный путь; пусто для значения по умолчанию
tui-settings-backup-dir = Папка резервных копий
tui-settings-help-backup-dir = Папка, где nudod хранит резервные копии. Пусто возвращает backups/ рядом с базой данных. Папка проверяется перед сохранением, а локальный nudod перезапускается, чтобы её использовать. Enter, чтобы ввести.
tui-settings-backup-dir-default = backups/ рядом с базой данных
tui-settings-backup-dir-not-utf8 = { $dir } не является корректным UTF-8.
tui-settings-backup-dir-relative = { $dir } не является абсолютным путём.
tui-settings-backup-dir-create = Не удаётся создать { $dir }: { $error }
tui-settings-backup-dir-write = Не удаётся записать в { $dir }: { $error }

# Dashboard settings: language
tui-settings-language = Язык
tui-settings-language-auto = Автоматически
tui-settings-help-language = Язык текста nudo, применяется сразу; автоматически следует локали (LC_ALL, LC_MESSAGES, LANG).

# Dashboard settings: comment author and nudod autostart
tui-prompt-author = Автор комментариев
tui-prompt-author-hint = имя автора ваших комментариев; пусто для имени системного пользователя
tui-settings-author = Автор комментариев
tui-settings-help-author = Имя, под которым пишутся ваши комментарии; применяется сразу. Пусто возвращает имя системного пользователя. Enter, чтобы ввести.
tui-settings-autostart = Запуск nudod
tui-settings-help-autostart = Запускает ли nudo локальный nudod, когда он нужен. Действует при следующем открытии nudo; выключение не останавливает уже работающий nudod (nudo stop). С удалённым сервером ничего не делает.

# Dashboard settings: the backup settings
tui-settings-backup-enabled = Автоматические копии
tui-settings-backup-keep = Сколько копий хранить
tui-settings-backup-days = Ежедневные копии, дней
tui-settings-backup-delay = Ожидание перед копией (с)
tui-prompt-backup-keep = Сколько копий хранить
tui-prompt-backup-days = Дней ежедневных копий
tui-prompt-backup-delay = Секунд до копии
tui-prompt-backup-number-hint = целое число; пусто для значения по умолчанию
tui-settings-help-backup-enabled = Делает ли nudod автоматические копии. Чтобы изменение вступило в силу, локальный nudod перезапускается. Enter, чтобы переключить.
tui-settings-help-backup-keep = Сколько последних копий хранить (по умолчанию 10). 0 считается как 1. Enter, чтобы ввести.
tui-settings-help-backup-days = Дополнительно хранить по одной копии в день столько дней (по умолчанию 30). 0 — без ежедневных копий. Enter, чтобы ввести.
tui-settings-help-backup-delay = Секунд без изменений перед копией (по умолчанию 300). 0 — копия после каждого изменения. Enter, чтобы ввести.
tui-settings-backup-off-note = копии выключены
tui-settings-background = Фон
tui-settings-background-terminal = фон терминала
tui-settings-background-theme = фон темы
tui-settings-help-background = Фон, на котором рисуется TUI: фон терминала (сохраняет его прозрачность, размытие или картинку) или собственный фон темы.
tui-settings-background-no-truecolor-note = фон терминала: нет 24-битного цвета
tui-settings-background-no-own-note = фон терминала: у темы его нет
tui-settings-backup-saved = Настройки копий сохранены. Применятся при запуске nudod.
tui-settings-backup-restarted = Настройки копий сохранены. Локальный nudod перезапущен.
tui-settings-backup-restart-yourself = Настройки копий сохранены. Автозапуск выключен: перезапустите локальный nudod сами.
tui-settings-backup-not-applied = Настройки копий сохранены в файле конфигурации, но локальный nudod их не подхватил.

cli-invalid-stage-id = недопустимый идентификатор этапа «{ $id }»: используйте строчные буквы, цифры и дефисы (до 32 символов)
cli-invalid-stage-tone = недопустимый тон этапа «{ $tone }»: используйте цвет терминала (red, bright-blue...), смешанный тон (orange, lime, teal, azure, violet, pink) или accent, success, warning, danger
cli-hint-no-project-stage = выполните `nudo init`, чтобы сделать этот каталог проектом, или используйте `--project`
cli-stage-col-id = id
cli-stage-col-name = имя
cli-stage-col-color = тёмная
cli-stage-col-light = светлая
cli-stage-blink = мигает
cli-stage-init-already = у проекта уже есть этапы помимо open и needs-input; ничего не записано
cli-stage-exists = в проекте уже есть этап «{ $id }»
cli-stage-edit-nothing = нечего менять: укажите --name, --color, --color-light или --blink (или их формы --no-)
cli-stage-mv-itself = этап нельзя поставить рядом с самим собой («{ $id }»)
cli-stage-open-first = этап «open» всегда идёт первым
cli-hint-stage-not-in-project = этапы проекта показывает `nudo stage ls`; фабрику настраивают `nudo stage init` или `nudo stage add <id>`
cli-hint-stage-in-use = укажите, куда перейдут его задачи, через `--to <этап>`, или `--to none`, чтобы оставить их без этапа
error-stage-not-in-project = «{ $stage }» не является этапом этого проекта (его этапы: { $valid })
error-stage-in-use = на этапе «{ $stage }» ещё остались задачи: { $tasks }
error-notes-changed = заметки задачи { $task } изменились с момента чтения
cli-hint-notes-changed = прочитайте `notes_md` и `notes_hash` заново через `nudo show <задача> --json`, повторите правку на новых заметках и попробуйте снова
error-mandatory-stage = этап «{ $stage }» обязателен: он есть у каждого проекта
error-invalid-stage-id = недопустимый идентификатор этапа: «{ $id }»
error-too-many-stages = в проекте не больше { $max } этапов

## TUI: вкладка Factory панели проекта

tui-factory-none = В этом проекте ещё нет фабрики.
tui-factory-about = Фабрика передаёт задачи агентам по этапам: задача переходит от этапа к этапу по мере планирования, работы и проверки. В каждом проекте есть «открыта» и «нужен ответ»; шаблон добавляет остальное.
tui-factory-apply = применить этот шаблон
tui-factory-other-flows = Другие потоки, которые можно собрать с помощью a, del и j/k:
tui-factory-flow-short = Open › Planning › In progress › On review
tui-factory-flow-long = Open › Planning › In progress › Agent review › Pull request
tui-factory-unsupported = Сервер не умеет настраивать этапы; обновите nudod
tui-factory-mandatory = «{ $name }» обязателен: он есть в каждом проекте
tui-confirm-delete-stage = Удалить этап { $name }? y/n
tui-confirm-delete-label = Удалить метку { $name }? Она будет снята со всех её задач (открыто: { $count }). y/n
tui-prompt-label-name = Название метки
tui-labels-tab-loading = Загрузка меток…
tui-labels-tab-none = В этом проекте нет меток: они создаются, когда их дают задаче
tui-label-updated = Метка { $name } обновлена
tui-label-deleted = Метка { $name } удалена
# Asked on `i` in the Factory tab of a project with stages of its own; `$name` is the project.
tui-confirm-reset-stages = Заменить этапы { $name } этапами шаблона? Задачи исчезающих этапов останутся без этапа. y/n
# Asked after `o` hands a task to a project with no factory; `$name` is the project.
tui-confirm-set-up-factory = Фабрика { $name } не готова: ни один агент не возьмёт задачу. Настроить её сейчас? y/n
tui-factory-template-already = Этапы уже совпадают с шаблоном
tui-picker-no-stage = Без этапа
tui-picker-stage-title = Перенести задачи этапа «{ $name }» в
tui-picker-stage-hint = enter перенести и удалить · esc отмена
tui-prompt-stage-name = Название этапа
tui-prompt-stage-name-hint = пусто, чтобы использовать id
tui-prompt-new-stage = Новый этап
tui-prompt-new-stage-hint = его id: строчные буквы, цифры и дефисы
tui-dashboard-hint-rename = имя
tui-dashboard-hint-animate = анимация
tui-dashboard-hint-color = цвет
# Heading of the popup that chooses the colour of a stage.
tui-color-heading = Цвет этапа
tui-color-heading-label = Цвет метки
# Foot of the colour popup while the keys are on the swatches: items split on " · ", key and what it does on the first space, so keep both.
tui-color-hint-swatches = ←↑↓→ выбрать · tab hex · enter сохранить · esc отмена
# Foot of the colour popup while the keys are in the hex field.
tui-color-hint-field = tab образцы · enter сохранить · esc отмена
# The hex field of the colour popup holds something that is not a colour.
tui-color-invalid = Не цвет: нужно шесть hex-цифр, например 5fffff
tui-dashboard-hint-add = добавить
tui-dashboard-hint-reorder = упорядочить
tui-dashboard-hint-delete = удалить
tui-dashboard-hint-template = шаблон

tui-invitations-heading = Приглашения
tui-invitations-hint = a принять · d отклонить
tui-invitations-keys = Ваши репозитории с этими ключами будут использовать проект:
tui-invitations-from = от { $user }
tui-invitation-accepted = Вы присоединились к проекту { $name }
tui-invitation-declined = Приглашение в проект { $name } отклонено
tui-invitation-gone = Приглашения в проект { $name } больше нет
tui-invitation-key-taken = У вас уже есть проект с одним из этих ключей
