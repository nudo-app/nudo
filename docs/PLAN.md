# nudo — gestor de tareas por proyecto: plan

## Contexto
Quieres una lista de tareas asociada a cualquier directorio o repo (a la raíz del repo, nunca a un subdirectorio). Se gestionaría de dos formas: hablando con agentes («añadir tarea: …», listar, marcar/desmarcar) y con una **app nativa** al estilo Superlist, que se abre con `nudo` y muestra también la **vista global** de todos los proyectos. Requisitos: backup siempre garantizado, subtareas + notas, fechas (Today/Overdue) y, más adelante, una app móvil que use los mismos datos a través de Tailscale. Stack preferido: Go o Rust.

Ya tienes en el Mac: `sqlite3`, `tailscale`, Node, `uv`. Go y Rust no están instalados. La skill antigua no está en `~/.claude/skills`, así que se rehace desde cero.

---

## 1. Dónde vive la base de datos: comparativa

| Opción | Cómo funciona | Pros | Contras |
|---|---|---|---|
| **A. Servidor central** | SQLite en tu servidor + API HTTP (`nudod`). El CLI, la app de escritorio y el móvil se conectan por Tailscale. | Una sola verdad. El móvil sale «gratis». El backup se hace en un solo sitio. | Sin red no se escribe (se arregla con una cola offline). Hay que mantener un servicio. |
| **B. SQLite local + réplica** | DB en el Mac y Litestream la replica de forma continua al servidor o a S3. | Lo más sencillo. Rapidísimo. Backup continuo. | Un solo escritor: el móvil **no puede** escribir. Para tener móvil habría que migrar después a A o C. |
| **C. Local-first con sync** | Cada dispositivo tiene su SQLite y se sincronizan (op-log propio, cr-sqlite, libSQL/sqld con réplicas embebidas). | Funciona offline en todas partes. Va instantáneo. | Bastante más complejo: conflictos, merges y depuración. Es excesivo para un solo usuario. |

**Recomendación: A con «outbox» offline.** Tu servidor ya existe y el móvil es un objetivo, así que lo natural es una sola fuente de verdad en el servidor. El CLI guarda las escrituras en una cola local (`~/.local/state/nudo/outbox.jsonl`) si no hay conexión y las reenvía al volver. Así nunca se pierde un «añadir tarea» hecho sin red.
Para no cerrarse puertas: IDs **UUIDv7** y `updated_at`/`deleted_at` (soft delete) en todas las tablas. Con eso, pasar a C más adelante sería viable sin rehacer el esquema.

> Aviso sobre tu enfoque anterior: un SQLite *vivo* en una carpeta sincronizada (kDrive, Dropbox…) se puede corromper cuando el sync copia el fichero a medio escribir. Sirve como destino de *snapshots*, no como ubicación de la DB activa.

## 2. Backups (no negociable)
> Revisado en «Decisiones»: los backups pasan a ser configurables, con snapshots integrados en `nudod`, destino vía rclone y Litestream opcional.

Tres capas en el servidor:
1. **Litestream**: replicación continua del WAL (segundos de RPO) a un bucket S3-compatible (Backblaze B2, Cloudflare R2 o MinIO en otra máquina).
2. **Snapshots diarios** con `VACUUM INTO` (consistente, sin parar el servicio), con retención 7 días / 4 semanas / 12 meses. Destino distinto al de Litestream (por ejemplo, copiar con rclone a kDrive).
3. **Test de restauración automático** semanal: restaurar el último backup en un fichero temporal, ejecutar `PRAGMA integrity_check` y contar filas. Si falla, avisa (ntfy, email o Telegram).

Extra: `nudo export --json` para tener un volcado legible y versionable cuando quieras.

## 3. Identidad del proyecto («a qué se asocia la tarea»)
- Dentro de un repo: `git rev-parse --show-toplevel`. Si es un worktree, se resuelve al repo principal con `--git-common-dir`.
- **Clave estable**: la URL del remoto `origin`, normalizada (`git@forgejo:xleon/foo.git` → `forgejo/xleon/foo`). Así el mismo repo clonado en otra ruta u otra máquina es el mismo proyecto. Repo sin remoto o directorio normal: se usa la ruta absoluta.
- Tabla `project_paths` con alias: si mueves el repo, la ruta nueva se asocia al proyecto existente.
- **Proyectos movidos** (decidido el 2026-10-31): un directorio o un repo sin remoto se identifica solo por su ruta, así que moverlo lo desconecta. Se repara a mano con `nudo link <proyecto>`, que sustituye la ruta vieja. El cliente detecta las rutas muertas, porque el servidor no ve el disco, y sugiere `link` si coincide el nombre del directorio, antes de que `nudo init` o un repo sin remoto creen un duplicado. Una ruta muerta es solo una pista (puede ser un disco sin montar): nada cambia solo. **Otra máquina** (decidido el 2026-11-01): si el proyecto no tiene ninguna ruta en esta máquina, `nudo link <proyecto>` añade el directorio actual en vez de mover; `nudo init` con una clave que ya existe falla con `project_exists` (409) y apunta a `link`, sin adjuntar por su cuenta. `POST /projects/{id}/paths` rechaza con `path_taken` una ruta de otro proyecto. Descartados un fichero marcador `.nudo` (ensucia cada proyecto y copiar la carpeta duplicaría la identidad), inodos (no sobreviven a la sincronización entre máquinas) y vigilar el sistema de ficheros (no ve lo movido con nudo parado).
- Bandeja **Inbox** para tareas sin proyecto, por ejemplo las creadas desde el móvil.
- **Borrar un proyecto** (decidido el 2026-11-01): solo desde la barra lateral de la TUI, sin comando en la CLI para que un agente no pueda borrar un proyecto entero. Es un borrado **definitivo**, la excepción al soft delete: quita las filas de `tasks` (también las ya borradas), `project_paths` y `projects`, y después solo se recupera desde una copia. Con un soft delete el proyecto conservaría su `key` única, así que un repo abierto de nuevo resolvería al proyecto oculto y a sus tareas viejas. Por eso un repo git vuelve a ser proyecto, vacío, la próxima vez que se resuelva, y un directorio necesita otro `nudo init`: es lo esperado y no se evita. La TUI pregunta antes si hay tareas, con el recuento del servidor porque solo tiene cargada parte de las completadas; sin tareas borra directamente. El Inbox no se puede borrar.
- **Directorios sin git** (decidido el 2026-10-19): solo son proyecto tras `nudo init`, para no crear proyectos por accidente. Desde un subdirectorio se sube al proyecto más cercano, como hace git con `.git`. **Los directorios se pueden anidar entre sí** (decidido el 2026-11-01; antes `nudo init` fallaba si un directorio superior ya era proyecto), pero un repo git no admite directorios-proyecto dentro, porque el proyecto de un repo es el repo entero: gana el proyecto más cercano y `nudo init` avisa si hay proyectos por encima o por debajo, pero no hay jerarquía y cada uno conserva sus tareas. Prohibirlo no protegía nada: un repo git dentro de un directorio-proyecto ya era su propio proyecto, y hacer `init` en el padre después del hijo ya estaba permitido. Como las rutas son por máquina, en una máquina sin el `init` del hijo sus directorios siguen cayendo en el padre. Si un directorio con un proyecto dentro pasa a ser repo, el repo se queda sus subdirectorios y las tareas del hijo solo se ven en las vistas globales: nudo no impide `git init`, y ya ocurría antes de este cambio. Fuera de cualquier proyecto, `nudo add` falla y propone `nudo init` o `--inbox`.

## 4. Modelo de datos (borrador)
```
projects(id, key, name, kind[git|dir|inbox], created_at, updated_at, archived_at)
project_paths(path, project_id, machine)
tasks(id, project_id, parent_id NULL, title, notes_md, due_date NULL,
      completed_at NULL, position, created_at, updated_at, deleted_at)
```
- `parent_id`: subtareas (un nivel, como Superlist; el esquema admite más).
- `position`: orden manual (fractional indexing para no renumerar). `POST /tasks/{id}/reorder` recibe el vecino (`after` o `before`, hermano del mismo proyecto y padre) y el servidor calcula la posición: punto medio entre los dos vecinos, o una más allá del extremo. Si el hueco se agota (`f64`), renumera los hermanos en la misma transacción. En la TUI, `J`/`K` mueven un sitio, solo donde el orden sale de `position`: vista de proyecto, fuera de Overdue y Upcoming (que van por fecha); las subtareas, en cualquier vista.
- FTS5 sobre `title` y `notes_md` para la búsqueda.

## 5. Arquitectura (Rust de punta a punta)
Un *workspace* Cargo con un núcleo común:
- `nudo-core`: modelo, migraciones (`rusqlite` + `refinery`) y lógica de negocio.
- `nudod` (servidor): API REST/JSON con `axum` sobre SQLite en WAL. Por defecto escucha en `127.0.0.1:7878` (`--listen`/`NUDO_LISTEN`); con `--listen tailscale:<puerto>` escucha solo en la IP de Tailscale, y en Docker en `0.0.0.0:7878` detrás del puerto publicado. La autenticación es un token *bearer* opcional (`--token`/`NUDO_TOKEN`) que se exige en todas las rutas existentes salvo `/health` (las rutas desconocidas y los métodos incorrectos responden 404/405 sin token); si escucha fuera de loopback sin token, avisa en el log. Los tokens por dispositivo y el método de login (Tailscale whois entre las opciones) están en «Decisiones (2026-10-20)». Sirve también un endpoint SSE `/events` para que las apps se refresquen en vivo cuando un agente añade una tarea.
- `nudo` (CLI, binario único):
  - `nudo add "…" [--due hoy|mañana|2026-10-20] [--parent ID]`
  - `nudo ls [--all] [--today] [--overdue] [--json]`
  - `nudo done ID` / `nudo undo ID` / `nudo edit ID` / `nudo rm ID`
  - `nudo` **sin argumentos** en una terminal abre la **TUI** en el proyecto actual; `nudo --all` la abre en la vista global.
  - `nudo app [--all]` abre la app de escritorio (deep link `nudo://project/<key>`).
- **TUI** (`ratatui`): otro cliente de `nudod`, dentro del mismo binario `nudo`. Muestra las mismas vistas que la app (Today/Overdue/proyecto/global) y se refresca en vivo por SSE. Pensada para quien vive en la consola, por ejemplo como panel lateral en herdr o tmux junto al agente.
- **App de escritorio: Tauri 2**. Backend en Rust (reutiliza `nudo-core`/el cliente HTTP) y UI web (Svelte o Solid + Tailwind), que es la forma más fiel de replicar el look de Superlist: tema oscuro, tipografía grande, checkboxes redondos, secciones plegables Overdue/Today. Ventana ligera (~10 MB) y atajo global (⌘⇧Espacio) para captura rápida.
  - Alternativa en Go: **Wails** (mismo concepto: Go + UI web). Si prefieres Go, se cambia `nudo-core` a Go con `modernc.org/sqlite` y `chi`. La arquitectura es la misma.
- **Agentes**: la skill nueva no toca SQLite directamente; llama al CLI (`nudo add … --json`). Hay un solo camino de escritura, con validación y outbox. Como opción, `nudo mcp` expone las mismas operaciones como servidor MCP (herramientas tipadas en lugar de bash).

### UI (inspirada en el pantallazo)
- Barra lateral: **Today**, **Upcoming**, **Todas**, **Inbox** y la lista de proyectos con contador.
- Vista principal: título grande + fecha, pestañas Open/Completed, «New task ⌘N», secciones plegables por fecha (Overdue/Today/Próximos/Sin fecha), navegación ← 📅 → por días y orden por fecha o manual.
- Detalle de tarea: notas en Markdown, subtareas y selector de fecha con lenguaje natural («viernes»).
- En la vista global, cada tarea lleva una etiqueta con su proyecto.

## 6. Móvil (fase posterior)
- **Opción 1, la más barata: PWA** servida por el propio `nudod` (la misma UI web de Tauri). Se abre por Tailscale y se añade a la pantalla de inicio. Cero App Store.
- **Opción 2: Tauri 2 mobile** (iOS/Android) con la misma base de código. En iOS necesitas cuenta de Apple Developer para no tener que reinstalar cada 7 días.
- En ambos casos, la app tiene que estar conectada a Tailscale en el móvil.

## 7. Fases
1. `nudo-core` + `nudod` + CLI + backups (copias `VACUUM INTO` al haber cambios, verificadas con `integrity_check`, en una carpeta configurable; ver «Decisiones»). Skill de agente apuntando al CLI. *(Hecho.)*
2. TUI (`nudo` en la terminal): vistas Today/Overdue/proyecto/global, subtareas, notas y SSE en vivo. *(Hecho.)*
3. App Tauri de escritorio (las mismas vistas) + deep link con `nudo app`.
4. Outbox offline y pulido: atajo global, búsqueda FTS, import/export.
5. Móvil: primero la PWA y, si se queda corta, Tauri mobile.

## 8. Verificación
- Tests de `nudo-core`: resolución de proyecto (raíz del repo, subdirectorio, worktree, sin remoto, repo movido).
- E2E: `nudo add` desde un subdirectorio de un repo → aparece bajo el repo en el CLI y en la app (vía SSE) sin recargar.
- Offline: cortar Tailscale, `nudo add`, reconectar → la tarea se sincroniza una sola vez.
- Backup: borrar la DB del servidor de pruebas, restaurar copiando encima una de las copias de `backup.dir` y comprobar `integrity_check` y el número de filas.

## Decisiones (2026-10-19)
- **Stack: Rust + Tauri.** La misma tecnología cubre servidor, CLI, escritorio y móvil.
- **Servidor: Linux + Docker.** El proyecto se publicará en GitHub, así que la instalación de referencia es una imagen Docker con `docker-compose.yml`, más el binario suelto para quien no use Docker. El servidor se sigue llamando `nudod`.
- **Backups configurables**, porque cada usuario elegirá su destino. Esto sustituye al §2:
  1. `nudod` hace por sí mismo snapshots periódicos con `VACUUM INTO` (intervalo y retención configurables) en una carpeta local. Funciona sin configurar nada.
  2. Destino externo opcional mediante **rclone** (kDrive por WebDAV, S3, B2, R2, SFTP…), indicado en la configuración.
  3. **Litestream opcional**, como servicio extra del compose, desactivado por defecto, para quien quiera RPO de segundos.
  4. Prueba de restauración periódica integrada, con aviso si falla.
- **Backups, diseño final (2026-10-19)**, pensado primero para el usuario casual en modo local:
  - `nudod` hace copias con `VACUUM INTO` **cuando hay cambios**: unos minutos después del último cambio y al apagarse. Cada copia se escribe aparte, se renombra al terminar y se verifica con `PRAGMA integrity_check`; la verificación de cada copia sustituye a la prueba de restauración semanal.
  - El destino es una **carpeta** (`backup.dir`). Por defecto, `backups/` junto a la base de datos. Para sacar las copias de la máquina basta con apuntar a una carpeta que ya se sincronice (iCloud, Dropbox, kDrive…). Retención: las 10 últimas más una por día durante 30 días.
  - **Configuración compartida:** `~/.config/nudo/config.toml` lo leen `nudo` y `nudod` (sección `[backup]`); también se puede fijar por variables de entorno (Docker) o con `nudo config set backup.dir …`. `nudo backup` hace una copia, muestra el estado y sugiere carpetas de nube si las copias solo están en el disco local.
  - rclone y Litestream quedan como opciones avanzadas para más adelante.
- **Mis copias**: `backup.dir` apuntando a donde ya copio a kDrive en el host.
- **TUI antes que Tauri** (fase 2). En una terminal, `nudo` sin argumentos abre la TUI; la app de escritorio se abre con `nudo app`.
- **Modo local, sin servidor ni Docker:** `nudod` corre en la propia máquina. Si `nudo` no encuentra el servidor y la dirección es local, lo arranca él mismo en segundo plano y espera a que responda. Se mantiene un único proceso que escribe y el SSE sigue funcionando. Opcional: `nudod service install` (launchd/systemd) para tenerlo siempre encendido. Se descarta que el CLI escriba directamente en SQLite. `nudo` y `nudod` se distribuyen juntos.

## Decisiones (2026-10-20)
- **Multiusuario dentro de una instancia** (requisito previo de las notificaciones):
  - **Usuarios y sesiones:** tabla `users` (con `is_admin`) y un **token por dispositivo** en lugar del `NUDO_TOKEN` global: `sessions(token_hash, user_id, device_name, created_at, last_used_at, revoked_at)`. Cada dispositivo se puede revocar sin tocar los demás. Los agentes usan el token del CLI y actúan como su usuario. En modo local (loopback) hay un usuario implícito y no hace falta iniciar sesión.
  - **Pendiente: el método de login.** Opciones: contraseña (`argon2`) con altas por invitación de un solo uso creadas por el admin, Tailscale whois (usuario del tailnet → usuario de nudo) u OIDC (Authelia, Authentik…). Todas acaban emitiendo el mismo token por dispositivo, así que el resto del diseño no depende de esta decisión.
  - **Proyectos compartidos:** cada proyecto tiene dueño y miembros. Cada usuario tiene su Inbox y sus proyectos privados; compartir un proyecto lo convierte en una lista común que todos los miembros ven y editan (por ejemplo, un equipo en el mismo repo).
    ```
    projects(..., owner_id)                      -- key único por usuario: UNIQUE(owner_id, key)
    project_members(project_id, user_id, role)   -- role: owner | editor
    project_paths(user_id, machine, path, project_id)
    tasks(..., created_by, assignee_id NULL, completed_by NULL)
    reminders(task_id, from_user, to_user, remind_at, sent_at)
    ```
  - **Asignar** una tarea a un miembro (`assignee_id`) y los **recordatorios** entre usuarios son los eventos que generarán notificaciones. `created_by` y `completed_by` permiten mostrar quién hizo qué.
  - **Resolución de proyecto:** la clave se busca entre los proyectos accesibles para el usuario, y como mucho puede haber uno por clave. Si al compartir un proyecto el destinatario ya tiene otro con la misma clave, se rechaza con un error claro; no se fusionan, porque no hay un caso de uso real.
  - Compartir **tareas sueltas** fuera de un proyecto compartido queda para más adelante (`task_shares` y una vista «Compartidas conmigo»).
  - **Código:** las operaciones del `Store` reciben el usuario que actúa y filtran por acceso desde un único punto (`accessible_projects(user)`). El middleware de `nudod` resuelve el usuario a partir del token. **El SSE `/events` filtra los eventos por usuario**; hoy los emite a todos. «Hoy» sigue viniendo del cliente, los backups siguen copiando la base de datos entera y, ante ediciones simultáneas, gana la última escritura (`updated_at`).
  - **Migración** (`V2`): crea un usuario admin inicial, le asigna todos los datos existentes y cambia el `UNIQUE(key)` por `UNIQUE(owner_id, key)`. Si existe `NUDO_TOKEN`, se convierte en una sesión de ese admin, así que los clientes actuales siguen funcionando.
  - **Acceso:** Tailscale (compartiendo el nodo) como ahora, o HTTPS público detrás de un reverse proxy. Esto último pasa a ser razonable con cuentas y tokens por dispositivo, y probablemente sea lo normal para quien use las apps de las tiendas.
  - Federación entre instancias: fuera de alcance.
- **Notificaciones push en las apps móviles (multiusuario):** avisos cuando alguien te comparte una tarea o te manda un recordatorio.
  - **Alcance:** el multiusuario dentro de una instancia descrito arriba. Compartir entre instancias distintas sería federación y queda fuera; si llega a hacer falta, se decidirá aparte.
  - **Gateway de push propio**, alojado por mí, como hacen Matrix (Sygnal), Nextcloud o Bitwarden. Las credenciales de APNs (`.p8`) y FCM pertenecen a quien publica las apps y no pueden ir dentro de cada `nudod` autoalojado. El flujo:
    1. La app se registra en APNs/FCM y manda su token al `nudod` donde tiene cuenta.
    2. `nudod` guarda los tokens (`device_tokens`: token, usuario, plataforma, fecha) y, cuando hay un evento, hace un `POST` al gateway. Solo necesita salida a internet.
    3. El gateway, el único sitio con las credenciales, reenvía a APNs (`a2`) o FCM HTTP v1 (`gcp_auth` + `reqwest`) y devuelve los errores para que `nudod` borre los tokens muertos (`410 Unregistered`, `UNREGISTERED`).
  - Los envíos salen de una **outbox** procesada en segundo plano, para que un fallo de APNs/FCM no rompa la petición que los origina.
  - **Abuso:** límites de envío por IP y por token, y **registro de instancias** (cada `nudod` obtiene un id y un secreto al instalarse) para poder poner cuotas y bloquear.
  - **Privacidad:** **payload mínimo** desde el principio (`{instance, event_id}`). La app pide el detalle a su `nudod` (en iOS, con una *Notification Service Extension*). Más adelante, cifrado de extremo a extremo con una clave pública que la app entrega a su `nudod` (modelo RFC 8291), sin cambiar la arquitectura.
  - En Android, **UnifiedPush** puede ser una alternativa opcional para quien no quiera pasar por el gateway ni por Google.
  - **Coste:** APNs y FCM son gratis. El gateway cabe en un VPS pequeño (~5 €/mes). Apple Developer (99 $/año) y Google Play (25 $ una vez) se pagan igualmente por publicar las apps.
  - Pendiente: comprobar qué soporte de push tiene Tauri 2 mobile, porque puede condicionar cómo se integra el registro en la app.

## Decisiones (2026-11-01)
- **Tipos de la API compartidos y sin crate `nudo-client`, de momento.** Los tipos de peticiones, respuestas y eventos viven en `nudo_core::api`, y `Client` tiene un método tipado por ruta, en un módulo de `nudo-cli`. No se extrae un crate porque `Client` depende del autoarranque, de la configuración y de los errores de la CLI, así que quedaría como «la CLI sin clap», y solo tendría un consumidor. La app Tauri seguramente tampoco querría un cliente bloqueante ni el SSE de la TUI, hecho con hilos y `mpsc`. Se extraerá cuando exista ese segundo consumidor y se sepa qué API necesita.
