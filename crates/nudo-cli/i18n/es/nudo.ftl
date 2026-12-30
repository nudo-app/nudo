# Texto visible de `nudo` en español (de España, tuteo). Un mensaje que falte aquí se
# muestra en inglés. Términos fijos: tarea, subtarea, proyecto, bandeja de entrada.
# Los textos de las pistas del pie son cortos: compiten por el ancho del terminal.

## Shared

inbox-name = Bandeja de entrada

## CLI: task output

cli-no-tasks = Sin tareas.
cli-due-overdue = vencida { $date }
cli-due-today = hoy
cli-due-tomorrow = mañana
cli-due-with-time = { $due } { $time }
cli-detail-id = id
cli-detail-project = proyecto
cli-detail-due = vence
cli-detail-done = hecha
cli-detail-stage = etapa
cli-deleted = Borrada { $id } { $title }
cli-comments-heading = Comentarios
cli-no-comments = Sin comentarios.
# Lo muestra `nudo notes history` cuando ningún cambio ha reemplazado aún las notas.
cli-no-notes-history = No hay versiones anteriores de las notas.
# El tamaño de una versión de las notas en `nudo notes history`.
cli-notes-chars = { $count ->
        [one] 1 carácter
       *[other] { $count } caracteres
    }
# `nudo notes history`: `$task` es lo que escribió el usuario, `$seq` el número de versión.
cli-notes-no-version = la tarea { $task } no tiene la versión { $seq } de sus notas
# `nudo notes restore`: `$seq` es la versión recuperada.
cli-notes-restored = Restauradas las notas de la versión { $seq }; las notas reemplazadas también quedan como una versión
cli-hint-notes-restore-changed = las notas cambiaron mientras se restauraban: mira `nudo notes history <tarea>` y vuelve a intentarlo
cli-invalid-notes-version = versión no válida '{ $version }': usa su número, como `3` o `v3`
cli-commented = Comentario { $id } añadido a { $task } { $title }
cli-comment-deleted = Borrado el comentario { $id }
cli-comment-edited = Editado el comentario { $id }
# Under a reply's header in `nudo comment ls` and `nudo show`: the comment it answers.
# `$id` is its short ID, `$author` who wrote it, `$excerpt` the start of its text.
cli-reply-to = ↳ a #{ $id }: «{ $excerpt }»
cli-reply-to-author = ↳ a #{ $id } · { $author }: «{ $excerpt }»
cli-reply-to-missing = ↳ a #{ $id }
# Last line of a question: whether it still waits. `$answer` is the start of the reply.
cli-question-open = pregunta · sin responder
cli-question-answered = pregunta · respondida con «{ $answer }»
cli-question-withdrawn = pregunta · retirada
# Notice in `nudo show`: `$count` questions of the task have no answer.
cli-open-questions =
    { $count ->
        [one] 1 pregunta sin responder
       *[other] { $count } preguntas sin responder
    }
# `nudo comment withdraw`: `$id` is the question as the user named it.
cli-comment-withdrawn = Retirada la pregunta { $id }
# `nudo edit --stage` on a task with open questions: `$questions` lists their short IDs.
error-open-questions = la tarea { $task } tiene preguntas abiertas ({ $questions })
cli-hint-open-questions = responde con `nudo comment add <tarea> --reply-to <pregunta>` o retírala con `nudo comment withdraw <pregunta>`
cli-nothing-to-change = nada que cambiar: usa --title, --due, --no-due, --notes, --append-notes, --prepend-notes, --parent, --no-parent, --project, --stage, --no-stage, --label o --unlabel
cli-parent-unsupported = el servidor es demasiado antiguo para cambiar la tarea madre; actualiza nudod
cli-subtask-moves-with-parent = una subtarea se mueve con su tarea madre
cli-hint-move-parent = mueve la tarea de primer nivel en su lugar: `nudo edit { $parent } --project <proyecto>`
cli-task-moved = movida a { $project }
cli-labels-unsupported = el servidor es demasiado antiguo para las etiquetas; actualiza nudod
cli-standup-yesterday = Ayer
cli-standup-friday = Viernes
cli-standup-weekend = Fin de semana
cli-standup-today = Hoy
cli-standup-tomorrow = Mañana
cli-standup-overdue-marker = [vencida]
cli-hint-no-project-add = ejecuta `nudo init` para convertir este directorio en un proyecto, o usa `--inbox`
cli-hint-no-project-ls = ejecuta `nudo init` para convertir este directorio en un proyecto, o usa `nudo ls --all`
cli-hint-no-project-search = ejecuta `nudo init` para convertir este directorio en un proyecto, o busca sin `--here`
cli-hint-no-project-labels = ejecuta `nudo init` para convertir este directorio en un proyecto, o usa `--project`

## CLI: projects

cli-no-projects = Sin proyectos.
cli-no-labels = Sin etiquetas.
cli-project-path-missing = (ruta no encontrada, mira `nudo link`)
cli-project-no-folder = sin carpeta
cli-project-git = { $name } es un repositorio git: ya es un proyecto.
cli-project-at = Proyecto { $name } en { $path }
cli-project-now-also-at = El proyecto { $name } ahora también está en { $path }
cli-project-now-at = El proyecto { $name } ahora está en { $path }
cli-project-renamed = { $old } renombrado a { $new }
cli-project-deleted = Proyecto { $name } borrado
cli-label-renamed = Etiqueta { $old } renombrada a { $new }
cli-label-recolored = La etiqueta { $name } ahora es { $color }
cli-label-deleted = Etiqueta { $name } borrada
cli-project-delete-inbox = la bandeja de entrada no se puede borrar
cli-confirm-delete-project = ¿Borrar el proyecto { $name } y { $tasks }? [y/N]
cli-confirm-required = borrar el proyecto { $name } necesita confirmación
cli-hint-confirm-yes = añade `--yes` para borrarlo sin preguntar
cli-cancelled = Cancelado
cli-project-inside = Está dentro del proyecto { $parent }, cuyas tareas se quedan allí.
cli-project-took-over = El repositorio ha absorbido estos proyectos; sus tareas solo aparecen en las vistas globales:
cli-project-keeps-nested = Estos proyectos que contiene conservan sus propias tareas:
cli-project-moved = '{ $path }' parece un proyecto que se ha movido
cli-project-has-remote = '{ $path }' tiene un remoto que pertenece al proyecto { $name }: encuentra su proyecto por sí mismo
cli-project-rekeyed = { $linked }
    Ahora sigue a { $key }
cli-project-link-inbox = la bandeja de entrada no tiene directorio y no se puede enlazar a uno
cli-project-not-found = no hay ningún proyecto llamado '{ $name }'
cli-label-not-found = no hay ninguna etiqueta llamada '{ $name }'
cli-project-ambiguous = varios proyectos se llaman '{ $name }'
cli-hint-see-projects = mira `nudo projects`
cli-hint-see-labels = mira `nudo labels`
cli-hint-use-id =
    usa su id:
      { $ids }
cli-hint-link-holder = para usar ese proyecto aquí, ejecuta `nudo link { $name }`
cli-hint-moved = si el proyecto se ha movido aquí, ejecuta { $commands }; si es nuevo, ejecuta `nudo init --new`
cli-or = { $left } o { $right }
cli-path-still-exists = '{ $path }' sigue existiendo
cli-path-not-of-project = '{ $path }' no es una ruta del proyecto '{ $name }'
cli-project-no-missing-path = el proyecto '{ $name }' no tiene ninguna ruta no encontrada en esta máquina
cli-project-several-missing-paths = el proyecto '{ $name }' tiene varias rutas no encontradas
cli-hint-choose-from =
    elige una con --from:
      { $paths }

## CLI: remote links

cli-links-heading = Enlaces
cli-no-links = Sin enlaces.
cli-link-kind-issue = incidencia
cli-link-kind-pull-request = pull request
cli-link-kind-link = página web
cli-link-state-open = abierto
cli-link-state-closed = cerrado
cli-link-state-merged = fusionado
cli-link-state-deleted = eliminado
cli-linked = { $task } { $title } enlazada a { $url }
# `nudo remote find` when no task links the item.
cli-remote-find-none = Ninguna tarea enlaza ese elemento.
# `nudo remote add`: heading of the list of the other tasks that link the item.
cli-linked-also = También lo enlazan:
cli-link-detached = Enlace { $id } quitado
error-ambiguous-link = el prefijo '{ $prefix }' coincide con más de un enlace

## CLI: dependencies

cli-depends-on-heading = Depende de
cli-blocks-heading = Bloquea a
# After the title of a blocked task in `nudo ls`.
cli-blocked-mark = (en espera)
# `nudo dep add` and `nudo dep rm`: `$task`/`$title` wait for `$on`/`$on_title`.
cli-dep-added = { $task } { $title } ahora depende de { $on } { $on_title }
cli-dep-exists = { $task } { $title } ya depende de { $on } { $on_title }
cli-dep-removed = { $task } { $title } ya no depende de { $on } { $on_title }
cli-reordered-before = Colocada { $task } { $title } antes de { $other } { $other_title }
cli-reordered-after = Colocada { $task } { $title } después de { $other } { $other_title }
error-dependency-self = la tarea { $task } no puede depender de sí misma
error-dependency-cycle = la tarea { $task } no puede depender de la tarea { $on }: sería un ciclo
error-dependency-missing = la tarea { $task } no depende de la tarea { $on }
error-reorder-self = la tarea { $task } no se puede colocar junto a sí misma
error-reorder-not-sibling = las tareas { $task } y { $other } no son hermanas: necesitan el mismo proyecto y la misma tarea madre

## CLI: devices

cli-no-devices = No hay dispositivos activos.
# `nudo device ls`: `$when` is a local date and time.
cli-device-created = creado { $when }
cli-device-last-used = último uso { $when }
cli-device-never-used = sin usar
# The mark on the device that made the request.
cli-device-current = este dispositivo
# `nudo device revoke`: `$name` is the device name and `$id` the end of its ID.
cli-device-revoked = Dispositivo { $name } revocado ({ $id })
# Same, for a device that was not in the list, named as the user named it.
cli-device-revoked-as-named = Dispositivo { $id } revocado
cli-device-revoked-current = Era el dispositivo que estás usando. Para recuperar el acceso, crea un código en el servidor con `nudod device add` y empareja este dispositivo.
# `nudo device add`: `$name` is the device name and `$when` the local date and time the code stops working.
cli-pairing-code = Código de emparejamiento para { $name }, de un solo uso y válido hasta { $when }:
# `nudo user invite`: `$name` is the name of the new user and `$when` the local date and time the code stops working.
cli-invitation-code = Invitación para { $name }, de un solo uso y válida hasta { $when }:
# `nudo user ls`: the mark on the admin.
cli-user-admin = administrador
# `nudo project share`: `$project` is the project, `$user` the user it was shared with and `$role` what they are on it.
cli-project-shared = Compartido { $project } con { $user } como { $role }
# `nudo project share` for a user who was a member already: `$user` is the user and `$project` the project.
cli-project-already-shared = { $user } ya es miembro de { $project }
# `nudo project unshare`: `$user` is no longer a member of `$project`.
cli-project-unshared = { $user } ya no está en { $project }
# `nudo project share`: `$user` was invited to `$project` and will be `$role` once they accept.
cli-project-invited = { $user } tiene una invitación a { $project } como { $role }. Se acepta con: nudo project accept
# `nudo project share` for a user who was invited already and has not accepted: `$user` is the user and `$project` the project.
cli-project-already-invited = { $user } ya tiene una invitación a { $project } y aún no la ha aceptado
# `nudo project members`: in place of the role of a user who was invited and has not accepted.
cli-member-invited = con invitación
# `nudo project invitations`: one line per project; `$project` is its name, `$user` shares it and `$keys` are the repo keys that will use it.
cli-project-invitation = { $project } de { $user } (claves: { $keys })
cli-project-invitation-no-folder = { $project } de { $user } (sin carpeta)
# `nudo project invitations` when there are none.
cli-no-project-invitations = No hay invitaciones
# `nudo project accept`: the user is now `$role` on `$project`; their repos with one of `$keys` use it.
cli-project-joined = Ahora eres { $role } de { $project }. Lo usan tus repositorios con estas claves: { $keys }
cli-project-joined-no-folder = Ahora eres { $role } de { $project }. No tiene carpeta: elígelo con --project
# `nudo project accept` asks before accepting: `$user` shares `$project`, and `$keys` are the repo keys that will use it. Ends in the [y/N] of the answer.
cli-project-accept-question = { $user } comparte { $project } contigo. Lo usarán tus repositorios con estas claves: { $keys }. ¿Aceptar? [y/N]
cli-project-accept-question-no-folder = { $user } comparte { $project } contigo. No tiene carpeta. ¿Aceptar? [y/N]
# Error of `nudo project accept` when there is nobody to ask: `$project` is the project and `$keys` the repo keys that would use it.
cli-project-accept-unconfirmed = tus repositorios con estas claves usarían { $project }: { $keys }
cli-project-accept-unconfirmed-no-folder = aceptar la invitación a { $project } necesita confirmación
# Hint after the error above.
cli-hint-accept-yes = Añade --yes para aceptarlas.
cli-hint-accept-yes-no-folder = Añade --yes para aceptarla.
# `nudo project decline`: `$project` is the project they will not join.
cli-project-declined = Invitación a { $project } rechazada
# Error: `$name` is what was typed for `nudo project accept` or `decline`.
cli-project-invitation-not-found = no hay ninguna invitación a un proyecto «{ $name }»
# Error: several invitations are to projects with the same name: `$name` is what was typed.
cli-project-invitation-ambiguous = hay varias invitaciones a proyectos llamados «{ $name }»
# `nudo projects`: the mark on a project with more than one member.
cli-project-shared-mark = compartido
# `nudo user rm`: `$user` is the user that was removed.
cli-user-removed = Usuario { $user } eliminado: sus proyectos compartidos pasaron al miembro más antiguo y el resto se purgará
# A user named on the command line (`nudo project share`) that the server does not have: `$name` is what was typed.
cli-user-not-found = no hay ningún usuario llamado '{ $name }'
# A fragment of an ID on the command line that fits several users: `$name` is what was typed.
cli-user-ambiguous = '{ $name }' coincide con varios usuarios
# Hint after a user that was not found: where to see the users.
cli-hint-see-users = mira `nudo user ls`
# What a user is on a project that they made (`nudo project members`, `nudo project share`).
cli-role-owner = propietario
# What a user is on a project that was shared with them.
cli-role-editor = editor
# `nudo device ls` on a server with several users: heads the list; `$name` is the user of the session that asks.
cli-devices-of = Sesiones de { $name }:
cli-pairing-login = En el dispositivo nuevo, ejecuta:
cli-pairing-scan = O escanea este código QR con la app de nudo:
# `$server` is the URL this client uses for the server.
cli-pairing-loopback = Este servidor está en { $server }, al que ningún otro dispositivo puede llegar, así que no hay código QR. Apunta este cliente a la dirección pública del servidor (`nudo config set server <url>`) y ejecuta el comando de nuevo.
# `nudo login`
cli-login-code-prompt = Código de emparejamiento:
cli-login-no-code = no se ha dado ningún código de emparejamiento
cli-login-bad-url = no es una dirección de servidor (debe empezar por http:// o https:// y no llevar query ni fragmento): { $url }
# `$device` is the name the device was given when its code was created.
cli-login-done = Sesión iniciada en { $server } como { $device }
# `$variable` is the name of an environment variable.
cli-login-env-overrides = aviso: { $variable } está definida en el entorno y tiene prioridad sobre lo que se acaba de guardar en el archivo de configuración
cli-hint-login-invalid-code = el código es incorrecto, ha caducado o ya se usó; crea uno nuevo con `nudo device add` o `nudod device add`
cli-hint-login-unsaved = el código ya se usó y no se guardó nada; crea uno nuevo y vuelve a intentarlo
# `$name` is what the user typed.
cli-device-ambiguous = varios dispositivos coinciden con '{ $name }'
# Hint: `$devices` is a list of devices, one per line, already indented.
cli-hint-device-choose =
    revoca uno por su ID:
      { $devices }
# Same as `error-ambiguous`, for a device ID prefix (`nudo device revoke`).
error-ambiguous-device = el prefijo '{ $prefix }' coincide con más de un dispositivo
# `$device` is what the user typed: no active device has that name or ID.
error-no-such-device = ningún dispositivo activo se llama ni tiene el ID '{ $device }'

## CLI: server

cli-stopped = nudod detenido en { $server }
cli-not-running = nudod no se está ejecutando en { $server }
cli-usage-all-alone = --all va solo o con `tui`; para un listado usa `nudo ls --all`
cli-no-project-at = no hay ningún proyecto en '{ $path }'
cli-offer-init =
    No hay ningún proyecto en { $path }.
    ¿Crear un proyecto en esta carpeta? [y/N]
## Errors nudod reports by code
error-not-found = no encontrado: { $what }
error-not-found-task = tarea no encontrada: { $reference }
error-not-found-project = proyecto no encontrado: { $reference }
error-not-found-comment = comentario no encontrado: { $reference }
error-not-found-link = enlace no encontrado: { $reference }
error-not-found-device = dispositivo no encontrado: { $reference }
error-not-found-label = etiqueta no encontrada: '{ $reference }'
error-not-found-project-path = ruta de proyecto no encontrada: '{ $reference }'
error-not-found-dependency = dependencia no encontrada: { $reference }
error-ambiguous = el prefijo '{ $prefix }' coincide con más de una tarea
error-id-too-short = el ID '{ $id }' es demasiado corto: usa al menos { $min } caracteres
error-invalid-id = ID no válido: '{ $id }'
error-title-empty = una tarea necesita un título
error-title-too-long = el título de una tarea puede tener como máximo { $max } caracteres (este tiene { $chars }); pon los detalles en las notas
error-parent-other-project = una subtarea debe estar en el mismo proyecto que su tarea madre
error-subtask-too-deep = solo se admite un nivel de subtareas
error-own-parent = una tarea no puede ser su propia tarea madre
error-under-own-subtask = una tarea no puede colgar de una de sus propias subtareas
error-parent-has-subtasks = una tarea con subtareas no puede pasar a ser subtarea
error-comment-empty = un comentario no puede estar vacío
error-label-added-and-removed = una etiqueta no puede añadirse y quitarse a la vez
error-unrecognized-date = fecha no reconocida: '{ $input }'
error-unrecognized-time = hora no reconocida: '{ $input }'
error-ambiguous-comment = el prefijo '{ $prefix }' coincide con más de un comentario
error-no-project = '{ $path }' no está dentro de un repositorio git ni de un proyecto inicializado
error-control-character-title = el título de una tarea no puede contener caracteres de control (se encontró { $char })
error-control-character-notes = las notas de una tarea no pueden contener caracteres de control, salvo saltos de línea y tabuladores (se encontró { $char })
error-control-character-project-name = el nombre de un proyecto no puede contener caracteres de control (se encontró { $char })
error-control-character-label = el nombre de una etiqueta no puede contener caracteres de control (se encontró { $char })
error-control-character-comment = un comentario no puede contener caracteres de control, salvo saltos de línea y tabuladores (se encontró { $char })
error-control-character-author = el autor de un comentario no puede contener caracteres de control (se encontró { $char })
error-control-character-device-name = el nombre de un dispositivo no puede contener caracteres de control (se encontró { $char })
error-control-character-stage-name = el nombre de una etapa no puede contener caracteres de control (se encontró { $char })
error-control-character-user-name = el nombre de un usuario no puede contener caracteres de control (se encontró { $char })
error-unauthorized = este dispositivo no tiene una sesión válida: falta el token o es desconocido (ejecuta `nudo login`)
error-session-revoked = la sesión de este dispositivo fue revocada (ejecuta `nudo login` para volver a emparejarlo)
error-invalid-code = este código de emparejamiento no es válido: puede ser incorrecto, haber caducado o estar ya usado
error-auth-disabled = este servidor no exige sesión, así que no tiene dispositivos que emparejar ni listar (define NUDO_TOKEN en el servidor)
error-too-many-attempts = demasiados intentos fallidos desde esta dirección: espera unos minutos y vuelve a intentarlo
error-payload-too-large = la petición es demasiado grande para el servidor (el límite es 1 MiB)
error-request-timeout = la petición tardó demasiado en llegar al servidor y no ha cambiado nada: inténtalo de nuevo

cli-err-no-log-dir = no se encuentra un directorio para el registro de nudod; define HOME
cli-err-create = no se puede crear { $path }: { $reason }
cli-err-open = no se puede abrir { $path }: { $reason }
cli-err-current-dir-gone = el directorio actual ya no existe; muévete a otro o usa --dir
cli-err-current-dir = no se puede leer el directorio actual: { $reason }
cli-err-write-output = no se puede escribir la salida: { $reason }
cli-err-read-code = no se puede leer el código de emparejamiento: { $reason }
cli-err-notes-create = no se puede crear el archivo de notas: { $reason }
cli-err-notes-read = no se puede leer el archivo de notas { $path }: { $reason }
cli-err-themes-dir = no se puede leer la carpeta de temas { $path }: { $reason }
cli-err-skill-no-dir = no se encuentra una carpeta de datos donde escribir la skill
cli-err-skill-write = no se puede escribir la skill en { $path }: { $reason }
cli-err-start-not-found = nudod no se está ejecutando en { $server } y no se ha podido iniciar: no se encuentra `{ $path }` junto a nudo ni en el PATH
cli-err-start = no se puede iniciar { $path }: { $reason }
cli-err-not-answering = nudod se ha iniciado pero no responde en { $server }; mira { $log }
cli-err-foreign-server = { $error }; puede que otro programa esté usando { $server }
cli-err-stop-remote = nudod en { $server } no está en esta máquina; detenlo donde se ejecuta
cli-err-stop-container = { $message }; si se ejecuta en un contenedor, detenlo con `docker compose stop`
cli-err-stop-timeout = nudod en { $server } no se ha detenido a tiempo
# `nudo upgrade` cuando no hay nada más nuevo, y `nudo upgrade --check` también. `$current` es la versión de nudo, como `X.Y.Z`.
cli-upgrade-up-to-date = nudo v{ $current } está al día
# Primera línea de `nudo upgrade --check` cuando hay una versión más nueva; siguen los comandos que se ejecutarían, uno por línea. `$current` y `$latest` son `X.Y.Z`; `$channel` es `homebrew`, `crates`, `installer` o `unknown` y se queda como está.
cli-upgrade-check-available = nudo v{ $latest } está disponible (tienes v{ $current }, instalado con { $channel })
# Lo que dice `nudo upgrade` antes de preguntar; siguen los comandos que se ejecutarán, uno por línea. Las mismas variables que `cli-upgrade-check-available`.
cli-upgrade-confirm = Actualizar nudo de v{ $current } a v{ $latest } (instalado con { $channel }). Esto ejecuta:
# La pregunta tras los comandos. Las respuestas que se aceptan son `y` y `yes` en todos los idiomas, así que `[y/N]` se queda.
cli-upgrade-prompt = ¿Continuar? [y/N]
# La respuesta a esa pregunta no fue un sí.
cli-upgrade-cancelled = No se ha cambiado nada.
# Final de `nudo upgrade`: la versión de nudo instalada y la del nudod que corre ahora, ambas `X.Y.Z`.
cli-upgrade-done = nudo v{ $nudo } · nudod v{ $nudod } en marcha
# Final de `nudo upgrade` cuando el nudod que responde no es la versión instalada. `nudo stop` es un comando y se queda.
cli-upgrade-done-stale-server = nudo v{ $nudo } está instalado, pero el nudod que corre es v{ $nudod }: páralo con `nudo stop` y ejecuta cualquier comando para arrancar el nuevo
# Final de `nudo upgrade` cuando no corría ningún nudod.
cli-upgrade-done-not-running = nudo v{ $nudo } está instalado; nudod no está en marcha, y el próximo comando arranca el nuevo
# Final de `nudo upgrade` con el autoarranque desactivado. `nudo stop` es un comando y se queda.
cli-upgrade-done-restart-yourself = nudo v{ $nudo } está instalado; el autoarranque está desactivado, así que el nudod antiguo sigue en marcha: páralo con `nudo stop` y arranca el nuevo tú mismo
# Final de `nudo upgrade` con un servidor en otra máquina; `$server` es su dirección.
cli-upgrade-done-remote = nudo v{ $nudo } está instalado. El servidor en { $server } no está en esta máquina: las notas de la versión dicen si hay que actualizarlo, y se hace donde corre
# Error de `nudo upgrade` cuando GitHub no dice cuál es la última versión.
cli-err-upgrade-no-latest = no se ha podido averiguar la última versión de nudo; revisa la conexión de red
# Error de `nudo upgrade` para una build que ningún canal instaló (una build de desarrollo, un archivo descargado a mano).
cli-err-upgrade-unknown-channel = nudo no sabe cómo se instaló (no fue con Homebrew, crates.io ni el script instalador), así que no puede actualizarse
# Error de uso de `nudo upgrade` sin terminal. `nudo upgrade -y` es un comando y se queda.
cli-err-upgrade-needs-yes = no hay terminal donde preguntar; ejecuta `nudo upgrade -y` para actualizar sin preguntar
# Error de `nudo upgrade` cuando un comando falla; `$command` es el comando, que se queda como está, y `$code` su código de salida.
cli-err-upgrade-step-failed = `{ $command }` falló con el código de salida { $code }; no se ejecutó nada más y nudod se dejó como estaba
# Error de `nudo upgrade`: `$command` no se pudo iniciar; `$reason` es la explicación del sistema.
cli-err-upgrade-spawn = no se pudo ejecutar `{ $command }`: { $reason }
# Error de `nudo upgrade`: `$url` es la dirección del instalador y `$reason` la explicación.
cli-err-upgrade-download = no se pudo descargar { $url }: { $reason }
# Error de `nudo upgrade` en Windows: `$path` es el propio archivo de nudo, que hay que renombrar para escribir el nuevo.
cli-err-upgrade-rename = no se pudo apartar { $path } para actualizarlo: { $reason }
cli-uninstall-dry-run = nudo uninstall ejecutaría:
cli-uninstall-confirm = Esto quita nudo y ejecuta:
cli-uninstall-confirm-purge = --purge borra también tus tareas, ajustes y copias de seguridad. Para guardar antes una copia, ejecuta `nudo export > nudo.json`.
cli-uninstall-prompt = ¿Desinstalar? [y/N]
cli-uninstall-cancelled = No se ha quitado nada.
cli-uninstall-kept = Tus tareas y ajustes siguen en estas carpetas (`--purge` las borra):
cli-uninstall-left = Se quedan donde están; bórralas tú si quieres:
cli-uninstall-done = nudo está desinstalado.
cli-uninstall-deferred = Cuando termine este comando se ejecutará `{ $command }`; cierra antes cualquier otro nudo.
cli-uninstall-remote = El servidor de { $server } no está en esta máquina y no se ha tocado; revoca este dispositivo desde otro con `nudo device revoke`.
cli-uninstall-container = El servidor corre en un contenedor y no se ha parado; páralo con `docker compose stop`.
cli-uninstall-server-still-running = Un servidor sigue respondiendo en { $server } (puede haberlo arrancado otro nudo); páralo tú.
cli-uninstall-skill-elsewhere = Si enlazaste la skill de nudo en las carpetas de otros agentes, quita también esos enlaces.
cli-err-uninstall-needs-yes = aquí nadie puede contestar la pregunta; ejecuta `nudo uninstall -y` para desinstalar sin preguntar
cli-err-uninstall-remove = no se pudo borrar { $path }: { $reason }
cli-err-uninstall-defer = no se pudo programar `{ $command }`: { $reason }
cli-err-uninstall-step-failed = `{ $command }` falló con el código de salida { $code }; no se ha quitado nada más
cli-error-label = error
cli-error-line = { $label }: { $message }
cli-hint-label = pista
cli-hint-line = { $label }: { $hint }
cli-err-unreachable = no se puede conectar con nudod en { $server }: { $reason }
cli-err-server-url = la URL del servidor no puede llevar query ni fragmento: { $url }
cli-err-server-too-old = el servidor en { $server } es demasiado antiguo para este comando (nivel de API { $have }, necesita { $need }); actualiza nudod
cli-err-no-valid-answer = respuesta no válida de nudod en { $server }: { $reason }
cli-err-gave-up = nudod en { $server } no volvió en { $seconds } s: { $reason }
cli-err-bad-response = respuesta incorrecta de nudod: { $reason }
cli-err-unexpected-response = respuesta inesperada de nudod: { $reason }
cli-err-answered = nudod ha respondido { $status }

## CLI: backup

cli-backup-disabled = Las copias de seguridad están desactivadas. Actívalas con `nudo config set backup.enabled true`.
cli-backup-folder = Carpeta
cli-backup-kept = Conservadas
cli-backup-latest = Última
cli-backup-saved = Guardada { $path } ({ $size })
cli-backup-kept-value =
    { $count } (las { $keep } más recientes + una al día durante { $days } { $days ->
        [one] día
       *[other] días
    })
cli-backup-last-error = Último error: { $error }
cli-backup-index-rebuilt = Índice de búsqueda reconstruido por última vez { $when }, tras una comprobación fallida
cli-backup-only-here-no-folders =
    Estas copias están solo en este disco. Para conservarlas en otro sitio,
    apunta backup.dir a una carpeta sincronizada o con copia de seguridad:
cli-backup-only-here-folders = Estas copias están solo en este disco. Carpetas sincronizadas con la nube aquí:
cli-backup-use-one = Para usar una: nudo config set backup.dir "<carpeta>/nudo"
cli-hint-backup-enable = actívalas con `nudo config set backup.enabled true`
cli-size-bytes = { $size } B
cli-size-kb = { $size } KB
cli-size-mb = { $size } MB

## CLI: config

cli-config-empty = { $path } está vacío o no existe. Claves:
cli-config-not-set = (sin definir)
cli-config-not-set-backup-dir = (sin definir; nudod usa backups/ junto a su base de datos)
cli-config-from-env = { $value } (de { $env })
cli-config-default = { $value } (por defecto)
cli-config-saved = Guardada { $key }.
cli-config-restarted = Reiniciado el nudod local para aplicarla.
cli-config-note-restart-yourself = Nota: nudod lee { $key } y el autoarranque está desactivado: reinicia tú el nudod local para aplicarla.
cli-config-saved-not-applied = { $key } está guardada en el archivo de configuración, pero el nudod local no la ha recogido.
cli-config-unknown-keys-ignored = { $keys }: claves desconocidas, ignoradas (¿escritas por otra versión de nudo?)
cli-config-note-remote = Nota: { $key } la lee nudod, que se ejecuta en { $server }; defínela allí.
cli-config-no-location = no se encuentra la ubicación del archivo de configuración; define HOME o NUDO_CONFIG
cli-config-remote-is-a-list = Los servidores remotos son una lista: `nudo login <url>` añade uno, la pestaña Ajustes del panel cambia entre ellos y los quita, o edita el archivo
cli-config-unknown-key =
    clave desconocida '{ $key }'. Claves conocidas:
    { $keys }
cli-config-cannot-read = no se puede leer { $path }: { $reason }
cli-config-invalid-file = { $path } no es válido: { $reason }
cli-config-invalid-result = resultado no válido: { $reason }
cli-config-cannot-create = no se puede crear { $path }: { $reason }
cli-config-cannot-write = no se puede escribir { $path }: { $reason }
cli-config-tmp-left = { $message }; el archivo temporal { $path } puede contener el token y no se ha podido eliminar ({ $reason }): bórralo a mano
cli-config-needs-bool = '{ $key }' admite true o false, no '{ $value }'
cli-config-needs-one-of = '{ $key }' admite { $values }, no '{ $value }'
cli-config-needs-number = '{ $key }' admite un número entero, no '{ $value }'

## CLI: watch

cli-hint-no-project-watch = ejecuta `nudo init` para convertir este directorio en un proyecto, o usa `nudo watch --all`
watch-task-created = tarea { $id } creada: { $title }
watch-task-updated = tarea { $id } actualizada: { $title }
watch-task-deleted = tarea { $id } eliminada
watch-project-updated = proyecto { $name } actualizado
watch-project-deleted = proyecto { $id } eliminado
watch-labels-changed = etiquetas del proyecto { $id } cambiadas
watch-comment = comentario en { $id } de { $author }: { $body }
watch-resync = resync: puede que se hayan perdido eventos
watch-lost = conexión perdida ({ $reason }); reintentando
watch-since-unsupported = el servidor no puede reanudar desde un cursor; se empieza de cero, puede que se hayan perdido eventos
watch-err-connect = no se pueden seguir los eventos: { $reason }

## TUI: views and sections

tui-view-today = Hoy
tui-view-upcoming = Próximas
tui-view-all = Todas
tui-view-inbox = { inbox-name }

tui-section-overdue = Vencidas
tui-section-today = Hoy
tui-section-upcoming = Próximas
tui-section-no-date = Sin fecha
tui-section-completed = Completadas
# Section header in the task list: tasks completed today.
tui-section-completed-today = Completadas hoy
# Section header in the task list: tasks completed yesterday.
tui-section-yesterday = Completadas ayer
tui-section-tomorrow = Mañana
tui-section-more = { $count } más

## TUI: list

tui-empty-list = No hay nada. Pulsa «a» para añadir una tarea.
tui-welcome-inbox = Aún no hay tareas. Un proyecto reúne las tareas de un repo git o de una carpeta: abre `nudo` dentro de un repo git y se crea solo, o ejecuta `nudo init` en una carpeta. Mientras tanto, pulsa «a» para añadir tareas a la bandeja de entrada.
tui-welcome-inbox-follow = Aún no hay tareas. Un proyecto reúne las tareas de un repo git o de una carpeta: enfoca un terminal en un repo git y su proyecto se abre aquí, o ejecuta `nudo init` en una carpeta. Mientras tanto, pulsa «a» para añadir tareas a la bandeja de entrada.
tui-welcome-project = Este es el proyecto de { $name }: aquí van las tareas de este repo o carpeta. Pulsa «a» para añadir la primera.
tui-empty-factory = No hay nada en la fábrica.
tui-empty-search = Ninguna tarea coincide con la búsqueda.
tui-loading = Cargando…
tui-start-retry = Pulsa r para reintentar o q para salir.
tui-start-quit = Pulsa q para salir.
tui-saving = Guardando… otros cambios quedarán en espera.

tui-header-labels-button = etiquetas
tui-header-factory-button = fábrica
tui-header-done = completadas: { $what }
tui-done-recent = hoy/ayer
tui-done-all = todas
tui-done-none = ninguna
tui-done-today = hoy
tui-done-shown = Tareas completadas: { $what }
tui-factory-on = Vista de fábrica: tareas por etapa
tui-factory-off = Vista habitual
tui-factory-hint = Este proyecto aún no tiene fábrica. Configúrala con p › 4 Fábrica.
tui-factory-hint-all = La fábrica se ve dentro de un proyecto: abre uno y pulsa f.
tui-factory-layout-auto = auto
tui-factory-layout-list = lista
tui-factory-layout-kanban = kanban
tui-factory-layout-set = Vista de fábrica: { $what }

## TUI: connection and header

tui-live-connecting = conectando
tui-live-unauthorized = no autorizado
tui-live-forbidden = prohibido
tui-live-blocked = bloqueado
# The session was revoked: the TUI stops trying.
tui-live-revoked = sesión revocada: ejecuta `nudo login`
tui-live-unreachable = servidor inaccesible
# Header: the server answered something that is not valid HTTP.
tui-live-transport = sin respuesta válida
# `$reason` is why the connection failed, as the HTTP client words it.
live-transport-reason = sin respuesta válida: { $reason }
tui-live-offline-http = sin conexión (HTTP { $code })
tui-live-offline = sin conexión
tui-server-local = local
# Header: the server speaks an older API level than this client.
tui-server-older = servidor antiguo
# Header: the server speaks a newer API level than this client.
tui-server-newer = servidor más nuevo
tui-update-available = v{ $version }
tui-update-installed = v{ $version }
tui-update-installer = vuelve a ejecutar el instalador: { $url }
tui-update-installers = vuelve a ejecutar los instaladores de nudo y nudod: { $url }
tui-project-git = git

## TUI: dates

tui-weekday-mon = lun
tui-weekday-tue = mar
tui-weekday-wed = mié
tui-weekday-thu = jue
tui-weekday-fri = vie
tui-weekday-sat = sáb
tui-weekday-sun = dom

tui-month-jan = ene
tui-month-feb = feb
tui-month-mar = mar
tui-month-apr = abr
tui-month-may = may
tui-month-jun = jun
tui-month-jul = jul
tui-month-aug = ago
tui-month-sep = sep
tui-month-oct = oct
tui-month-nov = nov
tui-month-dec = dic

tui-date-short = { $day } { $month }
tui-date-short-year = { $day } { $month } { $year }
tui-date-weekday-short = { $weekday } { $day } { $month }
tui-date-full = { $weekday } { $day } { $month } { $year }
tui-date-time = { $date } { $time }

tui-today = hoy
tui-tomorrow = mañana
tui-yesterday = ayer
tui-in-days =
    en { $count } { $count ->
        [one] día
       *[other] días
    }
tui-days-ago =
    hace { $count } { $count ->
        [one] día
       *[other] días
    }

## TUI: task detail

tui-field-id = id
tui-field-project = proyecto
tui-field-parent = madre
tui-field-due = vence
tui-field-created = creada
tui-field-done = hecha
tui-field-remote = remoto
tui-field-depends-on = depende
tui-field-blocks = bloquea
tui-field-stage = etapa
tui-field-waiting = espera
tui-pill-blocked = en espera
tui-link-state-open = abierto
tui-link-state-closed = cerrado
tui-link-state-merged = fusionado
tui-link-state-deleted = eliminado
tui-subtasks = Subtareas
tui-notes = Notas
tui-notes-empty = Aún no hay notas. Pulsa n para escribir.
tui-comments = Comentarios
tui-comment-button = + comentario

## TUI: footer, prompts and notices

tui-confirm-delete-project = ¿Borrar el proyecto { $name } y { $tasks }? y/n
tui-project-tasks =
    { $total ->
        [one] su única tarea
       *[other] sus { $total } tareas
    } ({ $parts })
tui-confirm-delete-task = ¿Borrar la tarea { $name }? y/n
tui-confirm-delete-comment = ¿Borrar el comentario { $name }? y/n
# What a question without buttons says once answered, or withdrawn.
tui-question-answered = respondida
tui-question-withdrawn = retirada
tui-question-send = Enviar
tui-confirm-delete-dependency = ¿Quitar la dependencia de { $name }? y/n
tui-confirm-delete-dependent = ¿Quitar que { $name } dependa de esta tarea? y/n
tui-confirm-delete-task-subtasks = ¿Borrar la tarea { $name } y { $subtasks }? y/n
tui-task-subtasks =
    { $total ->
        [one] su única subtarea
       *[other] sus { $total } subtareas
    } ({ $parts })
tui-count-open =
    { $count } { $count ->
        [one] pendiente
       *[other] pendientes
    }
tui-count-completed =
    { $count } { $count ->
        [one] completada
       *[other] completadas
    }

tui-prompt-add-subtask = Nueva subtarea
tui-prompt-add = Nueva tarea
tui-prompt-add-hint = enter añade, esc cancela
tui-prompt-add-dates-hint = enter añade, tab fechas, esc cancela
tui-prompt-add-labels-hint = enter añade, tab fechas y etiquetas, esc cancela
tui-prompt-add-row-hint = space aplica, enter añade, esc texto
tui-prompt-edit-hint = enter guarda, esc cancela
tui-prompt-edit-dates-hint = enter guarda, tab fechas, esc cancela
tui-prompt-edit-labels-hint = enter guarda, tab fechas y etiquetas, esc cancela
tui-prompt-edit-row-hint = space aplica, enter guarda, esc texto
tui-add-date-today = hoy
tui-add-date-tomorrow = mañana
tui-add-date-plus2d = +2d
tui-add-date-monday = lunes
tui-add-more =
    { $count ->
        [0] más…
       *[other] +{ $count } más…
    }
tui-prompt-title = Título
tui-prompt-due = Fecha
tui-prompt-due-hint = hoy, viernes, +3d, 2026-10-20; vacío la borra
tui-prompt-notes = Notas
tui-prompt-comment = Comentario
# Prompt of the input of a reply to a comment (`R` on a highlighted one).
tui-prompt-reply = Responder
tui-prompt-edit-comment = Editar comentario
tui-prompt-notes-hint = enter guarda, alt+enter o ctrl+j para nueva línea
tui-prompt-project-name = Nombre del proyecto

tui-elsewhere-created =
    +{ $count } { $count ->
        [one] tarea
       *[other] tareas
    } en { $name }
tui-elsewhere-changed =
    { $count } { $count ->
        [one] tarea cambiada
       *[other] tareas cambiadas
    } en { $name }

tui-undoable = { $message }, u para deshacer
tui-undone = Deshecho: { $what }
tui-copied = Copiado
tui-link-gone = Esa tarea ya no está
tui-history-empty = No hay a dónde volver
tui-no-links = Aquí no hay enlaces
tui-link-copied-ssh = Enlace copiado: por SSH, nudo no puede abrirlo en tu máquina
tui-link-ask-runs = Abrir { $path } puede ejecutar algo. ¿Abrirlo? y/n
tui-link-ask-elsewhere = { $path } está en otro equipo. ¿Abrirlo? y/n
tui-link-file-gone = Ese archivo ya no está
tui-link-open-failed = No se pudo abrir el enlace: { $error }
tui-settings-reload-failed = No se pudieron recargar los ajustes, se mantienen los anteriores: { $error }
tui-undone-more = Deshecho: { $what }, u para deshacer más
tui-undo-done = completado
tui-undo-delete = borrado
tui-undo-move = movimiento
tui-undo-reparent = cambio de tarea madre
tui-undo-due = cambio de fecha
tui-undo-labels = cambio de etiquetas
tui-undo-many = { $count } cambios
tui-nothing-to-undo = Nada que deshacer

tui-task-done = Completada: { $title }
tui-task-reopened = Reabierta: { $title }
tui-task-added = Añadida { $id }
tui-task-moved = Movida a { $project }
tui-selection-count = { $count } tareas seleccionadas · m mover · del borrar · esc quitar
tui-tasks-moved-many = { $count } tareas movidas
tui-labels-title-many = { $count } tareas
tui-labels-saved-many = Etiquetas guardadas en { $count } tareas
tui-stage-open-set-many = { $count } pasadas a los agentes (abiertas)
tui-stage-needs-input-set-many = { $count } necesitan respuesta otra vez: tienen preguntas abiertas
tui-stage-open-cleared-many = { $count } retiradas de los agentes
tui-stage-skipped-many = { $count } se quedan como estaban
tui-task-nested = Ahora es subtarea de «{ $parent }»
tui-task-unnested = Ahora es una tarea de primer nivel
tui-task-deleted = Borrada
tui-confirm-delete-tasks = ¿Borrar { $count } tareas? y/n
tui-confirm-delete-tasks-subtasks = ¿Borrar { $count } tareas y { $subtasks }? y/n
tui-tasks-subtasks =
    { $total ->
        [one] su única subtarea
       *[other] sus { $total } subtareas
    } ({ $parts })
tui-tasks-deleted-many = { $count } tareas borradas
tui-project-renamed = Renombrado a { $name }
tui-project-deleted = Borrado { $name }
tui-delete-dropped = No se inició el borrado de { $name }: pulsa del otra vez
tui-due-set = Vence { $date }
tui-due-cleared = Fecha borrada
tui-stage-open-set = Pasada a los agentes (abierta)
tui-stage-open-set-issue = Pasada a los agentes (abierta); su incidencia { $issue } sigue abierta en la forja
tui-stage-open-cleared = Retirada de los agentes
tui-stage-needs-input-set = Necesita respuesta otra vez: tiene preguntas abiertas
tui-notes-saved = Notas guardadas
tui-comment-added = Comentario añadido
tui-comment-added-ready = Comentario añadido. La tarea está lista: pulsa o para devolverla a abierta
tui-comment-added-open = Respuesta enviada: no quedan preguntas, la tarea vuelve a abierta
tui-comment-edited = Comentario editado
tui-comment-deleted = Comentario borrado
tui-dependency-added = Dependencia añadida
tui-dependency-removed = Dependencia quitada
tui-labels-saved = Etiquetas guardadas
tui-label-removed = Etiqueta { $name } quitada
tui-label-filter-set = Tareas con las etiquetas { $labels }
tui-label-filter-cleared = Filtro de etiquetas quitado

tui-error-inbox-rename = La bandeja de entrada no se puede renombrar
tui-error-inbox-delete = La bandeja de entrada no se puede borrar
tui-error-no-move-target = No hay a dónde moverla
tui-error-no-depend-target = No hay otra tarea abierta de la que depender
tui-error-open-completed = Una tarea completada no se puede abrir a los agentes
tui-error-open-in-stage = Su etapa es «{ $stage }»: solo se puede alternar una tarea sin etapa o en una etapa «necesita respuesta», «abierta» o «lista»
tui-error-parent-unsupported = Este nudod no admite cambiar la tarea madre; actualízalo
tui-error-has-subtasks = Esa tarea tiene subtareas, así que no puede serlo
tui-add-parent-gone = La tarea de la que colgaba ya no está aquí: se ha descartado la subtarea
tui-edit-row-gone = La tarea ha salido de la lista: se ha descartado la edición
tui-error-title-empty = el título está vacío
tui-error-completed-no-order = Las tareas completadas no tienen orden manual
tui-error-order-in-project = El orden se define dentro de un proyecto; abre uno
tui-error-order-by-due = Vencidas y Próximas se ordenan por fecha
tui-error-order-by-stage = Las tareas de una etapa se ordenan por cuándo entraron en ella
tui-error-order-in-search = Los resultados van por relevancia; borra antes la búsqueda
tui-error-task-not-found = tarea no encontrada
tui-error-comment-not-found = comentario no encontrado
tui-error-add-failed = No se ha podido añadir «{ $title }»: { $error }
tui-error-unsent-text = Sin guardar: «{ $text }»
tui-error-unsent = Lo que hiciste después del guardado fallido no se guardó
tui-error-worker = el proceso en segundo plano se ha detenido; reinicia nudo
# Printed after leaving with a second ctrl+c while a save had not ended.
tui-write-unknown = Has salido con un guardado en curso: puede haber llegado al servidor o no.
tui-write-no-answer = El guardado se ha quedado sin respuesta: puede haber llegado al servidor o no.
tui-error-terminal = no se puede iniciar la interfaz de terminal: { $error }
tui-background-panic = un hilo en segundo plano de nudo ha fallado: { $message }
tui-error-editor-exited = { $program } ha terminado con { $status }; nada guardado
tui-error-editor-run = no se puede ejecutar { $program }: { $error }
tui-confirm-upgrade = ¿Actualizar nudo y nudod ahora? y/n
tui-confirm-upgrade-drafts =
    ¿Actualizar nudo y nudod ahora? { $count ->
        [one] Se perderá 1 borrador sin guardar
       *[other] Se perderán { $count } borradores sin guardar
    }. y/n
tui-confirm-relaunch = ¿Reiniciar nudo ahora? y/n
tui-confirm-relaunch-drafts =
    ¿Reiniciar nudo ahora? { $count ->
        [one] Se perderá 1 borrador sin guardar
       *[other] Se perderán { $count } borradores sin guardar
    }. y/n
tui-upgrade-press-key = La actualización no ha funcionado. Pulsa una tecla para volver a nudo.
tui-error-upgrade-exited = la actualización ha terminado con { $status }
tui-error-upgrade-run = no se puede ejecutar { $program }: { $error }
tui-error-upgrade-exe = no se encuentra el programa nudo que actualizar
tui-error-relaunch = nudo se ha actualizado, pero { $program } no ha vuelto a arrancar: { $error }

tui-editing-notes =
    Editando las notas de «{ $title }» en { $editor }.
    Guarda y cierra el archivo para volver a nudo.

tui-editing-comment =
    Editando un comentario de «{ $title }» en { $editor }.
    Guarda y cierra el archivo para volver a nudo.

## TUI: pickers and help

tui-picker-no-match = Sin coincidencias
tui-picker-move-title = Mover «{ $title }»
tui-picker-move-hint = enter mover · esc cancelar
tui-picker-move-many-title = Mover { $count } tareas
tui-picker-theme-title = Tema
tui-picker-theme-hint = enter fijar · esc restaurar
tui-picker-theme-note = ◐ oscuro · ◑ claro · sin marca: sigue al terminal
tui-picker-factory-layout-title = Disposición de la fábrica
tui-picker-factory-layout-hint = enter aplicar · esc cerrar
tui-picker-factory-layout-note = auto: kanban si caben tres columnas
# Rows of the move picker: `$title` is a task to move under, `$name` a project.
tui-picker-no-parent = Sin tarea madre
tui-picker-parent = Dentro de: { $title }
tui-picker-project = Proyecto: { $name }
tui-picker-depend-title = Hacer que «{ $title }» dependa de
tui-picker-depend-hint = enter añadir · esc cancelar
tui-labels-heading = Asignar etiquetas
tui-labels-hint = space marcar · enter guardar · esc cancelar
tui-labels-hint-typed = ↓ elegir · enter guardar · esc cancelar
tui-labels-draft-hint = space marcar · enter listo · esc cancelar
tui-labels-draft-hint-typed = ↓ elegir · enter listo · esc cancelar
tui-labels-create = Crear «{ $name }»
tui-labels-none = Este proyecto aún no tiene etiquetas: escribe una
tui-label-filter-title = Filtrar por etiquetas
tui-label-filter-hint = space marcar · enter filtrar · esc cancelar
tui-label-filter-hint-typed = ↓ elegir · enter filtrar · esc cancelar
tui-label-filter-none = No hay etiquetas por las que filtrar

# The `esc` at the right of a popup's heading.
tui-popup-esc = esc
# Heading of the help popup.
tui-help-heading = Teclas
tui-help-group-navigation = Navegación
tui-help-group-views = Vistas
tui-help-group-tasks = Tareas
tui-help-group-notes = Notas y comentarios
tui-help-group-labels = Etiquetas y búsqueda
tui-help-group-screen = Pantalla
tui-help-group-general = General
# Keys at the foot of the help popup when everything fits.
tui-help-hint = esc cerrar
# Keys at the foot of the help popup when it scrolls.
tui-help-hint-scroll = ↑↓ desplazar · esc cerrar
# Heading of the release notes popup after an update. $version is the version, such as 0.3.0.
tui-news-heading = Novedades de v{ $version }
# Heading of the release notes popup when it tells about several versions, each under its own number.
tui-news-heading-many = Novedades
# Keys at the foot of the release notes popup when everything fits.
tui-news-hint = enter ok
# Keys at the foot of the release notes popup when it scrolls.
tui-news-hint-scroll = ↑↓ desplazar · enter ok
# Release notes popup, opened with `w`, when no version has notes yet.
tui-news-empty = Aún no hay nada que mostrar.
# Release notes of 0.3.0, shown in the news popup: a title and a line or two for each change.
news-0-3-0-1-title = `nudo upgrade` actualiza nudo
news-0-3-0-1-body = Actualiza nudo y nudod por el canal con el que se instalaron (Homebrew, cargo o el instalador) y reinicia el servidor local. `u` en el diálogo de versiones (`v`) lo hace desde la TUI y la vuelve a abrir en el mismo sitio.
news-0-3-0-2-title = nudo abierto detecta las actualizaciones
news-0-3-0-2-body = Si el binario se actualiza con la TUI abierta, la cabecera muestra ↻ y la nueva versión. Pulsa `r` en el diálogo de versiones (`v`) para reiniciarla.
news-0-3-0-3-title = Más colores de etapa y una fábrica más limpia
news-0-3-0-3-body = El selector de color de etapa ofrece 18 colores fijos más, y la vista de fábrica oculta las etapas sin tareas.
news-0-3-1-1-title = El tema por defecto toma los colores de nudo
news-0-3-1-1-body = El acento es el verde lima del logo y los enlaces de las notas, su cian. Con `nudo config set tui.background theme` la TUI se dibuja además sobre el fondo oscuro del logo.
news-0-4-0-1-title = Las etapas de la fábrica responden al ratón y a `e`
news-0-4-0-1-body = En la pestaña Fábrica del panel de control, un clic en una etapa la selecciona y `e` (o doble clic) la renombra; `open` siempre queda la primera. Las etiquetas también se renombran con `e`.
news-0-4-0-2-title = La fábrica es de cada proyecto
news-0-4-0-2-body = La vista de fábrica y su botón de la cabecera solo aparecen dentro de un proyecto. Al entregar con `o` una tarea sin etapa a los agentes, en un proyecto con etapas pero sin fábrica, se ofrece configurarla.
news-0-4-0-3-title = `-` adelanta la fecha un día
news-0-4-0-3-body = `-` adelanta un día la fecha de vencimiento, lo contrario de `+`, aunque la tarea quede vencida. Para volver atrás, `-` pasa a `'`.
news-0-4-1-1-title = `nudo uninstall` quita nudo
news-0-4-1-1-body = `nudo uninstall` para el servidor local y quita nudo y nudod por la misma vía con la que se instalaron. Tus tareas se quedan salvo que añadas `--purge`; `--dry-run` enseña lo que haría.
news-0-4-2-1-title = El panel lateral crea el proyecto
news-0-4-2-1-body = El panel lateral (`nudo --follow`, el del mod de Herdr) ahora crea y abre el proyecto de un repositorio git que aún no tiene ninguno, igual que `nudo` a secas.
news-0-4-2-2-title = Un inicio más tranquilo fuera de un proyecto
news-0-4-2-2-body = Fuera de cualquier proyecto, nudo arranca en la bandeja de entrada (`nudo -a` sigue abriendo Todas). Un usuario nuevo sin tareas recibe una bienvenida en la bandeja y en un proyecto vacío, y la barra lateral dice «Sin proyectos» cuando no hay ninguno.
news-0-4-3-1-title = La CLI se viste con tu tema
news-0-4-3-1-body = `nudo ls`, `search`, `standup`, `show` y los demás listados usan los colores del tema de la TUI, con tablas, símbolos y notas en Markdown, y cada escritura se confirma con ✓. En un pipe, con `NO_COLOR` o con `--json`, la salida no cambia. `nudo config` ya no muestra tu token.
news-0-4-3-2-title = Marca varias tareas a la vez
news-0-4-3-2-body = `shift+↑` y `shift+↓` (o un clic con una tecla modificadora) marcan un rango de tareas; `m` las mueve todas y `del` las borra con una sola pregunta y un solo deshacer.
news-0-4-3-3-title = Un proyecto para una carpeta nueva
news-0-4-3-3-body = Al abrir `nudo` en una carpeta que no está en ningún proyecto, pregunta si quieres crear uno allí, como hace `nudo init`.
news-0-4-3-4-title = `nudo watch` sigue donde lo dejó
news-0-4-3-4-body = `nudo watch --json --since <cursor>` continúa tras el último evento que mostró, sin perder ninguno.
news-0-5-0-1-title = Comparte un proyecto con otras personas
news-0-5-0-1-body = En tu propio servidor, invita a alguien con `nudo user invite ana` y comparte un proyecto con `nudo project share ana`. Esa persona acepta con `nudo project accept` o con `I` en la TUI. Cada usuario ve solo sus proyectos y los que comparten con él.
news-0-5-0-2-title = La fábrica en kanban
news-0-5-0-2-body = En un terminal ancho, la vista de fábrica dibuja ahora una columna por etapa. `F` elige entre auto, lista y kanban.
news-0-5-0-3-title = Subtareas a cualquier nivel
news-0-5-0-3-body = Una subtarea puede tener sus propias subtareas, a cualquier nivel. La TUI muestra tres niveles a la vez y cuenta las tareas abiertas que hay debajo, como `+3`.
news-0-5-0-4-title = Cualquier proyecto por su nombre
news-0-5-0-4-body = `nudo add --project <nombre>` y `nudo ls -p <nombre>` funcionan con un proyecto desde cualquier carpeta.
news-0-5-0-5-title = La base de datos cambia de formato
news-0-5-0-5-body = `nudod` la convierte la primera vez que arranca, y una versión anterior ya no puede abrirla. Al pararse deja una copia de seguridad, así que páralo antes de actualizar.

tui-versions-heading = Versiones
tui-versions-hint = esc cerrar
tui-versions-hint-scroll = ↑↓ desplazar · esc cerrar
tui-versions-hint-copy = u actualizar · y copiar · esc cerrar
tui-versions-hint-copy-scroll = ↑↓ desplazar · u actualizar · y copiar · esc cerrar
tui-versions-hint-relaunch = r reiniciar · esc cerrar
tui-versions-hint-relaunch-scroll = ↑↓ desplazar · r reiniciar · esc cerrar
tui-versions-installed = nudo v{ $version } ya está instalado en el disco. Este sigue siendo la versión antigua: reinícialo para usar la nueva.
tui-versions-command = Para actualizar, ejecuta:
tui-versions-not-connected = sin conexión
tui-versions-copied = Comando de actualización copiado
tui-versions-copied-part = Selección copiada
tui-versions-differs = El servidor y este nudo son de versiones distintas pero hablan el mismo nivel de API, así que funcionan juntos.
tui-versions-older-local = El servidor de esta máquina es más antiguo que este nudo y habla un nivel de API anterior. Actualízalo con el comando de abajo.
tui-versions-older-local-restart = El servidor de esta máquina habla un nivel de API anterior ({ $server }) al de este nudo ({ $nudo }). Páralo con `nudo stop` y ejecuta cualquier comando para arrancar el instalado. Si sigue siendo más antiguo, actualiza el nudod instalado aquí.
tui-versions-older-remote = El servidor corre en otra máquina y habla un nivel de API anterior al de este nudo. Se actualiza donde corre; nudo no puede hacerlo desde aquí.
tui-versions-newer = El servidor habla un nivel de API más nuevo que este nudo. Actualiza nudo con el comando de abajo.
tui-versions-newer-unreleased = El servidor habla un nivel de API más nuevo ({ $server }) que este nudo ({ $nudo }), pero no se conoce ninguna versión publicada de nudo más nueva. Puede que el servidor sea una compilación sin publicar. Puedes seguir usando este nudo y actualizarlo cuando salga la próxima versión.
tui-versions-newer-no-command = El servidor habla un nivel de API más nuevo ({ $server }) que este nudo ({ $nudo }).
tui-versions-unknown = Sin conexión con el servidor, así que no se conoce su versión.

## TUI: key hints in the footer

tui-hint-navigate = navegar
tui-hint-close = cerrar
tui-hint-clear = limpiar
tui-hint-done = completar
tui-hint-undone = reabrir
tui-hint-open = abrir
tui-hint-take-back = retirar
tui-hint-fold = plegar
tui-hint-unfold = desplegar
tui-hint-add = añadir
tui-hint-edit = editar
tui-hint-rename = renombrar
tui-hint-due = fecha
tui-hint-notes = notas
tui-hint-comment = comentar
tui-hint-delete = borrar
tui-hint-completed = completadas
tui-hint-search = buscar
# Footer hint on `s` with the focus on the sidebar: search the projects. Also the faint word in the field while it is empty.
tui-hint-search-projects = buscar proyectos
tui-search-hint = enter mantener · esc borrar · ↑↓ resultados
# Footer hints while the sidebar's search is typed: `enter` opens the project highlighted, `esc` closes the search, the arrows choose. Items are split on " · ", and each into its key and what it does on its first space.
tui-sidebar-search-hint = enter abrir · esc cerrar · ↑↓ elegir
tui-sidebar-no-projects = Sin proyectos
tui-hint-help = ayuda
tui-hint-reply = responder
tui-hint-reorder = reordenar

## TUI: help popup

tui-help-move = Navegar entre tareas y paneles
tui-help-top-bottom = Inicio / final
tui-help-next-view = Vista siguiente / anterior
tui-help-views = { tui-view-today }, { tui-view-upcoming }, { tui-view-all }, { tui-view-inbox }
tui-help-home = Proyecto inicial
tui-help-close = Cerrar tarea, limpiar búsqueda
tui-help-links = Enlace siguiente / anterior; enter lo sigue
tui-help-go-back = Volver tras seguir un enlace
tui-help-done = Completar / reabrir
tui-help-open = Pasar a los agentes / retirar
tui-help-fold = Plegar subtareas o sección (⏵ ⏷ ⏶)
tui-help-add = Añadir tarea/subtarea (@vie: fecha)
tui-help-edit = Editar título (detalle: comentario; barra lateral: nombre)
tui-help-due = Fecha: hoy, vie, +3d…
tui-help-due-today = Vence hoy
tui-help-postpone = Aplazar un día
tui-help-bring-forward = Adelantar un día
tui-help-notes = Notas rápidas (varias líneas: $EDITOR)
tui-help-notes-editor = Notas en $EDITOR
tui-help-comment = Añadir un comentario
tui-help-reply = Responder a un comentario
tui-help-move-task = Mover a otra tarea o proyecto
tui-help-select-range = Marcar un rango de tareas
tui-help-depend = Depender de otra tarea
tui-help-labels = Añadir o quitar etiquetas (tarea abierta: también l)
tui-help-label-filter = Filtrar por etiquetas (esc lo quita)
tui-help-delete = Borrar (barra lateral: proyecto)
tui-help-reorder = Bajar / subir tarea
tui-help-undo = Deshacer el último cambio
tui-help-cycle-done = Completadas: hoy/ayer, todas, ninguna…
tui-help-factory = Vista de fábrica: tareas agrupadas por etapa
tui-help-factory-layout = Disposición de la fábrica: auto, lista o kanban
tui-help-search = Buscar (barra lateral: proyectos; esc limpia)
tui-help-help = Ayuda
# Help popup: `w` shows what changed in the latest version.
tui-help-news = Novedades
tui-help-versions = Versiones y cómo actualizarlas
tui-help-invitations = Invitaciones a proyectos
tui-help-sidebar = Mostrar / ocultar barra lateral
tui-help-maximize = Panel a pantalla completa / volver
tui-help-ids = Mostrar / ocultar IDs de tarea
tui-help-quit = Salir

theme-embedded = tema integrado `{ $name }`
theme-error-name = `{ $name }` no es un nombre de tema válido: usa letras, dígitos, `-` y `_`
theme-error-not-found = no hay ningún tema llamado `{ $name }`: ese archivo no existe y los temas integrados son { $embedded }
theme-error-not-found-no-dir = no hay ningún tema llamado `{ $name }`: los temas integrados son { $embedded }
theme-error-extends-missing = extiende `{ $name }`, que no es un tema de la carpeta de temas ni uno integrado
theme-error-read = no se puede leer: { $error }
theme-error-invalid = el tema no es válido: { $detail }
theme-error-cycle = los temas se extienden entre sí en un bucle: { $chain }
theme-hint-env = Para iniciar la TUI, quita `NUDO_TUI_THEME` o ponlo a otro tema.
theme-hint-file = Para iniciar la TUI, ejecuta `nudo config unset tui.theme` o pon `tui.theme` a otro tema.
theme-hint-default = Para iniciar la TUI, corrige ese archivo o bórralo.
theme-detail-missing-key = falta la clave `{ $key }`
theme-detail-missing-table = falta la tabla `{ $key }`
theme-detail-colour = `{ $key }` debe ser un color, no el nombre de una entrada de la paleta
theme-detail-amount = `{ $key }` debe estar entre 0 y 1
theme-detail-fallback = `{ $key }` necesita un `fallback` o un `fallback_256`
theme-detail-task-link = `{ $key }` necesita un `fg` o uno de `bold`, `italic` y `underlined`
theme-error-no-file = el archivo no existe
cli-theme-embedded = { $name } (integrado)
cli-theme-user = { $name } ({ $path })
cli-theme-replaces = { $name } ({ $path }, sustituye al integrado)
cli-theme-valid = { $path }: el tema es válido
cli-theme-show-background = { $name }: fondo { $color } ({ $mode })
cli-theme-mode-dark = oscuro
cli-theme-mode-light = claro
cli-theme-show-none = { $name }: sin fondo propio

## Task stages

stage-open = abierta
stage-planning = planeando
stage-ready = lista
stage-in-progress = en curso
stage-on-review = en revisión
stage-needs-input = necesita respuesta
stage-unknown = desconocida

tui-help-dashboard = Panel de control (⚙)
tui-dashboard-tab-labels = Etiquetas
tui-dashboard-tab-stats = Cifras
tui-dashboard-tab-factory = Fábrica
tui-dashboard-tab-settings = Ajustes
tui-dashboard-hint-tabs = pestañas
tui-dashboard-hint-close = cerrar

# Drafts of the notes and comment inputs.
tui-draft-kept = Borrador guardado; ábrelo de nuevo para continuar
tui-draft-restored = Borrador recuperado
tui-error-draft-kept = { $error }; el texto se guarda como borrador
tui-notes-changed = Las notas cambiaron mientras las editabas; tu texto se guarda como borrador, ábrelo de nuevo para continuar sobre las notas actuales
tui-dashboard-hint-move = navegar
tui-dashboard-hint-change = cambiar
tui-dashboard-hint-remove = quitar
tui-settings-scope = Estos ajustes valen para todos los proyectos.
tui-settings-theme = Tema
tui-settings-density = Densidad
tui-settings-icons = Iconos
tui-settings-icons-auto = Automático ({ $value })
tui-settings-key-hints = Atajos
tui-settings-top-margin = Margen superior
tui-settings-top-margin-auto = Automático ({ $value })
tui-settings-density-compact = compacta
tui-settings-density-comfortable = cómoda
tui-settings-on = sí
tui-settings-off = no
tui-settings-fixed-by-env = fijado por { $var }
tui-settings-fixed-status = { $var } está definida en el entorno, así que manda sobre el archivo de configuración.
tui-settings-no-config = No hay ruta del archivo de configuración, así que aquí no se puede cambiar nada.
tui-settings-help-theme = Los colores de la TUI.
tui-settings-help-density = Cuánto espacio deja la lista entre filas.
tui-settings-help-icons = Iconos Nerd Font. Si ves cuadros debajo, instala una Nerd Font y elígela en tu terminal, o desactiva los iconos. En automático, nudo los apaga en Terminal.app si su fuente no es una Nerd Font.
tui-settings-help-key-hints = Muestra abajo las teclas de la lista de tareas; desactivado, su fila pasa a los paneles y ? sigue abriendo la ayuda. El panel del proyecto, la búsqueda y las ventanas emergentes conservan las suyas.
tui-settings-help-top-margin = Deja una fila vacía arriba para que la cabecera no toque la barra de pestañas del terminal. En automático, se activa en Warp.
tui-settings-icons-sample = Muestra:

tui-preview-task-normal = Una tarea normal
tui-preview-task-selected = La tarea seleccionada
tui-preview-task-done = Una tarea hecha
tui-preview-task-overdue = Una tarea vencida
tui-preview-task-today = Una tarea para hoy
tui-preview-task-label = Una tarea en curso
tui-preview-label = diseño
tui-preview-markdown-text = **Negrita**, *cursiva* y `código`
tui-preview-markdown-item = Un elemento de lista
tui-preview-markdown-quote = Una cita
tui-preview-comment = Un comentario de la tarea seleccionada
tui-preview-band = Una banda emergente
tui-preview-pill = pastilla

tui-stats-card-today = Hoy
tui-stats-card-open = Abiertas
tui-stats-card-week = Semana
tui-stats-card-month = Mes
tui-stats-card-active-days = Actividad
tui-stats-card-streak = Racha
tui-stats-overdue = { $count } vencidas
tui-stats-loading = Cargando…
tui-stats-unsupported = El servidor no tiene estadísticas; actualiza nudod
tui-stats-empty = Aún no se ha completado ninguna tarea
tui-prompt-server-url = URL del servidor
tui-prompt-server-url-hint = dirección del servidor de nudo
tui-settings-server = Servidor
tui-settings-server-local = Local
tui-settings-server-no-remote = No hay un servidor remoto guardado: enter para escribirlo.
tui-settings-help-server = Dónde están las tareas de nudo: Local, un nudod en esta máquina que nudo arranca cuando lo necesita, o un servidor remoto. ← → recorren Local y cada servidor remoto; enter añade uno, que se comprueba antes de guardarlo; d quita de este dispositivo el elegido. nudo lo usa desde el próximo arranque.
tui-settings-server-saved = Servidor guardado. Se aplica al reiniciar nudo.
tui-settings-server-not-nudo = { $url } responde, pero no es un servidor de nudo.
tui-settings-server-needs-pairing = Este servidor pide emparejar: nudo login { $url } <código>
tui-settings-server-remove-question = ¿Quitar de este dispositivo el servidor remoto { $url } y su token?
tui-settings-server-removed = { $url } quitado de este dispositivo. Sigue emparejado en el servidor.
tui-settings-server-local-not-removable = Local no se puede quitar.
tui-settings-server-not-in-use = sin usar
tui-settings-server-not-paired = sin emparejar
tui-settings-server-added-unpaired = { $url } añadido, pero pide emparejar: nudo login { $url } <código>

# The Stats tab's bars of completed tasks.
tui-stats-chart-weeks = Por semana
tui-stats-chart-months = Por mes
tui-prompt-backup-dir = Carpeta de copias
tui-prompt-backup-dir-hint = ruta absoluta; vacío para la predeterminada
tui-settings-backup-dir = Carpeta de copias
tui-settings-help-backup-dir = La carpeta donde nudod guarda sus copias. Vacía vuelve a backups/ junto a la base de datos. Se comprueba antes de guardar y el nudod local se reinicia para usarla. Enter para escribirla.
tui-settings-backup-dir-default = backups/ junto a la base de datos
tui-settings-backup-dir-not-utf8 = { $dir } no es UTF-8 válido.
tui-settings-backup-dir-relative = { $dir } no es una ruta absoluta.
tui-settings-backup-dir-create = No se puede crear { $dir }: { $error }
tui-settings-backup-dir-write = No se puede escribir en { $dir }: { $error }

# Dashboard settings: language
tui-settings-language = Idioma
tui-settings-language-auto = Automático
tui-settings-help-language = Idioma del texto de nudo, aplicado al instante; automático sigue la configuración regional (LC_ALL, LC_MESSAGES, LANG).

# Dashboard settings: comment author and nudod autostart
tui-prompt-author = Autor de los comentarios
tui-prompt-author-hint = nombre del autor de tus comentarios; vacío para el de tu usuario del sistema
tui-settings-author = Autor de los comentarios
tui-settings-help-author = El nombre con el que se escriben tus comentarios, aplicado al momento. Vacío vuelve al nombre de tu usuario del sistema. Enter para escribirlo.
tui-settings-autostart = Arrancar nudod
tui-settings-help-autostart = Si nudo arranca un nudod local cuando lo necesita. Cuenta la próxima vez que abras nudo; desactivarlo no detiene el nudod que ya corre (nudo stop). Con un servidor remoto no hace nada.

# Dashboard settings: the backup settings
tui-settings-backup-enabled = Copias automáticas
tui-settings-backup-keep = Copias a conservar
tui-settings-backup-days = Copias diarias durante (días)
tui-settings-backup-delay = Espera antes de una copia (s)
tui-prompt-backup-keep = Copias a conservar
tui-prompt-backup-days = Días de copias diarias
tui-prompt-backup-delay = Segundos antes de una copia
tui-prompt-backup-number-hint = un número entero; vacío para el predeterminado
tui-settings-help-backup-enabled = Si nudod hace copias automáticas. El nudod local se reinicia para aplicar un cambio. Enter para cambiarlo.
tui-settings-help-backup-keep = Cuántas copias recientes conservar (10 por defecto). 0 cuenta como 1. Enter para escribirlo.
tui-settings-help-backup-days = Conserva además una copia al día durante estos días (30 por defecto). 0 no conserva copias diarias. Enter para escribirlo.
tui-settings-help-backup-delay = Segundos sin cambios antes de una copia (300 por defecto). 0 hace una copia tras cada cambio. Enter para escribirlo.
tui-settings-backup-off-note = copias desactivadas
tui-settings-background = Fondo
tui-settings-background-terminal = el del terminal
tui-settings-background-theme = el del tema
tui-settings-help-background = El fondo sobre el que se dibuja la TUI: el del terminal (conserva su transparencia, desenfoque o imagen) o el propio del tema.
tui-settings-background-no-truecolor-note = el del terminal: sin color de 24 bits
tui-settings-background-no-own-note = el del terminal: el tema no tiene
tui-settings-backup-saved = Ajustes de copias guardados. Se aplican cuando arranque nudod.
tui-settings-backup-restarted = Ajustes de copias guardados. El nudod local se reinició para usarlos.
tui-settings-backup-restart-yourself = Ajustes de copias guardados. El autoarranque está desactivado: reinicia tú el nudod local para aplicarlos.
tui-settings-backup-not-applied = Los ajustes de copias están guardados en el archivo de configuración, pero el nudod local no los ha recogido.

cli-invalid-stage-id = id de etapa no válido '{ $id }': usa minúsculas, dígitos y guiones (hasta 32 caracteres)
cli-invalid-stage-tone = tono de etapa no válido '{ $tone }': usa un color del terminal (red, bright-blue...), un tono mixto (orange, lime, teal, azure, violet, pink) o accent, success, warning o danger
cli-hint-no-project-stage = ejecuta `nudo init` para convertir este directorio en un proyecto, o usa `--project`
cli-stage-col-id = id
cli-stage-col-name = nombre
cli-stage-col-color = oscuro
cli-stage-col-light = claro
cli-stage-blink = parpadea
cli-stage-init-already = este proyecto ya tiene etapas además de open y needs-input; no se escribió nada
cli-stage-exists = el proyecto ya tiene una etapa '{ $id }'
cli-stage-edit-nothing = nada que cambiar: pasa --name, --color, --color-light o --blink (o sus formas --no-)
cli-stage-mv-itself = una etapa no puede colocarse junto a sí misma ('{ $id }')
cli-stage-open-first = la etapa 'open' va siempre la primera
cli-hint-stage-not-in-project = mira las etapas del proyecto con `nudo stage ls`; crea una fábrica con `nudo stage init` o `nudo stage add <id>`
cli-hint-stage-in-use = indica adónde van sus tareas con `--to <etapa>`, o `--to none` para dejarlas sin etapa
error-stage-not-in-project = '{ $stage }' no es una etapa de este proyecto (sus etapas: { $valid })
error-stage-in-use = la etapa '{ $stage }' aún tiene { $tasks } tarea(s)
error-notes-changed = las notas de la tarea { $task } han cambiado desde que las leíste
cli-hint-notes-changed = vuelve a leer `notes_md` y `notes_hash` con `nudo show <tarea> --json`, rehaz la edición sobre las notas nuevas y reinténtalo
error-mandatory-stage = la etapa '{ $stage }' es obligatoria: todo proyecto la tiene
error-invalid-stage-id = id de etapa no válido: '{ $id }'
error-too-many-stages = un proyecto tiene como máximo { $max } etapas

## TUI: la pestaña Factory del panel

tui-factory-none = Este proyecto aún no tiene fábrica.
tui-factory-about = La fábrica reparte tareas a los agentes por etapas: una tarea pasa de una etapa a la siguiente a medida que se planifica, se trabaja y se revisa. Todo proyecto tiene «abierta» y «necesita respuesta»; la plantilla añade el resto.
tui-factory-apply = aplicar esta plantilla
tui-factory-other-flows = Otros flujos que puedes montar con a, del y j/k:
tui-factory-flow-short = Open › Planning › In progress › On review
tui-factory-flow-long = Open › Planning › In progress › Agent review › Pull request
tui-factory-unsupported = El servidor no puede configurar etapas; actualiza nudod
tui-factory-mandatory = «{ $name }» es obligatoria: todo proyecto la tiene
tui-confirm-delete-stage = ¿Borrar la etapa { $name }? y/n
tui-confirm-delete-label = ¿Borrar la etiqueta { $name }? Se quitará de todas sus tareas ({ $count } abiertas). y/n
tui-prompt-label-name = Nombre de la etiqueta
tui-labels-tab-loading = Cargando etiquetas…
tui-labels-tab-none = Este proyecto no tiene etiquetas: se crean al dárselas a una tarea
tui-label-updated = Etiqueta { $name } actualizada
tui-label-deleted = Etiqueta { $name } borrada
# Asked on `i` in the Factory tab of a project with stages of its own; `$name` is the project.
tui-confirm-reset-stages = ¿Cambiar las etapas de { $name } por las de la plantilla? Las tareas de las etapas que desaparecen se quedan sin etapa. y/n
# Asked after `o` hands a task to a project with no factory; `$name` is the project.
tui-confirm-set-up-factory = La fábrica de { $name } no está lista: ningún agente recogerá la tarea. ¿Configurarla ahora? y/n
tui-factory-template-already = Las etapas ya son las de la plantilla
tui-picker-no-stage = Sin etapa
tui-picker-stage-title = Mover las tareas de «{ $name }» a
tui-picker-stage-hint = enter mover y borrar · esc cancelar
tui-prompt-stage-name = Nombre de la etapa
tui-prompt-stage-name-hint = vacío para usar su id
tui-prompt-new-stage = Nueva etapa
tui-prompt-new-stage-hint = su id: minúsculas, dígitos y guiones
tui-dashboard-hint-rename = renombrar
tui-dashboard-hint-animate = animar
tui-dashboard-hint-color = color
# Heading of the popup that chooses the colour of a stage.
tui-color-heading = Color de la etapa
tui-color-heading-label = Color de la etiqueta
# Foot of the colour popup while the keys are on the swatches: items split on " · ", key and what it does on the first space, so keep both.
tui-color-hint-swatches = ←↑↓→ elegir · tab hex · enter guardar · esc cancelar
# Foot of the colour popup while the keys are in the hex field.
tui-color-hint-field = tab muestras · enter guardar · esc cancelar
# The hex field of the colour popup holds something that is not a colour.
tui-color-invalid = No es un color: usa seis dígitos hex como 5fffff
tui-dashboard-hint-add = añadir
tui-dashboard-hint-reorder = reordenar
tui-dashboard-hint-delete = borrar
tui-dashboard-hint-template = plantilla

tui-invitations-heading = Invitaciones
tui-invitations-hint = a aceptar · d rechazar
tui-invitations-keys = Tus repos con estas claves usarán el proyecto:
tui-invitations-from = de { $user }
tui-invitation-accepted = Te has unido a { $name }
tui-invitation-declined = Invitación a { $name } rechazada
tui-invitation-gone = La invitación a { $name } ya no existe
tui-invitation-key-taken = Ya tienes un proyecto con una de estas claves
