///
/// Generated file. Do not edit.
///
// coverage:ignore-file
// ignore_for_file: type=lint, unused_import
// dart format off

import 'package:flutter/widgets.dart';
import 'package:intl/intl.dart';
import 'package:slang/generated.dart';
import 'strings.g.dart';

// Path: <root>
class TranslationsEs extends Translations with BaseTranslations<AppLocale, Translations> {
	/// You can call this constructor and build your own translation instance of this locale.
	/// Constructing via the enum [AppLocale.build] is preferred.
	TranslationsEs({Map<String, Node>? overrides, PluralResolver? cardinalResolver, PluralResolver? ordinalResolver, TranslationMetadata<AppLocale, Translations>? meta})
		: assert(overrides == null, 'Set "translation_overrides: true" in order to enable this feature.'),
		  _meta = meta ?? TranslationMetadata(
		    locale: AppLocale.es,
		    overrides: overrides ?? {},
		    cardinalResolver: cardinalResolver,
		    ordinalResolver: ordinalResolver,
		  ),
		  super(cardinalResolver: cardinalResolver, ordinalResolver: ordinalResolver) {
		_meta.setFlatMapFunction(_flatMapFunction);
	}

	/// Metadata for the translations of <es>.
	final TranslationMetadata<AppLocale, Translations> _meta;
	@override TranslationMetadata<AppLocale, Translations> get $meta => _meta;

	/// Access flat map
	@override dynamic operator[](String key) => _meta.getTranslation(key) ?? super[key];

	late final TranslationsEs _root = this; // ignore: unused_field

	@override 
	TranslationsEs $copyWith({TranslationMetadata<AppLocale, Translations>? meta}) => TranslationsEs(meta: meta ?? this.$meta);

	// Translations
	@override late final _Translations$common$es common = _Translations$common$es._(_root);
	@override late final _Translations$errors$es errors = _Translations$errors$es._(_root);
	@override late final _Translations$labels$es labels = _Translations$labels$es._(_root);
	@override late final _Translations$members$es members = _Translations$members$es._(_root);
	@override late final _Translations$news$es news = _Translations$news$es._(_root);
	@override late final _Translations$pairing$es pairing = _Translations$pairing$es._(_root);
	@override late final _Translations$projects$es projects = _Translations$projects$es._(_root);
	@override late final _Translations$settings$es settings = _Translations$settings$es._(_root);
	@override late final _Translations$stages$es stages = _Translations$stages$es._(_root);
	@override late final _Translations$stats$es stats = _Translations$stats$es._(_root);
	@override late final _Translations$tasks$es tasks = _Translations$tasks$es._(_root);
	@override late final _Translations$users$es users = _Translations$users$es._(_root);
	@override late final _Translations$views$es views = _Translations$views$es._(_root);
}

// Path: common
class _Translations$common$es extends Translations$common$en {
	_Translations$common$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get today => 'Hoy';
	@override String get tomorrow => 'Mañana';
	@override String get yesterday => 'Ayer';
	@override String get inbox => 'Bandeja de entrada';
	@override String get chooseColor => 'Elegir un color';
	@override String get hexColor => 'Código hexadecimal';
	@override String get hexColorHelp => 'Seis dígitos hexadecimales';
	@override String get useColor => 'Usar';
}

// Path: errors
class _Translations$errors$es extends Translations$errors$en {
	_Translations$errors$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get generic => 'Algo ha ido mal';
	@override String get unreachable => 'No se puede llegar al servidor: revisa la dirección y tu conexión';
	@override String get timeout => 'El servidor no ha respondido a tiempo';
	@override String serverTooOld({required Object have, required Object need}) => 'Este servidor es demasiado antiguo para la app (habla el nivel de API ${have} y la app necesita ${need}): actualiza nudod';
	@override String get badResponse => 'El servidor ha respondido algo que la app no entiende: revisa la dirección';
	@override String tooManyAttemptsWait({required Object minutes}) => 'Demasiados intentos fallidos desde esta dirección: vuelve a intentarlo en ${minutes} min';
	@override String get tooManyAttempts => 'Demasiados intentos fallidos desde esta dirección: espera unos minutos y vuelve a intentarlo';
	@override String get unauthorized => 'Este dispositivo no tiene una sesión válida: falta el token o es desconocido';
	@override String get sessionRevoked => 'La sesión de este dispositivo fue revocada: vuelve a emparejarlo';
	@override String get invalidCode => 'Este código de emparejamiento no es válido: puede ser incorrecto, haber caducado o estar ya usado';
	@override String get authDisabled => 'Este servidor no exige sesión, así que no tiene dispositivos que emparejar ni listar';
	@override String get payloadTooLarge => 'La petición es demasiado grande para el servidor (el límite es 1 MiB)';
	@override String get requestTimeout => 'La petición tardó demasiado en llegar al servidor y no ha cambiado nada';
	@override String get notesChanged => 'Las notas cambiaron en otro sitio mientras las editabas. Lo que escribiste sigue en la tarea';
	@override String stageInUse({required Object stage, required Object tasks}) => 'La etapa ${stage} aún tiene tareas (${tasks})';
	@override String get dependencyCycle => 'No puede depender de esa tarea: sería un ciclo';
	@override String noProject({required Object path}) => '\'${path}\' no está dentro de un repositorio git ni de un proyecto inicializado';
	@override String notFound({required Object what}) => 'No encontrado: ${what}';
	@override String notFoundTask({required Object reference}) => 'Tarea no encontrada: ${reference}';
	@override String notFoundProject({required Object reference}) => 'Proyecto no encontrado: ${reference}';
	@override String notFoundComment({required Object reference}) => 'Comentario no encontrado: ${reference}';
	@override String notFoundLink({required Object reference}) => 'Enlace no encontrado: ${reference}';
	@override String notFoundDevice({required Object reference}) => 'Dispositivo no encontrado: ${reference}';
	@override String notFoundLabel({required Object reference}) => 'Etiqueta no encontrada: \'${reference}\'';
	@override String notFoundProjectPath({required Object reference}) => 'Ruta de proyecto no encontrada: \'${reference}\'';
	@override String notFoundDependency({required Object reference}) => 'Dependencia no encontrada: ${reference}';
	@override String notFoundUser({required Object reference}) => 'Usuario no encontrado: ${reference}';
	@override String ambiguous({required Object prefix}) => 'El prefijo \'${prefix}\' coincide con más de una tarea';
	@override String ambiguousComment({required Object prefix}) => 'El prefijo \'${prefix}\' coincide con más de un comentario';
	@override String ambiguousLink({required Object prefix}) => 'El prefijo \'${prefix}\' coincide con más de un enlace';
	@override String ambiguousDevice({required Object prefix}) => 'El prefijo \'${prefix}\' coincide con más de un dispositivo';
	@override String controlCharacterTitle({required Object char}) => 'El título de una tarea no puede contener caracteres de control (se encontró ${char})';
	@override String controlCharacterNotes({required Object char}) => 'Las notas de una tarea no pueden contener caracteres de control, salvo saltos de línea y tabuladores (se encontró ${char})';
	@override String controlCharacterProjectName({required Object char}) => 'El nombre de un proyecto no puede contener caracteres de control (se encontró ${char})';
	@override String controlCharacterLabel({required Object char}) => 'El nombre de una etiqueta no puede contener caracteres de control (se encontró ${char})';
	@override String controlCharacterComment({required Object char}) => 'Un comentario no puede contener caracteres de control, salvo saltos de línea y tabuladores (se encontró ${char})';
	@override String controlCharacterAuthor({required Object char}) => 'El autor de un comentario no puede contener caracteres de control (se encontró ${char})';
	@override String controlCharacterDeviceName({required Object char}) => 'El nombre de un dispositivo no puede contener caracteres de control (se encontró ${char})';
	@override String controlCharacterStageName({required Object char}) => 'El nombre de una etapa no puede contener caracteres de control (se encontró ${char})';
	@override String controlCharacterUserName({required Object char}) => 'El nombre de un usuario no puede contener caracteres de control (se encontró ${char})';
	@override late final _Translations$errors$reason$es reason = _Translations$errors$reason$es._(_root);
	@override String get forbidden => 'No tienes permiso para hacerlo';
	@override String get openQuestions => 'La tarea tiene preguntas abiertas: antes respóndelas o retíralas';
}

// Path: labels
class _Translations$labels$es extends Translations$labels$en {
	_Translations$labels$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get title => 'Etiquetas';
	@override String get empty => 'Este proyecto aún no tiene etiquetas';
	@override String get editTitle => 'Editar etiqueta';
	@override String get name => 'Nombre';
	@override String get color => 'Color';
	@override String get save => 'Guardar';
	@override String get cancel => 'Cancelar';
	@override String get delete => 'Borrar';
	@override String deleteTitle({required Object name}) => '¿Borrar ${name}?';
	@override String deleteBody({required Object open}) => 'Tiene ${open}. Se quitará de todas las tareas que la tienen, también de las completadas. No se puede deshacer.';
	@override String nameTaken({required Object name}) => 'Este proyecto ya tiene una etiqueta llamada ${name}';
}

// Path: members
class _Translations$members$es extends Translations$members$en {
	_Translations$members$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get title => 'Miembros';
	@override String get action => 'Miembros';
	@override String get owner => 'Propietario';
	@override String get you => 'tú';
	@override String get add => 'Añadir un miembro';
	@override String get addTitle => 'Compartir con…';
	@override String get nobody => 'No hay nadie más en este servidor con quien compartir.';
	@override String get invite => 'Invitar a tu servidor';
	@override String remove({required Object name}) => 'Quitar a ${name}';
	@override String removeTitle({required Object name}) => '¿Quitar a ${name}?';
	@override String removeBody({required Object name}) => '${name} perderá el acceso a este proyecto.';
	@override String get removeConfirm => 'Quitar';
	@override String get leave => 'Salir del proyecto';
	@override String get leaveTitle => '¿Salir de este proyecto?';
	@override String get leaveBody => 'Perderás el acceso hasta que su propietario te vuelva a añadir.';
	@override String get leaveConfirm => 'Salir';
	@override String get cancel => 'Cancelar';
	@override String keyTaken({required Object name, required Object key}) => '${name} ya tiene un proyecto con la clave ${key}.';
	@override String get invited => 'Con invitación';
	@override String takeBackTitle({required Object name}) => '¿Retirar la invitación a ${name}?';
	@override String takeBackBody({required Object name}) => '${name} aún no la ha aceptado.';
	@override String get takeBackConfirm => 'Retirar';
	@override String invitationFrom({required Object name}) => '${name} quiere compartirlo contigo';
	@override String joinTitle({required Object project}) => '¿Unirte a ${project}?';
	@override String joinBody({required Object name}) => '${name} quiere compartir este proyecto contigo. Lo usarán tus repositorios con estas claves:';
	@override String joinBodyNoKeys({required Object name}) => '${name} quiere compartir este proyecto contigo.';
	@override String get accept => 'Aceptar';
	@override String get decline => 'Rechazar';
	@override String get joinKeyTaken => 'Ya tienes un proyecto con una de estas claves.';
}

// Path: news
class _Translations$news$es extends Translations$news$en {
	_Translations$news$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get title => 'Novedades';
}

// Path: pairing
class _Translations$pairing$es extends Translations$pairing$en {
	_Translations$pairing$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get title => 'Vincular este dispositivo';
	@override String get saved => 'O vuelve a un servidor que ya tienes vinculado:';
	@override String get intro => 'Crea un código de vinculación en tu ordenador con `nudo device add`, o usa la invitación que te han dado.';
	@override String get tabScan => 'Escanear';
	@override String get tabManual => 'A mano';
	@override String get scanHint => 'Apunta la cámara al código QR que muestra `nudo device add` o tu invitación.';
	@override String get notNudoQr => 'Ese código QR no es un código de vinculación de nudo.';
	@override String get cameraUnavailable => 'La cámara no está disponible: permítela en los ajustes del sistema o escribe la vinculación a mano.';
	@override String get typeByHand => 'Escribirlo a mano';
	@override String get scanAgain => 'Escanear de nuevo';
	@override String get serverLabel => 'Dirección del servidor';
	@override String get serverHint => 'https://nudo.example';
	@override String get codeLabel => 'Código de vinculación';
	@override String get codeHint => 'ABCD-EFGH';
	@override String get pair => 'Vincular';
	@override String get pairing => 'Vinculando…';
	@override String get lostRevoked => 'Este dispositivo se revocó desde otro. Vincúlalo de nuevo.';
	@override String get lostUnknown => 'El servidor ya no conoce este dispositivo. Vincúlalo de nuevo.';
	@override String get invalidUrl => 'La dirección debe ser una URL como https://nudo.example.';
	@override String get insecureUrl => 'La dirección debe empezar por https://.';
	@override String get emptyCode => 'Escribe el código de vinculación.';
	@override String get invalidCode => 'El código no es válido, ha caducado o ya se usó: pide otro con `nudo device add`, o una invitación nueva.';
}

// Path: projects
class _Translations$projects$es extends Translations$projects$en {
	_Translations$projects$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get menu => 'Opciones del proyecto';
	@override String get newList => 'Nueva lista';
	@override String get create => 'Crear';
	@override String get newListGone => 'Esa lista se ha eliminado. Vuelve a crearla para hacer una nueva.';
	@override String get rename => 'Renombrar';
	@override String get delete => 'Eliminar';
	@override String get renameTitle => 'Renombrar proyecto';
	@override String get name => 'Nombre';
	@override String get save => 'Guardar';
	@override String get cancel => 'Cancelar';
	@override String deleteTitle({required Object name}) => '¿Eliminar ${name}?';
	@override String deleteBody({required Object open, required Object completed}) => 'El proyecto, ${open} y ${completed} se eliminarán para siempre. No se puede deshacer.';
	@override String get deleteShared => 'Está compartido: todos lo perderán.';
	@override String openTasks({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} tarea abierta',
		other: '${n} tareas abiertas',
	);
	@override String completedTasks({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} tarea completada',
		other: '${n} tareas completadas',
	);
	@override String get deleteConfirm => 'Eliminar';
}

// Path: settings
class _Translations$settings$es extends Translations$settings$en {
	_Translations$settings$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get title => 'Ajustes';
	@override String get theme => 'Tema';
	@override String get themeSystem => 'Sistema';
	@override String get themeLight => 'Claro';
	@override String get themeDark => 'Oscuro';
	@override String get language => 'Idioma';
	@override String get languageSystem => 'Automático';
	@override String get density => 'Densidad';
	@override String get densityComfortable => 'Cómoda';
	@override String get densityCompact => 'Compacta';
	@override String get commentName => 'Nombre en los comentarios';
	@override String get commentNameHelp => 'Firma tus comentarios y respuestas. Si se deja vacío, usan el nombre de tu cuenta.';
	@override String get server => 'Servidor';
	@override String get address => 'Dirección';
	@override String get device => 'Este dispositivo';
	@override String get account => 'Cuenta';
	@override String get appVersion => 'Versión de la app';
	@override String get serverVersion => 'Versión del servidor';
	@override String version({required Object version, required Object level}) => '${version} · nivel de API ${level}';
	@override String get checking => 'Comprobando…';
	@override String get unreachable => 'No se ha podido conectar con el servidor.';
	@override String get serverTooOld => 'Este servidor es demasiado antiguo para la app: actualiza nudod.';
	@override String get featuresMissing => 'Faltan algunas funciones hasta que se actualice nudod.';
	@override String get servers => 'Servidores';
	@override String get addServer => 'Añadir un servidor';
	@override String get switchTitle => '¿Cambiar de servidor?';
	@override String get switchConfirm => 'Cambiar';
	@override String get unpair => 'Desemparejar este dispositivo';
	@override String get unpairTitle => '¿Desemparejar este dispositivo?';
	@override String get unpairBody => 'La app cerrará la sesión de este dispositivo en el servidor y lo olvidará.';
	@override String get unpairDrafts => 'Lo que has escrito y no está guardado se perderá.';
	@override String get unpairConfirm => 'Desemparejar';
	@override String get cancel => 'Cancelar';
	@override String get revokeFailed => 'No se ha podido cerrar la sesión';
	@override String get revokeFailedHint => 'Puedes desemparejar solo aquí. El dispositivo sigue en el servidor hasta que lo revoques con `nudo device rm`.';
	@override String get noCurrentDevice => 'El servidor no ha dicho qué dispositivo es este.';
	@override String get unpairHere => 'Desemparejar solo aquí';
}

// Path: stages
class _Translations$stages$es extends Translations$stages$en {
	_Translations$stages$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get title => 'Etapas';
	@override String get add => 'Añadir etapa';
	@override String get addTitle => 'Nueva etapa';
	@override String get id => 'Id';
	@override String get idHelp => 'Minúsculas, dígitos y guiones';
	@override String get invalidId => 'Id de etapa no válido: usa minúsculas, dígitos y guiones (hasta 32 caracteres)';
	@override String idTaken({required Object id}) => 'El proyecto ya tiene una etapa ${id}';
	@override String get addConfirm => 'Añadir';
	@override String get editTitle => 'Editar etapa';
	@override String get name => 'Nombre';
	@override String get color => 'Color';
	@override String get save => 'Guardar';
	@override String get cancel => 'Cancelar';
	@override String get delete => 'Borrar';
	@override String deleteTitle({required Object name}) => '¿Borrar ${name}?';
	@override String deleteBody({required Object open}) => 'Tiene ${open}. ¿Adónde van?';
	@override String get noStage => 'Sin etapa';
	@override String get template => 'Usar la plantilla';
	@override String get templateTitle => '¿Usar la plantilla?';
	@override String get templateBody => 'Sustituye las etapas del proyecto. Las tareas de las etapas que desaparecen se quedan sin etapa.';
	@override String get templateConfirm => 'Sustituir';
	@override String get drag => 'Arrastra para reordenar';
	@override String get busy => 'Las etapas se están actualizando: inténtalo de nuevo';
	@override String get changed => 'Las etapas habían cambiado: no se ha guardado nada';
}

// Path: stats
class _Translations$stats$es extends Translations$stats$en {
	_Translations$stats$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get title => 'Cifras';
	@override String get open => 'Abiertas';
	@override String get week => 'Semana';
	@override String get month => 'Mes';
	@override String get activeDays => 'Actividad';
	@override String get streak => 'Racha';
	@override String overdue({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} vencida',
		other: '${n} vencidas',
	);
	@override String get unsupported => 'El servidor no tiene estadísticas; actualiza nudod';
	@override String get empty => 'Aún no se ha completado ninguna tarea';
	@override String tasksCompleted({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} tarea completada',
		other: '${n} tareas completadas',
	);
	@override String days({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} día',
		other: '${n} días',
	);
	@override String day({required Object date, required Object tasks}) => '${date}: ${tasks}';
	@override String yearSummary({required Object tasks, required Object days}) => 'Últimas 53 semanas: ${tasks} en ${days}';
}

// Path: tasks
class _Translations$tasks$es extends Translations$tasks$en {
	_Translations$tasks$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get placeholder => 'Añadir una tarea';
	@override String get restore => 'Recuperar texto';
	@override String get add => 'Añadir';
	@override String get completed => 'Completada';
	@override String get reopened => 'Reabierta';
	@override String get undo => 'Deshacer';
	@override String get title => 'Título';
	@override String get notes => 'Notas';
	@override String get notesPlaceholder => 'Añadir notas';
	@override String get editNotes => 'Editar notas';
	@override String get doneEditing => 'Hecho';
	@override String get notesConflict => 'Estas notas cambiaron en otro sitio mientras las editabas. ¿Cuáles quieres conservar?';
	@override String get notesKeepMine => 'Guardar las mías';
	@override String get notesUseTheirs => 'Usar las del servidor';
	@override String get notesOnServer => 'Ahora en el servidor';
	@override String get gone => 'Esta tarea ya no existe';
	@override String get due => 'Vence';
	@override String get dueSheet => 'Fecha de vencimiento';
	@override String get noDate => 'Sin fecha';
	@override String dueOn({required Object date}) => 'Vence: ${date}';
	@override String get dateRemoved => 'Fecha quitada';
	@override String get dueToday => 'Vence hoy';
	@override String get postpone => 'Posponer un día';
	@override String get bringForward => 'Adelantar un día';
	@override String get nextMonday => 'Próximo lunes';
	@override String get pickDate => 'Elegir fecha';
	@override String get setTime => 'Poner hora';
	@override String get changeTime => 'Cambiar hora';
	@override String get removeTime => 'Quitar hora';
	@override String get labels => 'Etiquetas';
	@override String get editLabels => 'Editar etiquetas';
	@override String get labelsChanged => 'Etiquetas cambiadas';
	@override String get labelSearch => 'Buscar o crear una etiqueta';
	@override String createLabel({required Object name}) => 'Crear «${name}»';
	@override String get subtasks => 'Subtareas';
	@override String get addSubtask => 'Añadir una subtarea';
	@override String get move => 'Mover';
	@override String get moveSearch => 'Buscar una tarea o un proyecto';
	@override String get noParent => 'Sin tarea madre';
	@override String get nowhereToMove => 'No hay a dónde moverla';
	@override String movedToProject({required Object project}) => 'Movida a ${project}';
	@override String movedUnder({required Object parent}) => 'Ahora es subtarea de «${parent}»';
	@override String get movedToTopLevel => 'Ahora es una tarea de primer nivel';
	@override String get dependsOn => 'Depende de';
	@override String get waitingFor => 'Esperando a';
	@override String get waitingMark => 'En espera';
	@override String get blocks => 'Bloquea a';
	@override String get addDependency => 'Añadir dependencia';
	@override String get removeDependency => 'Quitar dependencia';
	@override String get dependencyRemoved => 'Dependencia quitada';
	@override String get dependencySearch => 'Buscar por título o ID';
	@override String get noDependencyCandidates => 'No hay tareas abiertas para elegir';
	@override String get delete => 'Eliminar';
	@override String get deleted => 'Eliminada';
	@override String deletedWithSubtasks({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: 'Eliminada con ${n} subtarea',
		other: 'Eliminada con ${n} subtareas',
	);
	@override String hiddenBelow({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} subtarea abierta más por debajo',
		other: '${n} subtareas abiertas más por debajo',
	);
	@override String get hiddenOverdue => 'alguna vencida';
	@override String get hiddenWaiting => 'alguna esperando respuesta';
	@override String get comments => 'Comentarios';
	@override String get comment => 'Comentar';
	@override String get reply => 'Responder';
	@override String replyTo({required Object author}) => 'Responder a ${author}';
	@override String replyingTo({required Object author}) => 'en respuesta a ${author}';
	@override String get commentHint => 'Escribe un comentario';
	@override String get send => 'Enviar';
	@override String get commentAdded => 'Comentario añadido';
	@override String get commentAddedOpen => 'Respuesta enviada: no quedan preguntas, la tarea vuelve a abierta';
	@override String get commentAddedReady => 'Comentario añadido. La tarea está lista: encárgasela de nuevo a los agentes para que vuelva a abierta';
	@override String get questionOpen => 'espera respuesta';
	@override String get questionAnswered => 'respondida';
	@override String get questionWithdrawn => 'retirada';
	@override String get editComment => 'Editar comentario';
	@override String get edit => 'Editar';
	@override String get save => 'Guardar';
	@override String get cancel => 'Cancelar';
	@override String get commentEdited => 'Comentario editado';
	@override String get commentDeleted => 'Comentario eliminado';
	@override String get commentChanged => 'Este comentario ha cambiado en otro sitio. Si guardas, se sustituye por tu texto';
	@override String get commentGone => 'Este comentario se ha eliminado en otro sitio';
	@override String get commentGoneKeepsText => 'Este comentario se ha eliminado en otro sitio. Tu texto se conserva: cierra esto y pulsa «Comentar» para enviarlo como uno nuevo';
	@override String get deleteCommentTitle => '¿Eliminar este comentario?';
	@override String get deleteCommentBody => 'No se puede deshacer.';
	@override String get deleteCommentReopens => 'Responde a una pregunta: la pregunta volverá a quedar abierta y la tarea volverá a necesitar respuesta.';
	@override String get deleteCommentReopensQuestion => 'Responde a una pregunta: la pregunta volverá a quedar abierta.';
	@override String get deleteCommentChanged => 'Este comentario ha cambiado en otro sitio después de que pidieras eliminarlo.';
	@override String get deleteCommentGone => 'Este comentario ya se había eliminado.';
	@override String get close => 'Cerrar';
	@override String get openQuestions => 'Tiene preguntas abiertas';
	@override String get handOver => 'Pasar a los agentes';
	@override String get takeBack => 'Retirar de los agentes';
	@override late final _Translations$tasks$stageNames$es stageNames = _Translations$tasks$stageNames$es._(_root);
	@override late final _Translations$tasks$handover$es handover = _Translations$tasks$handover$es._(_root);
	@override String get foldSubtasks => 'Plegar subtareas';
	@override String get unfoldSubtasks => 'Desplegar subtareas';
	@override String shortId({required Object id}) => 'ID ${id}';
	@override String get idCopied => 'Copiado';
	@override String subtaskOf({required Object title}) => 'Subtarea de ${title}';
	@override String get links => 'Enlaces';
	@override String get linksMark => 'Tiene enlaces';
	@override String issueLink({required Object id}) => 'Incidencia #${id}';
	@override String pullRequestLink({required Object id}) => 'PR #${id}';
	@override late final _Translations$tasks$linkState$es linkState = _Translations$tasks$linkState$es._(_root);
	@override String get formerPlaceGone => 'El sitio donde estaba ya no existe';
	@override late final _Translations$tasks$selection$es selection = _Translations$tasks$selection$es._(_root);
}

// Path: users
class _Translations$users$es extends Translations$users$en {
	_Translations$users$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get invite => 'Invitar a tu servidor';
	@override String get title => 'Invitar a tu servidor';
	@override String get intro => 'Tendrá su propia cuenta en este servidor y no verá tus proyectos.';
	@override String get nameLabel => 'Nombre';
	@override String get nameHint => 'Ana';
	@override String get emptyName => 'Escribe un nombre.';
	@override String get create => 'Crear invitación';
	@override String nameTaken({required Object name}) => 'Ya hay alguien que se llama ${name}.';
	@override String scanHint({required Object name}) => '${name} puede escanear este código desde la pantalla de vinculación de la app de nudo.';
	@override String get codeLabel => 'O escribir este código de vinculación:';
	@override String validUntil({required Object when}) => 'Válido hasta ${when}.';
	@override String get shareHint => 'Cuando haya entrado, podrás compartir un proyecto con esa persona desde sus Miembros.';
	@override String serverLabel({required Object server}) => 'Servidor: ${server}';
	@override String get another => 'Otra invitación';
}

// Path: views
class _Translations$views$es extends Translations$views$en {
	_Translations$views$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get lists => 'Listas';
	@override String get all => 'Todas';
	@override String get upcoming => 'Próximas';
	@override String get sectionOverdue => 'Vencidas';
	@override String get sectionToday => 'Hoy';
	@override String get sectionUpcoming => 'Próximas';
	@override String get sectionNoDate => 'Sin fecha';
	@override String get sectionCompletedToday => 'Completadas hoy';
	@override String get sectionCompletedYesterday => 'Completadas ayer';
	@override String get emptyToday => 'Nada para hoy';
	@override String get emptyProject => 'No hay tareas aquí';
	@override String get emptyAll => 'Aún no hay tareas';
	@override String get emptyUpcoming => 'No hay tareas próximas';
	@override String get factory => 'Vista de fábrica';
	@override String get emptyFactory => 'No hay nada en la fábrica';
	@override String get retry => 'Reintentar';
	@override String get offline => 'Sin conexión: se muestran los últimos datos';
	@override String get completedTask => 'Completada';
	@override String get openTask => 'Sin completar';
	@override String get sectionCompletedOlder => 'Completadas';
	@override String get options => 'Vista';
	@override String get completedHeading => 'Tareas completadas';
	@override String get completedToday => 'Hoy';
	@override String get completedTodayAndYesterday => 'Hoy y ayer';
	@override String get completedAll => 'Todas';
	@override String get completedNone => 'Ninguna';
	@override String loadMore({required Object n}) => 'Cargar más (restantes: ${n})';
	@override String get labelsHeading => 'Etiquetas';
	@override String get noLabels => 'No hay etiquetas';
	@override String get emptyLabels => 'No hay tareas con estas etiquetas';
	@override String removeLabel({required Object name}) => 'Dejar de filtrar por ${name}';
	@override late final _Translations$views$search$es search = _Translations$views$search$es._(_root);
	@override String get showIds => 'Mostrar ids';
}

// Path: errors.reason
class _Translations$errors$reason$es extends Translations$errors$reason$en {
	_Translations$errors$reason$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String idTooShort({required Object id, required Object min}) => 'El ID \'${id}\' es demasiado corto: usa al menos ${min} caracteres';
	@override String invalidId({required Object id}) => 'ID no válido: \'${id}\'';
	@override String get titleEmpty => 'Una tarea necesita un título';
	@override String titleTooLong({required Object max, required Object chars}) => 'El título de una tarea puede tener como máximo ${max} caracteres (este tiene ${chars}); pon los detalles en las notas';
	@override String get parentInOtherProject => 'Una subtarea debe estar en el mismo proyecto que su tarea padre';
	@override String get subtaskTooDeep => 'Solo se admite un nivel de subtareas';
	@override String get ownParent => 'Una tarea no puede ser su propia tarea padre';
	@override String get parentHasSubtasks => 'Una tarea con subtareas no puede pasar a ser subtarea';
	@override String get underOwnSubtask => 'Una tarea no puede colgar de una de sus propias subtareas';
	@override String get commentEmpty => 'Un comentario no puede estar vacío';
	@override String get labelAddedAndRemoved => 'Una etiqueta no puede añadirse y quitarse a la vez';
	@override String unrecognizedDate({required Object input}) => 'Fecha no reconocida: \'${input}\'';
	@override String unrecognizedTime({required Object input}) => 'Hora no reconocida: \'${input}\'';
}

// Path: tasks.stageNames
class _Translations$tasks$stageNames$es extends Translations$tasks$stageNames$en {
	_Translations$tasks$stageNames$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get open => 'abierta';
	@override String get planning => 'planeando';
	@override String get ready => 'lista';
	@override String get inProgress => 'en curso';
	@override String get onReview => 'en revisión';
	@override String get needsInput => 'necesita respuesta';
	@override String get unknown => 'desconocida';
}

// Path: tasks.handover
class _Translations$tasks$handover$es extends Translations$tasks$handover$en {
	_Translations$tasks$handover$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get open => 'Pasada a los agentes (abierta)';
	@override String openWithIssue({required Object issue}) => 'Pasada a los agentes (abierta); su incidencia ${issue} sigue abierta en la forja';
	@override String get takenBack => 'Retirada de los agentes';
	@override String get needsInput => 'Necesita respuesta otra vez: tiene preguntas abiertas';
	@override String get completed => 'Una tarea completada no se puede abrir a los agentes';
	@override String inStage({required Object stage}) => 'Su etapa es «${stage}»: solo se puede alternar una tarea sin etapa o en una etapa «necesita respuesta», «abierta» o «lista»';
}

// Path: tasks.linkState
class _Translations$tasks$linkState$es extends Translations$tasks$linkState$en {
	_Translations$tasks$linkState$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get open => 'abierto';
	@override String get closed => 'cerrado';
	@override String get merged => 'fusionado';
	@override String get deleted => 'eliminado';
}

// Path: tasks.selection
class _Translations$tasks$selection$es extends Translations$tasks$selection$en {
	_Translations$tasks$selection$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get move => 'Mover';
	@override String moved({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} tarea movida',
		other: '${n} tareas movidas',
	);
	@override String get nowhereToMove => 'No hay ningún sitio al que moverlas';
	@override String get labelsOfOneProject => 'Las etiquetas son de cada proyecto: selecciona tareas de uno solo';
	@override String get onSome => 'en algunas de ellas';
	@override String undoneExcept({required Object reason}) => 'Deshecho, salvo: ${reason}';
	@override String get select => 'Seleccionar';
	@override String get close => 'Dejar de seleccionar';
	@override String count({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} seleccionada',
		other: '${n} seleccionadas',
	);
	@override String deleted({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} tarea eliminada',
		other: '${n} tareas eliminadas',
	);
	@override String partial({required Object done, required Object total, required Object reason}) => '${done} de ${total}: ${reason}';
	@override String undonePartly({required Object done, required Object total, required Object reason}) => '${done} de ${total} deshechas: ${reason}';
	@override String opened({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} pasada a los agentes (abierta)',
		other: '${n} pasadas a los agentes (abiertas)',
	);
	@override String held({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} necesita respuesta otra vez: tiene preguntas abiertas',
		other: '${n} necesitan respuesta otra vez: tienen preguntas abiertas',
	);
	@override String cleared({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} retirada de los agentes',
		other: '${n} retiradas de los agentes',
	);
	@override String skipped({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n,
		one: '${n} se queda como estaba',
		other: '${n} se quedan como estaban',
	);
}

// Path: views.search
class _Translations$views$search$es extends Translations$views$search$en {
	_Translations$views$search$es._(TranslationsEs root) : this._root = root, super.internal(root);

	final TranslationsEs _root; // ignore: unused_field

	// Translations
	@override String get action => 'Buscar';
	@override String get hint => 'Buscar tareas y proyectos';
	@override String get hintProject => 'Buscar tareas en este proyecto';
	@override String get clear => 'Borrar';
	@override String get noMatches => 'Sin resultados';
	@override String get completed => 'Completadas';
}

/// The flat map containing all translations for locale <es>.
/// Only for edge cases! For simple maps, use the map function of this library.
///
/// The Dart AOT compiler has issues with very large switch statements,
/// so the map is split into smaller functions (512 entries each).
extension on TranslationsEs {
	dynamic _flatMapFunction(String path) {
		return switch (path) {
			'common.today' => 'Hoy',
			'common.tomorrow' => 'Mañana',
			'common.yesterday' => 'Ayer',
			'common.inbox' => 'Bandeja de entrada',
			'common.chooseColor' => 'Elegir un color',
			'common.hexColor' => 'Código hexadecimal',
			'common.hexColorHelp' => 'Seis dígitos hexadecimales',
			'common.useColor' => 'Usar',
			'errors.generic' => 'Algo ha ido mal',
			'errors.unreachable' => 'No se puede llegar al servidor: revisa la dirección y tu conexión',
			'errors.timeout' => 'El servidor no ha respondido a tiempo',
			'errors.serverTooOld' => ({required Object have, required Object need}) => 'Este servidor es demasiado antiguo para la app (habla el nivel de API ${have} y la app necesita ${need}): actualiza nudod',
			'errors.badResponse' => 'El servidor ha respondido algo que la app no entiende: revisa la dirección',
			'errors.tooManyAttemptsWait' => ({required Object minutes}) => 'Demasiados intentos fallidos desde esta dirección: vuelve a intentarlo en ${minutes} min',
			'errors.tooManyAttempts' => 'Demasiados intentos fallidos desde esta dirección: espera unos minutos y vuelve a intentarlo',
			'errors.unauthorized' => 'Este dispositivo no tiene una sesión válida: falta el token o es desconocido',
			'errors.sessionRevoked' => 'La sesión de este dispositivo fue revocada: vuelve a emparejarlo',
			'errors.invalidCode' => 'Este código de emparejamiento no es válido: puede ser incorrecto, haber caducado o estar ya usado',
			'errors.authDisabled' => 'Este servidor no exige sesión, así que no tiene dispositivos que emparejar ni listar',
			'errors.payloadTooLarge' => 'La petición es demasiado grande para el servidor (el límite es 1 MiB)',
			'errors.requestTimeout' => 'La petición tardó demasiado en llegar al servidor y no ha cambiado nada',
			'errors.notesChanged' => 'Las notas cambiaron en otro sitio mientras las editabas. Lo que escribiste sigue en la tarea',
			'errors.stageInUse' => ({required Object stage, required Object tasks}) => 'La etapa ${stage} aún tiene tareas (${tasks})',
			'errors.dependencyCycle' => 'No puede depender de esa tarea: sería un ciclo',
			'errors.noProject' => ({required Object path}) => '\'${path}\' no está dentro de un repositorio git ni de un proyecto inicializado',
			'errors.notFound' => ({required Object what}) => 'No encontrado: ${what}',
			'errors.notFoundTask' => ({required Object reference}) => 'Tarea no encontrada: ${reference}',
			'errors.notFoundProject' => ({required Object reference}) => 'Proyecto no encontrado: ${reference}',
			'errors.notFoundComment' => ({required Object reference}) => 'Comentario no encontrado: ${reference}',
			'errors.notFoundLink' => ({required Object reference}) => 'Enlace no encontrado: ${reference}',
			'errors.notFoundDevice' => ({required Object reference}) => 'Dispositivo no encontrado: ${reference}',
			'errors.notFoundLabel' => ({required Object reference}) => 'Etiqueta no encontrada: \'${reference}\'',
			'errors.notFoundProjectPath' => ({required Object reference}) => 'Ruta de proyecto no encontrada: \'${reference}\'',
			'errors.notFoundDependency' => ({required Object reference}) => 'Dependencia no encontrada: ${reference}',
			'errors.notFoundUser' => ({required Object reference}) => 'Usuario no encontrado: ${reference}',
			'errors.ambiguous' => ({required Object prefix}) => 'El prefijo \'${prefix}\' coincide con más de una tarea',
			'errors.ambiguousComment' => ({required Object prefix}) => 'El prefijo \'${prefix}\' coincide con más de un comentario',
			'errors.ambiguousLink' => ({required Object prefix}) => 'El prefijo \'${prefix}\' coincide con más de un enlace',
			'errors.ambiguousDevice' => ({required Object prefix}) => 'El prefijo \'${prefix}\' coincide con más de un dispositivo',
			'errors.controlCharacterTitle' => ({required Object char}) => 'El título de una tarea no puede contener caracteres de control (se encontró ${char})',
			'errors.controlCharacterNotes' => ({required Object char}) => 'Las notas de una tarea no pueden contener caracteres de control, salvo saltos de línea y tabuladores (se encontró ${char})',
			'errors.controlCharacterProjectName' => ({required Object char}) => 'El nombre de un proyecto no puede contener caracteres de control (se encontró ${char})',
			'errors.controlCharacterLabel' => ({required Object char}) => 'El nombre de una etiqueta no puede contener caracteres de control (se encontró ${char})',
			'errors.controlCharacterComment' => ({required Object char}) => 'Un comentario no puede contener caracteres de control, salvo saltos de línea y tabuladores (se encontró ${char})',
			'errors.controlCharacterAuthor' => ({required Object char}) => 'El autor de un comentario no puede contener caracteres de control (se encontró ${char})',
			'errors.controlCharacterDeviceName' => ({required Object char}) => 'El nombre de un dispositivo no puede contener caracteres de control (se encontró ${char})',
			'errors.controlCharacterStageName' => ({required Object char}) => 'El nombre de una etapa no puede contener caracteres de control (se encontró ${char})',
			'errors.controlCharacterUserName' => ({required Object char}) => 'El nombre de un usuario no puede contener caracteres de control (se encontró ${char})',
			'errors.reason.idTooShort' => ({required Object id, required Object min}) => 'El ID \'${id}\' es demasiado corto: usa al menos ${min} caracteres',
			'errors.reason.invalidId' => ({required Object id}) => 'ID no válido: \'${id}\'',
			'errors.reason.titleEmpty' => 'Una tarea necesita un título',
			'errors.reason.titleTooLong' => ({required Object max, required Object chars}) => 'El título de una tarea puede tener como máximo ${max} caracteres (este tiene ${chars}); pon los detalles en las notas',
			'errors.reason.parentInOtherProject' => 'Una subtarea debe estar en el mismo proyecto que su tarea padre',
			'errors.reason.subtaskTooDeep' => 'Solo se admite un nivel de subtareas',
			'errors.reason.ownParent' => 'Una tarea no puede ser su propia tarea padre',
			'errors.reason.parentHasSubtasks' => 'Una tarea con subtareas no puede pasar a ser subtarea',
			'errors.reason.underOwnSubtask' => 'Una tarea no puede colgar de una de sus propias subtareas',
			'errors.reason.commentEmpty' => 'Un comentario no puede estar vacío',
			'errors.reason.labelAddedAndRemoved' => 'Una etiqueta no puede añadirse y quitarse a la vez',
			'errors.reason.unrecognizedDate' => ({required Object input}) => 'Fecha no reconocida: \'${input}\'',
			'errors.reason.unrecognizedTime' => ({required Object input}) => 'Hora no reconocida: \'${input}\'',
			'errors.forbidden' => 'No tienes permiso para hacerlo',
			'errors.openQuestions' => 'La tarea tiene preguntas abiertas: antes respóndelas o retíralas',
			'labels.title' => 'Etiquetas',
			'labels.empty' => 'Este proyecto aún no tiene etiquetas',
			'labels.editTitle' => 'Editar etiqueta',
			'labels.name' => 'Nombre',
			'labels.color' => 'Color',
			'labels.save' => 'Guardar',
			'labels.cancel' => 'Cancelar',
			'labels.delete' => 'Borrar',
			'labels.deleteTitle' => ({required Object name}) => '¿Borrar ${name}?',
			'labels.deleteBody' => ({required Object open}) => 'Tiene ${open}. Se quitará de todas las tareas que la tienen, también de las completadas. No se puede deshacer.',
			'labels.nameTaken' => ({required Object name}) => 'Este proyecto ya tiene una etiqueta llamada ${name}',
			'members.title' => 'Miembros',
			'members.action' => 'Miembros',
			'members.owner' => 'Propietario',
			'members.you' => 'tú',
			'members.add' => 'Añadir un miembro',
			'members.addTitle' => 'Compartir con…',
			'members.nobody' => 'No hay nadie más en este servidor con quien compartir.',
			'members.invite' => 'Invitar a tu servidor',
			'members.remove' => ({required Object name}) => 'Quitar a ${name}',
			'members.removeTitle' => ({required Object name}) => '¿Quitar a ${name}?',
			'members.removeBody' => ({required Object name}) => '${name} perderá el acceso a este proyecto.',
			'members.removeConfirm' => 'Quitar',
			'members.leave' => 'Salir del proyecto',
			'members.leaveTitle' => '¿Salir de este proyecto?',
			'members.leaveBody' => 'Perderás el acceso hasta que su propietario te vuelva a añadir.',
			'members.leaveConfirm' => 'Salir',
			'members.cancel' => 'Cancelar',
			'members.keyTaken' => ({required Object name, required Object key}) => '${name} ya tiene un proyecto con la clave ${key}.',
			'members.invited' => 'Con invitación',
			'members.takeBackTitle' => ({required Object name}) => '¿Retirar la invitación a ${name}?',
			'members.takeBackBody' => ({required Object name}) => '${name} aún no la ha aceptado.',
			'members.takeBackConfirm' => 'Retirar',
			'members.invitationFrom' => ({required Object name}) => '${name} quiere compartirlo contigo',
			'members.joinTitle' => ({required Object project}) => '¿Unirte a ${project}?',
			'members.joinBody' => ({required Object name}) => '${name} quiere compartir este proyecto contigo. Lo usarán tus repositorios con estas claves:',
			'members.joinBodyNoKeys' => ({required Object name}) => '${name} quiere compartir este proyecto contigo.',
			'members.accept' => 'Aceptar',
			'members.decline' => 'Rechazar',
			'members.joinKeyTaken' => 'Ya tienes un proyecto con una de estas claves.',
			'news.title' => 'Novedades',
			'pairing.title' => 'Vincular este dispositivo',
			'pairing.saved' => 'O vuelve a un servidor que ya tienes vinculado:',
			'pairing.intro' => 'Crea un código de vinculación en tu ordenador con `nudo device add`, o usa la invitación que te han dado.',
			'pairing.tabScan' => 'Escanear',
			'pairing.tabManual' => 'A mano',
			'pairing.scanHint' => 'Apunta la cámara al código QR que muestra `nudo device add` o tu invitación.',
			'pairing.notNudoQr' => 'Ese código QR no es un código de vinculación de nudo.',
			'pairing.cameraUnavailable' => 'La cámara no está disponible: permítela en los ajustes del sistema o escribe la vinculación a mano.',
			'pairing.typeByHand' => 'Escribirlo a mano',
			'pairing.scanAgain' => 'Escanear de nuevo',
			'pairing.serverLabel' => 'Dirección del servidor',
			'pairing.serverHint' => 'https://nudo.example',
			'pairing.codeLabel' => 'Código de vinculación',
			'pairing.codeHint' => 'ABCD-EFGH',
			'pairing.pair' => 'Vincular',
			'pairing.pairing' => 'Vinculando…',
			'pairing.lostRevoked' => 'Este dispositivo se revocó desde otro. Vincúlalo de nuevo.',
			'pairing.lostUnknown' => 'El servidor ya no conoce este dispositivo. Vincúlalo de nuevo.',
			'pairing.invalidUrl' => 'La dirección debe ser una URL como https://nudo.example.',
			'pairing.insecureUrl' => 'La dirección debe empezar por https://.',
			'pairing.emptyCode' => 'Escribe el código de vinculación.',
			'pairing.invalidCode' => 'El código no es válido, ha caducado o ya se usó: pide otro con `nudo device add`, o una invitación nueva.',
			'projects.menu' => 'Opciones del proyecto',
			'projects.newList' => 'Nueva lista',
			'projects.create' => 'Crear',
			'projects.newListGone' => 'Esa lista se ha eliminado. Vuelve a crearla para hacer una nueva.',
			'projects.rename' => 'Renombrar',
			'projects.delete' => 'Eliminar',
			'projects.renameTitle' => 'Renombrar proyecto',
			'projects.name' => 'Nombre',
			'projects.save' => 'Guardar',
			'projects.cancel' => 'Cancelar',
			'projects.deleteTitle' => ({required Object name}) => '¿Eliminar ${name}?',
			'projects.deleteBody' => ({required Object open, required Object completed}) => 'El proyecto, ${open} y ${completed} se eliminarán para siempre. No se puede deshacer.',
			'projects.deleteShared' => 'Está compartido: todos lo perderán.',
			'projects.openTasks' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} tarea abierta', other: '${n} tareas abiertas', ), 
			'projects.completedTasks' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} tarea completada', other: '${n} tareas completadas', ), 
			'projects.deleteConfirm' => 'Eliminar',
			'settings.title' => 'Ajustes',
			'settings.theme' => 'Tema',
			'settings.themeSystem' => 'Sistema',
			'settings.themeLight' => 'Claro',
			'settings.themeDark' => 'Oscuro',
			'settings.language' => 'Idioma',
			'settings.languageSystem' => 'Automático',
			'settings.density' => 'Densidad',
			'settings.densityComfortable' => 'Cómoda',
			'settings.densityCompact' => 'Compacta',
			'settings.commentName' => 'Nombre en los comentarios',
			'settings.commentNameHelp' => 'Firma tus comentarios y respuestas. Si se deja vacío, usan el nombre de tu cuenta.',
			'settings.server' => 'Servidor',
			'settings.address' => 'Dirección',
			'settings.device' => 'Este dispositivo',
			'settings.account' => 'Cuenta',
			'settings.appVersion' => 'Versión de la app',
			'settings.serverVersion' => 'Versión del servidor',
			'settings.version' => ({required Object version, required Object level}) => '${version} · nivel de API ${level}',
			'settings.checking' => 'Comprobando…',
			'settings.unreachable' => 'No se ha podido conectar con el servidor.',
			'settings.serverTooOld' => 'Este servidor es demasiado antiguo para la app: actualiza nudod.',
			'settings.featuresMissing' => 'Faltan algunas funciones hasta que se actualice nudod.',
			'settings.servers' => 'Servidores',
			'settings.addServer' => 'Añadir un servidor',
			'settings.switchTitle' => '¿Cambiar de servidor?',
			'settings.switchConfirm' => 'Cambiar',
			'settings.unpair' => 'Desemparejar este dispositivo',
			'settings.unpairTitle' => '¿Desemparejar este dispositivo?',
			'settings.unpairBody' => 'La app cerrará la sesión de este dispositivo en el servidor y lo olvidará.',
			'settings.unpairDrafts' => 'Lo que has escrito y no está guardado se perderá.',
			'settings.unpairConfirm' => 'Desemparejar',
			'settings.cancel' => 'Cancelar',
			'settings.revokeFailed' => 'No se ha podido cerrar la sesión',
			'settings.revokeFailedHint' => 'Puedes desemparejar solo aquí. El dispositivo sigue en el servidor hasta que lo revoques con `nudo device rm`.',
			'settings.noCurrentDevice' => 'El servidor no ha dicho qué dispositivo es este.',
			'settings.unpairHere' => 'Desemparejar solo aquí',
			'stages.title' => 'Etapas',
			'stages.add' => 'Añadir etapa',
			'stages.addTitle' => 'Nueva etapa',
			'stages.id' => 'Id',
			'stages.idHelp' => 'Minúsculas, dígitos y guiones',
			'stages.invalidId' => 'Id de etapa no válido: usa minúsculas, dígitos y guiones (hasta 32 caracteres)',
			'stages.idTaken' => ({required Object id}) => 'El proyecto ya tiene una etapa ${id}',
			'stages.addConfirm' => 'Añadir',
			'stages.editTitle' => 'Editar etapa',
			'stages.name' => 'Nombre',
			'stages.color' => 'Color',
			'stages.save' => 'Guardar',
			'stages.cancel' => 'Cancelar',
			'stages.delete' => 'Borrar',
			'stages.deleteTitle' => ({required Object name}) => '¿Borrar ${name}?',
			'stages.deleteBody' => ({required Object open}) => 'Tiene ${open}. ¿Adónde van?',
			'stages.noStage' => 'Sin etapa',
			'stages.template' => 'Usar la plantilla',
			'stages.templateTitle' => '¿Usar la plantilla?',
			'stages.templateBody' => 'Sustituye las etapas del proyecto. Las tareas de las etapas que desaparecen se quedan sin etapa.',
			'stages.templateConfirm' => 'Sustituir',
			'stages.drag' => 'Arrastra para reordenar',
			'stages.busy' => 'Las etapas se están actualizando: inténtalo de nuevo',
			'stages.changed' => 'Las etapas habían cambiado: no se ha guardado nada',
			'stats.title' => 'Cifras',
			'stats.open' => 'Abiertas',
			'stats.week' => 'Semana',
			'stats.month' => 'Mes',
			'stats.activeDays' => 'Actividad',
			'stats.streak' => 'Racha',
			'stats.overdue' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} vencida', other: '${n} vencidas', ), 
			'stats.unsupported' => 'El servidor no tiene estadísticas; actualiza nudod',
			'stats.empty' => 'Aún no se ha completado ninguna tarea',
			'stats.tasksCompleted' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} tarea completada', other: '${n} tareas completadas', ), 
			'stats.days' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} día', other: '${n} días', ), 
			'stats.day' => ({required Object date, required Object tasks}) => '${date}: ${tasks}',
			'stats.yearSummary' => ({required Object tasks, required Object days}) => 'Últimas 53 semanas: ${tasks} en ${days}',
			'tasks.placeholder' => 'Añadir una tarea',
			'tasks.restore' => 'Recuperar texto',
			'tasks.add' => 'Añadir',
			'tasks.completed' => 'Completada',
			'tasks.reopened' => 'Reabierta',
			'tasks.undo' => 'Deshacer',
			'tasks.title' => 'Título',
			'tasks.notes' => 'Notas',
			'tasks.notesPlaceholder' => 'Añadir notas',
			'tasks.editNotes' => 'Editar notas',
			'tasks.doneEditing' => 'Hecho',
			'tasks.notesConflict' => 'Estas notas cambiaron en otro sitio mientras las editabas. ¿Cuáles quieres conservar?',
			'tasks.notesKeepMine' => 'Guardar las mías',
			'tasks.notesUseTheirs' => 'Usar las del servidor',
			'tasks.notesOnServer' => 'Ahora en el servidor',
			'tasks.gone' => 'Esta tarea ya no existe',
			'tasks.due' => 'Vence',
			'tasks.dueSheet' => 'Fecha de vencimiento',
			'tasks.noDate' => 'Sin fecha',
			'tasks.dueOn' => ({required Object date}) => 'Vence: ${date}',
			'tasks.dateRemoved' => 'Fecha quitada',
			'tasks.dueToday' => 'Vence hoy',
			'tasks.postpone' => 'Posponer un día',
			'tasks.bringForward' => 'Adelantar un día',
			'tasks.nextMonday' => 'Próximo lunes',
			'tasks.pickDate' => 'Elegir fecha',
			'tasks.setTime' => 'Poner hora',
			'tasks.changeTime' => 'Cambiar hora',
			'tasks.removeTime' => 'Quitar hora',
			'tasks.labels' => 'Etiquetas',
			'tasks.editLabels' => 'Editar etiquetas',
			'tasks.labelsChanged' => 'Etiquetas cambiadas',
			'tasks.labelSearch' => 'Buscar o crear una etiqueta',
			'tasks.createLabel' => ({required Object name}) => 'Crear «${name}»',
			'tasks.subtasks' => 'Subtareas',
			'tasks.addSubtask' => 'Añadir una subtarea',
			'tasks.move' => 'Mover',
			'tasks.moveSearch' => 'Buscar una tarea o un proyecto',
			'tasks.noParent' => 'Sin tarea madre',
			'tasks.nowhereToMove' => 'No hay a dónde moverla',
			'tasks.movedToProject' => ({required Object project}) => 'Movida a ${project}',
			'tasks.movedUnder' => ({required Object parent}) => 'Ahora es subtarea de «${parent}»',
			'tasks.movedToTopLevel' => 'Ahora es una tarea de primer nivel',
			'tasks.dependsOn' => 'Depende de',
			'tasks.waitingFor' => 'Esperando a',
			'tasks.waitingMark' => 'En espera',
			'tasks.blocks' => 'Bloquea a',
			'tasks.addDependency' => 'Añadir dependencia',
			'tasks.removeDependency' => 'Quitar dependencia',
			'tasks.dependencyRemoved' => 'Dependencia quitada',
			'tasks.dependencySearch' => 'Buscar por título o ID',
			'tasks.noDependencyCandidates' => 'No hay tareas abiertas para elegir',
			'tasks.delete' => 'Eliminar',
			'tasks.deleted' => 'Eliminada',
			'tasks.deletedWithSubtasks' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: 'Eliminada con ${n} subtarea', other: 'Eliminada con ${n} subtareas', ), 
			'tasks.hiddenBelow' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} subtarea abierta más por debajo', other: '${n} subtareas abiertas más por debajo', ), 
			'tasks.hiddenOverdue' => 'alguna vencida',
			'tasks.hiddenWaiting' => 'alguna esperando respuesta',
			'tasks.comments' => 'Comentarios',
			'tasks.comment' => 'Comentar',
			'tasks.reply' => 'Responder',
			'tasks.replyTo' => ({required Object author}) => 'Responder a ${author}',
			'tasks.replyingTo' => ({required Object author}) => 'en respuesta a ${author}',
			'tasks.commentHint' => 'Escribe un comentario',
			'tasks.send' => 'Enviar',
			'tasks.commentAdded' => 'Comentario añadido',
			'tasks.commentAddedOpen' => 'Respuesta enviada: no quedan preguntas, la tarea vuelve a abierta',
			'tasks.commentAddedReady' => 'Comentario añadido. La tarea está lista: encárgasela de nuevo a los agentes para que vuelva a abierta',
			'tasks.questionOpen' => 'espera respuesta',
			'tasks.questionAnswered' => 'respondida',
			'tasks.questionWithdrawn' => 'retirada',
			'tasks.editComment' => 'Editar comentario',
			'tasks.edit' => 'Editar',
			'tasks.save' => 'Guardar',
			'tasks.cancel' => 'Cancelar',
			'tasks.commentEdited' => 'Comentario editado',
			'tasks.commentDeleted' => 'Comentario eliminado',
			'tasks.commentChanged' => 'Este comentario ha cambiado en otro sitio. Si guardas, se sustituye por tu texto',
			'tasks.commentGone' => 'Este comentario se ha eliminado en otro sitio',
			'tasks.commentGoneKeepsText' => 'Este comentario se ha eliminado en otro sitio. Tu texto se conserva: cierra esto y pulsa «Comentar» para enviarlo como uno nuevo',
			'tasks.deleteCommentTitle' => '¿Eliminar este comentario?',
			'tasks.deleteCommentBody' => 'No se puede deshacer.',
			'tasks.deleteCommentReopens' => 'Responde a una pregunta: la pregunta volverá a quedar abierta y la tarea volverá a necesitar respuesta.',
			'tasks.deleteCommentReopensQuestion' => 'Responde a una pregunta: la pregunta volverá a quedar abierta.',
			'tasks.deleteCommentChanged' => 'Este comentario ha cambiado en otro sitio después de que pidieras eliminarlo.',
			'tasks.deleteCommentGone' => 'Este comentario ya se había eliminado.',
			'tasks.close' => 'Cerrar',
			'tasks.openQuestions' => 'Tiene preguntas abiertas',
			'tasks.handOver' => 'Pasar a los agentes',
			'tasks.takeBack' => 'Retirar de los agentes',
			'tasks.stageNames.open' => 'abierta',
			'tasks.stageNames.planning' => 'planeando',
			'tasks.stageNames.ready' => 'lista',
			'tasks.stageNames.inProgress' => 'en curso',
			'tasks.stageNames.onReview' => 'en revisión',
			'tasks.stageNames.needsInput' => 'necesita respuesta',
			'tasks.stageNames.unknown' => 'desconocida',
			'tasks.handover.open' => 'Pasada a los agentes (abierta)',
			'tasks.handover.openWithIssue' => ({required Object issue}) => 'Pasada a los agentes (abierta); su incidencia ${issue} sigue abierta en la forja',
			'tasks.handover.takenBack' => 'Retirada de los agentes',
			'tasks.handover.needsInput' => 'Necesita respuesta otra vez: tiene preguntas abiertas',
			'tasks.handover.completed' => 'Una tarea completada no se puede abrir a los agentes',
			'tasks.handover.inStage' => ({required Object stage}) => 'Su etapa es «${stage}»: solo se puede alternar una tarea sin etapa o en una etapa «necesita respuesta», «abierta» o «lista»',
			'tasks.foldSubtasks' => 'Plegar subtareas',
			'tasks.unfoldSubtasks' => 'Desplegar subtareas',
			'tasks.shortId' => ({required Object id}) => 'ID ${id}',
			'tasks.idCopied' => 'Copiado',
			'tasks.subtaskOf' => ({required Object title}) => 'Subtarea de ${title}',
			'tasks.links' => 'Enlaces',
			'tasks.linksMark' => 'Tiene enlaces',
			'tasks.issueLink' => ({required Object id}) => 'Incidencia #${id}',
			'tasks.pullRequestLink' => ({required Object id}) => 'PR #${id}',
			'tasks.linkState.open' => 'abierto',
			'tasks.linkState.closed' => 'cerrado',
			'tasks.linkState.merged' => 'fusionado',
			'tasks.linkState.deleted' => 'eliminado',
			'tasks.formerPlaceGone' => 'El sitio donde estaba ya no existe',
			'tasks.selection.move' => 'Mover',
			'tasks.selection.moved' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} tarea movida', other: '${n} tareas movidas', ), 
			'tasks.selection.nowhereToMove' => 'No hay ningún sitio al que moverlas',
			'tasks.selection.labelsOfOneProject' => 'Las etiquetas son de cada proyecto: selecciona tareas de uno solo',
			'tasks.selection.onSome' => 'en algunas de ellas',
			'tasks.selection.undoneExcept' => ({required Object reason}) => 'Deshecho, salvo: ${reason}',
			'tasks.selection.select' => 'Seleccionar',
			'tasks.selection.close' => 'Dejar de seleccionar',
			'tasks.selection.count' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} seleccionada', other: '${n} seleccionadas', ), 
			'tasks.selection.deleted' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} tarea eliminada', other: '${n} tareas eliminadas', ), 
			'tasks.selection.partial' => ({required Object done, required Object total, required Object reason}) => '${done} de ${total}: ${reason}',
			'tasks.selection.undonePartly' => ({required Object done, required Object total, required Object reason}) => '${done} de ${total} deshechas: ${reason}',
			'tasks.selection.opened' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} pasada a los agentes (abierta)', other: '${n} pasadas a los agentes (abiertas)', ), 
			'tasks.selection.held' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} necesita respuesta otra vez: tiene preguntas abiertas', other: '${n} necesitan respuesta otra vez: tienen preguntas abiertas', ), 
			'tasks.selection.cleared' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} retirada de los agentes', other: '${n} retiradas de los agentes', ), 
			'tasks.selection.skipped' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('es'))(n, one: '${n} se queda como estaba', other: '${n} se quedan como estaban', ), 
			'users.invite' => 'Invitar a tu servidor',
			'users.title' => 'Invitar a tu servidor',
			'users.intro' => 'Tendrá su propia cuenta en este servidor y no verá tus proyectos.',
			'users.nameLabel' => 'Nombre',
			'users.nameHint' => 'Ana',
			'users.emptyName' => 'Escribe un nombre.',
			'users.create' => 'Crear invitación',
			'users.nameTaken' => ({required Object name}) => 'Ya hay alguien que se llama ${name}.',
			'users.scanHint' => ({required Object name}) => '${name} puede escanear este código desde la pantalla de vinculación de la app de nudo.',
			'users.codeLabel' => 'O escribir este código de vinculación:',
			'users.validUntil' => ({required Object when}) => 'Válido hasta ${when}.',
			'users.shareHint' => 'Cuando haya entrado, podrás compartir un proyecto con esa persona desde sus Miembros.',
			'users.serverLabel' => ({required Object server}) => 'Servidor: ${server}',
			'users.another' => 'Otra invitación',
			'views.lists' => 'Listas',
			'views.all' => 'Todas',
			'views.upcoming' => 'Próximas',
			'views.sectionOverdue' => 'Vencidas',
			'views.sectionToday' => 'Hoy',
			'views.sectionUpcoming' => 'Próximas',
			'views.sectionNoDate' => 'Sin fecha',
			'views.sectionCompletedToday' => 'Completadas hoy',
			'views.sectionCompletedYesterday' => 'Completadas ayer',
			'views.emptyToday' => 'Nada para hoy',
			'views.emptyProject' => 'No hay tareas aquí',
			'views.emptyAll' => 'Aún no hay tareas',
			'views.emptyUpcoming' => 'No hay tareas próximas',
			'views.factory' => 'Vista de fábrica',
			'views.emptyFactory' => 'No hay nada en la fábrica',
			'views.retry' => 'Reintentar',
			'views.offline' => 'Sin conexión: se muestran los últimos datos',
			'views.completedTask' => 'Completada',
			'views.openTask' => 'Sin completar',
			'views.sectionCompletedOlder' => 'Completadas',
			'views.options' => 'Vista',
			'views.completedHeading' => 'Tareas completadas',
			'views.completedToday' => 'Hoy',
			'views.completedTodayAndYesterday' => 'Hoy y ayer',
			'views.completedAll' => 'Todas',
			'views.completedNone' => 'Ninguna',
			'views.loadMore' => ({required Object n}) => 'Cargar más (restantes: ${n})',
			'views.labelsHeading' => 'Etiquetas',
			'views.noLabels' => 'No hay etiquetas',
			'views.emptyLabels' => 'No hay tareas con estas etiquetas',
			'views.removeLabel' => ({required Object name}) => 'Dejar de filtrar por ${name}',
			'views.search.action' => 'Buscar',
			'views.search.hint' => 'Buscar tareas y proyectos',
			'views.search.hintProject' => 'Buscar tareas en este proyecto',
			'views.search.clear' => 'Borrar',
			'views.search.noMatches' => 'Sin resultados',
			'views.search.completed' => 'Completadas',
			'views.showIds' => 'Mostrar ids',
			_ => null,
		};
	}
}
