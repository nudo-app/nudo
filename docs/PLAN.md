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
Tres capas en el servidor:
1. **Litestream**: replicación continua del WAL (segundos de RPO) a un bucket S3-compatible (Backblaze B2, Cloudflare R2 o MinIO en otra máquina).
2. **Snapshots diarios** con `VACUUM INTO` (consistente, sin parar el servicio), con retención 7 días / 4 semanas / 12 meses. Destino distinto al de Litestream (por ejemplo, copiar con rclone a kDrive).
3. **Test de restauración automático** semanal: restaurar el último backup en un fichero temporal, ejecutar `PRAGMA integrity_check` y contar filas. Si falla, avisa (ntfy, email o Telegram).

Extra: `nudo export --json` para tener un volcado legible y versionable cuando quieras.

## 3. Identidad del proyecto («a qué se asocia la tarea»)
- Dentro de un repo: `git rev-parse --show-toplevel`. Si es un worktree, se resuelve al repo principal con `--git-common-dir`.
- **Clave estable**: la URL del remoto `origin`, normalizada (`git@forgejo:xleon/foo.git` → `forgejo/xleon/foo`). Así el mismo repo clonado en otra ruta u otra máquina es el mismo proyecto. Repo sin remoto o directorio normal: se usa la ruta absoluta.
- Tabla `project_paths` con alias: si mueves el repo, la ruta nueva se asocia al proyecto existente.
- Bandeja **Inbox** para tareas sin proyecto, por ejemplo las creadas desde el móvil.

## 4. Modelo de datos (borrador)
```
projects(id, key, name, kind[git|dir|inbox], created_at, updated_at, archived_at)
project_paths(path, project_id, machine)
tasks(id, project_id, parent_id NULL, title, notes_md, due_date NULL,
      completed_at NULL, position, created_at, updated_at, deleted_at)
```
- `parent_id`: subtareas (un nivel, como Superlist; el esquema admite más).
- `position`: orden manual por arrastre (fractional indexing para no renumerar).
- FTS5 sobre `title` y `notes_md` para la búsqueda.

## 5. Arquitectura (Rust de punta a punta)
Un *workspace* Cargo con un núcleo común:
- `nudo-core`: modelo, migraciones (`rusqlite` + `refinery`) y lógica de negocio.
- `nudod` (servidor): API REST/JSON con `axum` sobre SQLite en WAL. Escucha **solo en la IP de Tailscale**; la autenticación la da Tailscale (whois/ACLs), con token opcional. Sirve también un endpoint SSE `/events` para que las apps se refresquen en vivo cuando un agente añade una tarea.
- `nudo` (CLI, binario único):
  - `nudo add "…" [--due hoy|mañana|2026-10-20] [--parent ID]`
  - `nudo ls [--all] [--today] [--overdue] [--json]`
  - `nudo done ID` / `nudo undo ID` / `nudo edit ID` / `nudo rm ID`
  - `nudo` **sin argumentos** abre la app de escritorio en el proyecto actual (deep link `nudo://project/<key>`); `nudo --all` la abre en la vista global.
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
1. `nudo-core` + `nudod` + CLI + backups (Litestream, snapshots, test de restauración) en el servidor. Skill de agente apuntando al CLI.
2. App Tauri de escritorio (vistas Today/Overdue/proyectos/global, subtareas, notas) + SSE en vivo + deep link desde `nudo`.
3. Outbox offline y pulido: atajo global, búsqueda FTS, import/export.
4. Móvil: primero la PWA y, si se queda corta, Tauri mobile.

## 8. Verificación
- Tests de `nudo-core`: resolución de proyecto (raíz del repo, subdirectorio, worktree, sin remoto, repo movido).
- E2E: `nudo add` desde un subdirectorio de un repo → aparece bajo el repo en el CLI y en la app (vía SSE) sin recargar.
- Offline: cortar Tailscale, `nudo add`, reconectar → la tarea se sincroniza una sola vez.
- Backup: borrar la DB del servidor de pruebas, restaurar con `litestream restore` y comprobar `integrity_check` y el número de filas.

## Decisiones abiertas para ti
- ¿Rust (Tauri) o Go (Wails)? Recomiendo **Rust + Tauri**: la misma tecnología cubre escritorio y móvil.
- ¿Qué destino de backup externo tienes o prefieres (B2, R2, otra máquina, kDrive para snapshots)?
- ¿Qué SO tiene el servidor? (Para el servicio systemd o Docker de `nudod` + Litestream.)
