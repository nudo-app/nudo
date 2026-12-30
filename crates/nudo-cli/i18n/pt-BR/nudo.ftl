# Texto visível do `nudo` em português do Brasil, revisado mensagem a mensagem contra o
# inglês e o glossário (i18n/GLOSSARY.md). Uma mensagem que falte aqui aparece em inglês.
# Tratamento formal (você, imperativo); aspas “ ” nos textos.
# Os textos das dicas do rodapé são curtos: disputam a largura do terminal.

## Shared

inbox-name = Caixa de entrada

## CLI: task output

cli-no-tasks = Nenhuma tarefa.
cli-due-overdue = atrasada { $date }
cli-due-today = hoje
cli-due-tomorrow = amanhã
cli-due-with-time = { $due } { $time }
cli-detail-id = id
cli-detail-project = projeto
cli-detail-due = vence
cli-detail-done = feita
cli-detail-stage = etapa
cli-deleted = Excluída { $id } { $title }
cli-comments-heading = Comentários
cli-no-comments = Nenhum comentário.
cli-no-notes-history = Nenhuma versão anterior das notas.
cli-notes-chars = { $count ->
        [one] 1 caractere
       *[other] { $count } caracteres
    }
cli-notes-no-version = a tarefa { $task } não tem a versão { $seq } das suas notas
cli-notes-restored = Notas da versão { $seq } restauradas; as notas substituídas também viram uma versão
cli-hint-notes-restore-changed = as notas mudaram durante a restauração: veja `nudo notes history <tarefa>` e tente de novo
cli-invalid-notes-version = versão inválida '{ $version }': use o número dela, como `3` ou `v3`
cli-commented = Comentário { $id } adicionado a { $task } { $title }
cli-comment-deleted = Comentário { $id } excluído
cli-comment-edited = Comentário { $id } editado
# Under a reply's header in `nudo comment ls` and `nudo show`: the comment it answers.
# `$id` is its short ID, `$author` who wrote it, `$excerpt` the start of its text.
cli-reply-to = ↳ para #{ $id }: “{ $excerpt }”
cli-reply-to-author = ↳ para #{ $id } · { $author }: “{ $excerpt }”
cli-reply-to-missing = ↳ para #{ $id }
# Last line of a question: whether it still waits. `$answer` is the start of the reply.
cli-question-open = pergunta · sem resposta
cli-question-answered = pergunta · respondida com “{ $answer }”
cli-question-withdrawn = pergunta · retirada
# Notice in `nudo show`: `$count` questions of the task have no answer.
cli-open-questions =
    { $count ->
        [one] 1 pergunta sem resposta
       *[other] { $count } perguntas sem resposta
    }
# `nudo comment withdraw`: `$id` is the question as the user named it.
cli-comment-withdrawn = Pergunta { $id } retirada
# `nudo edit --stage` on a task with open questions: `$questions` lists their short IDs.
error-open-questions = a tarefa { $task } tem perguntas abertas ({ $questions })
cli-hint-open-questions = responda com `nudo comment add <tarefa> --reply-to <pergunta>` ou retire a pergunta com `nudo comment withdraw <pergunta>`
cli-nothing-to-change = nada a alterar: use --title, --due, --no-due, --notes, --append-notes, --prepend-notes, --parent, --no-parent, --project, --stage, --no-stage, --label ou --unlabel
cli-parent-unsupported = o servidor é antigo demais para mudar a tarefa mãe; atualize o nudod
cli-subtask-moves-with-parent = uma subtarefa muda de projeto com a tarefa mãe
cli-hint-move-parent = mova a tarefa de primeiro nível: `nudo edit { $parent } --project <projeto>`
cli-task-moved = movida para { $project }
cli-labels-unsupported = o servidor é antigo demais para etiquetas; atualize o nudod
cli-standup-yesterday = Ontem
cli-standup-friday = Sexta-feira
cli-standup-weekend = Fim de semana
cli-standup-today = Hoje
cli-standup-tomorrow = Amanhã
cli-standup-overdue-marker = [atrasada]
cli-hint-no-project-add = execute `nudo init` para transformar este diretório em um projeto, ou use `--inbox`
cli-hint-no-project-ls = execute `nudo init` para transformar este diretório em um projeto, ou use `nudo ls --all`
cli-hint-no-project-search = execute `nudo init` para transformar este diretório em um projeto, ou busque sem `--here`
cli-hint-no-project-labels = execute `nudo init` para transformar este diretório em um projeto, ou use `--project`

## CLI: projects

cli-no-projects = Nenhum projeto.
cli-no-labels = Nenhuma etiqueta.
cli-project-path-missing = (caminho não encontrado, veja `nudo link`)
cli-project-no-folder = sem pasta
cli-project-git = { $name } é um repositório git: já é um projeto.
cli-project-at = Projeto { $name } em { $path }
cli-project-now-also-at = O projeto { $name } agora também está em { $path }
cli-project-now-at = O projeto { $name } agora está em { $path }
cli-project-renamed = { $old } renomeado para { $new }
cli-project-deleted = Projeto { $name } excluído
cli-label-renamed = Etiqueta { $old } renomeada para { $new }
cli-label-recolored = A etiqueta { $name } agora é { $color }
cli-label-deleted = Etiqueta { $name } excluída
cli-project-delete-inbox = a caixa de entrada não pode ser excluída
cli-confirm-delete-project = Excluir o projeto { $name } e { $tasks }? [y/N]
cli-confirm-required = excluir o projeto { $name } precisa de confirmação
cli-hint-confirm-yes = adicione `--yes` para excluí-lo sem perguntar
cli-cancelled = Cancelado
cli-project-inside = Está dentro do projeto { $parent }, cujas tarefas ficam lá.
cli-project-took-over = O repositório assumiu estes projetos; as tarefas deles só aparecem nas visões globais:
cli-project-keeps-nested = Estes projetos dentro dele mantêm suas próprias tarefas:
cli-project-moved = '{ $path }' parece um projeto que foi movido
cli-project-has-remote = '{ $path }' tem um remoto que pertence ao projeto { $name }: ele encontra seu projeto sozinho
cli-project-rekeyed = { $linked }
    Agora ele segue { $key }
cli-project-link-inbox = a caixa de entrada não tem diretório e não pode ser vinculada a um
cli-project-not-found = nenhum projeto chamado '{ $name }'
cli-label-not-found = nenhuma etiqueta chamada '{ $name }'
cli-project-ambiguous = vários projetos se chamam '{ $name }'
cli-hint-see-projects = veja `nudo projects`
cli-hint-see-labels = veja `nudo labels`
cli-hint-use-id =
    use o id dele:
      { $ids }
cli-hint-link-holder = para usar esse projeto aqui, execute `nudo link { $name }`
cli-hint-moved = se o projeto foi movido para cá, execute { $commands }; se é novo, execute `nudo init --new`
cli-or = { $left } ou { $right }
cli-path-still-exists = '{ $path }' ainda existe
cli-path-not-of-project = '{ $path }' não é um caminho do projeto '{ $name }'
cli-project-no-missing-path = o projeto '{ $name }' não tem nenhum caminho não encontrado nesta máquina
cli-project-several-missing-paths = o projeto '{ $name }' tem vários caminhos não encontrados
cli-hint-choose-from =
    escolha um com --from:
      { $paths }

## CLI: remote links

cli-links-heading = Links
cli-no-links = Sem links.
cli-link-kind-issue = issue
cli-link-kind-pull-request = pull request
cli-link-kind-link = página web
cli-link-state-open = aberto
cli-link-state-closed = fechado
cli-link-state-merged = mesclado
cli-link-state-deleted = excluído
cli-linked = { $task } { $title } vinculada a { $url }
# `nudo remote find` when no task links the item.
cli-remote-find-none = Nenhuma tarefa vincula esse item.
# `nudo remote add`: heading of the list of the other tasks that link the item.
cli-linked-also = Também vinculado por:
cli-link-detached = Link { $id } removido
error-ambiguous-link = o prefixo '{ $prefix }' corresponde a mais de um link

## CLI: dependencies

cli-depends-on-heading = Depende de
cli-blocks-heading = Bloqueia
# After the title of a blocked task in `nudo ls`.
cli-blocked-mark = (aguardando)
# `nudo dep add` and `nudo dep rm`: `$task`/`$title` wait for `$on`/`$on_title`.
cli-dep-added = { $task } { $title } agora depende de { $on } { $on_title }
cli-dep-exists = { $task } { $title } já depende de { $on } { $on_title }
cli-dep-removed = { $task } { $title } não depende mais de { $on } { $on_title }
cli-reordered-before = { $task } { $title } movida para antes de { $other } { $other_title }
cli-reordered-after = { $task } { $title } movida para depois de { $other } { $other_title }
error-dependency-self = a tarefa { $task } não pode depender de si mesma
error-dependency-cycle = a tarefa { $task } não pode depender da tarefa { $on }: isso seria um ciclo
error-dependency-missing = a tarefa { $task } não depende da tarefa { $on }
error-reorder-self = a tarefa { $task } não pode ser colocada ao lado de si mesma
error-reorder-not-sibling = as tarefas { $task } e { $other } não são irmãs: precisam do mesmo projeto e da mesma tarefa mãe

## CLI: devices

cli-no-devices = Nenhum dispositivo ativo.
# `nudo device ls`: `$when` is a local date and time.
cli-device-created = criado { $when }
cli-device-last-used = último uso { $when }
cli-device-never-used = nunca usado
# The mark on the device that made the request.
cli-device-current = este dispositivo
# `nudo device revoke`: `$name` is the device name and `$id` the end of its ID.
cli-device-revoked = Dispositivo { $name } revogado ({ $id })
# Same, for a device that was not in the list, named as the user named it.
cli-device-revoked-as-named = Dispositivo { $id } revogado
cli-device-revoked-current = Era o dispositivo que você está usando. Para recuperar o acesso, crie um código no servidor com `nudod device add` e pareie este dispositivo.
# `nudo device add`: `$name` is the device name and `$when` the local date and time the code stops working.
cli-pairing-code = Código de pareamento para { $name }, válido uma vez até { $when }:
# `nudo user invite`: `$name` is the name of the new user and `$when` the local date and time the code stops working.
cli-invitation-code = Convite para { $name }, válido uma vez até { $when }:
# `nudo user ls`: the mark on the admin.
cli-user-admin = administrador
# `nudo project share`: `$project` is the project, `$user` the user it was shared with and `$role` what they are on it.
cli-project-shared = { $project } compartilhado com { $user } como { $role }
# `nudo project share` for a user who was a member already: `$user` is the user and `$project` the project.
cli-project-already-shared = { $user } já é membro de { $project }
# `nudo project unshare`: `$user` is no longer a member of `$project`.
cli-project-unshared = { $user } removido de { $project }
# `nudo project share`: `$user` was invited to `$project` and will be `$role` once they accept.
cli-project-invited = { $user } recebeu um convite para { $project } como { $role }. Para aceitar: nudo project accept
# `nudo project share` for a user who was invited already and has not accepted: `$user` is the user and `$project` the project.
cli-project-already-invited = { $user } já tem um convite para { $project } e ainda não aceitou
# `nudo project members`: in place of the role of a user who was invited and has not accepted.
cli-member-invited = com convite
# `nudo project invitations`: one line per project; `$project` is its name, `$user` shares it and `$keys` are the repo keys that will use it.
cli-project-invitation = { $project } de { $user } (chaves: { $keys })
cli-project-invitation-no-folder = { $project } de { $user } (sem pasta)
# `nudo project invitations` when there are none.
cli-no-project-invitations = Nenhum convite
# `nudo project accept`: the user is now `$role` on `$project`; their repos with one of `$keys` use it.
cli-project-joined = Agora você é { $role } de { $project }. Seus repositórios com estas chaves o usam: { $keys }
cli-project-joined-no-folder = Agora você é { $role } de { $project }. Ele não tem pasta: escolha-o com --project
# `nudo project accept` asks before accepting: `$user` shares `$project`, and `$keys` are the repo keys that will use it. Ends in the [y/N] of the answer.
cli-project-accept-question = { $user } compartilha { $project } com você. Seus repositórios com estas chaves vão usá-lo: { $keys }. Aceitar? [y/N]
cli-project-accept-question-no-folder = { $user } compartilha { $project } com você. Ele não tem pasta. Aceitar? [y/N]
# Error of `nudo project accept` when there is nobody to ask: `$project` is the project and `$keys` the repo keys that would use it.
cli-project-accept-unconfirmed = seus repositórios com estas chaves usariam { $project }: { $keys }
cli-project-accept-unconfirmed-no-folder = aceitar o convite para { $project } precisa de confirmação
# Hint after the error above.
cli-hint-accept-yes = Adicione --yes para aceitá-las.
cli-hint-accept-yes-no-folder = Adicione --yes para aceitá-lo.
# `nudo project decline`: `$project` is the project they will not join.
cli-project-declined = Convite para { $project } recusado
# Error: `$name` is what was typed for `nudo project accept` or `decline`.
cli-project-invitation-not-found = nenhum convite para um projeto '{ $name }'
# Error: several invitations are to projects with the same name: `$name` is what was typed.
cli-project-invitation-ambiguous = há vários convites para projetos chamados '{ $name }'
# `nudo projects`: the mark on a project with more than one member.
cli-project-shared-mark = compartilhado
# `nudo user rm`: `$user` is the user that was removed.
cli-user-removed = Usuário { $user } removido: os projetos compartilhados passaram para o membro mais antigo e o resto será eliminado
# A user named on the command line (`nudo project share`) that the server does not have: `$name` is what was typed.
cli-user-not-found = nenhum usuário chamado '{ $name }'
# A fragment of an ID on the command line that fits several users: `$name` is what was typed.
cli-user-ambiguous = '{ $name }' corresponde a vários usuários
# Hint after a user that was not found: where to see the users.
cli-hint-see-users = veja `nudo user ls`
# What a user is on a project that they made (`nudo project members`, `nudo project share`).
cli-role-owner = proprietário
# What a user is on a project that was shared with them.
cli-role-editor = editor
# `nudo device ls` on a server with several users: heads the list; `$name` is the user of the session that asks.
cli-devices-of = Sessões de { $name }:
cli-pairing-login = No novo dispositivo, execute:
cli-pairing-scan = Ou escaneie este QR code com o app do nudo:
# `$server` is the URL this client uses for the server.
cli-pairing-loopback = Este servidor está em { $server }, que nenhum outro dispositivo alcança, então não há QR code. Aponte este cliente para o endereço público do servidor (`nudo config set server <url>`) e execute o comando de novo.
# `nudo login`
cli-login-code-prompt = Código de pareamento:
cli-login-no-code = nenhum código de pareamento informado
cli-login-bad-url = não é um endereço de servidor (deve começar com http:// ou https:// e não ter query nem fragmento): { $url }
# `$device` is the name the device was given when its code was created.
cli-login-done = Login feito em { $server } como { $device }
# `$variable` is the name of an environment variable.
cli-login-env-overrides = aviso: { $variable } está definida no ambiente e tem precedência sobre o que acabou de ser salvo no arquivo de configuração
cli-hint-login-invalid-code = o código está errado, expirou ou já foi usado; crie um novo com `nudo device add` ou `nudod device add`
cli-hint-login-unsaved = o código foi gasto e nada foi salvo; crie um novo e tente de novo
# `$name` is what the user typed.
cli-device-ambiguous = vários dispositivos correspondem a '{ $name }'
# Hint: `$devices` is a list of devices, one per line, already indented.
cli-hint-device-choose =
    revogue um pelo ID:
      { $devices }
# Same as `error-ambiguous`, for a device ID prefix (`nudo device revoke`).
error-ambiguous-device = o prefixo '{ $prefix }' corresponde a mais de um dispositivo
# `$device` is what the user typed: no active device has that name or ID.
error-no-such-device = nenhum dispositivo ativo se chama nem tem o ID '{ $device }'

## CLI: server

cli-stopped = nudod parado em { $server }
cli-not-running = nudod não está em execução em { $server }
cli-usage-all-alone = --all vai sozinho ou com `tui`; para uma listagem use `nudo ls --all`
cli-no-project-at = nenhum projeto em '{ $path }'
cli-offer-init =
    Não há nenhum projeto em { $path }.
    Criar um projeto nesta pasta? [y/N]
## Errors nudod reports by code
error-not-found = não encontrado: { $what }
error-not-found-task = tarefa não encontrada: { $reference }
error-not-found-project = projeto não encontrado: { $reference }
error-not-found-comment = comentário não encontrado: { $reference }
error-not-found-link = link não encontrado: { $reference }
error-not-found-device = dispositivo não encontrado: { $reference }
error-not-found-label = etiqueta não encontrada: '{ $reference }'
error-not-found-project-path = caminho de projeto não encontrado: '{ $reference }'
error-not-found-dependency = dependência não encontrada: { $reference }
error-ambiguous = o prefixo '{ $prefix }' corresponde a mais de uma tarefa
error-id-too-short = o ID '{ $id }' é curto demais: use pelo menos { $min } caracteres
error-invalid-id = ID inválido: '{ $id }'
error-title-empty = uma tarefa precisa de um título
error-title-too-long = o título de uma tarefa pode ter no máximo { $max } caracteres (este tem { $chars }); coloque os detalhes nas notas
error-parent-other-project = uma subtarefa deve estar no mesmo projeto que a tarefa mãe
error-subtask-too-deep = só há suporte a um nível de subtarefas
error-own-parent = uma tarefa não pode ser a própria tarefa mãe
error-under-own-subtask = uma tarefa não pode ficar sob uma das próprias subtarefas
error-parent-has-subtasks = uma tarefa com subtarefas não pode virar subtarefa
error-comment-empty = um comentário não pode estar vazio
error-label-added-and-removed = uma etiqueta não pode ser adicionada e removida ao mesmo tempo
error-unrecognized-date = data não reconhecida: '{ $input }'
error-unrecognized-time = hora não reconhecida: '{ $input }'
error-ambiguous-comment = o prefixo '{ $prefix }' corresponde a mais de um comentário
error-no-project = '{ $path }' não está dentro de um repositório git nem de um projeto inicializado
error-control-character-title = o título de uma tarefa não pode conter caracteres de controle (encontrado: { $char })
error-control-character-notes = as notas de uma tarefa não podem conter caracteres de controle além de quebras de linha e tabulações (encontrado: { $char })
error-control-character-project-name = o nome de um projeto não pode conter caracteres de controle (encontrado: { $char })
error-control-character-label = o nome de uma etiqueta não pode conter caracteres de controle (encontrado: { $char })
error-control-character-comment = um comentário não pode conter caracteres de controle além de quebras de linha e tabulações (encontrado: { $char })
error-control-character-author = o autor de um comentário não pode conter caracteres de controle (encontrado: { $char })
error-control-character-device-name = o nome de um dispositivo não pode conter caracteres de controle (encontrado: { $char })
error-control-character-stage-name = o nome de uma etapa não pode conter caracteres de controle (encontrado: { $char })
error-control-character-user-name = o nome de um usuário não pode conter caracteres de controle (encontrado: { $char })
error-unauthorized = este dispositivo não tem uma sessão válida: o token está ausente ou é desconhecido (execute `nudo login`)
error-session-revoked = a sessão deste dispositivo foi revogada (execute `nudo login` para pareá-lo novamente)
error-invalid-code = este código de pareamento não é válido: pode estar errado, expirado ou já usado
error-auth-disabled = este servidor não exige sessão, então não tem dispositivos para parear nem listar (defina NUDO_TOKEN no servidor)
error-too-many-attempts = muitas tentativas malsucedidas deste endereço: aguarde alguns minutos e tente de novo
error-payload-too-large = a requisição é grande demais para o servidor (o limite é 1 MiB)
error-request-timeout = a requisição demorou demais para chegar ao servidor e nada mudou: tente de novo

cli-err-no-log-dir = não foi possível achar um diretório para o log do nudod; defina HOME
cli-err-create = não foi possível criar { $path }: { $reason }
cli-err-open = não foi possível abrir { $path }: { $reason }
cli-err-current-dir-gone = o diretório atual não existe mais; vá para outro ou use --dir
cli-err-current-dir = não foi possível ler o diretório atual: { $reason }
cli-err-write-output = não foi possível escrever a saída: { $reason }
cli-err-read-code = não foi possível ler o código de login: { $reason }
cli-err-notes-create = não foi possível criar o arquivo de notas: { $reason }
cli-err-notes-read = não foi possível ler o arquivo de notas { $path }: { $reason }
cli-err-themes-dir = não foi possível ler a pasta de temas { $path }: { $reason }
cli-err-skill-no-dir = não foi possível encontrar uma pasta de dados para gravar a skill
cli-err-skill-write = não foi possível gravar a skill em { $path }: { $reason }
cli-err-start-not-found = nudod não está em execução em { $server } e não pôde ser iniciado: `{ $path }` não encontrado ao lado do nudo nem no PATH
cli-err-start = não foi possível iniciar { $path }: { $reason }
cli-err-not-answering = nudod foi iniciado mas não responde em { $server }; veja { $log }
cli-err-foreign-server = { $error }; talvez outro programa esteja usando { $server }
cli-err-stop-remote = nudod em { $server } não está nesta máquina; pare-o onde ele roda
cli-err-stop-container = { $message }; se ele roda em um contêiner, pare-o com `docker compose stop`
cli-err-stop-timeout = nudod em { $server } não parou a tempo
# `nudo upgrade` quando não há nada mais novo, e `nudo upgrade --check` também. `$current` é a versão do nudo, como `X.Y.Z`.
cli-upgrade-up-to-date = nudo v{ $current } está atualizado
# Primeira linha de `nudo upgrade --check` quando há uma versão mais nova; seguem os comandos que seriam executados, um por linha. `$current` e `$latest` são `X.Y.Z`; `$channel` é `homebrew`, `crates`, `installer` ou `unknown` e fica como está.
cli-upgrade-check-available = nudo v{ $latest } está disponível (você tem v{ $current }, instalado com { $channel })
# O que `nudo upgrade` diz antes de perguntar; seguem os comandos que serão executados, um por linha. As mesmas variáveis de `cli-upgrade-check-available`.
cli-upgrade-confirm = Atualizar o nudo de v{ $current } para v{ $latest } (instalado com { $channel }). Isto executa:
# A pergunta depois dos comandos. As respostas aceitas são `y` e `yes` em todos os idiomas, então `[y/N]` fica.
cli-upgrade-prompt = Continuar? [y/N]
# A resposta a essa pergunta não foi um sim.
cli-upgrade-cancelled = Nada foi alterado.
# Fim de `nudo upgrade`: a versão do nudo instalada e a do nudod em execução agora, ambas `X.Y.Z`.
cli-upgrade-done = nudo v{ $nudo } · nudod v{ $nudod } em execução
# Fim de `nudo upgrade` quando o nudod que responde não é a versão instalada. `nudo stop` é um comando e fica.
cli-upgrade-done-stale-server = nudo v{ $nudo } está instalado, mas o nudod em execução é v{ $nudod }: pare-o com `nudo stop` e execute qualquer comando para iniciar o novo
# Fim de `nudo upgrade` quando nenhum nudod estava em execução.
cli-upgrade-done-not-running = nudo v{ $nudo } está instalado; o nudod não está em execução, e o próximo comando inicia o novo
# Fim de `nudo upgrade` com a inicialização automática desligada. `nudo stop` é um comando e fica.
cli-upgrade-done-restart-yourself = nudo v{ $nudo } está instalado; a inicialização automática está desligada, então o nudod antigo continua em execução: pare-o com `nudo stop` e inicie o novo você mesmo
# Fim de `nudo upgrade` com um servidor em outra máquina; `$server` é o endereço dele.
cli-upgrade-done-remote = nudo v{ $nudo } está instalado. O servidor em { $server } não está nesta máquina: as notas da versão dizem se é preciso atualizá-lo, o que é feito onde ele roda
# Erro de `nudo upgrade` quando o GitHub não informa a última versão.
cli-err-upgrade-no-latest = não foi possível descobrir a última versão do nudo; verifique a conexão de rede
# Erro de `nudo upgrade` para um build que nenhum canal instalou (um build de desenvolvimento, um arquivo baixado à mão).
cli-err-upgrade-unknown-channel = o nudo não sabe como foi instalado (não foi pelo Homebrew, pelo crates.io nem pelo script instalador), então não pode se atualizar
# Erro de uso de `nudo upgrade` sem terminal. `nudo upgrade -y` é um comando e fica.
cli-err-upgrade-needs-yes = não há terminal para perguntar; execute `nudo upgrade -y` para atualizar sem perguntar
# Erro de `nudo upgrade` quando um comando falha; `$command` é o comando, que fica como está, e `$code` o código de saída dele.
cli-err-upgrade-step-failed = `{ $command }` falhou com o código de saída { $code }; nada mais foi executado e o nudod ficou como estava
# Erro de `nudo upgrade`: `$command` não pôde ser iniciado; `$reason` é a explicação do sistema.
cli-err-upgrade-spawn = não foi possível executar `{ $command }`: { $reason }
# Erro de `nudo upgrade`: `$url` é o endereço do instalador e `$reason` a explicação.
cli-err-upgrade-download = não foi possível baixar { $url }: { $reason }
# Erro de `nudo upgrade` no Windows: `$path` é o próprio arquivo do nudo, que precisa ser renomeado para gravar o novo.
cli-err-upgrade-rename = não foi possível tirar { $path } do caminho para atualizá-lo: { $reason }
cli-uninstall-dry-run = nudo uninstall executaria:
cli-uninstall-confirm = Isto remove o nudo e executa:
cli-uninstall-confirm-purge = --purge também apaga suas tarefas, configurações e backups. Para guardar uma cópia antes, execute `nudo export > nudo.json`.
cli-uninstall-prompt = Desinstalar? [y/N]
cli-uninstall-cancelled = Nada foi removido.
cli-uninstall-kept = Suas tarefas e configurações continuam nestas pastas (`--purge` as apaga):
cli-uninstall-left = Ficam onde estão; remova você mesmo se quiser:
cli-uninstall-done = O nudo foi desinstalado.
cli-uninstall-deferred = Quando este comando terminar, `{ $command }` será executado; feche antes qualquer outro nudo.
cli-uninstall-remote = O servidor em { $server } não está nesta máquina e não foi tocado; revogue este dispositivo a partir de outro com `nudo device revoke`.
cli-uninstall-container = O servidor roda em um contêiner e não foi parado; pare-o com `docker compose stop`.
cli-uninstall-server-still-running = Um servidor ainda responde em { $server } (outro nudo pode tê-lo iniciado); pare-o você mesmo.
cli-uninstall-skill-elsewhere = Se você vinculou a skill do nudo nas pastas de outros agentes, remova também esses vínculos.
cli-err-uninstall-needs-yes = ninguém pode responder à pergunta aqui; execute `nudo uninstall -y` para desinstalar sem perguntar
cli-err-uninstall-remove = não foi possível remover { $path }: { $reason }
cli-err-uninstall-defer = não foi possível agendar `{ $command }`: { $reason }
cli-err-uninstall-step-failed = `{ $command }` falhou com o código de saída { $code }; nada mais foi removido
cli-error-label = erro
cli-error-line = { $label }: { $message }
cli-hint-label = dica
cli-hint-line = { $label }: { $hint }
cli-err-unreachable = não foi possível conectar ao nudod em { $server }: { $reason }
cli-err-server-url = a URL do servidor não pode ter query nem fragmento: { $url }
cli-err-server-too-old = o servidor em { $server } é antigo demais para este comando (nível de API { $have }, precisa de { $need }); atualize o nudod
cli-err-no-valid-answer = resposta inválida do nudod em { $server }: { $reason }
cli-err-gave-up = o nudod em { $server } não voltou em { $seconds } s: { $reason }
cli-err-bad-response = resposta incorreta do nudod: { $reason }
cli-err-unexpected-response = resposta inesperada do nudod: { $reason }
cli-err-answered = nudod respondeu { $status }

## CLI: backup

cli-backup-disabled = Os backups estão desativados. Ative-os com `nudo config set backup.enabled true`.
cli-backup-folder = Pasta
cli-backup-kept = Mantidos
cli-backup-latest = Último
cli-backup-saved = Salvo { $path } ({ $size })
cli-backup-kept-value =
    { $count } (os { $keep } mais recentes + um por dia durante { $days } { $days ->
        [one] dia
       *[other] dias
    })
cli-backup-last-error = Último erro: { $error }
cli-backup-index-rebuilt = Índice de busca reconstruído pela última vez { $when }, após uma verificação com falha
cli-backup-only-here-no-folders =
    Estas cópias estão só neste disco. Para guardá-las em outro lugar,
    aponte backup.dir para uma pasta sincronizada ou com backup:
cli-backup-only-here-folders = Estas cópias estão só neste disco. Pastas sincronizadas com a nuvem aqui:
cli-backup-use-one = Para usar uma: nudo config set backup.dir "<pasta>/nudo"
cli-hint-backup-enable = ative-os com `nudo config set backup.enabled true`
cli-size-bytes = { $size } B
cli-size-kb = { $size } KB
cli-size-mb = { $size } MB

## CLI: config

cli-config-empty = { $path } está vazio ou não existe. Chaves:
cli-config-not-set = (não definido)
cli-config-not-set-backup-dir = (não definido; nudod usa backups/ ao lado do seu banco de dados)
cli-config-from-env = { $value } (de { $env })
cli-config-default = { $value } (padrão)
cli-config-saved = { $key } salva.
cli-config-restarted = nudod local reiniciado para aplicá-la.
cli-config-note-restart-yourself = Nota: { $key } é lido pelo nudod e o início automático está desativado: reinicie você mesmo o nudod local para aplicá-la.
cli-config-saved-not-applied = { $key } está salva no arquivo de configuração, mas o nudod local não a assumiu.
cli-config-unknown-keys-ignored = { $keys }: chaves desconhecidas, ignoradas (escritas por outra versão do nudo?)
cli-config-note-remote = Nota: { $key } é lida pelo nudod, que roda em { $server }; defina-a lá.
cli-config-no-location = não foi possível achar o local do arquivo de configuração; defina HOME ou NUDO_CONFIG
cli-config-remote-is-a-list = Os servidores remotos são uma lista: `nudo login <url>` adiciona um, a aba Configurações do painel alterna entre eles e os remove, ou edite o arquivo
cli-config-unknown-key =
    chave desconhecida '{ $key }'. Chaves conhecidas:
    { $keys }
cli-config-cannot-read = não foi possível ler { $path }: { $reason }
cli-config-invalid-file = { $path } é inválido: { $reason }
cli-config-invalid-result = resultado inválido: { $reason }
cli-config-cannot-create = não foi possível criar { $path }: { $reason }
cli-config-cannot-write = não foi possível gravar { $path }: { $reason }
cli-config-tmp-left = { $message }; o arquivo temporário { $path } pode conter o token e não pôde ser removido ({ $reason }): apague-o manualmente
cli-config-needs-bool = '{ $key }' aceita true ou false, não '{ $value }'
cli-config-needs-one-of = '{ $key }' aceita { $values }, não '{ $value }'
cli-config-needs-number = '{ $key }' aceita um número inteiro, não '{ $value }'

## CLI: watch

cli-hint-no-project-watch = execute `nudo init` para transformar este diretório em um projeto, ou use `nudo watch --all`
watch-task-created = tarefa { $id } criada: { $title }
watch-task-updated = tarefa { $id } atualizada: { $title }
watch-task-deleted = tarefa { $id } excluída
watch-project-updated = projeto { $name } atualizado
watch-project-deleted = projeto { $id } excluído
watch-labels-changed = rótulos do projeto { $id } alterados
watch-comment = comentário em { $id } de { $author }: { $body }
watch-resync = resync: eventos podem ter sido perdidos
watch-lost = conexão perdida ({ $reason }); tentando de novo
watch-since-unsupported = o servidor não consegue retomar a partir de um cursor; começando do zero, eventos podem ter sido perdidos
watch-err-connect = não é possível acompanhar os eventos: { $reason }

## TUI: views and sections

tui-view-today = Hoje
tui-view-upcoming = Próximas
tui-view-all = Todas
tui-view-inbox = { inbox-name }

tui-section-overdue = Atrasadas
tui-section-today = Hoje
tui-section-upcoming = Próximas
tui-section-no-date = Sem data
tui-section-completed = Concluídas
# Section header in the task list: tasks completed today.
tui-section-completed-today = Concluídas hoje
# Section header in the task list: tasks completed yesterday.
tui-section-yesterday = Concluídas ontem
tui-section-tomorrow = Amanhã
tui-section-more = mais { $count }

## TUI: list

tui-empty-list = Nada aqui. Pressione “a” para adicionar uma tarefa.
tui-welcome-inbox = Ainda não há tarefas. Um projeto reúne as tarefas de um repositório git ou de uma pasta: abra o `nudo` dentro de um repositório git e ele é criado sozinho, ou execute `nudo init` em uma pasta. Enquanto isso, pressione “a” para adicionar tarefas à caixa de entrada.
tui-welcome-inbox-follow = Ainda não há tarefas. Um projeto reúne as tarefas de um repositório git ou de uma pasta: foque um terminal em um repositório git e o projeto dele abre aqui, ou execute `nudo init` em uma pasta. Enquanto isso, pressione “a” para adicionar tarefas à caixa de entrada.
tui-welcome-project = Este é o projeto { $name }: as tarefas deste repositório ou pasta ficam aqui. Pressione “a” para adicionar a primeira.
tui-empty-factory = Nada na fábrica.
tui-empty-search = Nenhuma tarefa corresponde à busca.
tui-loading = Carregando…
tui-start-retry = Pressione r para tentar de novo ou q para sair.
tui-start-quit = Pressione q para sair.
tui-saving = Salvando… outras alterações ficarão em espera.

tui-header-labels-button = etiquetas
tui-header-factory-button = fábrica
tui-header-done = concluídas: { $what }
tui-done-recent = hoje/ontem
tui-done-all = todas
tui-done-none = nenhuma
tui-done-today = hoje
tui-done-shown = Tarefas concluídas exibidas: { $what }
tui-factory-on = Visão de fábrica: tarefas por etapa
tui-factory-off = Visão habitual
tui-factory-hint = Este projeto ainda não tem fábrica. Configure-a com p › 4 Fábrica.
tui-factory-hint-all = A visão de fábrica é por projeto: abra um e pressione f.
tui-factory-layout-auto = auto
tui-factory-layout-list = lista
tui-factory-layout-kanban = kanban
tui-factory-layout-set = Visão de fábrica: { $what }

## TUI: connection and header

tui-live-connecting = conectando
tui-live-unauthorized = não autorizado
tui-live-forbidden = proibido
tui-live-blocked = bloqueado
# The session was revoked: the TUI stops trying.
tui-live-revoked = sessão revogada: execute `nudo login`
tui-live-unreachable = servidor inacessível
# Header: the server answered something that is not valid HTTP.
tui-live-transport = sem resposta válida
# `$reason` is why the connection failed, as the HTTP client words it.
live-transport-reason = sem resposta válida: { $reason }
tui-live-offline-http = offline (HTTP { $code })
tui-live-offline = offline
tui-server-local = local
# Header: the server speaks an older API level than this client.
tui-server-older = servidor desatualizado
# Header: the server speaks a newer API level than this client.
tui-server-newer = servidor mais novo
tui-update-available = v{ $version }
tui-update-installed = v{ $version }
tui-update-installer = execute o instalador novamente: { $url }
tui-update-installers = execute os instaladores de nudo e nudod novamente: { $url }
tui-project-git = git

## TUI: dates

tui-weekday-mon = seg
tui-weekday-tue = ter
tui-weekday-wed = qua
tui-weekday-thu = qui
tui-weekday-fri = sex
tui-weekday-sat = sáb
tui-weekday-sun = dom

tui-month-jan = jan
tui-month-feb = fev
tui-month-mar = mar
tui-month-apr = abr
tui-month-may = mai
tui-month-jun = jun
tui-month-jul = jul
tui-month-aug = ago
tui-month-sep = set
tui-month-oct = out
tui-month-nov = nov
tui-month-dec = dez

tui-date-short = { $day } { $month }
tui-date-short-year = { $day } { $month } { $year }
tui-date-weekday-short = { $weekday } { $day } { $month }
tui-date-full = { $weekday } { $day } { $month } { $year }
tui-date-time = { $date } { $time }

tui-today = hoje
tui-tomorrow = amanhã
tui-yesterday = ontem
tui-in-days =
    em { $count } { $count ->
        [one] dia
       *[other] dias
    }
tui-days-ago =
    há { $count } { $count ->
        [one] dia
       *[other] dias
    }

## TUI: task detail

tui-field-id = id
tui-field-project = projeto
tui-field-parent = mãe
tui-field-due = vence
tui-field-created = criada
tui-field-done = feita
tui-field-remote = remoto
tui-field-depends-on = depende
tui-field-blocks = bloqueia
tui-field-stage = etapa
tui-field-waiting = aguarda
tui-pill-blocked = aguardando
tui-link-state-open = aberto
tui-link-state-closed = fechado
tui-link-state-merged = mesclado
tui-link-state-deleted = excluído
tui-subtasks = Subtarefas
tui-notes = Notas
tui-notes-empty = Ainda não há. Pressione n para escrever.
tui-comments = Comentários
tui-comment-button = + comentário

## TUI: footer, prompts and notices

tui-confirm-delete-project = Excluir o projeto { $name } e { $tasks }? y/n
tui-project-tasks =
    { $total ->
        [one] sua única tarefa
       *[other] suas { $total } tarefas
    } ({ $parts })
tui-confirm-delete-task = Excluir a tarefa { $name }? y/n
tui-confirm-delete-comment = Excluir o comentário { $name }? y/n
# What a question without buttons says once answered, or withdrawn.
tui-question-answered = respondida
tui-question-withdrawn = retirada
tui-question-send = Enviar
tui-confirm-delete-dependency = Remover a dependência de { $name }? y/n
tui-confirm-delete-dependent = Fazer { $name } deixar de depender desta tarefa? y/n
tui-confirm-delete-task-subtasks = Excluir a tarefa { $name } e { $subtasks }? y/n
tui-task-subtasks =
    { $total ->
        [one] sua única subtarefa
       *[other] suas { $total } subtarefas
    } ({ $parts })
tui-count-open =
    { $count } { $count ->
        [one] pendente
       *[other] pendentes
    }
tui-count-completed =
    { $count } { $count ->
        [one] concluída
       *[other] concluídas
    }

tui-prompt-add-subtask = Nova subtarefa
tui-prompt-add = Nova tarefa
tui-prompt-add-hint = enter adiciona, esc cancela
tui-prompt-add-dates-hint = enter adiciona, tab datas, esc cancela
tui-prompt-add-labels-hint = enter adiciona, tab datas e etiquetas, esc cancela
tui-prompt-add-row-hint = espaço aplica, enter adiciona, esc texto
tui-prompt-edit-hint = enter salva, esc cancela
tui-prompt-edit-dates-hint = enter salva, tab datas, esc cancela
tui-prompt-edit-labels-hint = enter salva, tab datas e etiquetas, esc cancela
tui-prompt-edit-row-hint = espaço aplica, enter salva, esc texto
tui-add-date-today = hoje
tui-add-date-tomorrow = amanhã
tui-add-date-plus2d = +2d
tui-add-date-monday = segunda
tui-add-more =
    { $count ->
        [0] mais…
       *[other] +{ $count } mais…
    }
tui-prompt-title = Título
tui-prompt-due = Vencimento
tui-prompt-due-hint = hoje, sexta, +3d, 2026-10-20; vazio limpa
tui-prompt-notes = Notas
tui-prompt-comment = Comentário
# Prompt of the input of a reply to a comment (`R` on a highlighted one).
tui-prompt-reply = Responder
tui-prompt-edit-comment = Editar comentário
tui-prompt-notes-hint = enter salva, alt+enter ou ctrl+j para nova linha
tui-prompt-project-name = Nome do projeto

tui-elsewhere-created =
    +{ $count } { $count ->
        [one] tarefa
       *[other] tarefas
    } em { $name }
tui-elsewhere-changed =
    { $count } { $count ->
        [one] tarefa alterada
       *[other] tarefas alteradas
    } em { $name }

tui-undoable = { $message }, u para desfazer
tui-undone = Desfeito: { $what }
tui-copied = Copiado
tui-link-gone = Essa tarefa não existe mais
tui-history-empty = Nenhum link de tarefa de onde voltar
tui-no-links = Nenhum link aqui
tui-link-copied-ssh = Link copiado: via SSH, o nudo não consegue abri-lo na sua máquina
tui-link-ask-runs = Abrir { $path } pode executar algo. Abrir? y/n
tui-link-ask-elsewhere = { $path } está em outra máquina. Abrir? y/n
tui-link-file-gone = Esse arquivo não existe mais
tui-link-open-failed = Não foi possível abrir o link: { $error }
tui-settings-reload-failed = Não foi possível recarregar as configurações, as anteriores permanecem: { $error }
tui-undone-more = Desfeito: { $what }, u para desfazer mais
tui-undo-done = conclusão
tui-undo-delete = exclusão
tui-undo-move = movimento
tui-undo-reparent = mudança de tarefa mãe
tui-undo-due = vencimento
tui-undo-labels = etiquetas
tui-undo-many = { $count } alterações
tui-nothing-to-undo = Nada para desfazer

tui-task-done = Concluída: { $title }
tui-task-reopened = Reaberta: { $title }
tui-task-added = Adicionada { $id }
tui-task-moved = Movida para { $project }
tui-selection-count = { $count } tarefas selecionadas · m mover · del excluir · esc limpar
tui-tasks-moved-many = { $count } tarefas movidas
tui-labels-title-many = { $count } tarefas
tui-labels-saved-many = Etiquetas salvas em { $count } tarefas
tui-stage-open-set-many = { $count } passadas aos agentes (abertas)
tui-stage-needs-input-set-many = { $count } precisam de resposta de novo: têm perguntas abertas
tui-stage-open-cleared-many = { $count } retiradas dos agentes
tui-stage-skipped-many = { $count } ficaram como estavam
tui-task-nested = Agora é subtarefa de “{ $parent }”
tui-task-unnested = Agora é uma tarefa de nível superior
tui-task-deleted = Excluída
tui-confirm-delete-tasks = Excluir { $count } tarefas? y/n
tui-confirm-delete-tasks-subtasks = Excluir { $count } tarefas e { $subtasks }? y/n
tui-tasks-subtasks =
    { $total ->
        [one] sua única subtarefa
       *[other] suas { $total } subtarefas
    } ({ $parts })
tui-tasks-deleted-many = { $count } tarefas excluídas
tui-project-renamed = Renomeado para { $name }
tui-project-deleted = Excluído { $name }
tui-delete-dropped = A exclusão de { $name } não foi iniciada: pressione del de novo
tui-due-set = Vence { $date }
tui-due-cleared = Vencimento removido
tui-stage-open-set = Passada aos agentes (aberta)
tui-stage-open-set-issue = Passada aos agentes (aberta); a issue { $issue } continua aberta na forja
tui-stage-open-cleared = Retirada dos agentes
tui-stage-needs-input-set = Precisa de resposta de novo: tem perguntas abertas
tui-notes-saved = Notas salvas
tui-comment-added = Comentário adicionado
tui-comment-added-ready = Comentário adicionado. A tarefa está pronta: pressione o para devolvê-la a aberta
tui-comment-added-open = Resposta enviada: não restam perguntas, a tarefa volta para aberta
tui-comment-edited = Comentário editado
tui-comment-deleted = Comentário excluído
tui-dependency-added = Dependência adicionada
tui-dependency-removed = Dependência removida
tui-labels-saved = Etiquetas salvas
tui-label-removed = Etiqueta { $name } removida
tui-label-filter-set = Tarefas com as etiquetas { $labels }
tui-label-filter-cleared = Filtro de etiquetas removido

tui-error-inbox-rename = A caixa de entrada não pode ser renomeada
tui-error-inbox-delete = A caixa de entrada não pode ser excluída
tui-error-no-move-target = Não há para onde movê-la
tui-error-no-depend-target = Não há outra tarefa aberta da qual depender
tui-error-open-completed = Uma tarefa concluída não pode ser aberta aos agentes
tui-error-open-in-stage = A tarefa está na etapa “{ $stage }”: só dá para alternar uma tarefa sem etapa, que precisa de resposta, aberta ou pronta
tui-error-parent-unsupported = Este nudod não permite mudar a tarefa mãe; atualize-o
tui-error-has-subtasks = Essa tarefa tem subtarefas, então não pode virar uma
tui-add-parent-gone = A tarefa sob a qual ela ficaria não está mais aqui: a subtarefa foi descartada
tui-edit-row-gone = A tarefa saiu da lista: a edição foi descartada
tui-error-title-empty = o título está vazio
tui-error-completed-no-order = Tarefas concluídas não têm ordem manual
tui-error-order-in-project = A ordem é definida dentro de um projeto; abra um
tui-error-order-by-due = Atrasadas e Próximas são ordenadas por vencimento
tui-error-order-by-stage = As tarefas de uma etapa são ordenadas por quando entraram nela
tui-error-order-in-search = Os resultados seguem a relevância; limpe a busca primeiro
tui-error-task-not-found = tarefa não encontrada
tui-error-comment-not-found = comentário não encontrado
tui-error-add-failed = Não foi possível adicionar “{ $title }”: { $error }
tui-error-unsent-text = Não salvo: “{ $text }”
tui-error-unsent = O que você fez depois do salvamento que falhou não foi salvo
tui-error-worker = o processo em segundo plano parou; reinicie o nudo
# Printed after leaving with a second ctrl+c while a save had not ended.
tui-write-unknown = Você saiu com um salvamento em andamento: ele pode ou não ter chegado ao servidor.
tui-write-no-answer = O salvamento ficou sem resposta: ele pode ou não ter chegado ao servidor.
tui-error-terminal = não foi possível iniciar a interface do terminal: { $error }
tui-background-panic = uma thread em segundo plano do nudo falhou: { $message }
tui-error-editor-exited = { $program } terminou com { $status }; nada salvo
tui-error-editor-run = não foi possível executar { $program }: { $error }
tui-confirm-upgrade = Atualizar o nudo e o nudod agora? y/n
tui-confirm-upgrade-drafts =
    Atualizar o nudo e o nudod agora? { $count ->
        [one] 1 rascunho não salvo será perdido
       *[other] { $count } rascunhos não salvos serão perdidos
    }. y/n
tui-confirm-relaunch = Reiniciar o nudo agora? y/n
tui-confirm-relaunch-drafts =
    Reiniciar o nudo agora? { $count ->
        [one] 1 rascunho não salvo será perdido
       *[other] { $count } rascunhos não salvos serão perdidos
    }. y/n
tui-upgrade-press-key = A atualização não funcionou. Pressione uma tecla para voltar ao nudo.
tui-error-upgrade-exited = a atualização terminou com { $status }
tui-error-upgrade-run = não foi possível executar { $program }: { $error }
tui-error-upgrade-exe = não foi possível encontrar o programa nudo para atualizar
tui-error-relaunch = o nudo foi atualizado, mas { $program } não iniciou de novo: { $error }

tui-editing-notes =
    Editando as notas de “{ $title }” em { $editor }.
    Salve e feche o arquivo para voltar ao nudo.

tui-editing-comment =
    Editando um comentário de “{ $title }” em { $editor }.
    Salve e feche o arquivo para voltar ao nudo.

## TUI: pickers and help

tui-picker-no-match = Nenhum resultado
tui-picker-move-title = Mover “{ $title }”
tui-picker-move-hint = enter mover · esc cancelar
tui-picker-move-many-title = Mover { $count } tarefas
tui-picker-theme-title = Tema
tui-picker-theme-hint = enter definir · esc restaurar
tui-picker-theme-note = ◐ escuro · ◑ claro · sem marca: segue o terminal
tui-picker-factory-layout-title = Disposição da fábrica
tui-picker-factory-layout-hint = enter aplicar · esc fechar
tui-picker-factory-layout-note = auto: kanban quando cabem três colunas
# Rows of the move picker: `$title` is a task to move under, `$name` a project.
tui-picker-no-parent = Sem tarefa mãe
tui-picker-parent = Sob: { $title }
tui-picker-project = Projeto: { $name }
tui-picker-depend-title = Fazer “{ $title }” depender de
tui-picker-depend-hint = enter adicionar · esc cancelar
tui-labels-heading = Atribuir etiquetas
tui-labels-hint = espaço marcar · enter salvar · esc cancelar
tui-labels-hint-typed = ↓ escolher · enter salvar · esc cancelar
tui-labels-draft-hint = espaço marcar · enter pronto · esc cancelar
tui-labels-draft-hint-typed = ↓ escolher · enter pronto · esc cancelar
tui-labels-create = Criar “{ $name }”
tui-labels-none = Ainda não há etiquetas neste projeto: digite uma
tui-label-filter-title = Filtrar por etiquetas
tui-label-filter-hint = espaço marcar · enter filtrar · esc cancelar
tui-label-filter-hint-typed = ↓ escolher · enter filtrar · esc cancelar
tui-label-filter-none = Não há etiquetas para filtrar

# The `esc` at the right of a popup's heading.
tui-popup-esc = esc
# Heading of the help popup.
tui-help-heading = Teclas
tui-help-group-navigation = Navegação
tui-help-group-views = Visualizações
tui-help-group-tasks = Tarefas
tui-help-group-notes = Notas e comentários
tui-help-group-labels = Etiquetas e busca
tui-help-group-screen = Tela
tui-help-group-general = Geral
# Keys at the foot of the help popup when everything fits.
tui-help-hint = esc fechar
# Keys at the foot of the help popup when it scrolls.
tui-help-hint-scroll = ↑↓ rolar · esc fechar
# Heading of the release notes popup after an update. $version is the version, such as 0.3.0.
tui-news-heading = Novidades da v{ $version }
# Heading of the release notes popup when it tells about several versions, each under its own number.
tui-news-heading-many = Novidades
# Keys at the foot of the release notes popup when everything fits.
tui-news-hint = enter ok
# Keys at the foot of the release notes popup when it scrolls.
tui-news-hint-scroll = ↑↓ rolar · enter ok
# Release notes popup, opened with `w`, when no version has notes yet.
tui-news-empty = Ainda não há nada para mostrar.
# Release notes of 0.3.0, shown in the news popup: a title and a line or two for each change.
news-0-3-0-1-title = `nudo upgrade` atualiza o nudo
news-0-3-0-1-body = Atualiza o nudo e o nudod pelo canal com que foram instalados (Homebrew, cargo ou o instalador) e reinicia o servidor local. `u` no diálogo de versões (`v`) faz isso a partir da TUI e a reabre no mesmo lugar.
news-0-3-0-2-title = O nudo aberto percebe atualizações
news-0-3-0-2-body = Se o binário for atualizado com a TUI aberta, o cabeçalho mostra ↻ e a nova versão. Pressione `r` no diálogo de versões (`v`) para reiniciá-la.
news-0-3-0-3-title = Mais cores de etapa e uma fábrica mais limpa
news-0-3-0-3-body = O seletor de cor de etapa oferece mais 18 cores fixas, e a visão de fábrica oculta as etapas sem tarefas.
news-0-3-1-1-title = O tema padrão ganha as cores do nudo
news-0-3-1-1-body = O destaque é o verde-limão do logo, e os links das notas, o seu ciano. Com `nudo config set tui.background theme`, a TUI também é desenhada sobre o fundo escuro do logo.
news-0-4-0-1-title = As etapas da fábrica respondem ao mouse e a `e`
news-0-4-0-1-body = Na aba Fábrica do painel, um clique em uma etapa a seleciona e `e` (ou clique duplo) a renomeia; `open` fica sempre em primeiro. As etiquetas também são renomeadas com `e`.
news-0-4-0-2-title = A fábrica pertence aos projetos
news-0-4-0-2-body = A visão de fábrica e seu botão no cabeçalho só aparecem dentro de um projeto. Ao entregar aos agentes com `o` uma tarefa sem etapa, em um projeto com etapas, mas sem fábrica, o nudo oferece configurá-la.
news-0-4-0-3-title = `-` adianta o vencimento em um dia
news-0-4-0-3-body = `-` adianta o vencimento em um dia, o oposto de `+`, mesmo que a tarefa fique atrasada. Para voltar, `-` passa a ser `'`.
news-0-4-1-1-title = `nudo uninstall` remove o nudo
news-0-4-1-1-body = `nudo uninstall` para o servidor local e remove o nudo e o nudod pelo mesmo caminho em que foram instalados. Suas tarefas ficam, a menos que você adicione `--purge`; `--dry-run` mostra o que ele faria.
news-0-4-2-1-title = O painel lateral cria o projeto
news-0-4-2-1-body = O painel lateral (`nudo --follow`, o do mod do Herdr) agora cria e abre o projeto de um repositório git que ainda não tem nenhum, como o `nudo` simples faz ali.
news-0-4-2-2-title = Um início mais tranquilo fora de um projeto
news-0-4-2-2-body = Fora de qualquer projeto, o nudo começa na caixa de entrada (`nudo -a` continua abrindo Todas). Um usuário novo sem tarefas recebe boas-vindas na caixa de entrada e em um projeto vazio, e a barra lateral diz “Sem projetos” quando não há nenhum.
news-0-4-3-1-title = A CLI usa as cores do seu tema
news-0-4-3-1-body = `nudo ls`, `search`, `standup`, `show` e as demais listagens usam as cores do tema da TUI, com tabelas, símbolos e notas em Markdown, e cada escrita é confirmada com ✓. Em um pipe, com `NO_COLOR` ou com `--json`, a saída não muda. `nudo config` não mostra mais o seu token.
news-0-4-3-2-title = Marque várias tarefas de uma vez
news-0-4-3-2-body = `shift+↑` e `shift+↓` (ou um clique com uma tecla modificadora) marcam um intervalo de tarefas; `m` move todas e `del` as exclui com uma só pergunta e um só desfazer.
news-0-4-3-3-title = Um projeto para uma pasta nova
news-0-4-3-3-body = Ao abrir o `nudo` em uma pasta que não está em nenhum projeto, ele pergunta se você quer criar um ali, como faz o `nudo init`.
news-0-4-3-4-title = `nudo watch` continua de onde parou
news-0-4-3-4-body = `nudo watch --json --since <cursor>` continua depois do último evento que mostrou, sem perder nenhum.
news-0-5-0-1-title = Compartilhe um projeto com outras pessoas
news-0-5-0-1-body = No seu próprio servidor, convide alguém com `nudo user invite ana` e compartilhe um projeto com `nudo project share ana`. A pessoa aceita com `nudo project accept` ou com `I` na TUI. Cada usuário vê só os próprios projetos e os compartilhados com ele.
news-0-5-0-2-title = A fábrica em kanban
news-0-5-0-2-body = Em um terminal largo, a visão de fábrica agora desenha uma coluna por etapa. `F` escolhe entre auto, lista e kanban.
news-0-5-0-3-title = Subtarefas em qualquer nível
news-0-5-0-3-body = Uma subtarefa pode ter suas próprias subtarefas, em qualquer nível. A TUI mostra três níveis por vez e conta as tarefas abertas abaixo deles, como `+3`.
news-0-5-0-4-title = Qualquer projeto pelo nome
news-0-5-0-4-body = `nudo add --project <nome>` e `nudo ls -p <nome>` funcionam com um projeto a partir de qualquer pasta.
news-0-5-0-5-title = O banco de dados muda de formato
news-0-5-0-5-body = O `nudod` o converte na primeira vez que inicia, e uma versão anterior não consegue mais abri-lo. Ao parar, ele deixa um backup, então pare-o antes de atualizar.

tui-versions-heading = Versões
tui-versions-hint = esc fechar
tui-versions-hint-scroll = ↑↓ rolar · esc fechar
tui-versions-hint-copy = u atualizar · y copiar · esc fechar
tui-versions-hint-copy-scroll = ↑↓ rolar · u atualizar · y copiar · esc fechar
tui-versions-hint-relaunch = r reiniciar · esc fechar
tui-versions-hint-relaunch-scroll = ↑↓ rolar · r reiniciar · esc fechar
tui-versions-installed = O nudo v{ $version } já está instalado no disco. Este ainda é a versão antiga: reinicie-o para usar a nova.
tui-versions-command = Para atualizar, execute:
tui-versions-not-connected = sem conexão
tui-versions-copied = Comando de atualização copiado
tui-versions-copied-part = Seleção copiada
tui-versions-differs = O servidor e este nudo são de versões diferentes, mas falam o mesmo nível de API, então funcionam juntos.
tui-versions-older-local = O servidor desta máquina é mais antigo que este nudo e fala um nível de API anterior. Atualize-o com o comando abaixo.
tui-versions-older-local-restart = O servidor desta máquina fala um nível de API anterior ({ $server }) ao deste nudo ({ $nudo }). Pare-o com `nudo stop` e execute qualquer comando para iniciar o que está instalado. Se ele continuar mais antigo, atualize o nudod instalado aqui.
tui-versions-older-remote = O servidor roda em outra máquina e fala um nível de API anterior ao deste nudo. Ele é atualizado onde roda; o nudo não pode fazer isso daqui.
tui-versions-newer = O servidor fala um nível de API mais novo que este nudo. Atualize o nudo com o comando abaixo.
tui-versions-newer-unreleased = O servidor fala um nível de API mais novo ({ $server }) que este nudo ({ $nudo }), mas nenhuma versão publicada mais nova do nudo é conhecida. O servidor pode ser uma compilação não publicada. Você pode continuar usando este nudo e atualizá-lo quando sair a próxima versão.
tui-versions-newer-no-command = O servidor fala um nível de API mais novo ({ $server }) que este nudo ({ $nudo }).
tui-versions-unknown = Sem conexão com o servidor, então a versão dele não é conhecida.

## TUI: key hints in the footer

tui-hint-navigate = navegar
tui-hint-close = fechar
tui-hint-clear = limpar
tui-hint-done = concluir
tui-hint-undone = reabrir
tui-hint-open = abrir
tui-hint-take-back = retirar
tui-hint-fold = recolher
tui-hint-unfold = expandir
tui-hint-add = novo
tui-hint-edit = editar
tui-hint-rename = renomear
tui-hint-due = prazo
tui-hint-notes = notas
tui-hint-comment = comentar
tui-hint-delete = excluir
tui-hint-completed = concluídas
tui-hint-search = buscar
# Footer hint on `s` with the focus on the sidebar: search the projects. Also the faint word in the field while it is empty.
tui-hint-search-projects = buscar projetos
tui-search-hint = enter manter · esc limpar · ↑↓ resultados
# Footer hints while the sidebar's search is typed: `enter` opens the project highlighted, `esc` closes the search, the arrows choose. Items are split on " · ", and each into its key and what it does on its first space.
tui-sidebar-search-hint = enter abrir · esc fechar · ↑↓ escolher
tui-sidebar-no-projects = Sem projetos
tui-hint-help = ajuda
tui-hint-reply = responder
tui-hint-reorder = reordenar

## TUI: help popup

tui-help-move = Navegar entre tarefas e painéis
tui-help-top-bottom = Início / fim
tui-help-next-view = Próxima / anterior visão
tui-help-views = { tui-view-today }, { tui-view-upcoming }, { tui-view-all }, { tui-view-inbox }
tui-help-home = Projeto inicial
tui-help-close = Fechar tarefa, limpar busca
tui-help-links = Link seguinte / anterior; enter o segue
tui-help-go-back = Voltar após seguir um link
tui-help-done = Concluir / reabrir
tui-help-open = Passar aos agentes / retirar
tui-help-fold = Recolher subtarefas ou seção (⏵ ⏷ ⏶)
tui-help-add = Nova tarefa/subtarefa (@sex: vencimento)
tui-help-edit = Editar título (detalhe: comentário; lateral: nome)
tui-help-due = Vencimento: hoje, sex, +3d…
tui-help-due-today = Vence hoje
tui-help-postpone = Adiar um dia
tui-help-bring-forward = Antecipar um dia
tui-help-notes = Notas rápidas (multilinha: $EDITOR)
tui-help-notes-editor = Notas no $EDITOR
tui-help-comment = Adicionar um comentário
tui-help-reply = Responder a um comentário
tui-help-move-task = Mover para tarefa ou projeto
tui-help-select-range = Marcar um intervalo de tarefas
tui-help-depend = Depender de outra tarefa
tui-help-labels = Adicionar/remover etiquetas (tarefa aberta: também l)
tui-help-label-filter = Filtrar por etiquetas (esc remove)
tui-help-delete = Excluir (lateral: projeto)
tui-help-reorder = Baixar / subir tarefa
tui-help-undo = Desfazer a última alteração
tui-help-cycle-done = Concluídas: hoje/ontem, todas, nenhuma…
tui-help-factory = Visão de fábrica: tarefas agrupadas por etapa
tui-help-factory-layout = Disposição da fábrica: auto, lista ou kanban
tui-help-search = Buscar (barra lateral: projetos; esc limpa)
tui-help-help = Ajuda
# Help popup: `w` shows what changed in the latest version.
tui-help-news = Novidades
tui-help-versions = Versões e como atualizá-las
tui-help-invitations = Convites para projetos
tui-help-sidebar = Mostrar / ocultar barra lateral
tui-help-maximize = Painel em tela cheia / voltar
tui-help-ids = Mostrar / ocultar IDs das tarefas
tui-help-quit = Sair

theme-embedded = tema embutido `{ $name }`
theme-error-name = `{ $name }` não é um nome de tema válido: use letras, dígitos, `-` e `_`
theme-error-not-found = não há nenhum tema chamado `{ $name }`: esse arquivo não existe e os temas embutidos são { $embedded }
theme-error-not-found-no-dir = não há nenhum tema chamado `{ $name }`: os temas embutidos são { $embedded }
theme-error-extends-missing = ele estende `{ $name }`, que não é um tema da pasta de temas nem um embutido
theme-error-read = não foi possível ler: { $error }
theme-error-invalid = o tema não é válido: { $detail }
theme-error-cycle = os temas se estendem uns aos outros em um ciclo: { $chain }
theme-hint-env = Para iniciar a TUI, remova `NUDO_TUI_THEME` ou defina-o como outro tema.
theme-hint-file = Para iniciar a TUI, execute `nudo config unset tui.theme` ou defina `tui.theme` como outro tema.
theme-hint-default = Para iniciar a TUI, corrija esse arquivo ou remova-o.
theme-detail-missing-key = falta a chave `{ $key }`
theme-detail-missing-table = falta a tabela `{ $key }`
theme-detail-colour = `{ $key }` deve ser uma cor, não um nome da paleta
theme-detail-amount = `{ $key }` deve estar entre 0 e 1
theme-detail-fallback = `{ $key }` precisa de um `fallback` ou de um `fallback_256`
theme-detail-task-link = `{ $key }` precisa de um `fg` ou de um entre `bold`, `italic` e `underlined`
theme-error-no-file = o arquivo não existe
cli-theme-embedded = { $name } (incorporado)
cli-theme-user = { $name } ({ $path })
cli-theme-replaces = { $name } ({ $path }, substitui o incorporado)
cli-theme-valid = { $path }: o tema é válido
cli-theme-show-background = { $name }: fundo { $color } ({ $mode })
cli-theme-mode-dark = escuro
cli-theme-mode-light = claro
cli-theme-show-none = { $name }: sem fundo próprio

## Task stages

stage-open = aberta
stage-planning = em planejamento
stage-ready = pronta
stage-in-progress = em andamento
stage-on-review = em revisão
stage-needs-input = precisa de resposta
stage-unknown = desconhecida

tui-help-dashboard = Painel de controle (⚙)
tui-dashboard-tab-labels = Etiquetas
tui-dashboard-tab-stats = Métricas
tui-dashboard-tab-factory = Fábrica
tui-dashboard-tab-settings = Ajustes
tui-dashboard-hint-tabs = abas
tui-dashboard-hint-close = fechar

# Drafts of the notes and comment inputs.
tui-draft-kept = Rascunho guardado; abra de novo para continuar
tui-draft-restored = Rascunho restaurado
tui-error-draft-kept = { $error }; o texto fica guardado como rascunho
tui-notes-changed = As notas mudaram enquanto você as editava; seu texto fica guardado como rascunho, abra de novo para continuar sobre as notas atuais
tui-dashboard-hint-move = navegar
tui-dashboard-hint-change = alterar
tui-dashboard-hint-remove = remover
tui-settings-scope = Estas configurações valem para todos os projetos.
tui-settings-theme = Tema
tui-settings-density = Densidade
tui-settings-icons = Ícones
tui-settings-icons-auto = Automático ({ $value })
tui-settings-key-hints = Dicas de teclas
tui-settings-top-margin = Margem superior
tui-settings-top-margin-auto = Automático ({ $value })
tui-settings-density-compact = compacta
tui-settings-density-comfortable = confortável
tui-settings-on = sim
tui-settings-off = não
tui-settings-fixed-by-env = fixado por { $var }
tui-settings-fixed-status = { $var } está definida no ambiente, então prevalece sobre o arquivo de configuração.
tui-settings-no-config = Não há caminho para o arquivo de configuração, então nada pode ser alterado aqui.
tui-settings-help-theme = As cores da TUI.
tui-settings-help-density = Quanto espaço a lista deixa entre as linhas.
tui-settings-help-icons = Ícones Nerd Font. Se você vir quadrados abaixo, instale uma Nerd Font e escolha-a no terminal, ou desative os ícones. No automático, o nudo as desativa no Terminal.app se a fonte não for uma Nerd Font.
tui-settings-help-key-hints = Mostra embaixo as teclas da lista de tarefas; desligado, a linha delas vai para os painéis e ? ainda abre a ajuda. O painel do projeto, a busca e os popups mantêm as suas.
tui-settings-help-top-margin = Deixa uma linha vazia no topo, para que o cabeçalho não encoste na barra de abas do terminal. No automático, liga no Warp.
tui-settings-icons-sample = Amostra:

tui-preview-task-normal = Uma tarefa normal
tui-preview-task-selected = A tarefa selecionada
tui-preview-task-done = Uma tarefa concluída
tui-preview-task-overdue = Uma tarefa atrasada
tui-preview-task-today = Uma tarefa para hoje
tui-preview-task-label = Uma tarefa em andamento
tui-preview-label = design
tui-preview-markdown-text = **Negrito**, *itálico* e `código`
tui-preview-markdown-item = Um item de lista
tui-preview-markdown-quote = Uma citação
tui-preview-comment = Um comentário da tarefa selecionada
tui-preview-band = Uma faixa de popup
tui-preview-pill = pílula

tui-stats-card-today = Hoje
tui-stats-card-open = Abertas
tui-stats-card-week = Semana
tui-stats-card-month = Mês
tui-stats-card-active-days = Ativos
tui-stats-card-streak = Sequência
tui-stats-overdue = { $count } atrasadas
tui-stats-loading = Carregando…
tui-stats-unsupported = O servidor não tem estatísticas; atualize o nudod
tui-stats-empty = Nenhuma tarefa concluída ainda
tui-prompt-server-url = URL do servidor
tui-prompt-server-url-hint = endereço do servidor do nudo
tui-settings-server = Servidor
tui-settings-server-local = Local
tui-settings-server-no-remote = Não há servidor remoto guardado: enter para digitar um.
tui-settings-help-server = Onde ficam as tarefas do nudo: Local, um nudod nesta máquina que o nudo inicia quando precisa, ou um servidor remoto. ← → percorrem Local e cada servidor remoto; enter adiciona um, verificado antes de ser salvo; d remove deste dispositivo o escolhido. O nudo o usa a partir da próxima vez que iniciar.
tui-settings-server-saved = Servidor salvo. Vale ao reiniciar o nudo.
tui-settings-server-not-nudo = { $url } responde, mas não é um servidor do nudo.
tui-settings-server-needs-pairing = Este servidor pede pareamento: nudo login { $url } <código>
tui-settings-server-remove-question = Remover deste dispositivo o servidor remoto { $url } e seu token?
tui-settings-server-removed = { $url } removido deste dispositivo. Continua pareado no servidor.
tui-settings-server-local-not-removable = Local não pode ser removido.
tui-settings-server-not-in-use = fora de uso
tui-settings-server-not-paired = não pareado
tui-settings-server-added-unpaired = { $url } adicionado, mas pede pareamento: nudo login { $url } <código>

# The Stats tab's bars of completed tasks.
tui-stats-chart-weeks = Por semana
tui-stats-chart-months = Por mês
tui-prompt-backup-dir = Pasta de backups
tui-prompt-backup-dir-hint = caminho absoluto; vazio para o padrão
tui-settings-backup-dir = Pasta de backups
tui-settings-help-backup-dir = A pasta onde o nudod guarda seus backups. Vazia volta para backups/ ao lado do banco de dados. A pasta é verificada antes de salvar, e o nudod local reinicia para usá-la. Enter para digitar.
tui-settings-backup-dir-default = backups/ ao lado do banco de dados
tui-settings-backup-dir-not-utf8 = { $dir } não é UTF-8 válido.
tui-settings-backup-dir-relative = { $dir } não é um caminho absoluto.
tui-settings-backup-dir-create = Não foi possível criar { $dir }: { $error }
tui-settings-backup-dir-write = Não foi possível escrever em { $dir }: { $error }

# Dashboard settings: language
tui-settings-language = Idioma
tui-settings-language-auto = Automático
tui-settings-help-language = Idioma dos textos do nudo, aplicado na hora; automático segue a localidade (LC_ALL, LC_MESSAGES, LANG).

# Dashboard settings: comment author and nudod autostart
tui-prompt-author = Autor dos comentários
tui-prompt-author-hint = nome do autor dos seus comentários; vazio para o do seu usuário do sistema
tui-settings-author = Autor dos comentários
tui-settings-help-author = O nome com que seus comentários são escritos, aplicado na hora. Vazio volta ao nome do seu usuário do sistema. Enter para digitá-lo.
tui-settings-autostart = Iniciar o nudod
tui-settings-help-autostart = Se o nudo inicia um nudod local quando precisa de um. Vale na próxima vez que você abrir o nudo; desativar não para o nudod em execução (nudo stop). Com um servidor remoto não faz nada.

# Dashboard settings: the backup settings
tui-settings-backup-enabled = Backups automáticos
tui-settings-backup-keep = Backups a manter
tui-settings-backup-days = Backups diários durante (dias)
tui-settings-backup-delay = Espera antes de um backup (s)
tui-prompt-backup-keep = Backups a manter
tui-prompt-backup-days = Dias de backups diários
tui-prompt-backup-delay = Segundos antes de um backup
tui-prompt-backup-number-hint = um número inteiro; vazio para o padrão
tui-settings-help-backup-enabled = Se o nudod faz backups automáticos. O nudod local reinicia para aplicar uma mudança. Enter para alternar.
tui-settings-help-backup-keep = Quantos backups recentes manter (10 por padrão). 0 conta como 1. Enter para digitar.
tui-settings-help-backup-days = Mantém também um backup por dia durante esta quantidade de dias (30 por padrão). 0 não mantém backups diários. Enter para digitar.
tui-settings-help-backup-delay = Segundos sem mudanças antes de um backup (300 por padrão). 0 faz um backup após cada mudança. Enter para digitar.
tui-settings-backup-off-note = backups desativados
tui-settings-background = Fundo
tui-settings-background-terminal = o do terminal
tui-settings-background-theme = o do tema
tui-settings-help-background = O fundo sobre o qual a TUI é desenhada: o do terminal (mantém sua transparência, desfoque ou imagem) ou o próprio do tema.
tui-settings-background-no-truecolor-note = o do terminal: sem cor de 24 bits
tui-settings-background-no-own-note = o do terminal: o tema não tem
tui-settings-backup-saved = Configurações de backup salvas. Valem quando o nudod iniciar.
tui-settings-backup-restarted = Configurações de backup salvas. O nudod local reiniciou para usá-las.
tui-settings-backup-restart-yourself = Configurações de backup salvas. A inicialização automática está desativada: reinicie você mesmo o nudod local.
tui-settings-backup-not-applied = As configurações de backup estão salvas no arquivo de configuração, mas o nudod local não as carregou.

cli-invalid-stage-id = id de etapa inválido '{ $id }': use minúsculas, dígitos e hífens (até 32 caracteres)
cli-invalid-stage-tone = tom de etapa inválido '{ $tone }': use uma cor do terminal (red, bright-blue...), um tom misto (orange, lime, teal, azure, violet, pink) ou accent, success, warning ou danger
cli-hint-no-project-stage = execute `nudo init` para transformar este diretório em um projeto, ou use `--project`
cli-stage-col-id = id
cli-stage-col-name = nome
cli-stage-col-color = escuro
cli-stage-col-light = claro
cli-stage-blink = pisca
cli-stage-init-already = este projeto já tem etapas além de open e needs-input; nada foi escrito
cli-stage-exists = o projeto já tem uma etapa '{ $id }'
cli-stage-edit-nothing = nada a alterar: passe --name, --color, --color-light ou --blink (ou suas formas --no-)
cli-stage-mv-itself = uma etapa não pode ser colocada ao lado de si mesma ('{ $id }')
cli-stage-open-first = a etapa 'open' vai sempre em primeiro lugar
cli-hint-stage-not-in-project = veja as etapas do projeto com `nudo stage ls`; configure uma fábrica com `nudo stage init` ou `nudo stage add <id>`
cli-hint-stage-in-use = diga para onde vão suas tarefas com `--to <etapa>`, ou `--to none` para deixá-las sem etapa
error-stage-not-in-project = '{ $stage }' não é uma etapa deste projeto (suas etapas: { $valid })
error-stage-in-use = a etapa '{ $stage }' ainda tem { $tasks } tarefa(s)
error-notes-changed = as notas da tarefa { $task } mudaram desde que você as leu
cli-hint-notes-changed = leia `notes_md` e `notes_hash` de novo com `nudo show <tarefa> --json`, refaça a edição sobre as notas novas e tente outra vez
error-mandatory-stage = a etapa '{ $stage }' é obrigatória: todo projeto a tem
error-invalid-stage-id = id de etapa inválido: '{ $id }'
error-too-many-stages = um projeto tem no máximo { $max } etapas

## TUI: the dashboard's Factory tab

tui-factory-none = Este projeto ainda não tem fábrica.
tui-factory-about = A fábrica entrega tarefas aos agentes por etapa: uma tarefa passa de uma etapa à seguinte conforme é planejada, trabalhada e revisada. Todo projeto tem aberta e precisa de resposta; o modelo acrescenta o resto.
tui-factory-apply = aplicar este modelo
tui-factory-other-flows = Outros fluxos que você pode montar com a, del e j/k:
tui-factory-flow-short = Open › Planning › In progress › On review
tui-factory-flow-long = Open › Planning › In progress › Agent review › Pull request
tui-factory-unsupported = O servidor não consegue configurar etapas; atualize o nudod
tui-factory-mandatory = “{ $name }” é obrigatória: todo projeto a tem
tui-confirm-delete-stage = Excluir a etapa { $name }? y/n
tui-confirm-delete-label = Excluir a etiqueta { $name }? Ela será removida de todas as suas tarefas ({ $count } abertas). y/n
tui-prompt-label-name = Nome da etiqueta
tui-labels-tab-loading = Carregando etiquetas…
tui-labels-tab-none = Este projeto não tem etiquetas: elas são criadas ao dá-las a uma tarefa
tui-label-updated = Etiqueta { $name } atualizada
tui-label-deleted = Etiqueta { $name } excluída
# Asked on `i` in the Factory tab of a project with stages of its own; `$name` is the project.
tui-confirm-reset-stages = Trocar as etapas de { $name } pelas do modelo? As tarefas das etapas que somem ficam sem etapa. y/n
# Asked after `o` hands a task to a project with no factory; `$name` is the project.
tui-confirm-set-up-factory = A fábrica de { $name } não está pronta: nenhum agente pegará a tarefa. Configurá-la agora? y/n
tui-factory-template-already = As etapas já são as do modelo
tui-picker-no-stage = Sem etapa
tui-picker-stage-title = Mover as tarefas de “{ $name }” para
tui-picker-stage-hint = enter mover e excluir · esc cancelar
tui-prompt-stage-name = Nome da etapa
tui-prompt-stage-name-hint = vazio para usar o id
tui-prompt-new-stage = Nova etapa
tui-prompt-new-stage-hint = seu id: minúsculas, dígitos e hifens
tui-dashboard-hint-rename = renomear
tui-dashboard-hint-animate = animar
tui-dashboard-hint-color = cor
# Heading of the popup that chooses the colour of a stage.
tui-color-heading = Cor da etapa
tui-color-heading-label = Cor da etiqueta
# Foot of the colour popup while the keys are on the swatches: items split on " · ", key and what it does on the first space, so keep both.
tui-color-hint-swatches = ←↑↓→ escolher · tab hex · enter salvar · esc cancelar
# Foot of the colour popup while the keys are in the hex field.
tui-color-hint-field = tab amostras · enter salvar · esc cancelar
# The hex field of the colour popup holds something that is not a colour.
tui-color-invalid = Não é uma cor: use seis dígitos hex como 5fffff
tui-dashboard-hint-add = adicionar
tui-dashboard-hint-reorder = reordenar
tui-dashboard-hint-delete = excluir
tui-dashboard-hint-template = modelo

tui-invitations-heading = Convites
tui-invitations-hint = a aceitar · d recusar
tui-invitations-keys = Seus repositórios com estas chaves usarão o projeto:
tui-invitations-from = de { $user }
tui-invitation-accepted = Você entrou em { $name }
tui-invitation-declined = Convite para { $name } recusado
tui-invitation-gone = O convite para { $name } não existe mais
tui-invitation-key-taken = Você já tem um projeto com uma destas chaves
