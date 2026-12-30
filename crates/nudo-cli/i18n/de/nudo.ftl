# Sichtbarer Text von `nudo` auf Deutsch (Du-Form, Anführungszeichen „ “). Fehlt hier eine
# Nachricht, erscheint sie auf Englisch.
# Feste Begriffe: Aufgabe, Teilaufgabe, Projekt, Eingang (Inbox), Phase (stage), Backup,
# erledigt / offen, fällig, überfällig, Notizen.
# Die Hinweise in der Fußzeile sind kurz: sie konkurrieren um die Breite des Terminals.

## Shared

inbox-name = Eingang

## CLI: task output

cli-no-tasks = Keine Aufgaben.
cli-due-overdue = überfällig { $date }
cli-due-today = heute
cli-due-tomorrow = morgen
cli-due-with-time = { $due } { $time }
cli-detail-id = ID
cli-detail-project = Projekt
cli-detail-due = fällig
cli-detail-done = erledigt
cli-detail-stage = Phase
cli-deleted = { $id } { $title } gelöscht
cli-comments-heading = Kommentare
cli-no-comments = Keine Kommentare.
cli-no-notes-history = Keine früheren Versionen der Notizen.
cli-notes-chars = { $count ->
        [one] 1 Zeichen
       *[other] { $count } Zeichen
    }
cli-notes-no-version = Aufgabe { $task } hat keine Version { $seq } ihrer Notizen
cli-notes-restored = Notizen von Version { $seq } wiederhergestellt; die ersetzten Notizen sind ebenfalls eine Version
cli-hint-notes-restore-changed = die Notizen haben sich während der Wiederherstellung geändert: sieh dir `nudo notes history <Aufgabe>` an und versuche es erneut
cli-invalid-notes-version = ungültige Version '{ $version }': gib ihre Nummer an, etwa `3` oder `v3`
cli-commented = Kommentar { $id } zu { $task } { $title } hinzugefügt
cli-comment-deleted = Kommentar { $id } gelöscht
cli-comment-edited = Kommentar { $id } bearbeitet
# Under a reply's header in `nudo comment ls` and `nudo show`: the comment it answers.
# `$id` is its short ID, `$author` who wrote it, `$excerpt` the start of its text.
cli-reply-to = ↳ Antwort auf #{ $id }: „{ $excerpt }“
cli-reply-to-author = ↳ Antwort auf #{ $id } · { $author }: „{ $excerpt }“
cli-reply-to-missing = ↳ Antwort auf #{ $id }
# Last line of a question: whether it still waits. `$answer` is the start of the reply.
cli-question-open = Frage · unbeantwortet
cli-question-answered = Frage · beantwortet mit „{ $answer }“
cli-question-withdrawn = Frage · zurückgezogen
# Notice in `nudo show`: `$count` questions of the task have no answer.
cli-open-questions =
    { $count ->
        [one] 1 unbeantwortete Frage
       *[other] { $count } unbeantwortete Fragen
    }
# `nudo comment withdraw`: `$id` is the question as the user named it.
cli-comment-withdrawn = Frage { $id } zurückgezogen
# `nudo edit --stage` on a task with open questions: `$questions` lists their short IDs.
error-open-questions = die Aufgabe { $task } hat offene Fragen ({ $questions })
cli-hint-open-questions = antworte mit `nudo comment add <Aufgabe> --reply-to <Frage>` oder ziehe die Frage mit `nudo comment withdraw <Frage>` zurück
cli-nothing-to-change = nichts zu ändern: verwende --title, --due, --no-due, --notes, --append-notes, --prepend-notes, --parent, --no-parent, --project, --stage, --no-stage, --label oder --unlabel
cli-parent-unsupported = der Server ist zu alt, um die übergeordnete Aufgabe zu ändern; aktualisiere nudod
cli-subtask-moves-with-parent = eine Teilaufgabe wird mit ihrer übergeordneten Aufgabe verschoben
cli-hint-move-parent = verschiebe stattdessen die Aufgabe der obersten Ebene: `nudo edit { $parent } --project <Projekt>`
cli-task-moved = verschoben nach { $project }
cli-labels-unsupported = der Server ist zu alt für Labels; aktualisiere nudod
cli-standup-yesterday = Gestern
cli-standup-friday = Freitag
cli-standup-weekend = Wochenende
cli-standup-today = Heute
cli-standup-tomorrow = Morgen
cli-standup-overdue-marker = [überfällig]
cli-hint-no-project-add = führe `nudo init` aus, um dieses Verzeichnis zu einem Projekt zu machen, oder verwende `--inbox`
cli-hint-no-project-ls = führe `nudo init` aus, um dieses Verzeichnis zu einem Projekt zu machen, oder verwende `nudo ls --all`
cli-hint-no-project-search = führe `nudo init` aus, um dieses Verzeichnis zu einem Projekt zu machen, oder suche ohne `--here`
cli-hint-no-project-labels = führe `nudo init` aus, um dieses Verzeichnis zu einem Projekt zu machen, oder verwende `--project`

## CLI: projects

cli-no-projects = Keine Projekte.
cli-no-labels = Keine Labels.
cli-project-path-missing = (Pfad fehlt, siehe `nudo link`)
cli-project-no-folder = ohne Ordner
cli-project-git = { $name } ist ein Git-Repository: es ist bereits ein Projekt.
cli-project-at = Projekt { $name } in { $path }
cli-project-now-also-at = Projekt { $name } liegt jetzt auch in { $path }
cli-project-now-at = Projekt { $name } liegt jetzt in { $path }
cli-project-renamed = { $old } umbenannt in { $new }
cli-project-deleted = Projekt { $name } gelöscht
cli-label-renamed = Label { $old } umbenannt in { $new }
cli-label-recolored = Label { $name } ist jetzt { $color }
cli-label-deleted = Label { $name } gelöscht
cli-project-delete-inbox = der Eingang kann nicht gelöscht werden
cli-confirm-delete-project = Projekt { $name } und { $tasks } löschen? [y/N]
cli-confirm-required = das Löschen des Projekts { $name } muss bestätigt werden
cli-hint-confirm-yes = füge `--yes` hinzu, um es ohne Nachfrage zu löschen
cli-cancelled = Abgebrochen
cli-project-inside = Es liegt im Projekt { $parent }, dessen Aufgaben dort bleiben.
cli-project-took-over = Das Repository hat diese Projekte übernommen; ihre Aufgaben erscheinen nur in den globalen Ansichten:
cli-project-keeps-nested = Diese darin enthaltenen Projekte behalten ihre eigenen Aufgaben:
cli-project-moved = '{ $path }' sieht aus wie ein verschobenes Projekt
cli-project-has-remote = '{ $path }' hat ein Remote, das zum Projekt { $name } gehört: es findet sein Projekt von selbst
cli-project-rekeyed = { $linked }
    Es folgt jetzt { $key }
cli-project-link-inbox = der Eingang hat kein Verzeichnis und kann nicht mit einem verknüpft werden
cli-project-not-found = kein Projekt namens '{ $name }'
cli-label-not-found = kein Label namens '{ $name }'
cli-project-ambiguous = mehrere Projekte heißen '{ $name }'
cli-hint-see-projects = siehe `nudo projects`
cli-hint-see-labels = siehe `nudo labels`
cli-hint-use-id =
    verwende seine ID:
      { $ids }
cli-hint-link-holder = um dieses Projekt hier zu verwenden, führe `nudo link { $name }` aus
cli-hint-moved = wenn das Projekt hierher verschoben wurde, führe { $commands } aus; wenn es neu ist, führe `nudo init --new` aus
cli-or = { $left } oder { $right }
cli-path-still-exists = '{ $path }' existiert noch
cli-path-not-of-project = '{ $path }' ist kein Pfad des Projekts '{ $name }'
cli-project-no-missing-path = das Projekt '{ $name }' hat auf diesem Rechner keinen fehlenden Pfad
cli-project-several-missing-paths = das Projekt '{ $name }' hat mehrere fehlende Pfade
cli-hint-choose-from =
    wähle einen mit --from:
      { $paths }

## CLI: remote links

cli-links-heading = Verknüpfungen
cli-no-links = Keine Verknüpfungen.
cli-link-kind-issue = Issue
cli-link-kind-pull-request = Pull-Request
cli-link-kind-link = Webseite
cli-link-state-open = offen
cli-link-state-closed = geschlossen
cli-link-state-merged = gemergt
cli-link-state-deleted = gelöscht
cli-linked = { $task } { $title } mit { $url } verknüpft
# `nudo remote find` when no task links the item.
cli-remote-find-none = Keine Aufgabe verknüpft dieses Element.
# `nudo remote add`: heading of the list of the other tasks that link the item.
cli-linked-also = Auch verknüpft von:
cli-link-detached = { $id } entknüpft
error-ambiguous-link = das Präfix '{ $prefix }' passt zu mehr als einer Verknüpfung

## CLI: dependencies

cli-depends-on-heading = Hängt ab von
cli-blocks-heading = Blockiert
# After the title of a blocked task in `nudo ls`.
cli-blocked-mark = (wartet)
# `nudo dep add` and `nudo dep rm`: `$task`/`$title` wait for `$on`/`$on_title`.
cli-dep-added = { $task } { $title } hängt jetzt von { $on } { $on_title } ab
cli-dep-exists = { $task } { $title } hängt bereits von { $on } { $on_title } ab
cli-dep-removed = { $task } { $title } hängt nicht mehr von { $on } { $on_title } ab
cli-reordered-before = { $task } { $title } vor { $other } { $other_title } verschoben
cli-reordered-after = { $task } { $title } hinter { $other } { $other_title } verschoben
error-dependency-self = die Aufgabe { $task } kann nicht von sich selbst abhängen
error-dependency-cycle = die Aufgabe { $task } kann nicht von der Aufgabe { $on } abhängen: das wäre ein Zyklus
error-dependency-missing = die Aufgabe { $task } hängt nicht von der Aufgabe { $on } ab
error-reorder-self = die Aufgabe { $task } kann nicht neben sich selbst platziert werden
error-reorder-not-sibling = die Aufgaben { $task } und { $other } sind keine Geschwister: sie brauchen dasselbe Projekt und dieselbe übergeordnete Aufgabe

## CLI: devices

cli-no-devices = Keine aktiven Geräte.
# `nudo device ls`: `$when` is a local date and time.
cli-device-created = erstellt { $when }
cli-device-last-used = zuletzt benutzt { $when }
cli-device-never-used = nie benutzt
# The mark on the device that made the request.
cli-device-current = dieses Gerät
# `nudo device revoke`: `$name` is the device name and `$id` the end of its ID.
cli-device-revoked = Gerät { $name } widerrufen ({ $id })
# Same, for a device that was not in the list, named as the user named it.
cli-device-revoked-as-named = Gerät { $id } widerrufen
cli-device-revoked-current = Das war das Gerät, das du gerade benutzt. Um wieder Zugriff zu bekommen, erstelle auf dem Server mit `nudod device add` einen Code und koppele dieses Gerät.
# `nudo device add`: `$name` is the device name and `$when` the local date and time the code stops working.
cli-pairing-code = Kopplungscode für { $name }, einmal gültig bis { $when }:
# `nudo user invite`: `$name` is the name of the new user and `$when` the local date and time the code stops working.
cli-invitation-code = Einladung für { $name }, einmal gültig bis { $when }:
# `nudo user ls`: the mark on the admin.
cli-user-admin = Admin
# `nudo project share`: `$project` is the project, `$user` the user it was shared with and `$role` what they are on it.
cli-project-shared = { $project } mit { $user } geteilt, als { $role }
# `nudo project share` for a user who was a member already: `$user` is the user and `$project` the project.
cli-project-already-shared = { $user } ist bereits Mitglied von { $project }
# `nudo project unshare`: `$user` is no longer a member of `$project`.
cli-project-unshared = { $user } aus { $project } entfernt
# `nudo project share`: `$user` was invited to `$project` and will be `$role` once they accept.
cli-project-invited = { $user } zu { $project } eingeladen, als { $role }. Annehmen mit: nudo project accept
# `nudo project share` for a user who was invited already and has not accepted: `$user` is the user and `$project` the project.
cli-project-already-invited = { $user } ist bereits zu { $project } eingeladen und hat noch nicht angenommen
# `nudo project members`: in place of the role of a user who was invited and has not accepted.
cli-member-invited = eingeladen
# `nudo project invitations`: one line per project; `$project` is its name, `$user` shares it and `$keys` are the repo keys that will use it.
cli-project-invitation = { $project } von { $user } (Schlüssel: { $keys })
cli-project-invitation-no-folder = { $project } von { $user } (ohne Ordner)
# `nudo project invitations` when there are none.
cli-no-project-invitations = Keine Einladungen
# `nudo project accept`: the user is now `$role` on `$project`; their repos with one of `$keys` use it.
cli-project-joined = Du bist jetzt { $role } von { $project }. Deine Repos mit diesen Schlüsseln nutzen es: { $keys }
cli-project-joined-no-folder = Du bist jetzt { $role } von { $project }. Es hat keinen Ordner: Wähle es mit --project
# `nudo project accept` asks before accepting: `$user` shares `$project`, and `$keys` are the repo keys that will use it. Ends in the [y/N] of the answer.
cli-project-accept-question = { $user } teilt { $project } mit dir. Deine Repos mit diesen Schlüsseln werden es nutzen: { $keys }. Annehmen? [y/N]
cli-project-accept-question-no-folder = { $user } teilt { $project } mit dir. Es hat keinen Ordner. Annehmen? [y/N]
# Error of `nudo project accept` when there is nobody to ask: `$project` is the project and `$keys` the repo keys that would use it.
cli-project-accept-unconfirmed = deine Repos mit diesen Schlüsseln würden { $project } nutzen: { $keys }
cli-project-accept-unconfirmed-no-folder = die Einladung zu { $project } muss bestätigt werden
# Hint after the error above.
cli-hint-accept-yes = Mit --yes nimmst du sie an.
cli-hint-accept-yes-no-folder = Mit --yes nimmst du sie an.
# `nudo project decline`: `$project` is the project they will not join.
cli-project-declined = Einladung zu { $project } abgelehnt
# Error: `$name` is what was typed for `nudo project accept` or `decline`.
cli-project-invitation-not-found = keine Einladung zu einem Projekt „{ $name }“
# Error: several invitations are to projects with the same name: `$name` is what was typed.
cli-project-invitation-ambiguous = mehrere Einladungen zu Projekten namens „{ $name }“
# `nudo projects`: the mark on a project with more than one member.
cli-project-shared-mark = geteilt
# `nudo user rm`: `$user` is the user that was removed.
cli-user-removed = Benutzer { $user } entfernt: ihre geteilten Projekte gingen an das älteste andere Mitglied, der Rest wird bereinigt
# A user named on the command line (`nudo project share`) that the server does not have: `$name` is what was typed.
cli-user-not-found = kein Benutzer namens '{ $name }'
# A fragment of an ID on the command line that fits several users: `$name` is what was typed.
cli-user-ambiguous = '{ $name }' passt auf mehrere Benutzer
# Hint after a user that was not found: where to see the users.
cli-hint-see-users = siehe `nudo user ls`
# What a user is on a project that they made (`nudo project members`, `nudo project share`).
cli-role-owner = Eigentümer
# What a user is on a project that was shared with them.
cli-role-editor = Bearbeiter
# `nudo device ls` on a server with several users: heads the list; `$name` is the user of the session that asks.
cli-devices-of = Sitzungen von { $name }:
cli-pairing-login = Führe auf dem neuen Gerät aus:
cli-pairing-scan = Oder scanne diesen QR-Code mit der nudo-App:
# `$server` is the URL this client uses for the server.
cli-pairing-loopback = Dieser Server liegt unter { $server }, das kein anderes Gerät erreichen kann, daher gibt es keinen QR-Code. Richte diesen Client auf die öffentliche Adresse des Servers (`nudo config set server <url>`) und führe den Befehl erneut aus.
# `nudo login`
cli-login-code-prompt = Kopplungscode:
cli-login-no-code = kein Kopplungscode angegeben
cli-login-bad-url = keine Serveradresse (sie muss mit http:// oder https:// beginnen und darf keine Query und kein Fragment haben): { $url }
# `$device` is the name the device was given when its code was created.
cli-login-done = Bei { $server } als { $device } angemeldet
# `$variable` is the name of an environment variable.
cli-login-env-overrides = Warnung: { $variable } ist in der Umgebung gesetzt und hat Vorrang vor dem, was gerade in der Konfigurationsdatei gespeichert wurde
cli-hint-login-invalid-code = der Code ist falsch, abgelaufen oder schon benutzt; erstelle einen neuen mit `nudo device add` oder `nudod device add`
cli-hint-login-unsaved = der Code ist verbraucht und nichts wurde gespeichert; erstelle einen neuen und versuche es erneut
# `$name` is what the user typed.
cli-device-ambiguous = mehrere Geräte passen zu '{ $name }'
# Hint: `$devices` is a list of devices, one per line, already indented.
cli-hint-device-choose =
    widerrufe eines über seine ID:
      { $devices }
# Same as `error-ambiguous`, for a device ID prefix (`nudo device revoke`).
error-ambiguous-device = das Präfix '{ $prefix }' passt zu mehr als einem Gerät
# `$device` is what the user typed: no active device has that name or ID.
error-no-such-device = kein aktives Gerät heißt '{ $device }' oder hat diese ID

## CLI: server

cli-stopped = nudod unter { $server } gestoppt
cli-not-running = nudod läuft nicht unter { $server }
cli-usage-all-alone = --all steht allein oder mit `tui`; für eine Liste verwende `nudo ls --all`
cli-no-project-at = kein Projekt in '{ $path }'
cli-offer-init =
    Es gibt kein Projekt in { $path }.
    Ein Projekt in diesem Ordner anlegen? [y/N]
## Errors nudod reports by code
error-not-found = nicht gefunden: { $what }
error-not-found-task = Aufgabe nicht gefunden: { $reference }
error-not-found-project = Projekt nicht gefunden: { $reference }
error-not-found-comment = Kommentar nicht gefunden: { $reference }
error-not-found-link = Verknüpfung nicht gefunden: { $reference }
error-not-found-device = Gerät nicht gefunden: { $reference }
error-not-found-label = Label nicht gefunden: '{ $reference }'
error-not-found-project-path = Projektpfad nicht gefunden: '{ $reference }'
error-not-found-dependency = Abhängigkeit nicht gefunden: { $reference }
error-ambiguous = das Präfix '{ $prefix }' passt zu mehr als einer Aufgabe
error-id-too-short = die ID '{ $id }' ist zu kurz: verwende mindestens { $min } Zeichen
error-invalid-id = ungültige ID: '{ $id }'
error-title-empty = eine Aufgabe braucht einen Titel
error-title-too-long = der Titel einer Aufgabe darf höchstens { $max } Zeichen haben (dieser hat { $chars }); schreibe die Details in die Notizen
error-parent-other-project = eine Teilaufgabe muss im selben Projekt liegen wie ihre übergeordnete Aufgabe
error-subtask-too-deep = es wird nur eine Ebene von Teilaufgaben unterstützt
error-own-parent = eine Aufgabe kann nicht ihre eigene übergeordnete Aufgabe sein
error-under-own-subtask = eine Aufgabe kann nicht unter eine ihrer eigenen Teilaufgaben verschoben werden
error-parent-has-subtasks = eine Aufgabe mit Teilaufgaben kann keine Teilaufgabe werden
error-comment-empty = ein Kommentar darf nicht leer sein
error-label-added-and-removed = ein Label kann nicht gleichzeitig hinzugefügt und entfernt werden
error-unrecognized-date = Datum nicht erkannt: '{ $input }'
error-unrecognized-time = Uhrzeit nicht erkannt: '{ $input }'
error-ambiguous-comment = das Präfix '{ $prefix }' passt zu mehr als einem Kommentar
error-no-project = '{ $path }' liegt weder in einem Git-Repository noch in einem initialisierten Projekt
error-control-character-title = ein Aufgabentitel darf keine Steuerzeichen enthalten (gefunden: { $char })
error-control-character-notes = Aufgabennotizen dürfen außer Zeilenumbrüchen und Tabulatoren keine Steuerzeichen enthalten (gefunden: { $char })
error-control-character-project-name = ein Projektname darf keine Steuerzeichen enthalten (gefunden: { $char })
error-control-character-label = ein Labelname darf keine Steuerzeichen enthalten (gefunden: { $char })
error-control-character-comment = ein Kommentar darf außer Zeilenumbrüchen und Tabulatoren keine Steuerzeichen enthalten (gefunden: { $char })
error-control-character-author = der Autor eines Kommentars darf keine Steuerzeichen enthalten (gefunden: { $char })
error-control-character-device-name = der Name eines Geräts darf keine Steuerzeichen enthalten (gefunden: { $char })
error-control-character-stage-name = der Name einer Phase darf keine Steuerzeichen enthalten (gefunden: { $char })
error-control-character-user-name = der Name eines Benutzers darf keine Steuerzeichen enthalten (gefunden: { $char })
error-unauthorized = dieses Gerät hat keine gültige Sitzung: das Token fehlt oder ist unbekannt (führe `nudo login` aus)
error-session-revoked = die Sitzung dieses Geräts wurde widerrufen (führe `nudo login` aus, um es erneut zu koppeln)
error-invalid-code = dieser Kopplungscode ist ungültig: er ist falsch, abgelaufen oder schon benutzt
error-auth-disabled = dieser Server verlangt keine Sitzung und hat daher keine Geräte zum Koppeln oder Auflisten (setze NUDO_TOKEN auf dem Server)
error-too-many-attempts = zu viele fehlgeschlagene Versuche von dieser Adresse: warte ein paar Minuten und versuche es erneut
error-payload-too-large = die Anfrage ist für den Server zu groß (das Limit beträgt 1 MiB)
error-request-timeout = die Anfrage hat zu lange bis zum Server gebraucht, nichts wurde geändert: versuche es noch einmal

cli-err-no-log-dir = kein Verzeichnis für das nudod-Log gefunden; setze HOME
cli-err-create = { $path } kann nicht erstellt werden: { $reason }
cli-err-open = { $path } kann nicht geöffnet werden: { $reason }
cli-err-current-dir-gone = das aktuelle Verzeichnis existiert nicht mehr; wechsle in ein anderes oder nutze --dir
cli-err-current-dir = das aktuelle Verzeichnis kann nicht gelesen werden: { $reason }
cli-err-write-output = die Ausgabe kann nicht geschrieben werden: { $reason }
cli-err-read-code = der Kopplungscode kann nicht gelesen werden: { $reason }
cli-err-notes-create = die Notizdatei kann nicht erstellt werden: { $reason }
cli-err-notes-read = die Notizdatei { $path } kann nicht gelesen werden: { $reason }
cli-err-themes-dir = der Theme-Ordner { $path } kann nicht gelesen werden: { $reason }
cli-err-skill-no-dir = kein Datenordner gefunden, in den die Skill geschrieben werden kann
cli-err-skill-write = die Skill kann nicht nach { $path } geschrieben werden: { $reason }
cli-err-start-not-found = nudod läuft nicht unter { $server } und konnte nicht gestartet werden: `{ $path }` weder neben nudo noch im PATH gefunden
cli-err-start = { $path } kann nicht gestartet werden: { $reason }
cli-err-not-answering = nudod wurde gestartet, antwortet aber nicht unter { $server }; siehe { $log }
cli-err-foreign-server = { $error }; vielleicht belegt ein anderes Programm { $server }
cli-err-stop-remote = nudod unter { $server } läuft nicht auf diesem Rechner; stoppe es dort, wo es läuft
cli-err-stop-container = { $message }; läuft es in einem Container, stoppe es mit `docker compose stop`
cli-err-stop-timeout = nudod unter { $server } wurde nicht rechtzeitig gestoppt
# `nudo upgrade`, wenn nichts Neueres da ist, und auch `nudo upgrade --check`. `$current` ist die Version von nudo als `X.Y.Z`.
cli-upgrade-up-to-date = nudo v{ $current } ist aktuell
# Erste Zeile von `nudo upgrade --check`, wenn es ein neueres Release gibt; danach die Befehle, die laufen würden, einer pro Zeile. `$current` und `$latest` sind `X.Y.Z`; `$channel` ist `homebrew`, `crates`, `installer` oder `unknown` und bleibt, wie es ist.
cli-upgrade-check-available = nudo v{ $latest } ist verfügbar (du hast v{ $current }, installiert über { $channel })
# Was `nudo upgrade` sagt, bevor es fragt; danach die Befehle, die laufen werden, einer pro Zeile. Dieselben Variablen wie bei `cli-upgrade-check-available`.
cli-upgrade-confirm = nudo von v{ $current } auf v{ $latest } aktualisieren (installiert über { $channel }). Dabei läuft:
# Die Frage nach den Befehlen. Angenommen werden in jeder Sprache `y` und `yes`, deshalb bleibt `[y/N]`.
cli-upgrade-prompt = Fortfahren? [y/N]
# Die Antwort auf diese Frage war kein Ja.
cli-upgrade-cancelled = Es wurde nichts geändert.
# Ende von `nudo upgrade`: die installierte Version von nudo und die des laufenden nudod, beide `X.Y.Z`.
cli-upgrade-done = nudo v{ $nudo } · nudod v{ $nudod } läuft
# Ende von `nudo upgrade`, wenn das nudod, das antwortet, nicht die installierte Version ist. `nudo stop` ist ein Befehl und bleibt.
cli-upgrade-done-stale-server = nudo v{ $nudo } ist installiert, aber das laufende nudod ist v{ $nudod }: Stoppe es mit `nudo stop` und führe einen beliebigen Befehl aus, um das neue zu starten
# Ende von `nudo upgrade`, wenn kein nudod lief.
cli-upgrade-done-not-running = nudo v{ $nudo } ist installiert; nudod läuft nicht, und der nächste Befehl startet das neue
# Ende von `nudo upgrade` bei ausgeschaltetem Autostart. `nudo stop` ist ein Befehl und bleibt.
cli-upgrade-done-restart-yourself = nudo v{ $nudo } ist installiert; Autostart ist aus, deshalb läuft das alte nudod weiter: Stoppe es mit `nudo stop` und starte das neue selbst
# Ende von `nudo upgrade` mit einem Server auf einer anderen Maschine; `$server` ist seine Adresse.
cli-upgrade-done-remote = nudo v{ $nudo } ist installiert. Der Server unter { $server } läuft nicht auf diesem Rechner: Die Release Notes sagen, ob er aktualisiert werden muss; das geschieht dort, wo er läuft
# Fehler von `nudo upgrade`, wenn GitHub das neueste Release nicht nennt.
cli-err-upgrade-no-latest = das neueste Release von nudo konnte nicht ermittelt werden; prüfe die Netzwerkverbindung
# Fehler von `nudo upgrade` bei einem Build, den kein Kanal installiert hat (ein Entwicklungs-Build, ein von Hand geladenes Archiv).
cli-err-upgrade-unknown-channel = nudo weiß nicht, wie es installiert wurde (nicht über Homebrew, crates.io oder das Installationsskript), und kann sich deshalb nicht selbst aktualisieren
# Aufruffehler von `nudo upgrade` ohne Terminal. `nudo upgrade -y` ist ein Befehl und bleibt.
cli-err-upgrade-needs-yes = es gibt kein Terminal, in dem gefragt werden kann; führe `nudo upgrade -y` aus, um ohne Rückfrage zu aktualisieren
# Fehler von `nudo upgrade`, wenn ein Befehl fehlschlägt; `$command` ist der Befehl, der bleibt, wie er ist, und `$code` sein Exit-Code.
cli-err-upgrade-step-failed = `{ $command }` ist mit Exit-Code { $code } fehlgeschlagen; es lief nichts weiter und nudod blieb, wie es war
# Fehler von `nudo upgrade`: `$command` ließ sich nicht starten; `$reason` ist die Erklärung des Systems.
cli-err-upgrade-spawn = `{ $command }` ließ sich nicht ausführen: { $reason }
# Fehler von `nudo upgrade`: `$url` ist die Adresse des Installers und `$reason` die Erklärung.
cli-err-upgrade-download = { $url } ließ sich nicht herunterladen: { $reason }
# Fehler von `nudo upgrade` unter Windows: `$path` ist die eigene Datei von nudo, die umbenannt werden muss, damit die neue geschrieben werden kann.
cli-err-upgrade-rename = { $path } ließ sich für die Aktualisierung nicht beiseiteschieben: { $reason }
cli-uninstall-dry-run = nudo uninstall würde ausführen:
cli-uninstall-confirm = Das entfernt nudo und führt aus:
cli-uninstall-confirm-purge = --purge löscht auch deine Aufgaben, Einstellungen und Sicherungen. Um vorher eine Kopie zu behalten, führe `nudo export > nudo.json` aus.
cli-uninstall-prompt = Deinstallieren? [y/N]
cli-uninstall-cancelled = Es wurde nichts entfernt.
cli-uninstall-kept = Deine Aufgaben und Einstellungen bleiben in diesen Ordnern (`--purge` löscht sie):
cli-uninstall-left = Bleibt erhalten, entferne es selbst, wenn du willst:
cli-uninstall-done = nudo ist deinstalliert.
cli-uninstall-deferred = Sobald dieser Befehl endet, läuft `{ $command }`; schließe vorher jedes andere nudo.
cli-uninstall-remote = Der Server unter { $server } ist nicht auf diesem Rechner und wurde nicht angetastet; widerrufe dieses Gerät von einem anderen mit `nudo device revoke`.
cli-uninstall-container = Der Server läuft in einem Container und wurde nicht gestoppt; stoppe ihn mit `docker compose stop`.
cli-uninstall-server-still-running = Unter { $server } antwortet noch ein Server (ein anderes nudo hat ihn vielleicht gestartet); stoppe ihn selbst.
cli-uninstall-skill-elsewhere = Wenn du den nudo-Skill in die Ordner anderer Agenten verlinkt hast, entferne auch diese Links.
cli-err-uninstall-needs-yes = hier kann niemand die Frage beantworten; führe `nudo uninstall -y` aus, um ohne Nachfrage zu deinstallieren
cli-err-uninstall-remove = { $path } ließ sich nicht entfernen: { $reason }
cli-err-uninstall-defer = `{ $command }` ließ sich nicht einplanen: { $reason }
cli-err-uninstall-step-failed = `{ $command }` schlug mit Exit-Code { $code } fehl; sonst wurde nichts entfernt
cli-error-label = Fehler
cli-error-line = { $label }: { $message }
cli-hint-label = Hinweis
cli-hint-line = { $label }: { $hint }
cli-err-unreachable = nudod unter { $server } nicht erreichbar: { $reason }
cli-err-server-url = die Server-URL darf keine Query und kein Fragment haben: { $url }
cli-err-server-too-old = der Server unter { $server } ist für diesen Befehl zu alt (API-Level { $have }, benötigt { $need }); aktualisiere nudod
cli-err-no-valid-answer = keine gültige Antwort von nudod unter { $server }: { $reason }
cli-err-gave-up = nudod unter { $server } war nach { $seconds } s nicht wieder da: { $reason }
cli-err-bad-response = fehlerhafte Antwort von nudod: { $reason }
cli-err-unexpected-response = unerwartete Antwort von nudod: { $reason }
cli-err-answered = nudod antwortete { $status }

## CLI: backup

cli-backup-disabled = Backups sind deaktiviert. Aktiviere sie mit `nudo config set backup.enabled true`.
cli-backup-folder = Ordner
cli-backup-kept = Aufbewahrt
cli-backup-latest = Zuletzt
cli-backup-saved = { $path } gespeichert ({ $size })
cli-backup-kept-value =
    { $count } (die { $keep } neuesten + eine pro Tag für { $days } { $days ->
        [one] Tag
       *[other] Tage
    })
cli-backup-last-error = Letzter Fehler: { $error }
cli-backup-index-rebuilt = Suchindex zuletzt { $when } neu aufgebaut, nach einer fehlgeschlagenen Prüfung
cli-backup-only-here-no-folders =
    Diese Backups liegen nur auf diesem Datenträger. Um sie woanders aufzubewahren,
    verweise backup.dir auf einen synchronisierten oder gesicherten Ordner:
cli-backup-only-here-folders = Diese Backups liegen nur auf diesem Datenträger. Hier mit der Cloud synchronisierte Ordner:
cli-backup-use-one = Um einen zu verwenden: nudo config set backup.dir "<Ordner>/nudo"
cli-hint-backup-enable = aktiviere sie mit `nudo config set backup.enabled true`
cli-size-bytes = { $size } B
cli-size-kb = { $size } KB
cli-size-mb = { $size } MB

## CLI: config

cli-config-empty = { $path } ist leer oder fehlt. Schlüssel:
cli-config-not-set = (nicht gesetzt)
cli-config-not-set-backup-dir = (nicht gesetzt; nudod verwendet backups/ neben seiner Datenbank)
cli-config-from-env = { $value } (aus { $env })
cli-config-default = { $value } (Standard)
cli-config-saved = { $key } gespeichert.
cli-config-restarted = Lokales nudod neu gestartet, um es anzuwenden.
cli-config-note-restart-yourself = Hinweis: { $key } wird von nudod gelesen und der Autostart ist aus: Starte das lokale nudod selbst neu, um es anzuwenden.
cli-config-saved-not-applied = { $key } ist in der Konfigurationsdatei gespeichert, aber das lokale nudod hat es nicht übernommen.
cli-config-unknown-keys-ignored = { $keys }: unbekannte Schlüssel, ignoriert (von einer anderen nudo-Version geschrieben?)
cli-config-note-remote = Hinweis: { $key } wird von nudod gelesen, das unter { $server } läuft; setze es dort.
cli-config-no-location = Speicherort der Konfigurationsdatei nicht gefunden; setze HOME oder NUDO_CONFIG
cli-config-remote-is-a-list = Die Remote-Server sind eine Liste: `nudo login <url>` fügt einen hinzu, der Tab Optionen des Dashboards wechselt zwischen ihnen und entfernt sie, oder bearbeite die Datei
cli-config-unknown-key =
    unbekannter Schlüssel '{ $key }'. Bekannte Schlüssel:
    { $keys }
cli-config-cannot-read = { $path } kann nicht gelesen werden: { $reason }
cli-config-invalid-file = { $path } ist ungültig: { $reason }
cli-config-invalid-result = ungültiges Ergebnis: { $reason }
cli-config-cannot-create = { $path } kann nicht erstellt werden: { $reason }
cli-config-cannot-write = { $path } kann nicht geschrieben werden: { $reason }
cli-config-tmp-left = { $message }; die temporäre Datei { $path } kann das Token enthalten und konnte nicht entfernt werden ({ $reason }): lösche sie von Hand
cli-config-needs-bool = '{ $key }' erwartet true oder false, nicht '{ $value }'
cli-config-needs-one-of = '{ $key }' erwartet { $values }, nicht '{ $value }'
cli-config-needs-number = '{ $key }' erwartet eine ganze Zahl, nicht '{ $value }'

## CLI: watch

cli-hint-no-project-watch = führe `nudo init` aus, um dieses Verzeichnis zu einem Projekt zu machen, oder verwende `nudo watch --all`
watch-task-created = Aufgabe { $id } erstellt: { $title }
watch-task-updated = Aufgabe { $id } geändert: { $title }
watch-task-deleted = Aufgabe { $id } gelöscht
watch-project-updated = Projekt { $name } geändert
watch-project-deleted = Projekt { $id } gelöscht
watch-labels-changed = Labels von Projekt { $id } geändert
watch-comment = Kommentar zu { $id } von { $author }: { $body }
watch-resync = resync: Ereignisse könnten verpasst worden sein
watch-lost = Verbindung verloren ({ $reason }); neuer Versuch
watch-since-unsupported = Der Server kann nicht ab einem Cursor fortsetzen; es geht von vorn los, Ereignisse könnten verpasst worden sein
watch-err-connect = die Ereignisse können nicht verfolgt werden: { $reason }

## TUI: views and sections

tui-view-today = Heute
tui-view-upcoming = Demnächst
tui-view-all = Alle
tui-view-inbox = { inbox-name }

tui-section-overdue = Überfällig
tui-section-today = Heute
tui-section-upcoming = Demnächst
tui-section-no-date = Ohne Datum
tui-section-completed = Erledigt
# Section header in the task list: tasks completed today.
tui-section-completed-today = Heute erledigt
# Section header in the task list: tasks completed yesterday.
tui-section-yesterday = Gestern erledigt
tui-section-tomorrow = Morgen
tui-section-more = { $count } weitere

## TUI: list

tui-empty-list = Nichts hier. Drücke a, um eine Aufgabe hinzuzufügen.
tui-welcome-inbox = Noch keine Aufgaben. Ein Projekt sammelt die Aufgaben eines Git-Repos oder eines Ordners: Öffne `nudo` in einem Git-Repo, dann wird es automatisch angelegt, oder führe `nudo init` in einem Ordner aus. Bis dahin fügt a Aufgaben zum Eingang hinzu.
tui-welcome-inbox-follow = Noch keine Aufgaben. Ein Projekt sammelt die Aufgaben eines Git-Repos oder eines Ordners: Fokussiere ein Terminal in einem Git-Repo, dann öffnet sich sein Projekt hier, oder führe `nudo init` in einem Ordner aus. Bis dahin fügt a Aufgaben zum Eingang hinzu.
tui-welcome-project = Dies ist das Projekt { $name }: Hier landen die Aufgaben dieses Repos oder Ordners. Drücke a, um die erste hinzuzufügen.
tui-empty-factory = Nichts in der Fabrik.
tui-empty-search = Keine Aufgabe passt zur Suche.
tui-loading = Wird geladen…
tui-start-retry = Drücke r für einen neuen Versuch oder q zum Beenden.
tui-start-quit = Drücke q zum Beenden.
tui-saving = Wird gespeichert… weitere Änderungen warten.

tui-header-labels-button = Labels
tui-header-factory-button = Fabrik
tui-header-done = erledigt: { $what }
tui-done-recent = heute/gestern
tui-done-all = alle
tui-done-none = keine
tui-done-today = heute
tui-done-shown = Erledigte Aufgaben angezeigt: { $what }
tui-factory-on = Fabrikansicht: Aufgaben nach Phase
tui-factory-off = Übliche Ansicht
tui-factory-hint = Dieses Projekt hat noch keine Fabrik. Richte sie mit p › 4 Fabrik ein.
tui-factory-hint-all = Die Fabrik-Ansicht gehört zu einem Projekt: öffne eines und drücke f.
tui-factory-layout-auto = automatisch
tui-factory-layout-list = Liste
tui-factory-layout-kanban = Kanban
tui-factory-layout-set = Fabrikansicht: { $what }

## TUI: connection and header

tui-live-connecting = verbinde
tui-live-unauthorized = nicht autorisiert
tui-live-forbidden = verboten
tui-live-blocked = gesperrt
# The session was revoked: the TUI stops trying.
tui-live-revoked = Sitzung widerrufen: führe `nudo login` aus
tui-live-unreachable = Server nicht erreichbar
# Header: the server answered something that is not valid HTTP.
tui-live-transport = keine gültige Antwort
# `$reason` is why the connection failed, as the HTTP client words it.
live-transport-reason = keine gültige Antwort: { $reason }
tui-live-offline-http = offline (HTTP { $code })
tui-live-offline = offline
tui-server-local = lokal
# Header: the server speaks an older API level than this client.
tui-server-older = Server veraltet
# Header: the server speaks a newer API level than this client.
tui-server-newer = Server zu neu
tui-update-available = v{ $version }
tui-update-installed = v{ $version }
tui-update-installer = führe den Installer erneut aus: { $url }
tui-update-installers = führe die Installer von nudo und nudod erneut aus: { $url }
tui-project-git = git

## TUI: dates

tui-weekday-mon = Mo
tui-weekday-tue = Di
tui-weekday-wed = Mi
tui-weekday-thu = Do
tui-weekday-fri = Fr
tui-weekday-sat = Sa
tui-weekday-sun = So

tui-month-jan = Jan
tui-month-feb = Feb
tui-month-mar = Mär
tui-month-apr = Apr
tui-month-may = Mai
tui-month-jun = Jun
tui-month-jul = Jul
tui-month-aug = Aug
tui-month-sep = Sep
tui-month-oct = Okt
tui-month-nov = Nov
tui-month-dec = Dez

tui-date-short = { $day }. { $month }
tui-date-short-year = { $day }. { $month } { $year }
tui-date-weekday-short = { $weekday } { $day }. { $month }
tui-date-full = { $weekday } { $day }. { $month } { $year }
tui-date-time = { $date } { $time }

tui-today = heute
tui-tomorrow = morgen
tui-yesterday = gestern
tui-in-days =
    in { $count } { $count ->
        [one] Tag
       *[other] Tagen
    }
tui-days-ago =
    vor { $count } { $count ->
        [one] Tag
       *[other] Tagen
    }

## TUI: task detail

tui-field-id = ID
tui-field-project = Projekt
tui-field-parent = Teil von
tui-field-due = fällig
tui-field-created = erstellt
tui-field-done = erledigt
tui-field-remote = extern
tui-field-depends-on = abhängig
tui-field-blocks = blockt
tui-field-stage = Phase
tui-field-waiting = wartet
tui-pill-blocked = wartet
tui-link-state-open = offen
tui-link-state-closed = geschlossen
tui-link-state-merged = gemergt
tui-link-state-deleted = gelöscht
tui-subtasks = Teilaufgaben
tui-notes = Notizen
tui-notes-empty = Noch keine. Drücke n zum Schreiben.
tui-comments = Kommentare
tui-comment-button = + Kommentar

## TUI: footer, prompts and notices

tui-confirm-delete-project = Projekt { $name } und { $tasks } löschen? y/n
tui-project-tasks =
    { $total ->
        [one] seine einzige Aufgabe
       *[other] seine { $total } Aufgaben
    } ({ $parts })
tui-confirm-delete-task = Aufgabe { $name } löschen? y/n
tui-confirm-delete-comment = Kommentar { $name } löschen? y/n
# What a question without buttons says once answered, or withdrawn.
tui-question-answered = beantwortet
tui-question-withdrawn = zurückgezogen
tui-question-send = Senden
tui-confirm-delete-dependency = Abhängigkeit von { $name } entfernen? y/n
tui-confirm-delete-dependent = { $name } nicht mehr von dieser Aufgabe abhängig machen? y/n
tui-confirm-delete-task-subtasks = Aufgabe { $name } und { $subtasks } löschen? y/n
tui-task-subtasks =
    { $total ->
        [one] ihre einzige Teilaufgabe
       *[other] ihre { $total } Teilaufgaben
    } ({ $parts })
tui-count-open = { $count } offen
tui-count-completed = { $count } erledigt

tui-prompt-add-subtask = Neue Teilaufgabe
tui-prompt-add = Neue Aufgabe
tui-prompt-add-hint = enter fügt hinzu, esc bricht ab
tui-prompt-add-dates-hint = enter fügt hinzu, tab Datum, esc bricht ab
tui-prompt-add-labels-hint = enter fügt hinzu, tab Datum und Labels, esc bricht ab
tui-prompt-add-row-hint = space setzt, enter fügt hinzu, esc Text
tui-prompt-edit-hint = enter speichert, esc bricht ab
tui-prompt-edit-dates-hint = enter speichert, tab Datum, esc bricht ab
tui-prompt-edit-labels-hint = enter speichert, tab Datum und Labels, esc bricht ab
tui-prompt-edit-row-hint = space setzt, enter speichert, esc Text
tui-add-date-today = heute
tui-add-date-tomorrow = morgen
tui-add-date-plus2d = +2d
tui-add-date-monday = montag
tui-add-more =
    { $count ->
        [0] mehr…
       *[other] +{ $count } mehr…
    }
tui-prompt-title = Titel
tui-prompt-due = Fällig
tui-prompt-due-hint = heute, freitag, +3d, 2026-10-20; leer löscht
tui-prompt-notes = Notizen
tui-prompt-comment = Kommentar
# Prompt of the input of a reply to a comment (`R` on a highlighted one).
tui-prompt-reply = Antwort
tui-prompt-edit-comment = Kommentar ändern
tui-prompt-notes-hint = enter speichert, alt+enter oder ctrl+j für neue Zeile
tui-prompt-project-name = Projektname

tui-elsewhere-created =
    +{ $count } { $count ->
        [one] Aufgabe
       *[other] Aufgaben
    } in { $name }
tui-elsewhere-changed =
    { $count } { $count ->
        [one] Aufgabe geändert
       *[other] Aufgaben geändert
    } in { $name }

tui-undoable = { $message }, u zum Rückgängigmachen
tui-undone = Rückgängig: { $what }
tui-copied = Kopiert
tui-link-gone = Diese Aufgabe gibt es nicht mehr
tui-history-empty = Kein Aufgaben-Link, zu dem du zurückgehen kannst
tui-no-links = Hier gibt es keine Links
tui-link-copied-ssh = Link kopiert: über SSH kann nudo ihn nicht auf deinem Rechner öffnen
tui-link-ask-runs = Das Öffnen von { $path } kann etwas ausführen. Öffnen? y/n
tui-link-ask-elsewhere = { $path } liegt auf einem anderen Rechner. Öffnen? y/n
tui-link-file-gone = Diese Datei gibt es nicht mehr
tui-link-open-failed = Der Link konnte nicht geöffnet werden: { $error }
tui-settings-reload-failed = Die Einstellungen konnten nicht neu geladen werden, die bisherigen bleiben: { $error }
tui-undone-more = Rückgängig: { $what }, u für mehr
tui-undo-done = erledigt
tui-undo-delete = löschen
tui-undo-move = verschieben
tui-undo-reparent = Änderung der übergeordneten Aufgabe
tui-undo-due = Fälligkeit
tui-undo-labels = Labels
tui-undo-many = { $count } Änderungen
tui-nothing-to-undo = Nichts rückgängig zu machen

tui-task-done = Erledigt: { $title }
tui-task-reopened = Wieder geöffnet: { $title }
tui-task-added = { $id } hinzugefügt
tui-task-moved = Verschoben nach { $project }
tui-selection-count = { $count } Aufgaben ausgewählt · m verschieben · del löschen · esc aufheben
tui-tasks-moved-many = { $count } Aufgaben verschoben
tui-labels-title-many = { $count } Aufgaben
tui-labels-saved-many = Labels bei { $count } Aufgaben gespeichert
tui-stage-open-set-many = { $count } an Agenten übergeben (offen)
tui-stage-needs-input-set-many = { $count } wieder in „braucht Antwort“: offene Fragen
tui-stage-open-cleared-many = { $count } von den Agenten zurückgenommen
tui-stage-skipped-many = { $count } unverändert gelassen
tui-task-nested = Jetzt Teilaufgabe von „{ $parent }“
tui-task-unnested = Jetzt eine Aufgabe der obersten Ebene
tui-task-deleted = Gelöscht
tui-confirm-delete-tasks = { $count } Aufgaben löschen? y/n
tui-confirm-delete-tasks-subtasks = { $count } Aufgaben und { $subtasks } löschen? y/n
tui-tasks-subtasks =
    { $total ->
        [one] ihre einzige Teilaufgabe
       *[other] ihre { $total } Teilaufgaben
    } ({ $parts })
tui-tasks-deleted-many = { $count } Aufgaben gelöscht
tui-project-renamed = Umbenannt in { $name }
tui-project-deleted = { $name } gelöscht
tui-delete-dropped = Löschen von { $name } nicht gestartet: del erneut drücken
tui-due-set = Fällig { $date }
tui-due-cleared = Fälligkeit gelöscht
tui-stage-open-set = An Agenten übergeben (offen)
tui-stage-open-set-issue = An Agenten übergeben (offen); ihr Issue { $issue } ist im Forge noch offen
tui-stage-open-cleared = Von den Agenten zurückgenommen
tui-stage-needs-input-set = Wieder in „braucht Antwort“: sie hat offene Fragen
tui-notes-saved = Notizen gespeichert
tui-comment-added = Kommentar hinzugefügt
tui-comment-added-ready = Kommentar hinzugefügt. Die Aufgabe ist bereit: o schickt sie zurück auf offen
tui-comment-added-open = Antwort gesendet: keine Fragen mehr offen, die Aufgabe geht zurück auf offen
tui-comment-edited = Kommentar geändert
tui-comment-deleted = Kommentar gelöscht
tui-dependency-added = Abhängigkeit hinzugefügt
tui-dependency-removed = Abhängigkeit entfernt
tui-labels-saved = Labels gespeichert
tui-label-removed = Label { $name } entfernt
tui-label-filter-set = Aufgaben mit den Labels { $labels }
tui-label-filter-cleared = Label-Filter entfernt

tui-error-inbox-rename = Der Eingang kann nicht umbenannt werden
tui-error-inbox-delete = Der Eingang kann nicht gelöscht werden
tui-error-no-move-target = Es gibt kein Ziel zum Verschieben
tui-error-no-depend-target = Es gibt keine andere offene Aufgabe als Abhängigkeit
tui-error-open-completed = Eine erledigte Aufgabe kann nicht an Agenten übergeben werden
tui-error-open-in-stage = Die Phase ist „{ $stage }“: nur Aufgaben ohne Phase oder in „braucht Antwort“, „offen“ oder „bereit“ lassen sich umschalten
tui-error-parent-unsupported = Dieses nudod unterstützt das Ändern der übergeordneten Aufgabe nicht; aktualisiere es
tui-error-has-subtasks = Diese Aufgabe hat Teilaufgaben und kann keine werden
tui-add-parent-gone = Die Aufgabe, unter die sie gehören sollte, ist nicht mehr da: die Teilaufgabe wurde verworfen
tui-edit-row-gone = Die Aufgabe ist nicht mehr in der Liste: die Änderung wurde verworfen
tui-error-title-empty = der Titel ist leer
tui-error-completed-no-order = Erledigte Aufgaben haben keine manuelle Reihenfolge
tui-error-order-in-project = Die Reihenfolge gilt innerhalb eines Projekts; öffne eines
tui-error-order-by-due = Überfällig und Demnächst sind nach Fälligkeit sortiert
tui-error-order-by-stage = Aufgaben einer Phase sind nach ihrem Eintritt in die Phase sortiert
tui-error-order-in-search = Ergebnisse sind nach Relevanz sortiert; lösche zuerst die Suche
tui-error-task-not-found = Aufgabe nicht gefunden
tui-error-comment-not-found = Kommentar nicht gefunden
tui-error-add-failed = „{ $title }“ konnte nicht hinzugefügt werden: { $error }
tui-error-unsent-text = Nicht gespeichert: „{ $text }“
tui-error-unsent = Was du nach dem fehlgeschlagenen Speichern getan hast, wurde nicht gespeichert
tui-error-worker = der Hintergrundprozess wurde beendet; starte nudo neu
# Printed after leaving with a second ctrl+c while a save had not ended.
tui-write-unknown = Beendet, während noch ein Speichern lief: Es ist möglicherweise nicht beim Server angekommen.
tui-write-no-answer = Keine Antwort auf das Speichern: Es ist möglicherweise beim Server angekommen, vielleicht aber auch nicht.
tui-error-terminal = Terminal-Oberfläche kann nicht gestartet werden: { $error }
tui-background-panic = ein Hintergrund-Thread von nudo ist fehlgeschlagen: { $message }
tui-error-editor-exited = { $program } mit { $status } beendet; nichts gespeichert
tui-error-editor-run = { $program } kann nicht ausgeführt werden: { $error }
tui-confirm-upgrade = nudo und nudod jetzt aktualisieren? y/n
tui-confirm-upgrade-drafts =
    nudo und nudod jetzt aktualisieren? { $count ->
        [one] 1 ungespeicherter Entwurf geht verloren
       *[other] { $count } ungespeicherte Entwürfe gehen verloren
    }. y/n
tui-confirm-relaunch = nudo jetzt neu starten? y/n
tui-confirm-relaunch-drafts =
    nudo jetzt neu starten? { $count ->
        [one] 1 ungespeicherter Entwurf geht verloren
       *[other] { $count } ungespeicherte Entwürfe gehen verloren
    }. y/n
tui-upgrade-press-key = Die Aktualisierung hat nicht funktioniert. Drücke eine Taste, um zu nudo zurückzukehren.
tui-error-upgrade-exited = die Aktualisierung endete mit { $status }
tui-error-upgrade-run = { $program } kann nicht ausgeführt werden: { $error }
tui-error-upgrade-exe = Das zu aktualisierende nudo-Programm wurde nicht gefunden
tui-error-relaunch = nudo wurde aktualisiert, aber { $program } ließ sich nicht neu starten: { $error }

tui-editing-notes =
    Notizen von „{ $title }“ werden in { $editor } bearbeitet.
    Speichere und schließe die Datei, um zu nudo zurückzukehren.

tui-editing-comment =
    Ein Kommentar zu „{ $title }“ wird in { $editor } bearbeitet.
    Speichere und schließe die Datei, um zu nudo zurückzukehren.

## TUI: pickers and help

tui-picker-no-match = Keine Treffer
tui-picker-move-title = „{ $title }“ verschieben
tui-picker-move-hint = enter verschieben · esc abbrechen
tui-picker-move-many-title = { $count } Aufgaben verschieben
tui-picker-theme-title = Theme
tui-picker-theme-hint = enter setzen · esc zurücksetzen
tui-picker-theme-note = ◐ dunkel · ◑ hell · ohne Zeichen: folgt dem Terminal
tui-picker-factory-layout-title = Anordnung der Fabrik
tui-picker-factory-layout-hint = enter übernehmen · esc schließen
tui-picker-factory-layout-note = automatisch: Kanban, wenn drei Spalten passen
# Rows of the move picker: `$title` is a task to move under, `$name` a project.
tui-picker-no-parent = Keine übergeordnete Aufgabe
tui-picker-parent = Unter: { $title }
tui-picker-project = Projekt: { $name }
tui-picker-depend-title = „{ $title }“ abhängig machen von
tui-picker-depend-hint = enter hinzufügen · esc abbrechen
tui-labels-heading = Labels zuweisen
tui-labels-hint = space markieren · enter speichern · esc abbrechen
tui-labels-hint-typed = ↓ wählen · enter speichern · esc abbrechen
tui-labels-draft-hint = space markieren · enter fertig · esc zurück
tui-labels-draft-hint-typed = ↓ wählen · enter fertig · esc zurück
tui-labels-create = „{ $name }“ anlegen
tui-labels-none = Noch keine Labels in diesem Projekt: tippe eines
tui-label-filter-title = Nach Labels filtern
tui-label-filter-hint = space markieren · enter filtern · esc abbrechen
tui-label-filter-hint-typed = ↓ wählen · enter filtern · esc abbrechen
tui-label-filter-none = Keine Labels zum Filtern

# The `esc` at the right of a popup's heading.
tui-popup-esc = esc
# Heading of the help popup.
tui-help-heading = Tasten
tui-help-group-navigation = Navigation
tui-help-group-views = Ansichten
tui-help-group-tasks = Aufgaben
tui-help-group-notes = Notizen und Kommentare
tui-help-group-labels = Labels und Suche
tui-help-group-screen = Bildschirm
tui-help-group-general = Allgemein
# Keys at the foot of the help popup when everything fits.
tui-help-hint = esc schließen
# Keys at the foot of the help popup when it scrolls.
tui-help-hint-scroll = ↑↓ scrollen · esc schließen
# Heading of the release notes popup after an update. $version is the version, such as 0.3.0.
tui-news-heading = Neu in v{ $version }
# Heading of the release notes popup when it tells about several versions, each under its own number.
tui-news-heading-many = Was ist neu
# Keys at the foot of the release notes popup when everything fits.
tui-news-hint = enter ok
# Keys at the foot of the release notes popup when it scrolls.
tui-news-hint-scroll = ↑↓ scrollen · enter ok
# Release notes popup, opened with `w`, when no version has notes yet.
tui-news-empty = Noch nichts anzuzeigen.
# Release notes of 0.3.0, shown in the news popup: a title and a line or two for each change.
news-0-3-0-1-title = `nudo upgrade` aktualisiert nudo
news-0-3-0-1-body = Es aktualisiert nudo und nudod über den Weg, mit dem sie installiert wurden (Homebrew, cargo oder das Installationsskript), und startet den lokalen Server neu. `u` im Versionsdialog (`v`) erledigt das aus der TUI und startet sie an derselben Stelle neu.
news-0-3-0-2-title = Offenes nudo bemerkt Updates
news-0-3-0-2-body = Wird die Programmdatei unter einer offenen TUI aktualisiert, zeigt die Kopfzeile ↻ und die neue Version. Drücke `r` im Versionsdialog (`v`), um sie neu zu starten.
news-0-3-0-3-title = Mehr Phasenfarben, aufgeräumtere Fabrik
news-0-3-0-3-body = Die Farbauswahl für Phasen bietet 18 weitere feste Farben, und die Fabrikansicht blendet Phasen ohne Aufgaben aus.
news-0-3-1-1-title = Das Standard-Theme trägt die Farben von nudo
news-0-3-1-1-body = Die Akzentfarbe ist das Limettengrün des Logos, die Links in den Notizen sein Cyan. Mit `nudo config set tui.background theme` wird die TUI auch auf dem dunklen Hintergrund des Logos gezeichnet.
news-0-4-0-1-title = Fabrikphasen folgen der Maus und `e`
news-0-4-0-1-body = Im Tab Fabrik des Dashboards wählt ein Klick eine Phase aus, `e` (oder ein Doppelklick) benennt sie um; `open` bleibt immer die erste. Auch Labels benennst du mit `e` um.
news-0-4-0-2-title = Die Fabrik gehört zu Projekten
news-0-4-0-2-body = Die Fabrikansicht und ihre Schaltfläche in der Kopfzeile erscheinen nur innerhalb eines Projekts. Gibst du mit `o` eine Aufgabe ohne Phase an die Agenten ab, und das Projekt hat Phasen, aber keine Fabrik, wirst du gefragt, ob sie eingerichtet werden soll.
news-0-4-0-3-title = `-` zieht die Fälligkeit um einen Tag vor
news-0-4-0-3-body = `-` zieht die Fälligkeit um einen Tag vor, das Gegenstück zu `+`, auch wenn die Aufgabe dadurch überfällig wird. Zurück geht es jetzt mit `'` statt `-`.
news-0-4-1-1-title = `nudo uninstall` entfernt nudo
news-0-4-1-1-body = `nudo uninstall` stoppt den lokalen Server und entfernt nudo und nudod auf dem Weg, auf dem sie installiert wurden. Deine Aufgaben bleiben, außer du fügst `--purge` hinzu; `--dry-run` zeigt, was es tun würde.
news-0-4-2-1-title = Das Seitenpanel legt das Projekt an
news-0-4-2-1-body = Das Seitenpanel (`nudo --follow`, das Panel des Herdr-Mods) legt jetzt das Projekt eines Git-Repos an und öffnet es, wenn es noch keines hat – wie ein einfaches `nudo` dort.
news-0-4-2-2-title = Ein ruhigerer Start außerhalb eines Projekts
news-0-4-2-2-body = Außerhalb eines Projekts startet nudo im Eingang (`nudo -a` öffnet weiterhin Alle). Neue Nutzer ohne Aufgaben bekommen eine Begrüßung im Eingang und in einem leeren Projekt, und die Seitenleiste zeigt „Keine Projekte“, wenn es keine gibt.
news-0-4-3-1-title = Die CLI trägt dein Theme
news-0-4-3-1-body = `nudo ls`, `search`, `standup`, `show` und die anderen Listen nutzen die Farben deines TUI-Themes, mit Tabellen, Symbolen und Notizen in Markdown, und jede Änderung wird mit ✓ bestätigt. In einer Pipe, mit `NO_COLOR` oder mit `--json` bleibt die Ausgabe gleich. `nudo config` zeigt dein Token nicht mehr an.
news-0-4-3-2-title = Mehrere Aufgaben auf einmal markieren
news-0-4-3-2-body = `shift+↑` und `shift+↓` (oder ein Klick mit einer Zusatztaste) markieren einen Bereich von Aufgaben; `m` verschiebt sie alle, und `del` löscht sie mit einer einzigen Rückfrage und einem einzigen Rückgängig.
news-0-4-3-3-title = Ein Projekt für einen neuen Ordner
news-0-4-3-3-body = Wenn du `nudo` in einem Ordner öffnest, der zu keinem Projekt gehört, fragt es, ob dort eines angelegt werden soll, wie es `nudo init` tut.
news-0-4-3-4-title = `nudo watch` macht weiter, wo es aufgehört hat
news-0-4-3-4-body = `nudo watch --json --since <cursor>` setzt nach dem zuletzt ausgegebenen Ereignis fort, ohne eines zu verlieren.
news-0-5-0-1-title = Teile ein Projekt mit anderen
news-0-5-0-1-body = Lade auf deinem eigenen Server jemanden mit `nudo user invite ana` ein und teile ein Projekt mit `nudo project share ana`. Angenommen wird mit `nudo project accept` oder mit `I` in der TUI. Alle sehen nur ihre eigenen und die mit ihnen geteilten Projekte.
news-0-5-0-2-title = Die Fabrik als Kanban
news-0-5-0-2-body = In einem breiten Terminal zeichnet die Fabrikansicht jetzt eine Spalte pro Phase. `F` wählt zwischen automatisch, Liste und Kanban.
news-0-5-0-3-title = Teilaufgaben in beliebiger Tiefe
news-0-5-0-3-body = Eine Teilaufgabe kann eigene Teilaufgaben haben, beliebig tief. Die TUI zeigt drei Ebenen auf einmal und zählt die offenen Aufgaben darunter, etwa `+3`.
news-0-5-0-4-title = Jedes Projekt über seinen Namen
news-0-5-0-4-body = `nudo add --project <Name>` und `nudo ls -p <Name>` arbeiten aus jedem Ordner mit einem Projekt.
news-0-5-0-5-title = Die Datenbank ändert ihr Format
news-0-5-0-5-body = `nudod` wandelt sie beim ersten Start um, und eine ältere Version kann sie danach nicht mehr öffnen. Beim Beenden legt es ein Backup an, also beende es vor dem Aktualisieren.

tui-versions-heading = Versionen
tui-versions-hint = esc schließen
tui-versions-hint-scroll = ↑↓ scrollen · esc schließen
tui-versions-hint-copy = u aktualisieren · y kopieren · esc schließen
tui-versions-hint-copy-scroll = ↑↓ scrollen · u aktualisieren · y kopieren · esc schließen
tui-versions-hint-relaunch = r neu starten · esc schließen
tui-versions-hint-relaunch-scroll = ↑↓ scrollen · r neu starten · esc schließen
tui-versions-installed = nudo v{ $version } ist bereits auf der Festplatte installiert. Dieses läuft noch in der alten Version: starte es neu, um die neue zu verwenden.
tui-versions-command = Zum Aktualisieren ausführen:
tui-versions-not-connected = nicht verbunden
tui-versions-copied = Update-Befehl kopiert
tui-versions-copied-part = Auswahl kopiert
tui-versions-differs = Server und dieses nudo haben unterschiedliche Versionen, sprechen aber dieselbe API-Stufe und arbeiten daher zusammen.
tui-versions-older-local = Der Server auf diesem Rechner ist älter als dieses nudo und spricht eine ältere API-Stufe. Aktualisiere ihn mit dem Befehl unten.
tui-versions-older-local-restart = Der Server auf diesem Rechner spricht ein älteres API-Level ({ $server }) als dieses nudo ({ $nudo }). Stoppe ihn mit `nudo stop` und führe einen beliebigen Befehl aus, um den installierten zu starten. Ist er dann immer noch älter, aktualisiere das hier installierte nudod.
tui-versions-older-remote = Der Server läuft auf einem anderen Rechner und spricht eine ältere API-Stufe als dieses nudo. Er wird dort aktualisiert, wo er läuft; nudo kann das von hier aus nicht.
tui-versions-newer = Der Server spricht eine neuere API-Stufe als dieses nudo. Aktualisiere nudo mit dem Befehl unten.
tui-versions-newer-unreleased = Der Server spricht ein neueres API-Level ({ $server }) als dieses nudo ({ $nudo }), aber es ist keine neuere Version von nudo bekannt. Der Server ist vielleicht ein unveröffentlichter Build. Du kannst dieses nudo weiter benutzen und es aktualisieren, sobald die nächste Version erscheint.
tui-versions-newer-no-command = Der Server spricht ein neueres API-Level ({ $server }) als dieses nudo ({ $nudo }).
tui-versions-unknown = Keine Verbindung zum Server, seine Version ist daher unbekannt.

## TUI: key hints in the footer

tui-hint-navigate = navigieren
tui-hint-close = schließen
tui-hint-clear = leeren
tui-hint-done = erledigt
tui-hint-undone = offen
tui-hint-open = übergeben
tui-hint-take-back = zurücknehmen
tui-hint-fold = zuklappen
tui-hint-unfold = aufklappen
tui-hint-add = neu
tui-hint-edit = ändern
tui-hint-rename = umbenennen
tui-hint-due = fällig
tui-hint-notes = Notizen
tui-hint-comment = kommentieren
tui-hint-delete = löschen
tui-hint-completed = erledigte
tui-hint-search = suchen
# Footer hint on `s` with the focus on the sidebar: search the projects. Also the faint word in the field while it is empty.
tui-hint-search-projects = Projekte suchen
tui-search-hint = enter behalten · esc löschen · ↑↓ Treffer
# Footer hints while the sidebar's search is typed: `enter` opens the project highlighted, `esc` closes the search, the arrows choose. Items are split on " · ", and each into its key and what it does on its first space.
tui-sidebar-search-hint = enter öffnen · esc schließen · ↑↓ wählen
tui-sidebar-no-projects = Keine Projekte
tui-hint-help = Hilfe
tui-hint-reply = antworten
tui-hint-reorder = umsortieren

## TUI: help popup

tui-help-move = Zwischen Aufgaben und Bereichen bewegen
tui-help-top-bottom = Anfang / Ende
tui-help-next-view = Nächste / vorige Ansicht
tui-help-views = { tui-view-today }, { tui-view-upcoming }, { tui-view-all }, { tui-view-inbox }
tui-help-home = Startprojekt
tui-help-close = Aufgabe schließen, Suche leeren
tui-help-links = Nächster / vorheriger Link; enter folgt ihm
tui-help-go-back = Zurück nach einem Link
tui-help-done = Erledigt / offen
tui-help-open = An Agenten übergeben / zurücknehmen
tui-help-fold = Teilaufgaben oder Abschnitt auf-/zuklappen (Klick auf ⏵ ⏷ ⏶)
tui-help-add = Aufgabe oder Teilaufgabe hinzufügen (Titel @fr: fällig)
tui-help-edit = Titel ändern (Detail: Kommentar; Seitenleiste: Name)
tui-help-due = Fällig: heute, fr, +3d…
tui-help-due-today = Heute fällig
tui-help-postpone = Um einen Tag verschieben
tui-help-bring-forward = Um einen Tag vorziehen
tui-help-notes = Kurznotiz (mehrzeilig: $EDITOR)
tui-help-notes-editor = Notizen in $EDITOR
tui-help-comment = Kommentar hinzufügen
tui-help-reply = Auf einen Kommentar antworten
tui-help-move-task = In Aufgabe/Projekt verschieben
tui-help-select-range = Bereich von Aufgaben markieren
tui-help-depend = Von Aufgabe abhängig machen
tui-help-labels = Labels hinzufügen/entfernen (offene Aufgabe: auch l)
tui-help-label-filter = Nach Labels filtern (esc hebt auf)
tui-help-delete = Löschen (Seitenleiste: Projekt)
tui-help-reorder = Aufgabe nach unten / oben
tui-help-undo = Letzte Änderung rückgängig
tui-help-cycle-done = Erledigt: heute/gestern, alle, keine…
tui-help-factory = Fabrikansicht: Aufgaben nach Phase gruppiert
tui-help-factory-layout = Anordnung der Fabrik: automatisch, Liste oder Kanban
tui-help-search = Suchen (Seitenleiste: Projekte; esc leert)
tui-help-help = Hilfe
# Help popup: `w` shows what changed in the latest version.
tui-help-news = Neuigkeiten
tui-help-versions = Versionen und wie man sie aktualisiert
tui-help-invitations = Einladungen zu Projekten
tui-help-sidebar = Seitenleiste ein- / ausblenden
tui-help-maximize = Panel im Vollbild / zurück
tui-help-ids = Aufgaben-IDs anzeigen / ausblenden
tui-help-quit = Beenden

theme-embedded = eingebettetes Theme `{ $name }`
theme-error-name = `{ $name }` ist kein gültiger Theme-Name: Verwende Buchstaben, Ziffern, `-` und `_`
theme-error-not-found = Es gibt kein Theme namens `{ $name }`: Die Datei existiert nicht, und die eingebetteten Themes sind { $embedded }
theme-error-not-found-no-dir = Es gibt kein Theme namens `{ $name }`: Die eingebetteten Themes sind { $embedded }
theme-error-extends-missing = Es erweitert `{ $name }`, das weder ein Theme im Theme-Ordner noch ein eingebettetes ist
theme-error-read = Lesen nicht möglich: { $error }
theme-error-invalid = Das Theme ist ungültig: { $detail }
theme-error-cycle = Die Themes erweitern sich gegenseitig in einer Schleife: { $chain }
theme-hint-env = Um die TUI zu starten, entferne `NUDO_TUI_THEME` oder setze es auf ein anderes Theme.
theme-hint-file = Um die TUI zu starten, führe `nudo config unset tui.theme` aus oder setze `tui.theme` auf ein anderes Theme.
theme-hint-default = Um die TUI zu starten, korrigiere diese Datei oder entferne sie.
theme-detail-missing-key = Schlüssel `{ $key }` fehlt
theme-detail-missing-table = Tabelle `{ $key }` fehlt
theme-detail-colour = `{ $key }` muss eine Farbe sein, kein Paletten-Name
theme-detail-amount = `{ $key }` muss zwischen 0 und 1 liegen
theme-detail-fallback = `{ $key }` braucht ein `fallback` oder ein `fallback_256`
theme-detail-task-link = `{ $key }` braucht ein `fg` oder eines von `bold`, `italic` und `underlined`
theme-error-no-file = die Datei existiert nicht
cli-theme-embedded = { $name } (eingebettet)
cli-theme-user = { $name } ({ $path })
cli-theme-replaces = { $name } ({ $path }, ersetzt das eingebettete)
cli-theme-valid = { $path }: das Theme ist gültig
cli-theme-show-background = { $name }: Hintergrund { $color } ({ $mode })
cli-theme-mode-dark = dunkel
cli-theme-mode-light = hell
cli-theme-show-none = { $name }: kein eigener Hintergrund

## Task stages

stage-open = offen
stage-planning = in Planung
stage-ready = bereit
stage-in-progress = in Arbeit
stage-on-review = im Review
stage-needs-input = braucht Antwort
stage-unknown = unbekannt

tui-help-dashboard = Dashboard (⚙)
tui-dashboard-tab-labels = Labels
tui-dashboard-tab-stats = Statistik
tui-dashboard-tab-factory = Fabrik
tui-dashboard-tab-settings = Optionen
tui-dashboard-hint-tabs = Tabs
tui-dashboard-hint-close = schließen

# Drafts of the notes and comment inputs.
tui-draft-kept = Entwurf gespeichert; öffne ihn erneut, um weiterzumachen
tui-draft-restored = Entwurf wiederhergestellt
tui-error-draft-kept = { $error }; der Text bleibt als Entwurf erhalten
tui-notes-changed = Die Notizen wurden während der Bearbeitung geändert; dein Text bleibt als Entwurf erhalten, öffne ihn erneut, um die aktuellen Notizen zu sehen
tui-dashboard-hint-move = navigieren
tui-dashboard-hint-change = ändern
tui-dashboard-hint-remove = entfernen
tui-settings-scope = Diese Einstellungen gelten für alle Projekte.
tui-settings-theme = Theme
tui-settings-density = Dichte
tui-settings-icons = Symbole
tui-settings-icons-auto = Automatisch ({ $value })
tui-settings-key-hints = Tastenhinweise
tui-settings-top-margin = Oberer Rand
tui-settings-top-margin-auto = Automatisch ({ $value })
tui-settings-density-compact = kompakt
tui-settings-density-comfortable = geräumig
tui-settings-on = an
tui-settings-off = aus
tui-settings-fixed-by-env = festgelegt durch { $var }
tui-settings-fixed-status = { $var } ist in der Umgebung gesetzt und hat deshalb Vorrang vor der Konfigurationsdatei.
tui-settings-no-config = Es gibt keinen Pfad für die Konfigurationsdatei, daher lässt sich hier nichts ändern.
tui-settings-help-theme = Die Farben der TUI.
tui-settings-help-density = Wie viel Platz die Liste zwischen den Zeilen lässt.
tui-settings-help-icons = Nerd-Font-Symbole. Siehst du unten Kästchen, installiere eine Nerd Font und wähle sie im Terminal, oder schalte die Symbole aus. Automatisch schaltet nudo sie in Terminal.app aus, wenn die Schrift keine Nerd Font ist.
tui-settings-help-key-hints = Zeigt unten die Tasten der Aufgabenliste; ausgeschaltet gehört ihre Zeile den Panels, und ? öffnet weiterhin die Hilfe. Das Dashboard, die Suche und die Popups behalten ihre.
tui-settings-help-top-margin = Lässt oben eine leere Zeile frei, damit die Kopfzeile nicht an der Tableiste des Terminals klebt. Automatisch schaltet ihn in Warp ein.
tui-settings-icons-sample = Beispiel:

tui-preview-task-normal = Eine normale Aufgabe
tui-preview-task-selected = Die ausgewählte Aufgabe
tui-preview-task-done = Eine erledigte Aufgabe
tui-preview-task-overdue = Eine überfällige Aufgabe
tui-preview-task-today = Eine Aufgabe für heute
tui-preview-task-label = Eine laufende Aufgabe
tui-preview-label = Design
tui-preview-markdown-text = **Fett**, *kursiv* und `Code`
tui-preview-markdown-item = Ein Listenpunkt
tui-preview-markdown-quote = Ein Zitat
tui-preview-comment = Ein Kommentar zur ausgewählten Aufgabe
tui-preview-band = Ein Popup-Band
tui-preview-pill = Badge

tui-stats-card-today = Heute
tui-stats-card-open = Offen
tui-stats-card-week = Woche
tui-stats-card-month = Monat
tui-stats-card-active-days = Tage aktiv
tui-stats-card-streak = Serie
tui-stats-overdue = { $count } überfällig
tui-stats-loading = Wird geladen…
tui-stats-unsupported = Der Server hat keine Statistiken; aktualisiere nudod
tui-stats-empty = Noch keine Aufgabe erledigt
tui-prompt-server-url = Server-URL
tui-prompt-server-url-hint = Adresse des nudo-Servers
tui-settings-server = Server
tui-settings-server-local = Lokal
tui-settings-server-no-remote = Kein entfernter Server gespeichert: enter, um einen einzugeben.
tui-settings-help-server = Wo die Aufgaben von nudo liegen: Lokal, ein nudod auf diesem Rechner, das nudo bei Bedarf startet, oder ein entfernter Server. ← → wechseln zwischen Lokal und jedem entfernten Server; enter fügt einen hinzu, der vor dem Speichern geprüft wird; d entfernt den gewählten Server von diesem Gerät. nudo nutzt ihn ab dem nächsten Start.
tui-settings-server-saved = Server gespeichert. Gilt nach einem Neustart von nudo.
tui-settings-server-not-nudo = { $url } antwortet, ist aber kein nudo-Server.
tui-settings-server-needs-pairing = Dieser Server verlangt eine Kopplung: nudo login { $url } <Code>
tui-settings-server-remove-question = Den entfernten Server { $url } und sein Token von diesem Gerät entfernen?
tui-settings-server-removed = { $url } von diesem Gerät entfernt. Auf dem Server bleibt es gekoppelt.
tui-settings-server-local-not-removable = Lokal kann nicht entfernt werden.
tui-settings-server-not-in-use = nicht in Gebrauch
tui-settings-server-not-paired = nicht gekoppelt
tui-settings-server-added-unpaired = { $url } hinzugefügt, verlangt aber eine Kopplung: nudo login { $url } <Code>

# The Stats tab's bars of completed tasks.
tui-stats-chart-weeks = Pro Woche
tui-stats-chart-months = Pro Monat
tui-prompt-backup-dir = Backup-Ordner
tui-prompt-backup-dir-hint = absoluter Pfad; leer für den Standard
tui-settings-backup-dir = Backup-Ordner
tui-settings-help-backup-dir = Der Ordner, in dem nudod seine Backups ablegt. Leer setzt auf backups/ neben der Datenbank zurück. Der Ordner wird vor dem Speichern geprüft, und das lokale nudod startet neu, um ihn zu nutzen. Enter zum Eintippen.
tui-settings-backup-dir-default = backups/ neben der Datenbank
tui-settings-backup-dir-not-utf8 = { $dir } ist kein gültiges UTF-8.
tui-settings-backup-dir-relative = { $dir } ist kein absoluter Pfad.
tui-settings-backup-dir-create = { $dir } kann nicht angelegt werden: { $error }
tui-settings-backup-dir-write = In { $dir } kann nicht geschrieben werden: { $error }

# Dashboard settings: language
tui-settings-language = Sprache
tui-settings-language-auto = Automatisch
tui-settings-help-language = Sprache der nudo-Texte, sofort angewendet; automatisch folgt dem Gebietsschema (LC_ALL, LC_MESSAGES, LANG).

# Dashboard settings: comment author and nudod autostart
tui-prompt-author = Kommentarautor
tui-prompt-author-hint = Name des Autors deiner Kommentare; leer für deinen Systemnamen
tui-settings-author = Kommentarautor
tui-settings-help-author = Der Name, unter dem deine Kommentare geschrieben werden, sofort angewendet. Leer geht zurück auf den Namen deines Systembenutzers. Enter zum Eingeben.
tui-settings-autostart = nudod starten
tui-settings-help-autostart = Ob nudo ein lokales nudod startet, wenn es eines braucht. Gilt beim nächsten Öffnen von nudo; Ausschalten stoppt das laufende nudod nicht (nudo stop). Mit einem entfernten Server bewirkt es nichts.

# Dashboard settings: the backup settings
tui-settings-backup-enabled = Automatische Backups
tui-settings-backup-keep = Backups behalten
tui-settings-backup-days = Tägliche Backups für (Tage)
tui-settings-backup-delay = Wartezeit vor einem Backup (s)
tui-prompt-backup-keep = Backups behalten
tui-prompt-backup-days = Tage täglicher Backups
tui-prompt-backup-delay = Sekunden vor einem Backup
tui-prompt-backup-number-hint = eine ganze Zahl; leer für den Standard
tui-settings-help-backup-enabled = Ob nudod automatische Backups macht. Das lokale nudod startet neu, um eine Änderung zu übernehmen. Enter zum Umschalten.
tui-settings-help-backup-keep = Wie viele aktuelle Backups behalten werden (standardmäßig 10). 0 zählt als 1. Enter zum Eintippen.
tui-settings-help-backup-days = Zusätzlich ein Backup pro Tag für so viele Tage behalten (standardmäßig 30). 0 behält keine täglichen Backups. Enter zum Eintippen.
tui-settings-help-backup-delay = Sekunden ohne Änderungen vor einem Backup (standardmäßig 300). 0 macht nach jeder Änderung ein Backup. Enter zum Eintippen.
tui-settings-backup-off-note = Backups aus
tui-settings-background = Hintergrund
tui-settings-background-terminal = der des Terminals
tui-settings-background-theme = der des Themes
tui-settings-help-background = Der Hintergrund, auf den die TUI gezeichnet wird: der des Terminals (behält dessen Transparenz, Unschärfe oder Bild) oder der eigene des Themes.
tui-settings-background-no-truecolor-note = der des Terminals: keine 24-Bit-Farben
tui-settings-background-no-own-note = der des Terminals: das Theme hat keinen
tui-settings-backup-saved = Backup-Einstellungen gespeichert. Sie gelten, wenn nudod startet.
tui-settings-backup-restarted = Backup-Einstellungen gespeichert. Das lokale nudod wurde neu gestartet.
tui-settings-backup-restart-yourself = Backup-Einstellungen gespeichert. Autostart ist aus: starte das lokale nudod selbst neu.
tui-settings-backup-not-applied = Die Backup-Einstellungen sind in der Konfigurationsdatei gespeichert, aber das lokale nudod hat sie nicht übernommen.

cli-invalid-stage-id = ungültige Phasen-ID '{ $id }': verwende Kleinbuchstaben, Ziffern und Bindestriche (bis zu 32 Zeichen)
cli-invalid-stage-tone = ungültiger Farbton '{ $tone }': verwende eine Terminalfarbe (red, bright-blue ...), einen Mischton (orange, lime, teal, azure, violet, pink) oder accent, success, warning oder danger
cli-hint-no-project-stage = führe `nudo init` aus, um dieses Verzeichnis zu einem Projekt zu machen, oder verwende `--project`
cli-stage-col-id = ID
cli-stage-col-name = Name
cli-stage-col-color = dunkel
cli-stage-col-light = hell
cli-stage-blink = blinkt
cli-stage-init-already = dieses Projekt hat bereits Phasen außer open und needs-input; nichts wurde geschrieben
cli-stage-exists = das Projekt hat bereits eine Phase '{ $id }'
cli-stage-edit-nothing = nichts zu ändern: gib --name, --color, --color-light oder --blink an (oder ihre --no--Formen)
cli-stage-mv-itself = eine Phase kann nicht neben sich selbst platziert werden ('{ $id }')
cli-stage-open-first = die Phase 'open' steht immer an erster Stelle
cli-hint-stage-not-in-project = zeige die Phasen des Projekts mit `nudo stage ls`; richte eine Fabrik mit `nudo stage init` oder `nudo stage add <id>` ein
cli-hint-stage-in-use = gib mit `--to <Phase>` an, wohin ihre Aufgaben gehen, oder mit `--to none`, um sie ohne Phase zu lassen
error-stage-not-in-project = '{ $stage }' ist keine Phase dieses Projekts (seine Phasen: { $valid })
error-stage-in-use = die Phase '{ $stage }' hat noch { $tasks } Aufgabe(n)
error-notes-changed = die Notizen der Aufgabe { $task } haben sich seit dem Lesen geändert
cli-hint-notes-changed = lies `notes_md` und `notes_hash` erneut mit `nudo show <Aufgabe> --json`, wiederhole die Änderung an den neuen Notizen und versuche es noch einmal
error-mandatory-stage = die Phase '{ $stage }' ist verpflichtend: jedes Projekt hat sie
error-invalid-stage-id = ungültige Phasen-ID: '{ $id }'
error-too-many-stages = ein Projekt hat höchstens { $max } Phasen

## TUI: the dashboard's Factory tab

tui-factory-none = Dieses Projekt hat noch keine Fabrik.
tui-factory-about = Die Fabrik übergibt Aufgaben phasenweise an Agenten: Eine Aufgabe wandert von Phase zu Phase, während sie geplant, bearbeitet und geprüft wird. Jedes Projekt hat offen und braucht Antwort; die Vorlage fügt den Rest hinzu.
tui-factory-apply = diese Vorlage einrichten
tui-factory-other-flows = Weitere Abläufe, die du mit a, del und j/k bauen kannst:
tui-factory-flow-short = Open › Planning › In progress › On review
tui-factory-flow-long = Open › Planning › In progress › Agent review › Pull request
tui-factory-unsupported = Der Server kann keine Phasen konfigurieren; aktualisiere nudod
tui-factory-mandatory = „{ $name }“ ist Pflicht: Jedes Projekt hat sie
tui-confirm-delete-stage = Phase { $name } löschen? y/n
tui-confirm-delete-label = Label { $name } löschen? Es wird von allen seinen Aufgaben entfernt ({ $count } offen). y/n
tui-prompt-label-name = Labelname
tui-labels-tab-loading = Labels werden geladen…
tui-labels-tab-none = Dieses Projekt hat keine Labels: Sie entstehen, wenn man sie einer Aufgabe gibt
tui-label-updated = Label { $name } aktualisiert
tui-label-deleted = Label { $name } gelöscht
# Asked on `i` in the Factory tab of a project with stages of its own; `$name` is the project.
tui-confirm-reset-stages = Die Phasen von { $name } durch die der Vorlage ersetzen? Die Aufgaben wegfallender Phasen bleiben ohne Phase. y/n
# Asked after `o` hands a task to a project with no factory; `$name` is the project.
tui-confirm-set-up-factory = Die Fabrik von { $name } ist nicht bereit: Kein Agent wird die Aufgabe übernehmen. Jetzt einrichten? y/n
tui-factory-template-already = Die Phasen entsprechen bereits der Vorlage
tui-picker-no-stage = Keine Phase
tui-picker-stage-title = Aufgaben von „{ $name }“ verschieben nach
tui-picker-stage-hint = enter verschieben und löschen · esc abbrechen
tui-prompt-stage-name = Name der Phase
tui-prompt-stage-name-hint = leer, um die ID zu verwenden
tui-prompt-new-stage = Neue Phase
tui-prompt-new-stage-hint = ihre ID: Kleinbuchstaben, Ziffern und Bindestriche
tui-dashboard-hint-rename = umbenennen
tui-dashboard-hint-animate = Animieren
tui-dashboard-hint-color = Farbe
# Heading of the popup that chooses the colour of a stage.
tui-color-heading = Farbe der Phase
tui-color-heading-label = Farbe des Labels
# Foot of the colour popup while the keys are on the swatches: items split on " · ", key and what it does on the first space, so keep both.
tui-color-hint-swatches = ←↑↓→ wählen · tab Hex · enter speichern · esc abbrechen
# Foot of the colour popup while the keys are in the hex field.
tui-color-hint-field = tab Farbfelder · enter speichern · esc abbrechen
# The hex field of the colour popup holds something that is not a colour.
tui-color-invalid = Keine Farbe: verwende sechs Hex-Ziffern, etwa 5fffff
tui-dashboard-hint-add = hinzufügen
tui-dashboard-hint-reorder = umsortieren
tui-dashboard-hint-delete = löschen
tui-dashboard-hint-template = Vorlage

tui-invitations-heading = Einladungen
tui-invitations-hint = a annehmen · d ablehnen
tui-invitations-keys = Deine Repos mit diesen Schlüsseln nutzen dann das Projekt:
tui-invitations-from = von { $user }
tui-invitation-accepted = Du bist { $name } beigetreten
tui-invitation-declined = Einladung zu { $name } abgelehnt
tui-invitation-gone = Die Einladung zu { $name } gibt es nicht mehr
tui-invitation-key-taken = Du hast schon ein Projekt mit einem dieser Schlüssel
