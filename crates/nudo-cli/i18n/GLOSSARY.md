# Glossary for translators

The terms, forms of address and rules that the catalogs of `nudo` share. The English
catalog (`en/nudo.ftl`) is the source: each message there has a `#` comment that says where it
appears and what its `$variables` are, and a line `# Fits: N cells.` where the text has a fixed
width. A translation keeps those widths, counted in terminal cells (a character of Japanese or
Chinese takes two).

The terms below are the ones the catalogs use today. A message uses the term of its language
as written here, in each of its forms (singular, plural, case); to change a term, change it in
every message that uses it.

## Terms

| English | es | de | fr | pt-BR | ru | ja | zh-Hans |
| --- | --- | --- | --- | --- | --- | --- | --- |
| task | tarea | Aufgabe | tâche | tarefa | задача | タスク | 任务 |
| subtask | subtarea | Teilaufgabe | sous-tâche | subtarefa | подзадача | サブタスク | 子任务 |
| parent task | tarea madre | übergeordnete Aufgabe | tâche parente | tarefa mãe | родительская задача | 親タスク | 父任务 |
| project | proyecto | Projekt | projet | projeto | проект | プロジェクト | 项目 |
| inbox | Bandeja de entrada | Eingang | Boîte de réception | Caixa de entrada | Входящие | 受信箱 | 收件箱 |
| stage | etapa | Phase | étape | etapa | этап | ステージ | 阶段 |
| label | etiqueta | Label | étiquette | etiqueta | метка | ラベル | 标签 |
| due date | fecha (field: vence) | Fälligkeit (field: fällig) | échéance | vencimento (field: vence) | срок | 期限 | 截止日期 (field: 截止) |
| notes | notas | Notizen | notes | notas | заметки | メモ | 备注 |
| comment | comentario | Kommentar | commentaire | comentário | комментарий | コメント | 评论 |
| question | pregunta | Frage | question | pergunta | вопрос | 質問 | 问题 |
| link (of a task to an issue, a pull request or a page) | enlace | Verknüpfung | lien | link | ссылка | リンク | 链接 |
| link (a URL followed in the detail) | enlace | Link | lien | link | ссылка | リンク | 链接 |
| Factory | Fábrica | Fabrik | Usine | Fábrica | Фабрика | ファクトリー | 工厂 |
| backup | copia de seguridad (short: copia) | Backup | sauvegarde | backup | резервное копирование, копия | バックアップ | 备份 |
| device | dispositivo | Gerät | appareil | dispositivo | устройство | デバイス | 设备 |
| pairing | emparejamiento | Kopplung | appairage | pareamento | сопряжение | ペアリング | 配对 |
| server | servidor | Server | serveur | servidor | сервер | サーバー | 服务器 |
| settings | ajustes | Einstellungen | réglages | ajustes | настройки | 設定 | 设置 |
| theme | tema | Theme | thème | tema | тема | テーマ | 主题 |
| pull request | pull request | Pull-Request | pull request | pull request | pull request | プルリクエスト | 拉取请求 |
| issue (of a forge) | incidencia | Issue | ticket | issue | issue | issue | 议题 |

German uses `Phase` for every stage (the plural is `Phasen`; `Stufe` is no longer used, and the API level of the server is `API-Level`), and Japanese now uses `ステージ` everywhere. The catalogs were inconsistent here: the language pieces picked one term per language.

The stages have a name in each language, which the TUI and the CLI show in place of the stage's
id:

| id | English | es | de | fr | pt-BR | ru | ja | zh-Hans |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `open` | open | abierta | offen | ouverte | aberta | открыта | オープン | 开放 |
| `planning` | planning | planeando | in Planung | en planification | em planejamento | в планировании | 計画中 | 规划中 |
| `ready` | ready | lista | bereit | prête | pronta | готова | 準備完了 | 就绪 |
| `in-progress` | in progress | en curso | in Arbeit | en cours | em andamento | в работе | 作業中 | 进行中 |
| `on-review` | in review | en revisión | im Review | en revue | em revisão | на ревью | レビュー中 | 评审中 |
| `needs-input` | needs input | necesita respuesta | braucht Antwort | attend une réponse | precisa de resposta | нужен ответ | 返答待ち | 需要回复 |

The tabs of the dashboard are, in order:

| English | es | de | fr | pt-BR | ru | ja | zh-Hans |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Settings | Ajustes | Optionen | Réglages | Ajustes | Настройки | 設定 | 设置 |
| Stats | Cifras | Statistik | Stats | Métricas | Статистика | 統計 | 统计 |
| Labels | Etiquetas | Labels | Étiquettes | Etiquetas | Метки | ラベル | 标签 |
| Factory | Fábrica | Fabrik | Usine | Fábrica | Фабрика | ファクトリ | 工厂 |
| About | Acerca de | Info | À propos | Sobre | О программе | 情報 | 关于 |

The names of the views and their sections: Today, Upcoming, All, Overdue, No date, Completed.
They are in the catalog under `tui-view-*` and `tui-section-*`; keep the word that each language
already uses for them there.

## Form of address

The usual form of each language, as the catalogs already write it:

| Language | Form | Example in the catalog |
| --- | --- | --- |
| es | informal (tú), imperative | `Pulsa a para añadir una tarea.` |
| de | informal (du), imperative | `Drücke a, um eine Aufgabe hinzuzufügen.` |
| fr | formal (vous) | `Appuyez sur a pour ajouter une tâche.` |
| pt-BR | formal (você), imperative | `Pressione a para adicionar uma tarefa.` |
| ru | formal (вы) | `Нажмите a, чтобы добавить задачу.` |
| ja | polite (です・ます), no pronoun | `a でタスクを追加できます。` |
| zh-Hans | neutral, no pronoun; `请` when asking for something | `按 a 添加任务。` |

Most messages need no pronoun at all: a status line or a label names what happened or what
something is. Use the form of address only in the messages that speak to the user.

## Capitalisation

- Tabs, headings, prompts, picker titles and section names start with a capital letter:
  `Settings`, `Comments`, `New task`. German also capitalises its nouns, as the language does.
- Labels of fields in the task detail, footer hints, values and notices start in lower case in
  English (`project`, `due`, `navigate`) and follow the language's own rule elsewhere.
- A message that is a sentence starts with a capital letter and ends with a full stop in
  languages that use one. A notice in the footer, a hint or a label has no full stop.
- Keys are written as the keyboard names them and are never translated or capitalised:
  `a`, `esc`, `enter`, `tab`, `del`, `space`, `alt+enter`, `ctrl+j`.

## Quotation marks

A title, a name or an excerpt quoted inside a message uses the quotation marks of its language,
the same in every message of the catalog:

| Language | Quotes | Example in the catalog |
| --- | --- | --- |
| es | « » | `Mover «{ $title }»` (the first-level quotes the RAE recommends) |
| de | „ “ | `Antwort auf #{ $id }: „{ $excerpt }“` |
| fr | « », with a space inside | `à #{ $id } : « { $excerpt } »` |
| pt-BR | “ ” | `para #{ $id }: “{ $excerpt }”` |
| ru | « » | `к #{ $id }: «{ $excerpt }»` |
| ja | 「 」 | `#{ $id } への返信：「{ $excerpt }」` |
| zh-Hans | “ ” | `回复 #{ $id }：“{ $excerpt }”` |

Straight quotes " " stay only inside a command, as in
`nudo config set backup.dir "<folder>/nudo"`.

## What is not translated

- Message ids, variable names (`$name`) and the `{ ... }` placeables: only the text around them.
- Commands, options and ids of the CLI: `nudo`, `nudod`, `nudo ls`, `--json`, `--yes`,
  `backup.dir`, the stage ids (`open`, `needs-input`, ...) and the names of keys of the config
  and theme files. A command inside backticks is written as it is typed.
- `--json` output, which is never translated.
- The names of keys of the keyboard (see above) and `y/n` at the end of a question.
- Names of environment variables (`HOME`, `NUDO_TOKEN`, `$EDITOR`, `LANG`) and of programs
  and products (`Nerd Font`, `Terminal.app`, `docker compose`).
- The date words of the date buttons (`tui-add-date-*`) and of the examples next to a due date
  input are read back by the parser (`nudo_core::due`, the words in `RELATIVE` and the weekday
  tables). Use a word it accepts in your language, and keep `+2d` and `+3d` as they are;
  `tui/tests/language.rs` checks that each button's word parses.
- The example flows of the Factory tab (`tui-factory-flow-short` and `tui-factory-flow-long`),
  which show the stage ids of the template.

## Width

A line `# Fits: N cells.` in the English comment is a limit that the translation keeps; the
test `every_language_fits_the_cells_its_english_comment_gives` measures it, with a number for
each `$count` and a word for the other variables. How each width was measured is written at the
top of `en/nudo.ftl`. Where a text has no `Fits` line, it wraps or is cut with `…` when it does
not fit, so prefer the short form that a language already has (`copia`, `vence`).
