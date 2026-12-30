# Texte visible de `nudo` en français, relu message par message. Un message absent ici
# s'affiche en anglais. On s'adresse à l'utilisateur avec « vous ».
# Termes fixes : tâche, sous-tâche, projet, boîte de réception (inbox), terminée /
# ouverte, échéance, en retard, sauvegarde, notes, étape, usine (factory), appairage.
# Les indices du pied de page sont courts : ils se disputent la largeur du terminal.

## Shared

inbox-name = Boîte de réception

## CLI: task output

cli-no-tasks = Aucune tâche.
cli-due-overdue = en retard { $date }
cli-due-today = aujourd'hui
cli-due-tomorrow = demain
cli-due-with-time = { $due } { $time }
cli-detail-id = id
cli-detail-project = projet
cli-detail-due = échéance
cli-detail-done = terminée
cli-detail-stage = étape
cli-deleted = Supprimée { $id } { $title }
cli-comments-heading = Commentaires
cli-no-comments = Aucun commentaire.
cli-no-notes-history = Aucune version antérieure des notes.
cli-notes-chars = { $count ->
        [one] { $count } caractère
       *[other] { $count } caractères
    }
cli-notes-no-version = la tâche { $task } n'a pas de version { $seq } de ses notes
cli-notes-restored = Notes de la version { $seq } restaurées ; les notes remplacées forment aussi une version
cli-hint-notes-restore-changed = les notes ont changé pendant la restauration : consultez `nudo notes history <tâche>` et réessayez
cli-invalid-notes-version = version invalide '{ $version }' : donnez son numéro, comme `3` ou `v3`
cli-commented = Commentaire { $id } ajouté à { $task } { $title }
cli-comment-deleted = Commentaire { $id } supprimé
cli-comment-edited = Commentaire { $id } modifié
# Under a reply's header in `nudo comment ls` and `nudo show`: the comment it answers.
# `$id` is its short ID, `$author` who wrote it, `$excerpt` the start of its text.
cli-reply-to = ↳ à #{ $id } : « { $excerpt } »
cli-reply-to-author = ↳ à #{ $id } · { $author } : « { $excerpt } »
cli-reply-to-missing = ↳ à #{ $id }
# Last line of a question: whether it still waits. `$answer` is the start of the reply.
cli-question-open = question · sans réponse
cli-question-answered = question · réponse : « { $answer } »
cli-question-withdrawn = question · retirée
# Notice in `nudo show`: `$count` questions of the task have no answer.
cli-open-questions =
    { $count ->
        [one] { $count } question sans réponse
       *[other] { $count } questions sans réponse
    }
# `nudo comment withdraw`: `$id` is the question as the user named it.
cli-comment-withdrawn = Question { $id } retirée
# `nudo edit --stage` on a task with open questions: `$questions` lists their short IDs.
error-open-questions = la tâche { $task } a des questions ouvertes ({ $questions })
cli-hint-open-questions = répondez avec `nudo comment add <tâche> --reply-to <question>` ou retirez la question avec `nudo comment withdraw <question>`
cli-nothing-to-change = rien à modifier : utilisez --title, --due, --no-due, --notes, --append-notes, --prepend-notes, --parent, --no-parent, --project, --stage, --no-stage, --label ou --unlabel
cli-parent-unsupported = le serveur est trop ancien pour changer la tâche parente ; mettez nudod à jour
cli-subtask-moves-with-parent = une sous-tâche suit sa tâche parente
cli-hint-move-parent = déplacez plutôt la tâche de premier niveau : `nudo edit { $parent } --project <projet>`
cli-task-moved = déplacée vers { $project }
cli-labels-unsupported = le serveur est trop ancien pour les étiquettes ; mettez nudod à jour
cli-standup-yesterday = Hier
cli-standup-friday = Vendredi
cli-standup-weekend = Week-end
cli-standup-today = Aujourd'hui
cli-standup-tomorrow = Demain
cli-standup-overdue-marker = [en retard]
cli-hint-no-project-add = lancez `nudo init` pour faire de ce répertoire un projet, ou utilisez `--inbox`
cli-hint-no-project-ls = lancez `nudo init` pour faire de ce répertoire un projet, ou utilisez `nudo ls --all`
cli-hint-no-project-search = lancez `nudo init` pour faire de ce répertoire un projet, ou cherchez sans `--here`
cli-hint-no-project-labels = lancez `nudo init` pour faire de ce répertoire un projet, ou utilisez `--project`

## CLI: projects

cli-no-projects = Aucun projet.
cli-no-labels = Aucune étiquette.
cli-project-path-missing = (chemin introuvable, voir `nudo link`)
cli-project-no-folder = sans dossier
cli-project-git = { $name } est un dépôt git : c'est déjà un projet.
cli-project-at = Projet { $name } dans { $path }
cli-project-now-also-at = Le projet { $name } est maintenant aussi dans { $path }
cli-project-now-at = Le projet { $name } est maintenant dans { $path }
cli-project-renamed = { $old } renommé en { $new }
cli-project-deleted = Projet { $name } supprimé
cli-label-renamed = Étiquette { $old } renommée en { $new }
cli-label-recolored = L'étiquette { $name } est maintenant { $color }
cli-label-deleted = Étiquette { $name } supprimée
cli-project-delete-inbox = la boîte de réception ne peut pas être supprimée
cli-confirm-delete-project = Supprimer le projet { $name } et { $tasks } ? [y/N]
cli-confirm-required = la suppression du projet { $name } doit être confirmée
cli-hint-confirm-yes = ajoutez `--yes` pour le supprimer sans demander
cli-cancelled = Annulé
cli-project-inside = Il se trouve dans le projet { $parent }, dont les tâches y restent.
cli-project-took-over = Le dépôt a repris ces projets ; leurs tâches n'apparaissent que dans les vues globales :
cli-project-keeps-nested = Ces projets qu'il contient gardent leurs propres tâches :
cli-project-moved = '{ $path }' ressemble à un projet qui a été déplacé
cli-project-has-remote = '{ $path }' a un dépôt distant qui appartient au projet { $name } : il retrouve son projet tout seul
cli-project-rekeyed = { $linked }
    Il suit maintenant { $key }
cli-project-link-inbox = la boîte de réception n'a pas de répertoire et ne peut pas être liée à un
cli-project-not-found = aucun projet nommé '{ $name }'
cli-label-not-found = aucune étiquette nommée '{ $name }'
cli-project-ambiguous = plusieurs projets s'appellent '{ $name }'
cli-hint-see-projects = voir `nudo projects`
cli-hint-see-labels = voir `nudo labels`
cli-hint-use-id =
    utilisez son id :
      { $ids }
cli-hint-link-holder = pour utiliser ce projet ici, lancez `nudo link { $name }`
cli-hint-moved = si le projet a été déplacé ici, lancez { $commands } ; s'il est nouveau, lancez `nudo init --new`
cli-or = { $left } ou { $right }
cli-path-still-exists = '{ $path }' existe encore
cli-path-not-of-project = '{ $path }' n'est pas un chemin du projet '{ $name }'
cli-project-no-missing-path = le projet '{ $name }' n'a aucun chemin introuvable sur cette machine
cli-project-several-missing-paths = le projet '{ $name }' a plusieurs chemins introuvables
cli-hint-choose-from =
    choisissez-en un avec --from :
      { $paths }

## CLI: remote links

cli-links-heading = Liens
cli-no-links = Aucun lien.
cli-link-kind-issue = ticket
cli-link-kind-pull-request = pull request
cli-link-kind-link = page web
cli-link-state-open = ouvert
cli-link-state-closed = fermé
cli-link-state-merged = fusionné
cli-link-state-deleted = supprimé
cli-linked = { $task } { $title } liée à { $url }
# `nudo remote find` when no task links the item.
cli-remote-find-none = Aucune tâche ne lie cet élément.
# `nudo remote add`: heading of the list of the other tasks that link the item.
cli-linked-also = Également lié par :
cli-link-detached = Lien { $id } retiré
error-ambiguous-link = le préfixe '{ $prefix }' correspond à plus d'un lien

## CLI: dependencies

cli-depends-on-heading = Dépend de
cli-blocks-heading = Bloque
# After the title of a blocked task in `nudo ls`.
cli-blocked-mark = (en attente)
# `nudo dep add` and `nudo dep rm`: `$task`/`$title` wait for `$on`/`$on_title`.
cli-dep-added = { $task } { $title } dépend maintenant de { $on } { $on_title }
cli-dep-exists = { $task } { $title } dépend déjà de { $on } { $on_title }
cli-dep-removed = { $task } { $title } ne dépend plus de { $on } { $on_title }
cli-reordered-before = { $task } { $title } placée avant { $other } { $other_title }
cli-reordered-after = { $task } { $title } placée après { $other } { $other_title }
error-dependency-self = la tâche { $task } ne peut pas dépendre d'elle-même
error-dependency-cycle = la tâche { $task } ne peut pas dépendre de la tâche { $on } : ce serait un cycle
error-dependency-missing = la tâche { $task } ne dépend pas de la tâche { $on }
error-reorder-self = la tâche { $task } ne peut pas être placée à côté d'elle-même
error-reorder-not-sibling = les tâches { $task } et { $other } ne sont pas sœurs : il leur faut le même projet et la même tâche parente

## CLI: devices

cli-no-devices = Aucun appareil actif.
# `nudo device ls`: `$when` is a local date and time.
cli-device-created = créé { $when }
cli-device-last-used = dernière utilisation { $when }
cli-device-never-used = jamais utilisé
# The mark on the device that made the request.
cli-device-current = cet appareil
# `nudo device revoke`: `$name` is the device name and `$id` the end of its ID.
cli-device-revoked = Appareil { $name } révoqué ({ $id })
# Same, for a device that was not in the list, named as the user named it.
cli-device-revoked-as-named = Appareil { $id } révoqué
cli-device-revoked-current = C'était l'appareil que vous utilisez. Pour retrouver l'accès, créez un code sur le serveur avec `nudod device add` et appairez cet appareil.
# `nudo device add`: `$name` is the device name and `$when` the local date and time the code stops working.
cli-pairing-code = Code d'appairage pour { $name }, à usage unique, valable jusqu'au { $when } :
# `nudo user invite`: `$name` is the name of the new user and `$when` the local date and time the code stops working.
cli-invitation-code = Invitation pour { $name }, à usage unique, valable jusqu'au { $when } :
# `nudo user ls`: the mark on the admin.
cli-user-admin = admin
# `nudo project share`: `$project` is the project, `$user` the user it was shared with and `$role` what they are on it.
cli-project-shared = { $project } partagé avec { $user } en tant que { $role }
# `nudo project share` for a user who was a member already: `$user` is the user and `$project` the project.
cli-project-already-shared = { $user } est déjà membre de { $project }
# `nudo project unshare`: `$user` is no longer a member of `$project`.
cli-project-unshared = { $user } retiré de { $project }
# `nudo project share`: `$user` was invited to `$project` and will be `$role` once they accept.
cli-project-invited = { $user } invité à { $project } en tant que { $role }. Pour accepter : nudo project accept
# `nudo project share` for a user who was invited already and has not accepted: `$user` is the user and `$project` the project.
cli-project-already-invited = { $user } est déjà invité à { $project } et n'a pas encore accepté
# `nudo project members`: in place of the role of a user who was invited and has not accepted.
cli-member-invited = invité
# `nudo project invitations`: one line per project; `$project` is its name, `$user` shares it and `$keys` are the repo keys that will use it.
cli-project-invitation = { $project } de { $user } (clés : { $keys })
cli-project-invitation-no-folder = { $project } de { $user } (sans dossier)
# `nudo project invitations` when there are none.
cli-no-project-invitations = Aucune invitation
# `nudo project accept`: the user is now `$role` on `$project`; their repos with one of `$keys` use it.
cli-project-joined = Vous êtes maintenant { $role } de { $project }. Vos dépôts avec ces clés l'utilisent : { $keys }
cli-project-joined-no-folder = Vous êtes maintenant { $role } de { $project }. Il n'a pas de dossier : choisissez-le avec --project
# `nudo project accept` asks before accepting: `$user` shares `$project`, and `$keys` are the repo keys that will use it. Ends in the [y/N] of the answer.
cli-project-accept-question = { $user } partage { $project } avec vous. Vos dépôts avec ces clés l'utiliseront : { $keys }. Accepter ? [y/N]
cli-project-accept-question-no-folder = { $user } partage { $project } avec vous. Il n'a pas de dossier. Accepter ? [y/N]
# Error of `nudo project accept` when there is nobody to ask: `$project` is the project and `$keys` the repo keys that would use it.
cli-project-accept-unconfirmed = vos dépôts avec ces clés utiliseraient { $project } : { $keys }
cli-project-accept-unconfirmed-no-folder = l'invitation à { $project } doit être confirmée
# Hint after the error above.
cli-hint-accept-yes = Ajoutez --yes pour les accepter.
cli-hint-accept-yes-no-folder = Ajoutez --yes pour l'accepter.
# `nudo project decline`: `$project` is the project they will not join.
cli-project-declined = Invitation à { $project } refusée
# Error: `$name` is what was typed for `nudo project accept` or `decline`.
cli-project-invitation-not-found = aucune invitation à un projet « { $name } »
# Error: several invitations are to projects with the same name: `$name` is what was typed.
cli-project-invitation-ambiguous = plusieurs invitations à des projets nommés « { $name } »
# `nudo projects`: the mark on a project with more than one member.
cli-project-shared-mark = partagé
# `nudo user rm`: `$user` is the user that was removed.
cli-user-removed = Utilisateur { $user } supprimé : ses projets partagés sont passés au plus ancien autre membre, le reste sera purgé
# A user named on the command line (`nudo project share`) that the server does not have: `$name` is what was typed.
cli-user-not-found = aucun utilisateur nommé '{ $name }'
# A fragment of an ID on the command line that fits several users: `$name` is what was typed.
cli-user-ambiguous = '{ $name }' correspond à plusieurs utilisateurs
# Hint after a user that was not found: where to see the users.
cli-hint-see-users = voir `nudo user ls`
# What a user is on a project that they made (`nudo project members`, `nudo project share`).
cli-role-owner = propriétaire
# What a user is on a project that was shared with them.
cli-role-editor = éditeur
# `nudo device ls` on a server with several users: heads the list; `$name` is the user of the session that asks.
cli-devices-of = Sessions de { $name } :
cli-pairing-login = Sur le nouvel appareil, lancez :
cli-pairing-scan = Ou scannez ce code QR avec l'app nudo :
# `$server` is the URL this client uses for the server.
cli-pairing-loopback = Ce serveur est à { $server }, qu'aucun autre appareil ne peut joindre : il n'y a donc pas de code QR. Faites pointer ce client vers l'adresse publique du serveur (`nudo config set server <url>`) et relancez la commande.
# `nudo login`
cli-login-code-prompt = Code d'appairage :
cli-login-no-code = aucun code d'appairage donné
cli-login-bad-url = ce n'est pas une adresse de serveur (elle doit commencer par http:// ou https:// et n'avoir ni requête ni fragment) : { $url }
# `$device` is the name the device was given when its code was created.
cli-login-done = Connecté à { $server } en tant que { $device }
# `$variable` is the name of an environment variable.
cli-login-env-overrides = avertissement : { $variable } est définie dans l'environnement et l'emporte sur ce qui vient d'être enregistré dans le fichier de configuration
cli-hint-login-invalid-code = le code est faux, expiré ou déjà utilisé ; créez-en un nouveau avec `nudo device add` ou `nudod device add`
cli-hint-login-unsaved = le code est épuisé et rien n'a été enregistré ; créez-en un nouveau et réessayez
# `$name` is what the user typed.
cli-device-ambiguous = plusieurs appareils correspondent à '{ $name }'
# Hint: `$devices` is a list of devices, one per line, already indented.
cli-hint-device-choose =
    révoquez-en un par son ID :
      { $devices }
# Same as `error-ambiguous`, for a device ID prefix (`nudo device revoke`).
error-ambiguous-device = le préfixe '{ $prefix }' correspond à plus d'un appareil
# `$device` is what the user typed: no active device has that name or ID.
error-no-such-device = aucun appareil actif n'a ce nom ni cet ID : '{ $device }'

## CLI: server

cli-stopped = nudod arrêté sur { $server }
cli-not-running = nudod ne tourne pas sur { $server }
cli-usage-all-alone = --all s'utilise seul ou avec `tui` ; pour une liste, utilisez `nudo ls --all`
cli-no-project-at = aucun projet dans '{ $path }'
cli-offer-init =
    Aucun projet dans { $path }.
    Créer un projet dans ce dossier ? [y/N]
## Errors nudod reports by code
error-not-found = introuvable : { $what }
error-not-found-task = tâche introuvable : { $reference }
error-not-found-project = projet introuvable : { $reference }
error-not-found-comment = commentaire introuvable : { $reference }
error-not-found-link = lien introuvable : { $reference }
error-not-found-device = appareil introuvable : { $reference }
error-not-found-label = étiquette introuvable : '{ $reference }'
error-not-found-project-path = chemin de projet introuvable : '{ $reference }'
error-not-found-dependency = dépendance introuvable : { $reference }
error-ambiguous = le préfixe '{ $prefix }' correspond à plus d'une tâche
error-id-too-short = l'ID '{ $id }' est trop court : utilisez au moins { $min } caractères
error-invalid-id = ID invalide : '{ $id }'
error-title-empty = une tâche a besoin d'un titre
error-title-too-long = le titre d'une tâche peut avoir au plus { $max } caractères (celui-ci en a { $chars }) : mettez les détails dans les notes
error-parent-other-project = une sous-tâche doit être dans le même projet que sa tâche parente
error-subtask-too-deep = un seul niveau de sous-tâches est pris en charge
error-own-parent = une tâche ne peut pas être sa propre tâche parente
error-under-own-subtask = une tâche ne peut pas passer sous l'une de ses propres sous-tâches
error-parent-has-subtasks = une tâche qui a des sous-tâches ne peut pas devenir une sous-tâche
error-comment-empty = un commentaire ne peut pas être vide
error-label-added-and-removed = une étiquette ne peut pas être ajoutée et retirée en même temps
error-unrecognized-date = date non reconnue : '{ $input }'
error-unrecognized-time = heure non reconnue : '{ $input }'
error-ambiguous-comment = le préfixe '{ $prefix }' correspond à plus d'un commentaire
error-no-project = '{ $path }' n'est ni dans un dépôt git ni dans un projet initialisé
error-control-character-title = le titre d'une tâche ne peut pas contenir de caractères de contrôle (trouvé : { $char })
error-control-character-notes = les notes d'une tâche ne peuvent pas contenir de caractères de contrôle autres que des sauts de ligne et des tabulations (trouvé : { $char })
error-control-character-project-name = le nom d'un projet ne peut pas contenir de caractères de contrôle (trouvé : { $char })
error-control-character-label = le nom d'une étiquette ne peut pas contenir de caractères de contrôle (trouvé : { $char })
error-control-character-comment = un commentaire ne peut pas contenir de caractères de contrôle autres que des sauts de ligne et des tabulations (trouvé : { $char })
error-control-character-author = l'auteur d'un commentaire ne peut pas contenir de caractères de contrôle (trouvé : { $char })
error-control-character-device-name = le nom d'un appareil ne peut pas contenir de caractères de contrôle (trouvé : { $char })
error-control-character-stage-name = le nom d'une étape ne peut pas contenir de caractères de contrôle (trouvé : { $char })
error-control-character-user-name = le nom d'un utilisateur ne peut pas contenir de caractères de contrôle (trouvé : { $char })
error-unauthorized = cet appareil n'a pas de session valide : le jeton est absent ou inconnu (lancez `nudo login`)
error-session-revoked = la session de cet appareil a été révoquée (lancez `nudo login` pour le réappairer)
error-invalid-code = ce code d'appairage n'est pas valide : il est peut-être faux, expiré ou déjà utilisé
error-auth-disabled = ce serveur n'exige pas de session, il n'a donc pas d'appareils à appairer ni à lister (définissez NUDO_TOKEN sur le serveur)
error-too-many-attempts = trop de tentatives échouées depuis cette adresse : attendez quelques minutes et réessayez
error-payload-too-large = la requête est trop volumineuse pour le serveur (la limite est de 1 Mio)
error-request-timeout = la requête a mis trop de temps à arriver au serveur et rien n’a changé : réessayez

cli-err-no-log-dir = aucun répertoire trouvé pour le journal de nudod ; définissez HOME
cli-err-create = impossible de créer { $path } : { $reason }
cli-err-open = impossible d'ouvrir { $path } : { $reason }
cli-err-current-dir-gone = le répertoire courant n'existe plus ; placez-vous dans un autre ou utilisez --dir
cli-err-current-dir = impossible de lire le répertoire courant : { $reason }
cli-err-write-output = impossible d'écrire la sortie : { $reason }
cli-err-read-code = impossible de lire le code de connexion : { $reason }
cli-err-notes-create = impossible de créer le fichier de notes : { $reason }
cli-err-notes-read = impossible de lire le fichier de notes { $path } : { $reason }
cli-err-themes-dir = impossible de lire le dossier des thèmes { $path } : { $reason }
cli-err-skill-no-dir = aucun dossier de données où écrire la skill
cli-err-skill-write = impossible d'écrire la skill dans { $path } : { $reason }
cli-err-start-not-found = nudod ne tourne pas sur { $server } et n'a pas pu être lancé : `{ $path }` introuvable à côté de nudo et dans le PATH
cli-err-start = impossible de lancer { $path } : { $reason }
cli-err-not-answering = nudod a été lancé mais ne répond pas sur { $server } ; voir { $log }
cli-err-foreign-server = { $error } ; un autre programme utilise peut-être { $server }
cli-err-stop-remote = nudod sur { $server } n'est pas sur cette machine ; arrêtez-le là où il tourne
cli-err-stop-container = { $message } ; s'il tourne dans un conteneur, arrêtez-le avec `docker compose stop`
cli-err-stop-timeout = nudod sur { $server } ne s'est pas arrêté à temps
# `nudo upgrade` quand il n'y a rien de plus récent, et `nudo upgrade --check` aussi. `$current` est la version de nudo, sous la forme `X.Y.Z`.
cli-upgrade-up-to-date = nudo v{ $current } est à jour
# Première ligne de `nudo upgrade --check` quand une version plus récente existe ; suivent les commandes qui s'exécuteraient, une par ligne. `$current` et `$latest` sont `X.Y.Z` ; `$channel` vaut `homebrew`, `crates`, `installer` ou `unknown` et reste tel quel.
cli-upgrade-check-available = nudo v{ $latest } est disponible (vous avez v{ $current }, installé via { $channel })
# Ce que dit `nudo upgrade` avant de demander ; suivent les commandes qui vont s'exécuter, une par ligne. Mêmes variables que `cli-upgrade-check-available`.
cli-upgrade-confirm = Mettre à jour nudo de v{ $current } à v{ $latest } (installé via { $channel }). Cela exécute :
# La question après les commandes. Les réponses acceptées sont `y` et `yes` dans toutes les langues, donc `[y/N]` reste.
cli-upgrade-prompt = Continuer ? [y/N]
# La réponse à cette question n'était pas un oui.
cli-upgrade-cancelled = Rien n'a été modifié.
# Fin de `nudo upgrade` : la version de nudo installée et celle du nudod en marche, toutes deux `X.Y.Z`.
cli-upgrade-done = nudo v{ $nudo } · nudod v{ $nudod } en marche
# Fin de `nudo upgrade` quand le nudod qui répond n'est pas la version installée. `nudo stop` est une commande et reste.
cli-upgrade-done-stale-server = nudo v{ $nudo } est installé, mais le nudod en marche est v{ $nudod } : arrêtez-le avec `nudo stop` et lancez une commande quelconque pour démarrer le nouveau
# Fin de `nudo upgrade` quand aucun nudod ne tournait.
cli-upgrade-done-not-running = nudo v{ $nudo } est installé ; nudod n'est pas en marche, et la prochaine commande démarre le nouveau
# Fin de `nudo upgrade` quand le démarrage automatique est désactivé. `nudo stop` est une commande et reste.
cli-upgrade-done-restart-yourself = nudo v{ $nudo } est installé ; le démarrage automatique est désactivé, donc l'ancien nudod continue de tourner : arrêtez-le avec `nudo stop` et démarrez le nouveau vous-même
# Fin de `nudo upgrade` avec un serveur sur une autre machine ; `$server` est son adresse.
cli-upgrade-done-remote = nudo v{ $nudo } est installé. Le serveur sur { $server } n'est pas sur cette machine : les notes de version indiquent s'il faut le mettre à jour, ce qui se fait là où il tourne
# Erreur de `nudo upgrade` quand GitHub ne donne pas la dernière version.
cli-err-upgrade-no-latest = impossible de trouver la dernière version de nudo ; vérifiez la connexion réseau
# Erreur de `nudo upgrade` pour un build qu'aucun canal n'a installé (un build de développement, une archive téléchargée à la main).
cli-err-upgrade-unknown-channel = nudo ne sait pas comment il a été installé (ni par Homebrew, ni par crates.io, ni par le script d'installation) et ne peut donc pas se mettre à jour
# Erreur d'usage de `nudo upgrade` sans terminal. `nudo upgrade -y` est une commande et reste.
cli-err-upgrade-needs-yes = il n'y a pas de terminal où poser la question ; lancez `nudo upgrade -y` pour mettre à jour sans demander
# Erreur de `nudo upgrade` quand une commande échoue ; `$command` est la commande, qui reste telle quelle, et `$code` son code de sortie.
cli-err-upgrade-step-failed = `{ $command }` a échoué avec le code de sortie { $code } ; rien d'autre n'a été exécuté et nudod est resté comme il était
# Erreur de `nudo upgrade` : `$command` n'a pas pu démarrer ; `$reason` est l'explication du système.
cli-err-upgrade-spawn = impossible d'exécuter `{ $command }` : { $reason }
# Erreur de `nudo upgrade` : `$url` est l'adresse de l'installateur et `$reason` l'explication.
cli-err-upgrade-download = impossible de télécharger { $url } : { $reason }
# Erreur de `nudo upgrade` sous Windows : `$path` est le fichier de nudo lui-même, qu'il faut renommer pour écrire le nouveau.
cli-err-upgrade-rename = impossible d'écarter { $path } pour le mettre à jour : { $reason }
cli-uninstall-dry-run = nudo uninstall exécuterait :
cli-uninstall-confirm = Ceci supprime nudo et exécute :
cli-uninstall-confirm-purge = --purge supprime aussi vos tâches, réglages et sauvegardes. Pour en garder une copie d'abord, lancez `nudo export > nudo.json`.
cli-uninstall-prompt = Désinstaller ? [y/N]
cli-uninstall-cancelled = Rien n'a été supprimé.
cli-uninstall-kept = Vos tâches et réglages restent dans ces dossiers (`--purge` les supprime) :
cli-uninstall-left = Laissé en place, supprimez-le vous-même si vous voulez :
cli-uninstall-done = nudo est désinstallé.
cli-uninstall-deferred = À la fin de cette commande, `{ $command }` s'exécute ; fermez d'abord tout autre nudo.
cli-uninstall-remote = Le serveur à { $server } n'est pas sur cette machine et n'a pas été touché ; révoquez cet appareil depuis un autre avec `nudo device revoke`.
cli-uninstall-container = Le serveur tourne dans un conteneur et n'a pas été arrêté ; arrêtez-le avec `docker compose stop`.
cli-uninstall-server-still-running = Un serveur répond encore à { $server } (un autre nudo l'a peut-être démarré) ; arrêtez-le vous-même.
cli-uninstall-skill-elsewhere = Si vous avez lié la skill nudo dans les dossiers d'autres agents, supprimez aussi ces liens.
cli-err-uninstall-needs-yes = personne ne peut répondre à la question ici ; lancez `nudo uninstall -y` pour désinstaller sans demander
cli-err-uninstall-remove = impossible de supprimer { $path } : { $reason }
cli-err-uninstall-defer = impossible de programmer `{ $command }` : { $reason }
cli-err-uninstall-step-failed = `{ $command }` a échoué avec le code de sortie { $code } ; rien d'autre n'a été supprimé
cli-error-label = erreur
cli-error-line = { $label } : { $message }
cli-hint-label = conseil
cli-hint-line = { $label } : { $hint }
cli-err-unreachable = impossible de joindre nudod sur { $server } : { $reason }
cli-err-server-url = l'URL du serveur ne peut pas avoir de requête ni de fragment : { $url }
cli-err-server-too-old = le serveur sur { $server } est trop ancien pour cette commande (niveau d'API { $have }, il faut { $need }) ; mettez nudod à jour
cli-err-no-valid-answer = réponse non valide de nudod sur { $server } : { $reason }
cli-err-gave-up = nudod sur { $server } n'est pas revenu en { $seconds } s : { $reason }
cli-err-bad-response = mauvaise réponse de nudod : { $reason }
cli-err-unexpected-response = réponse inattendue de nudod : { $reason }
cli-err-answered = nudod a répondu { $status }

## CLI: backup

cli-backup-disabled = Les sauvegardes sont désactivées. Activez-les avec `nudo config set backup.enabled true`.
cli-backup-folder = Dossier
cli-backup-kept = Conservées
cli-backup-latest = Dernière
cli-backup-saved = Sauvegardé { $path } ({ $size })
cli-backup-kept-value =
    { $count } (les { $keep } plus récentes + une par jour pendant { $days } { $days ->
        [one] jour
       *[other] jours
    })
cli-backup-last-error = Dernière erreur : { $error }
cli-backup-index-rebuilt = Index de recherche reconstruit pour la dernière fois { $when }, après une vérification échouée
cli-backup-only-here-no-folders =
    Ces sauvegardes se trouvent uniquement sur ce disque. Pour les garder ailleurs,
    faites pointer backup.dir vers un dossier synchronisé ou sauvegardé :
cli-backup-only-here-folders = Ces sauvegardes se trouvent uniquement sur ce disque. Dossiers de cette machine synchronisés avec le cloud :
cli-backup-use-one = Pour en utiliser un : nudo config set backup.dir "<dossier>/nudo"
cli-hint-backup-enable = activez-les avec `nudo config set backup.enabled true`
cli-size-bytes = { $size } o
cli-size-kb = { $size } Ko
cli-size-mb = { $size } Mo

## CLI: config

cli-config-empty = { $path } est vide ou absent. Clés :
cli-config-not-set = (non défini)
cli-config-not-set-backup-dir = (non défini ; nudod utilise backups/ à côté de sa base de données)
cli-config-from-env = { $value } (depuis { $env })
cli-config-default = { $value } (par défaut)
cli-config-saved = { $key } enregistré.
cli-config-restarted = nudod local redémarré pour l'appliquer.
cli-config-note-restart-yourself = Note : { $key } est lu par nudod et le démarrage automatique est désactivé : redémarrez vous-même le nudod local pour l'appliquer.
cli-config-saved-not-applied = { $key } est enregistré dans le fichier de configuration, mais le nudod local ne l'a pas pris en compte.
cli-config-unknown-keys-ignored = { $keys } : clés inconnues, ignorées (écrites par une autre version de nudo ?)
cli-config-note-remote = Note : { $key } est lu par nudod, qui tourne sur { $server } ; définissez-le là-bas.
cli-config-no-location = impossible de trouver l'emplacement du fichier de configuration ; définissez HOME ou NUDO_CONFIG
cli-config-remote-is-a-list = Les serveurs distants forment une liste : `nudo login <url>` en ajoute un, l'onglet Réglages du tableau de bord permet de passer de l'un à l'autre et de les retirer, ou modifiez le fichier
cli-config-unknown-key =
    clé inconnue '{ $key }'. Clés connues :
    { $keys }
cli-config-cannot-read = impossible de lire { $path } : { $reason }
cli-config-invalid-file = { $path } n'est pas valide : { $reason }
cli-config-invalid-result = résultat non valide : { $reason }
cli-config-cannot-create = impossible de créer { $path } : { $reason }
cli-config-cannot-write = impossible d'écrire { $path } : { $reason }
cli-config-tmp-left = { $message } ; le fichier temporaire { $path } peut contenir le jeton et n'a pas pu être supprimé ({ $reason }) : supprimez-le à la main
cli-config-needs-bool = '{ $key }' accepte true ou false, pas '{ $value }'
cli-config-needs-one-of = '{ $key }' accepte { $values }, pas '{ $value }'
cli-config-needs-number = '{ $key }' accepte un nombre entier, pas '{ $value }'

## CLI: watch

cli-hint-no-project-watch = lancez `nudo init` pour faire de ce répertoire un projet, ou utilisez `nudo watch --all`
watch-task-created = tâche { $id } créée : { $title }
watch-task-updated = tâche { $id } modifiée : { $title }
watch-task-deleted = tâche { $id } supprimée
watch-project-updated = projet { $name } modifié
watch-project-deleted = projet { $id } supprimé
watch-labels-changed = étiquettes du projet { $id } modifiées
watch-comment = commentaire sur { $id } de { $author } : { $body }
watch-resync = resync : des événements ont pu être manqués
watch-lost = connexion perdue ({ $reason }) ; nouvelle tentative
watch-since-unsupported = le serveur ne peut pas reprendre à partir d'un curseur ; on repart de zéro, des événements ont pu être manqués
watch-err-connect = impossible de suivre les événements : { $reason }

## TUI: views and sections

tui-view-today = Aujourd'hui
tui-view-upcoming = À venir
tui-view-all = Toutes
tui-view-inbox = { inbox-name }

tui-section-overdue = En retard
tui-section-today = Aujourd'hui
tui-section-upcoming = À venir
tui-section-no-date = Sans date
tui-section-completed = Terminées
# Section header in the task list: tasks completed today.
tui-section-completed-today = Terminées aujourd'hui
# Section header in the task list: tasks completed yesterday.
tui-section-yesterday = Terminées hier
tui-section-tomorrow = Demain
tui-section-more = { $count } de plus

## TUI: list

tui-empty-list = Rien ici. Appuyez sur « a » pour ajouter une tâche.
tui-welcome-inbox = Aucune tâche pour l'instant. Un projet réunit les tâches d'un dépôt git ou d'un dossier : ouvrez `nudo` dans un dépôt git et il se crée tout seul, ou exécutez `nudo init` dans un dossier. En attendant, appuyez sur « a » pour ajouter des tâches à la boîte de réception.
tui-welcome-inbox-follow = Aucune tâche pour l'instant. Un projet réunit les tâches d'un dépôt git ou d'un dossier : placez le focus sur un terminal dans un dépôt git et son projet s'ouvre ici, ou exécutez `nudo init` dans un dossier. En attendant, appuyez sur « a » pour ajouter des tâches à la boîte de réception.
tui-welcome-project = Voici le projet { $name } : les tâches de ce dépôt ou de ce dossier vont ici. Appuyez sur « a » pour ajouter la première.
tui-empty-factory = Rien dans l'usine.
tui-empty-search = Aucune tâche ne correspond à la recherche.
tui-loading = Chargement…
tui-start-retry = Appuyez sur r pour réessayer ou sur q pour quitter.
tui-start-quit = Appuyez sur q pour quitter.
tui-saving = Enregistrement… les autres modifications sont en attente.

tui-header-labels-button = étiquettes
tui-header-factory-button = usine
tui-header-done = terminées : { $what }
tui-done-recent = aujourd'hui/hier
tui-done-all = toutes
tui-done-none = aucune
tui-done-today = aujourd'hui
tui-done-shown = Tâches terminées affichées : { $what }
tui-factory-on = Vue usine : tâches par étape
tui-factory-off = Vue habituelle
tui-factory-hint = Ce projet n'a pas encore d'usine. Configurez-la avec p › 4 Usine.
tui-factory-hint-all = La vue usine est propre à chaque projet : ouvrez-en un et appuyez sur f.
tui-factory-layout-auto = auto
tui-factory-layout-list = liste
tui-factory-layout-kanban = kanban
tui-factory-layout-set = Vue usine : { $what }

## TUI: connection and header

tui-live-connecting = connexion
tui-live-unauthorized = non autorisé
tui-live-forbidden = interdit
tui-live-blocked = bloqué
# The session was revoked: the TUI stops trying.
tui-live-revoked = session révoquée : exécutez `nudo login`
tui-live-unreachable = serveur injoignable
# Header: the server answered something that is not valid HTTP.
tui-live-transport = pas de réponse valide
# `$reason` is why the connection failed, as the HTTP client words it.
live-transport-reason = pas de réponse valide : { $reason }
tui-live-offline-http = hors ligne (HTTP { $code })
tui-live-offline = hors ligne
tui-server-local = local
# Header: the server speaks an older API level than this client.
tui-server-older = serveur obsolète
# Header: the server speaks a newer API level than this client.
tui-server-newer = serveur plus récent
tui-update-available = v{ $version }
tui-update-installed = v{ $version }
tui-update-installer = relance l'installateur : { $url }
tui-update-installers = relance les installateurs de nudo et nudod : { $url }
tui-project-git = git

## TUI: dates

tui-weekday-mon = lun
tui-weekday-tue = mar
tui-weekday-wed = mer
tui-weekday-thu = jeu
tui-weekday-fri = ven
tui-weekday-sat = sam
tui-weekday-sun = dim

tui-month-jan = janv
tui-month-feb = févr
tui-month-mar = mars
tui-month-apr = avr
tui-month-may = mai
tui-month-jun = juin
tui-month-jul = juil
tui-month-aug = août
tui-month-sep = sept
tui-month-oct = oct
tui-month-nov = nov
tui-month-dec = déc

tui-date-short = { $day } { $month }
tui-date-short-year = { $day } { $month } { $year }
tui-date-weekday-short = { $weekday } { $day } { $month }
tui-date-full = { $weekday } { $day } { $month } { $year }
tui-date-time = { $date } { $time }

tui-today = aujourd'hui
tui-tomorrow = demain
tui-yesterday = hier
tui-in-days =
    dans { $count } { $count ->
        [one] jour
       *[other] jours
    }
tui-days-ago =
    il y a { $count } { $count ->
        [one] jour
       *[other] jours
    }

## TUI: task detail

tui-field-id = id
tui-field-project = projet
tui-field-parent = parent
tui-field-due = échéance
tui-field-created = créée
tui-field-done = terminée
tui-field-remote = distant
tui-field-depends-on = dépend
tui-field-blocks = bloque
tui-field-stage = étape
tui-field-waiting = attente
tui-pill-blocked = en attente
tui-link-state-open = ouvert
tui-link-state-closed = fermé
tui-link-state-merged = fusionné
tui-link-state-deleted = supprimé
tui-subtasks = Sous-tâches
tui-notes = Notes
tui-notes-empty = Aucune note pour l'instant. Appuyez sur n pour en écrire.
tui-comments = Commentaires
tui-comment-button = + commentaire

## TUI: footer, prompts and notices

tui-confirm-delete-project = Supprimer le projet { $name } et { $tasks } ? y/n
tui-project-tasks =
    { $total ->
        [0] ses 0 tâche
        [one] son unique tâche
       *[other] ses { $total } tâches
    } ({ $parts })
tui-confirm-delete-task = Supprimer la tâche { $name } ? y/n
tui-confirm-delete-comment = Supprimer le commentaire { $name } ? y/n
# What a question without buttons says once answered, or withdrawn.
tui-question-answered = répondue
tui-question-withdrawn = retirée
tui-question-send = Envoyer
tui-confirm-delete-dependency = Supprimer la dépendance à { $name } ? y/n
tui-confirm-delete-dependent = { $name } ne dépendra plus de cette tâche ? y/n
tui-confirm-delete-task-subtasks = Supprimer la tâche { $name } et { $subtasks } ? y/n
tui-task-subtasks =
    { $total ->
        [0] ses 0 sous-tâche
        [one] son unique sous-tâche
       *[other] ses { $total } sous-tâches
    } ({ $parts })
tui-count-open =
    { $count } { $count ->
        [one] ouverte
       *[other] ouvertes
    }
tui-count-completed =
    { $count } { $count ->
        [one] terminée
       *[other] terminées
    }

tui-prompt-add-subtask = Nouvelle sous-tâche
tui-prompt-add = Nouvelle tâche
tui-prompt-add-hint = enter ajoute, esc annule
tui-prompt-add-dates-hint = enter ajoute, tab dates, esc annule
tui-prompt-add-labels-hint = enter ajoute, tab dates et étiquettes, esc annule
tui-prompt-add-row-hint = espace applique, enter ajoute, esc texte
tui-prompt-edit-hint = enter enregistre, esc annule
tui-prompt-edit-dates-hint = enter enregistre, tab dates, esc annule
tui-prompt-edit-labels-hint = enter enregistre, tab dates et étiquettes, esc annule
tui-prompt-edit-row-hint = espace applique, enter enregistre, esc texte
tui-add-date-today = aujourd'hui
tui-add-date-tomorrow = demain
tui-add-date-plus2d = +2d
tui-add-date-monday = lundi
tui-add-more =
    { $count ->
        [0] plus…
       *[other] +{ $count } de plus…
    }
tui-prompt-title = Titre
tui-prompt-due = Échéance
tui-prompt-due-hint = aujourd'hui, vendredi, +3d, 2026-10-20 ; vide efface
tui-prompt-notes = Notes
tui-prompt-comment = Commentaire
# Prompt of the input of a reply to a comment (`R` on a highlighted one).
tui-prompt-reply = Répondre
tui-prompt-edit-comment = Modifier le commentaire
tui-prompt-notes-hint = enter enregistre, alt+enter ou ctrl+j pour une nouvelle ligne
tui-prompt-project-name = Nom du projet

tui-elsewhere-created =
    +{ $count } { $count ->
        [one] tâche
       *[other] tâches
    } dans { $name }
tui-elsewhere-changed =
    { $count } { $count ->
        [one] tâche modifiée
       *[other] tâches modifiées
    } dans { $name }

tui-undoable = { $message }, u pour annuler
tui-undone = Annulé : { $what }
tui-copied = Copié
tui-link-gone = Cette tâche n'existe plus
tui-history-empty = Aucun lien de tâche d'où revenir
tui-no-links = Aucun lien ici
tui-link-copied-ssh = Lien copié : via SSH, nudo ne peut pas l'ouvrir sur votre machine
tui-link-ask-runs = Ouvrir { $path } peut exécuter quelque chose. L'ouvrir ? y/n
tui-link-ask-elsewhere = { $path } est sur une autre machine. L'ouvrir ? y/n
tui-link-file-gone = Ce fichier n'existe plus
tui-link-open-failed = Impossible d'ouvrir le lien : { $error }
tui-settings-reload-failed = Impossible de recharger les réglages, les précédents restent : { $error }
tui-undone-more = Annulé : { $what }, u pour en annuler plus
tui-undo-done = terminée
tui-undo-delete = suppression
tui-undo-move = déplacement
tui-undo-reparent = changement de tâche parente
tui-undo-due = échéance
tui-undo-labels = étiquettes
tui-undo-many = { $count } modifications
tui-nothing-to-undo = Rien à annuler

tui-task-done = Terminée : { $title }
tui-task-reopened = Rouverte : { $title }
tui-task-added = Ajoutée { $id }
tui-task-moved = Déplacée vers { $project }
tui-selection-count = { $count } tâches sélectionnées · m déplacer · del supprimer · esc annuler
tui-tasks-moved-many = { $count } tâches déplacées
tui-labels-title-many = { $count } tâches
tui-labels-saved-many = Étiquettes enregistrées sur { $count } tâches
tui-stage-open-set-many = { $count } confiées aux agents (ouvertes)
tui-stage-needs-input-set-many = { $count } de nouveau en attente de réponse : questions ouvertes
tui-stage-open-cleared-many = { $count } reprises aux agents
tui-stage-skipped-many = { $count } laissées telles quelles
tui-task-nested = Désormais sous-tâche de « { $parent } »
tui-task-unnested = Désormais une tâche de premier niveau
tui-task-deleted = Supprimée
tui-confirm-delete-tasks = Supprimer { $count } tâches ? y/n
tui-confirm-delete-tasks-subtasks = Supprimer { $count } tâches et { $subtasks } ? y/n
tui-tasks-subtasks =
    { $total ->
        [one] leur unique sous-tâche
       *[other] leurs { $total } sous-tâches
    } ({ $parts })
tui-tasks-deleted-many = { $count } tâches supprimées
tui-project-renamed = Renommé en { $name }
tui-project-deleted = Supprimé { $name }
tui-delete-dropped = Suppression de { $name } non lancée : appuyez de nouveau sur del
tui-due-set = Échéance { $date }
tui-due-cleared = Échéance effacée
tui-stage-open-set = Confiée aux agents (ouverte)
tui-stage-open-set-issue = Confiée aux agents (ouverte) ; son ticket { $issue } est encore ouvert sur la forge
tui-stage-open-cleared = Reprise aux agents
tui-stage-needs-input-set = De nouveau en attente de réponse : elle a des questions ouvertes
tui-notes-saved = Notes enregistrées
tui-comment-added = Commentaire ajouté
tui-comment-added-ready = Commentaire ajouté. La tâche est prête : appuyez sur o pour la remettre en ouverte
tui-comment-added-open = Réponse envoyée : plus aucune question, la tâche revient en ouverte
tui-comment-edited = Commentaire modifié
tui-comment-deleted = Commentaire supprimé
tui-dependency-added = Dépendance ajoutée
tui-dependency-removed = Dépendance supprimée
tui-labels-saved = Étiquettes enregistrées
tui-label-removed = Étiquette { $name } retirée
tui-label-filter-set = Tâches avec les étiquettes { $labels }
tui-label-filter-cleared = Filtre d'étiquettes retiré

tui-error-inbox-rename = La boîte de réception ne peut pas être renommée
tui-error-inbox-delete = La boîte de réception ne peut pas être supprimée
tui-error-no-move-target = Il n'y a nulle part où la déplacer
tui-error-no-depend-target = Il n'y a pas d'autre tâche ouverte dont dépendre
tui-error-open-completed = Une tâche terminée ne peut pas être confiée aux agents
tui-error-open-in-stage = Son étape est « { $stage } » : seule une tâche sans étape, en attente de réponse, ouverte ou prête peut basculer
tui-error-parent-unsupported = Ce nudod ne permet pas de changer la tâche parente ; mettez-le à jour
tui-error-has-subtasks = Cette tâche a des sous-tâches, elle ne peut pas en devenir une
tui-add-parent-gone = La tâche sous laquelle elle allait n'est plus là : la sous-tâche a été abandonnée
tui-edit-row-gone = La tâche a quitté la liste : la modification a été abandonnée
tui-error-title-empty = le titre est vide
tui-error-completed-no-order = Les tâches terminées n'ont pas d'ordre manuel
tui-error-order-in-project = L'ordre se définit dans un projet ; ouvrez-en un
tui-error-order-by-due = En retard et À venir sont triées par échéance
tui-error-order-by-stage = Les tâches d'une étape sont triées par date d'entrée dans l'étape
tui-error-order-in-search = Les résultats sont triés par pertinence ; effacez d'abord la recherche
tui-error-task-not-found = tâche introuvable
tui-error-comment-not-found = commentaire introuvable
tui-error-add-failed = Impossible d'ajouter « { $title } » : { $error }
tui-error-unsent-text = Non enregistré : « { $text } »
tui-error-unsent = Ce que vous avez fait après l'enregistrement échoué n'a pas été enregistré
tui-error-worker = le processus d'arrière-plan s'est arrêté ; relancez nudo
# Printed after leaving with a second ctrl+c while a save had not ended.
tui-write-unknown = Vous avez quitté pendant un enregistrement : il a pu atteindre le serveur ou non.
tui-write-no-answer = L'enregistrement n'a pas reçu de réponse : il a pu atteindre le serveur ou non.
tui-error-terminal = impossible de démarrer l'interface du terminal : { $error }
tui-background-panic = un thread d'arrière-plan de nudo a échoué : { $message }
tui-error-editor-exited = { $program } s'est terminé avec { $status } ; rien n'a été enregistré
tui-error-editor-run = impossible d'exécuter { $program } : { $error }
tui-confirm-upgrade = Mettre à jour nudo et nudod maintenant ? y/n
tui-confirm-upgrade-drafts =
    Mettre à jour nudo et nudod maintenant ? { $count ->
        [one] 1 brouillon non enregistré sera perdu
       *[other] { $count } brouillons non enregistrés seront perdus
    }. y/n
tui-confirm-relaunch = Relancer nudo maintenant ? y/n
tui-confirm-relaunch-drafts =
    Relancer nudo maintenant ? { $count ->
        [one] 1 brouillon non enregistré sera perdu
       *[other] { $count } brouillons non enregistrés seront perdus
    }. y/n
tui-upgrade-press-key = La mise à jour a échoué. Appuyez sur une touche pour revenir à nudo.
tui-error-upgrade-exited = la mise à jour s'est terminée avec { $status }
tui-error-upgrade-run = impossible d'exécuter { $program } : { $error }
tui-error-upgrade-exe = impossible de trouver le programme nudo à mettre à jour
tui-error-relaunch = nudo a été mis à jour, mais { $program } n'a pas redémarré : { $error }

tui-editing-notes =
    Modification des notes de « { $title } » dans { $editor }.
    Enregistrez et fermez le fichier pour revenir à nudo.

tui-editing-comment =
    Modification d'un commentaire de « { $title } » dans { $editor }.
    Enregistrez et fermez le fichier pour revenir à nudo.

## TUI: pickers and help

tui-picker-no-match = Aucun résultat
tui-picker-move-title = Déplacer « { $title } »
tui-picker-move-hint = enter déplacer · esc annuler
tui-picker-move-many-title = Déplacer { $count } tâches
tui-picker-theme-title = Thème
tui-picker-theme-hint = enter appliquer · esc rétablir
tui-picker-theme-note = ◐ sombre · ◑ clair · sans marque : suit le terminal
tui-picker-factory-layout-title = Disposition de l'usine
tui-picker-factory-layout-hint = enter appliquer · esc fermer
tui-picker-factory-layout-note = auto : kanban quand trois colonnes tiennent
# Rows of the move picker: `$title` is a task to move under, `$name` a project.
tui-picker-no-parent = Sans tâche parente
tui-picker-parent = Sous : { $title }
tui-picker-project = Projet : { $name }
tui-picker-depend-title = Faire dépendre « { $title } » de
tui-picker-depend-hint = enter ajouter · esc annuler
tui-labels-heading = Attribuer des étiquettes
tui-labels-hint = espace cocher · enter enregistrer · esc annuler
tui-labels-hint-typed = ↓ choisir · enter enregistrer · esc annuler
tui-labels-draft-hint = espace cocher · enter valider · esc annuler
tui-labels-draft-hint-typed = ↓ choisir · enter valider · esc annuler
tui-labels-create = Créer « { $name } »
tui-labels-none = Aucune étiquette dans ce projet : tapez-en une
tui-label-filter-title = Filtrer par étiquettes
tui-label-filter-hint = espace cocher · enter filtrer · esc annuler
tui-label-filter-hint-typed = ↓ choisir · enter filtrer · esc annuler
tui-label-filter-none = Aucune étiquette pour filtrer

# The `esc` at the right of a popup's heading.
tui-popup-esc = esc
# Heading of the help popup.
tui-help-heading = Touches
tui-help-group-navigation = Navigation
tui-help-group-views = Vues
tui-help-group-tasks = Tâches
tui-help-group-notes = Notes et commentaires
tui-help-group-labels = Étiquettes et recherche
tui-help-group-screen = Écran
tui-help-group-general = Général
# Keys at the foot of the help popup when everything fits.
tui-help-hint = esc fermer
# Keys at the foot of the help popup when it scrolls.
tui-help-hint-scroll = ↑↓ défiler · esc fermer
# Heading of the release notes popup after an update. $version is the version, such as 0.3.0.
tui-news-heading = Nouveautés de v{ $version }
# Heading of the release notes popup when it tells about several versions, each under its own number.
tui-news-heading-many = Nouveautés
# Keys at the foot of the release notes popup when everything fits.
tui-news-hint = enter ok
# Keys at the foot of the release notes popup when it scrolls.
tui-news-hint-scroll = ↑↓ défiler · enter ok
# Release notes popup, opened with `w`, when no version has notes yet.
tui-news-empty = Rien à afficher pour l'instant.
# Release notes of 0.3.0, shown in the news popup: a title and a line or two for each change.
news-0-3-0-1-title = `nudo upgrade` met à jour nudo
news-0-3-0-1-body = Elle met à jour nudo et nudod par le canal qui les a installés (Homebrew, cargo ou le script d'installation) et relance le serveur local. `u` dans la boîte des versions (`v`) le fait depuis la TUI et la relance au même endroit.
news-0-3-0-2-title = nudo ouvert détecte les mises à jour
news-0-3-0-2-body = Quand son binaire est mis à jour sous une TUI ouverte, l'en-tête affiche ↻ et la nouvelle version. Appuyez sur `r` dans la boîte des versions (`v`) pour la relancer.
news-0-3-0-3-title = Plus de couleurs d'étape, une usine plus nette
news-0-3-0-3-body = Le sélecteur de couleur d'étape propose 18 couleurs fixes de plus, et la vue usine masque les étapes sans tâches.
news-0-3-1-1-title = Le thème par défaut prend les couleurs de nudo
news-0-3-1-1-body = L'accent est le vert citron du logo, et les liens des notes son cyan. Avec `nudo config set tui.background theme`, la TUI est aussi dessinée sur l'arrière-plan sombre du logo.
news-0-4-0-1-title = Les étapes de l'usine répondent à la souris et à `e`
news-0-4-0-1-body = Dans l'onglet Usine du tableau de bord, un clic sur une étape la sélectionne et `e` (ou un double clic) la renomme ; `open` reste toujours la première. Les étiquettes se renomment aussi avec `e`.
news-0-4-0-2-title = L'usine appartient aux projets
news-0-4-0-2-body = La vue usine et son bouton dans l'en-tête n'apparaissent que dans un projet. Confier avec `o` une tâche sans étape aux agents, dans un projet qui a des étapes mais pas d'usine, propose de la mettre en place.
news-0-4-0-3-title = `-` avance l'échéance d'un jour
news-0-4-0-3-body = `-` avance l'échéance d'un jour, à l'inverse de `+`, même si la tâche passe en retard. Pour revenir en arrière, `-` passe à `'`.
news-0-4-1-1-title = `nudo uninstall` supprime nudo
news-0-4-1-1-body = `nudo uninstall` arrête le serveur local et supprime nudo et nudod par la voie qui les a installés. Vos tâches restent, sauf si vous ajoutez `--purge` ; `--dry-run` montre ce qu'il ferait.
news-0-4-2-1-title = Le panneau latéral crée le projet
news-0-4-2-1-body = Le panneau latéral (`nudo --follow`, celui du mod Herdr) crée et ouvre désormais le projet d'un dépôt git qui n'en a pas encore, comme `nudo` seul.
news-0-4-2-2-title = Un démarrage plus calme hors d'un projet
news-0-4-2-2-body = Hors de tout projet, nudo démarre sur la boîte de réception (`nudo -a` ouvre toujours Toutes). Un nouvel utilisateur sans tâches reçoit un message de bienvenue dans la boîte de réception et dans un projet vide, et la barre latérale indique « Aucun projet » quand il n'y en a pas.
news-0-4-3-1-title = La CLI prend les couleurs de votre thème
news-0-4-3-1-body = `nudo ls`, `search`, `standup`, `show` et les autres listes utilisent les couleurs du thème de la TUI, avec des tableaux, des symboles et des notes en Markdown, et chaque écriture se confirme par ✓. Dans un pipe, avec `NO_COLOR` ou avec `--json`, la sortie ne change pas. `nudo config` n'affiche plus votre jeton.
news-0-4-3-2-title = Marquer plusieurs tâches à la fois
news-0-4-3-2-body = `shift+↑` et `shift+↓` (ou un clic avec une touche de modification) marquent une plage de tâches ; `m` les déplace toutes et `del` les supprime avec une seule question et une seule annulation.
news-0-4-3-3-title = Un projet pour un nouveau dossier
news-0-4-3-3-body = Ouvrir `nudo` dans un dossier qui n'appartient à aucun projet propose d'en créer un, comme le fait `nudo init`.
news-0-4-3-4-title = `nudo watch` reprend là où il s'était arrêté
news-0-4-3-4-body = `nudo watch --json --since <cursor>` reprend après le dernier événement affiché, sans en perdre aucun.
news-0-5-0-1-title = Partagez un projet avec d'autres personnes
news-0-5-0-1-body = Sur votre propre serveur, invitez quelqu'un avec `nudo user invite ana` et partagez un projet avec `nudo project share ana`. Cette personne accepte avec `nudo project accept` ou avec `I` dans la TUI. Chacun ne voit que ses projets et ceux qu'on partage avec lui.
news-0-5-0-2-title = L'usine en kanban
news-0-5-0-2-body = Dans un terminal large, la vue usine dessine désormais une colonne par étape. `F` choisit entre auto, liste et kanban.
news-0-5-0-3-title = Des sous-tâches à toute profondeur
news-0-5-0-3-body = Une sous-tâche peut avoir ses propres sous-tâches, à toute profondeur. La TUI montre trois niveaux à la fois et compte les tâches ouvertes en dessous, comme `+3`.
news-0-5-0-4-title = N'importe quel projet par son nom
news-0-5-0-4-body = `nudo add --project <nom>` et `nudo ls -p <nom>` agissent sur un projet depuis n'importe quel dossier.
news-0-5-0-5-title = La base de données change de format
news-0-5-0-5-body = `nudod` la convertit à son premier démarrage, et une version antérieure ne peut plus l'ouvrir. Il laisse une sauvegarde en s'arrêtant : arrêtez-le donc avant de mettre à jour.

tui-versions-heading = Versions
tui-versions-hint = esc fermer
tui-versions-hint-scroll = ↑↓ défiler · esc fermer
tui-versions-hint-copy = u mettre à jour · y copier · esc fermer
tui-versions-hint-copy-scroll = ↑↓ défiler · u mettre à jour · y copier · esc fermer
tui-versions-hint-relaunch = r relancer · esc fermer
tui-versions-hint-relaunch-scroll = ↑↓ défiler · r relancer · esc fermer
tui-versions-installed = nudo v{ $version } est déjà installé sur le disque. Celui-ci est encore l'ancienne version : relancez-le pour utiliser la nouvelle.
tui-versions-command = Pour mettre à jour, lancez :
tui-versions-not-connected = non connecté
tui-versions-copied = Commande de mise à jour copiée
tui-versions-copied-part = Sélection copiée
tui-versions-differs = Le serveur et ce nudo ont des versions différentes mais parlent le même niveau d'API : ils fonctionnent ensemble.
tui-versions-older-local = Le serveur de cette machine est plus ancien que ce nudo et parle un niveau d'API antérieur. Mettez-le à jour avec la commande ci-dessous.
tui-versions-older-local-restart = Le serveur de cette machine parle un niveau d'API antérieur ({ $server }) à celui de ce nudo ({ $nudo }). Arrêtez-le avec `nudo stop` et lancez n'importe quelle commande pour démarrer celui qui est installé. S'il est toujours plus ancien, mettez à jour le nudod installé ici.
tui-versions-older-remote = Le serveur tourne sur une autre machine et parle un niveau d'API antérieur à celui de ce nudo. Il se met à jour là où il tourne ; nudo ne peut pas le faire d'ici.
tui-versions-newer = Le serveur parle un niveau d'API plus récent que ce nudo. Mettez nudo à jour avec la commande ci-dessous.
tui-versions-newer-unreleased = Le serveur parle un niveau d'API plus récent ({ $server }) que ce nudo ({ $nudo }), mais aucune version publiée plus récente de nudo n'est connue. Le serveur est peut-être une version non publiée. Vous pouvez continuer à utiliser ce nudo et le mettre à jour à la sortie de la prochaine version.
tui-versions-newer-no-command = Le serveur parle un niveau d'API plus récent ({ $server }) que ce nudo ({ $nudo }).
tui-versions-unknown = Pas de connexion au serveur : sa version est inconnue.

## TUI: key hints in the footer

tui-hint-navigate = naviguer
tui-hint-close = fermer
tui-hint-clear = effacer
tui-hint-done = terminer
tui-hint-undone = rouvrir
tui-hint-open = confier
tui-hint-take-back = reprendre
tui-hint-fold = replier
tui-hint-unfold = déplier
tui-hint-add = ajouter
tui-hint-edit = modifier
tui-hint-rename = renommer
tui-hint-due = échéance
tui-hint-notes = notes
tui-hint-comment = commenter
tui-hint-delete = suppr.
tui-hint-completed = terminées
tui-hint-search = chercher
# Footer hint on `s` with the focus on the sidebar: search the projects. Also the faint word in the field while it is empty.
tui-hint-search-projects = chercher des projets
tui-search-hint = enter garder · esc effacer · ↑↓ résultats
# Footer hints while the sidebar's search is typed: `enter` opens the project highlighted, `esc` closes the search, the arrows choose. Items are split on " · ", and each into its key and what it does on its first space.
tui-sidebar-search-hint = enter ouvrir · esc fermer · ↑↓ choisir
tui-sidebar-no-projects = Aucun projet
tui-hint-help = aide
tui-hint-reply = répondre
tui-hint-reorder = réordonner

## TUI: help popup

tui-help-move = Naviguer entre tâches et panneaux
tui-help-top-bottom = Début / fin
tui-help-next-view = Vue suivante / précédente
tui-help-views = { tui-view-today }, { tui-view-upcoming }, { tui-view-all }, Boîte
tui-help-home = Projet de départ
tui-help-close = Fermer la tâche, effacer la recherche
tui-help-links = Lien suivant / précédent ; enter le suit
tui-help-go-back = Revenir après un lien suivi
tui-help-done = Terminer / rouvrir
tui-help-open = Confier aux agents / reprendre
tui-help-fold = Replier sous-tâches ou section (⏵ ⏷ ⏶)
tui-help-add = Ajouter tâche ou sous-tâche (@ven : échéance)
tui-help-edit = Modifier titre (détail : commentaire ; barre latérale : nom)
tui-help-due = Échéance : aujourd'hui, ven, +3d…
tui-help-due-today = Échéance aujourd'hui
tui-help-postpone = Reporter d'un jour
tui-help-bring-forward = Avancer d'un jour
tui-help-notes = Notes rapides (multiligne : $EDITOR)
tui-help-notes-editor = Notes dans $EDITOR
tui-help-comment = Ajouter un commentaire
tui-help-reply = Répondre à un commentaire
tui-help-move-task = Déplacer vers tâche ou projet
tui-help-select-range = Marquer une plage de tâches
tui-help-depend = Dépendre d'une autre tâche
tui-help-labels = Ajouter/retirer des étiquettes (tâche ouverte : aussi l)
tui-help-label-filter = Filtrer par étiquettes (esc le retire)
tui-help-delete = Supprimer (barre latérale : projet)
tui-help-reorder = Descendre / monter la tâche
tui-help-undo = Annuler le dernier changement
tui-help-cycle-done = Terminées : aujourd'hui/hier, toutes, aucune…
tui-help-factory = Vue usine : tâches groupées par étape
tui-help-factory-layout = Disposition de l'usine : auto, liste ou kanban
tui-help-search = Chercher (barre latérale : projets ; esc efface)
tui-help-help = Aide
# Help popup: `w` shows what changed in the latest version.
tui-help-news = Nouveautés
tui-help-versions = Versions et comment les mettre à jour
tui-help-invitations = Invitations à des projets
tui-help-sidebar = Afficher / masquer la barre latérale
tui-help-maximize = Panneau en plein écran / revenir
tui-help-ids = Afficher / masquer les ID des tâches
tui-help-quit = Quitter

theme-embedded = thème intégré `{ $name }`
theme-error-name = `{ $name }` n'est pas un nom de thème valide : utilisez des lettres, des chiffres, `-` et `_`
theme-error-not-found = aucun thème ne s'appelle `{ $name }` : ce fichier n'existe pas et les thèmes intégrés sont { $embedded }
theme-error-not-found-no-dir = aucun thème ne s'appelle `{ $name }` : les thèmes intégrés sont { $embedded }
theme-error-extends-missing = il étend `{ $name }`, qui n'est ni un thème du dossier des thèmes ni un thème intégré
theme-error-read = lecture impossible : { $error }
theme-error-invalid = le thème n'est pas valide : { $detail }
theme-error-cycle = les thèmes s'étendent les uns les autres en boucle : { $chain }
theme-hint-env = Pour démarrer la TUI, supprimez `NUDO_TUI_THEME` ou donnez-lui un autre thème.
theme-hint-file = Pour démarrer la TUI, exécutez `nudo config unset tui.theme` ou donnez à `tui.theme` un autre thème.
theme-hint-default = Pour démarrer la TUI, corrigez ce fichier ou supprimez-le.
theme-detail-missing-key = clé `{ $key }` manquante
theme-detail-missing-table = table `{ $key }` manquante
theme-detail-colour = `{ $key }` doit être une couleur, pas un nom de palette
theme-detail-amount = `{ $key }` doit être compris entre 0 et 1
theme-detail-fallback = `{ $key }` a besoin d'un `fallback` ou d'un `fallback_256`
theme-detail-task-link = `{ $key }` a besoin d'un `fg` ou de l'un de `bold`, `italic` et `underlined`
theme-error-no-file = le fichier n'existe pas
cli-theme-embedded = { $name } (intégré)
cli-theme-user = { $name } ({ $path })
cli-theme-replaces = { $name } ({ $path }, remplace le thème intégré)
cli-theme-valid = { $path } : le thème est valide
cli-theme-show-background = { $name } : fond { $color } ({ $mode })
cli-theme-mode-dark = sombre
cli-theme-mode-light = clair
cli-theme-show-none = { $name } : pas de fond propre

## Task stages

stage-open = ouverte
stage-planning = en planification
stage-ready = prête
stage-in-progress = en cours
stage-on-review = en revue
stage-needs-input = attend une réponse
stage-unknown = inconnue

tui-help-dashboard = Tableau de bord (⚙)
tui-dashboard-tab-labels = Étiquettes
tui-dashboard-tab-stats = Stats
tui-dashboard-tab-factory = Usine
tui-dashboard-tab-settings = Réglages
tui-dashboard-hint-tabs = onglets
tui-dashboard-hint-close = fermer

# Drafts of the notes and comment inputs.
tui-draft-kept = Brouillon conservé ; rouvrez-le pour continuer
tui-draft-restored = Brouillon restauré
tui-error-draft-kept = { $error } ; le texte est conservé comme brouillon
tui-notes-changed = Les notes ont changé pendant que vous les modifiiez ; votre texte est conservé comme brouillon, rouvrez-le pour continuer sur les notes actuelles
tui-dashboard-hint-move = naviguer
tui-dashboard-hint-change = changer
tui-dashboard-hint-remove = retirer
tui-settings-scope = Ces réglages valent pour tous les projets.
tui-settings-theme = Thème
tui-settings-density = Densité
tui-settings-icons = Icônes
tui-settings-icons-auto = Automatique ({ $value })
tui-settings-key-hints = Raccourcis
tui-settings-top-margin = Marge en haut
tui-settings-top-margin-auto = Automatique ({ $value })
tui-settings-density-compact = compacte
tui-settings-density-comfortable = confortable
tui-settings-on = oui
tui-settings-off = non
tui-settings-fixed-by-env = fixé par { $var }
tui-settings-fixed-status = { $var } est définie dans l'environnement, elle l'emporte donc sur le fichier de configuration.
tui-settings-no-config = Il n'y a pas de chemin pour le fichier de configuration, rien ne peut donc être changé ici.
tui-settings-help-theme = Les couleurs de la TUI.
tui-settings-help-density = La place que la liste laisse entre les lignes.
tui-settings-help-icons = Icônes Nerd Font. Si vous voyez des carrés ci-dessous, installez une Nerd Font et choisissez-la dans votre terminal, ou désactivez les icônes. En automatique, nudo les désactive dans Terminal.app si sa police n'est pas une Nerd Font.
tui-settings-help-key-hints = Affiche en bas les touches de la liste des tâches ; désactivé, leur ligne passe aux panneaux et ? ouvre toujours l'aide. Le tableau de bord, la recherche et les popups gardent les leurs.
tui-settings-help-top-margin = Laisse une ligne vide en haut, pour que l'en-tête ne touche pas la barre d'onglets du terminal. En automatique, elle s'active dans Warp.
tui-settings-icons-sample = Exemple :

tui-preview-task-normal = Une tâche normale
tui-preview-task-selected = La tâche sélectionnée
tui-preview-task-done = Une tâche terminée
tui-preview-task-overdue = Une tâche en retard
tui-preview-task-today = Une tâche pour aujourd'hui
tui-preview-task-label = Une tâche en cours
tui-preview-label = design
tui-preview-markdown-text = **Gras**, *italique* et `code`
tui-preview-markdown-item = Un élément de liste
tui-preview-markdown-quote = Une citation
tui-preview-comment = Un commentaire de la tâche sélectionnée
tui-preview-band = Une bande de popup
tui-preview-pill = pastille

tui-stats-card-today = Du jour
tui-stats-card-open = Ouvertes
tui-stats-card-week = Semaine
tui-stats-card-month = Mois
tui-stats-card-active-days = Jours act.
tui-stats-card-streak = Série
tui-stats-overdue = { $count } en retard
tui-stats-loading = Chargement…
tui-stats-unsupported = Le serveur n'a pas de statistiques ; mettez nudod à jour
tui-stats-empty = Aucune tâche terminée pour l'instant
tui-prompt-server-url = URL du serveur
tui-prompt-server-url-hint = adresse du serveur nudo
tui-settings-server = Serveur
tui-settings-server-local = Local
tui-settings-server-no-remote = Aucun serveur distant gardé : appuyez sur enter pour en saisir un.
tui-settings-help-server = Où sont les tâches de nudo : Local, un nudod sur cette machine que nudo démarre au besoin, ou un serveur distant. ← → parcourent Local et chaque serveur distant ; enter en ajoute un, vérifié avant d'être enregistré ; d retire de cet appareil celui qui est choisi. nudo l'utilise dès son prochain démarrage.
tui-settings-server-saved = Serveur enregistré. Il s'applique au redémarrage de nudo.
tui-settings-server-not-nudo = { $url } répond, mais ce n'est pas un serveur nudo.
tui-settings-server-needs-pairing = Ce serveur demande un appairage : nudo login { $url } <code>
tui-settings-server-remove-question = Retirer de cet appareil le serveur distant { $url } et son jeton ?
tui-settings-server-removed = { $url } retiré de cet appareil. Il reste appairé sur le serveur.
tui-settings-server-local-not-removable = Local ne peut pas être retiré.
tui-settings-server-not-in-use = non utilisé
tui-settings-server-not-paired = non appairé
tui-settings-server-added-unpaired = { $url } ajouté, mais il demande un appairage : nudo login { $url } <code>

# The Stats tab's bars of completed tasks.
tui-stats-chart-weeks = Par semaine
tui-stats-chart-months = Par mois
tui-prompt-backup-dir = Dossier des sauvegardes
tui-prompt-backup-dir-hint = chemin absolu ; vide pour celui par défaut
tui-settings-backup-dir = Dossier des sauvegardes
tui-settings-help-backup-dir = Le dossier où nudod garde ses sauvegardes. Vide, il revient à backups/ à côté de la base. Il est vérifié avant d'être enregistré, et le nudod local redémarre pour l'utiliser. Appuyez sur enter pour le saisir.
tui-settings-backup-dir-default = backups/ à côté de la base
tui-settings-backup-dir-not-utf8 = { $dir } n'est pas de l'UTF-8 valide.
tui-settings-backup-dir-relative = { $dir } n'est pas un chemin absolu.
tui-settings-backup-dir-create = Impossible de créer { $dir } : { $error }
tui-settings-backup-dir-write = Impossible d'écrire dans { $dir } : { $error }

# Dashboard settings: language
tui-settings-language = Langue
tui-settings-language-auto = Automatique
tui-settings-help-language = Langue des textes de nudo, appliquée aussitôt ; automatique suit les paramètres régionaux (LC_ALL, LC_MESSAGES, LANG).

# Dashboard settings: comment author and nudod autostart
tui-prompt-author = Auteur des commentaires
tui-prompt-author-hint = nom de l'auteur de vos commentaires ; vide pour celui de votre utilisateur système
tui-settings-author = Auteur des commentaires
tui-settings-help-author = Le nom sous lequel vos commentaires sont écrits, appliqué aussitôt. Vide revient au nom de votre utilisateur système. Appuyez sur enter pour le saisir.
tui-settings-autostart = Démarrer nudod
tui-settings-help-autostart = Indique si nudo démarre un nudod local quand il en a besoin. Pris en compte à la prochaine ouverture de nudo ; le désactiver n'arrête pas le nudod en cours (nudo stop). Sans effet avec un serveur distant.

# Dashboard settings: the backup settings
tui-settings-backup-enabled = Sauvegardes automatiques
tui-settings-backup-keep = Sauvegardes à garder
tui-settings-backup-days = Sauvegardes quotidiennes pendant (jours)
tui-settings-backup-delay = Attente avant une sauvegarde (s)
tui-prompt-backup-keep = Sauvegardes à garder
tui-prompt-backup-days = Jours de sauvegardes quotidiennes
tui-prompt-backup-delay = Secondes avant une sauvegarde
tui-prompt-backup-number-hint = un nombre entier ; vide pour celui par défaut
tui-settings-help-backup-enabled = Si nudod fait des sauvegardes automatiques. Le nudod local redémarre pour appliquer un changement. Appuyez sur enter pour activer ou désactiver.
tui-settings-help-backup-keep = Combien de sauvegardes récentes garder (10 par défaut). 0 compte pour 1. Appuyez sur enter pour le saisir.
tui-settings-help-backup-days = Garde aussi une sauvegarde par jour pendant ce nombre de jours (30 par défaut). 0 ne garde aucune sauvegarde quotidienne. Appuyez sur enter pour le saisir.
tui-settings-help-backup-delay = Secondes sans modification avant une sauvegarde (300 par défaut). 0 fait une sauvegarde après chaque modification. Appuyez sur enter pour le saisir.
tui-settings-backup-off-note = sauvegardes désactivées
tui-settings-background = Arrière-plan
tui-settings-background-terminal = celui du terminal
tui-settings-background-theme = celui du thème
tui-settings-help-background = L'arrière-plan sur lequel la TUI est dessinée : celui du terminal (il garde sa transparence, son flou ou son image) ou celui du thème.
tui-settings-background-no-truecolor-note = celui du terminal : pas de couleur 24 bits
tui-settings-background-no-own-note = celui du terminal : le thème n'en a pas
tui-settings-backup-saved = Réglages des sauvegardes enregistrés. Ils s'appliquent au démarrage de nudod.
tui-settings-backup-restarted = Réglages des sauvegardes enregistrés. Le nudod local a redémarré pour les utiliser.
tui-settings-backup-restart-yourself = Réglages des sauvegardes enregistrés. Le démarrage automatique est désactivé : redémarrez vous-même le nudod local.
tui-settings-backup-not-applied = Les réglages des sauvegardes sont enregistrés dans le fichier de configuration, mais le nudod local ne les a pas pris en compte.

cli-invalid-stage-id = identifiant d'étape invalide '{ $id }' : utilisez des minuscules, des chiffres et des tirets (32 caractères au plus)
cli-invalid-stage-tone = teinte d'étape invalide '{ $tone }' : utilisez une couleur du terminal (red, bright-blue...), une teinte mixte (orange, lime, teal, azure, violet, pink) ou accent, success, warning ou danger
cli-hint-no-project-stage = lancez `nudo init` pour faire de ce répertoire un projet, ou utilisez `--project`
cli-stage-col-id = id
cli-stage-col-name = nom
cli-stage-col-color = sombre
cli-stage-col-light = clair
cli-stage-blink = clignote
cli-stage-init-already = ce projet a déjà des étapes en plus de open et needs-input ; rien n'a été écrit
cli-stage-exists = le projet a déjà une étape '{ $id }'
cli-stage-edit-nothing = rien à modifier : passez --name, --color, --color-light ou --blink (ou leurs formes --no-)
cli-stage-mv-itself = une étape ne peut pas être placée à côté d'elle-même ('{ $id }')
cli-stage-open-first = l'étape 'open' est toujours la première
cli-hint-stage-not-in-project = voyez les étapes du projet avec `nudo stage ls` ; configurez une usine avec `nudo stage init` ou `nudo stage add <id>`
cli-hint-stage-in-use = indiquez où vont ses tâches avec `--to <étape>`, ou `--to none` pour les laisser sans étape
error-stage-not-in-project = '{ $stage }' n'est pas une étape de ce projet (ses étapes : { $valid })
error-stage-in-use = l'étape '{ $stage }' a encore { $tasks } tâche(s)
error-notes-changed = les notes de la tâche { $task } ont changé depuis votre lecture
cli-hint-notes-changed = relisez `notes_md` et `notes_hash` avec `nudo show <tâche> --json`, refaites la modification sur les nouvelles notes et réessayez
error-mandatory-stage = l'étape '{ $stage }' est obligatoire : tout projet l'a
error-invalid-stage-id = identifiant d'étape invalide : '{ $id }'
error-too-many-stages = un projet a au plus { $max } étapes

## TUI : l'onglet Factory du tableau de bord

tui-factory-none = Ce projet n'a pas encore d'usine.
tui-factory-about = L'usine confie les tâches aux agents par étape : une tâche passe d'une étape à la suivante à mesure qu'elle est planifiée, travaillée et relue. Tout projet a les étapes « ouverte » et « attend une réponse » ; le modèle ajoute le reste.
tui-factory-apply = appliquer ce modèle
tui-factory-other-flows = Autres flux possibles avec a, del et j/k :
tui-factory-flow-short = Open › Planning › In progress › On review
tui-factory-flow-long = Open › Planning › In progress › Agent review › Pull request
tui-factory-unsupported = Le serveur ne peut pas configurer les étapes ; mettez nudod à jour
tui-factory-mandatory = « { $name } » est obligatoire : tout projet l'a
tui-confirm-delete-stage = Supprimer l'étape { $name } ? y/n
tui-confirm-delete-label = Supprimer l'étiquette { $name } ? Elle sera retirée de toutes ses tâches ({ $count } ouvertes). y/n
tui-prompt-label-name = Nom de l'étiquette
tui-labels-tab-loading = Chargement des étiquettes…
tui-labels-tab-none = Ce projet n'a pas d'étiquettes : elles se créent en les donnant à une tâche
tui-label-updated = Étiquette { $name } mise à jour
tui-label-deleted = Étiquette { $name } supprimée
# Asked on `i` in the Factory tab of a project with stages of its own; `$name` is the project.
tui-confirm-reset-stages = Remplacer les étapes de { $name } par celles du modèle ? Les tâches des étapes qui disparaissent restent sans étape. y/n
# Asked after `o` hands a task to a project with no factory; `$name` is the project.
tui-confirm-set-up-factory = L'usine de { $name } n'est pas prête : aucun agent ne prendra la tâche. La configurer maintenant ? y/n
tui-factory-template-already = Les étapes sont déjà celles du modèle
tui-picker-no-stage = Sans étape
tui-picker-stage-title = Déplacer les tâches de « { $name } » vers
tui-picker-stage-hint = enter déplacer et supprimer · esc annuler
tui-prompt-stage-name = Nom de l'étape
tui-prompt-stage-name-hint = vide pour utiliser son id
tui-prompt-new-stage = Nouvelle étape
tui-prompt-new-stage-hint = son id : minuscules, chiffres et tirets
tui-dashboard-hint-rename = renommer
tui-dashboard-hint-animate = animer
tui-dashboard-hint-color = couleur
# Heading of the popup that chooses the colour of a stage.
tui-color-heading = Couleur de l'étape
tui-color-heading-label = Couleur de l'étiquette
# Foot of the colour popup while the keys are on the swatches: items split on " · ", key and what it does on the first space, so keep both.
tui-color-hint-swatches = ←↑↓→ choisir · tab hex · enter enregistrer · esc annuler
# Foot of the colour popup while the keys are in the hex field.
tui-color-hint-field = tab échantillons · enter enregistrer · esc annuler
# The hex field of the colour popup holds something that is not a colour.
tui-color-invalid = Couleur invalide : six chiffres hexadécimaux, comme 5fffff
tui-dashboard-hint-add = ajouter
tui-dashboard-hint-reorder = réordonner
tui-dashboard-hint-delete = supprimer
tui-dashboard-hint-template = modèle

tui-invitations-heading = Invitations
tui-invitations-hint = a accepter · d refuser
tui-invitations-keys = Vos dépôts avec ces clés utiliseront le projet :
tui-invitations-from = de { $user }
tui-invitation-accepted = Vous avez rejoint { $name }
tui-invitation-declined = Invitation à { $name } refusée
tui-invitation-gone = L'invitation à { $name } n'existe plus
tui-invitation-key-taken = Vous avez déjà un projet avec l'une de ces clés
