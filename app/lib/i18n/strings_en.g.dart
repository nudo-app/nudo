///
/// Generated file. Do not edit.
///
// coverage:ignore-file
// ignore_for_file: type=lint, unused_import
// dart format off

part of 'strings.g.dart';

// Path: <root>
typedef TranslationsEn = Translations; // ignore: unused_element
class Translations with BaseTranslations<AppLocale, Translations> {
	/// Returns the current translations of the given [context].
	///
	/// Usage:
	/// final t = Translations.of(context);
	static Translations of(BuildContext context) => InheritedLocaleData.of<AppLocale, Translations>(context).translations;

	/// You can call this constructor and build your own translation instance of this locale.
	/// Constructing via the enum [AppLocale.build] is preferred.
	Translations({Map<String, Node>? overrides, PluralResolver? cardinalResolver, PluralResolver? ordinalResolver, TranslationMetadata<AppLocale, Translations>? meta})
		: assert(overrides == null, 'Set "translation_overrides: true" in order to enable this feature.'),
		  _meta = meta ?? TranslationMetadata(
		    locale: AppLocale.en,
		    overrides: overrides ?? {},
		    cardinalResolver: cardinalResolver,
		    ordinalResolver: ordinalResolver,
		  ) {
		_meta.setFlatMapFunction(_flatMapFunction);
	}

	/// Metadata for the translations of <en>.
	final TranslationMetadata<AppLocale, Translations> _meta;
	@override TranslationMetadata<AppLocale, Translations> get $meta => _meta;

	/// Access flat map
	dynamic operator[](String key) => _meta.getTranslation(key);

	late final Translations _root = this; // ignore: unused_field

	Translations $copyWith({TranslationMetadata<AppLocale, Translations>? meta}) => Translations(meta: meta ?? this.$meta);

	// Translations
	late final Translations$common$en common = Translations$common$en.internal(_root);
	late final Translations$errors$en errors = Translations$errors$en.internal(_root);
	late final Translations$labels$en labels = Translations$labels$en.internal(_root);
	late final Translations$members$en members = Translations$members$en.internal(_root);
	late final Translations$news$en news = Translations$news$en.internal(_root);
	late final Translations$pairing$en pairing = Translations$pairing$en.internal(_root);
	late final Translations$projects$en projects = Translations$projects$en.internal(_root);
	late final Translations$settings$en settings = Translations$settings$en.internal(_root);
	late final Translations$stages$en stages = Translations$stages$en.internal(_root);
	late final Translations$stats$en stats = Translations$stats$en.internal(_root);
	late final Translations$tasks$en tasks = Translations$tasks$en.internal(_root);
	late final Translations$users$en users = Translations$users$en.internal(_root);
	late final Translations$views$en views = Translations$views$en.internal(_root);
}

// Path: common
class Translations$common$en {
	Translations$common$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Today'
	String get today => 'Today';

	/// en: 'Tomorrow'
	String get tomorrow => 'Tomorrow';

	/// en: 'Yesterday'
	String get yesterday => 'Yesterday';

	/// en: 'Inbox'
	String get inbox => 'Inbox';

	/// en: 'Choose a color'
	String get chooseColor => 'Choose a color';

	/// en: 'Hex code'
	String get hexColor => 'Hex code';

	/// en: 'Six hexadecimal digits'
	String get hexColorHelp => 'Six hexadecimal digits';

	/// en: 'Use'
	String get useColor => 'Use';
}

// Path: errors
class Translations$errors$en {
	Translations$errors$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Something went wrong'
	String get generic => 'Something went wrong';

	/// en: 'Can't reach the server: check the address and your connection'
	String get unreachable => 'Can\'t reach the server: check the address and your connection';

	/// en: 'The server did not answer in time'
	String get timeout => 'The server did not answer in time';

	/// en: 'This server is too old for the app (it speaks API level {have}, the app needs {need}): update nudod'
	String serverTooOld({required Object have, required Object need}) => 'This server is too old for the app (it speaks API level ${have}, the app needs ${need}): update nudod';

	/// en: 'The server answered something the app doesn't understand: check the address'
	String get badResponse => 'The server answered something the app doesn\'t understand: check the address';

	/// en: 'Too many failed attempts from this address: try again in {minutes} min'
	String tooManyAttemptsWait({required Object minutes}) => 'Too many failed attempts from this address: try again in ${minutes} min';

	/// en: 'Too many failed attempts from this address: wait a few minutes and try again'
	String get tooManyAttempts => 'Too many failed attempts from this address: wait a few minutes and try again';

	/// en: 'This device has no valid session: the token is missing or unknown'
	String get unauthorized => 'This device has no valid session: the token is missing or unknown';

	/// en: 'This device's session was revoked: pair it again'
	String get sessionRevoked => 'This device\'s session was revoked: pair it again';

	/// en: 'This pairing code is not valid: it may be wrong, expired or already used'
	String get invalidCode => 'This pairing code is not valid: it may be wrong, expired or already used';

	/// en: 'This server requires no session, so it has no devices to pair or list'
	String get authDisabled => 'This server requires no session, so it has no devices to pair or list';

	/// en: 'The request is too large for the server (the limit is 1 MiB)'
	String get payloadTooLarge => 'The request is too large for the server (the limit is 1 MiB)';

	/// en: 'The request took too long to reach the server and nothing changed'
	String get requestTimeout => 'The request took too long to reach the server and nothing changed';

	/// en: 'The notes changed elsewhere while you were editing. What you wrote is kept in the task'
	String get notesChanged => 'The notes changed elsewhere while you were editing. What you wrote is kept in the task';

	/// en: 'Stage {stage} still has tasks ({tasks})'
	String stageInUse({required Object stage, required Object tasks}) => 'Stage ${stage} still has tasks (${tasks})';

	/// en: 'It cannot depend on that task: it would be a cycle'
	String get dependencyCycle => 'It cannot depend on that task: it would be a cycle';

	/// en: ''{path}' is not inside a git repo or an initialized project'
	String noProject({required Object path}) => '\'${path}\' is not inside a git repo or an initialized project';

	/// en: 'Not found: {what}'
	String notFound({required Object what}) => 'Not found: ${what}';

	/// en: 'Task not found: {reference}'
	String notFoundTask({required Object reference}) => 'Task not found: ${reference}';

	/// en: 'Project not found: {reference}'
	String notFoundProject({required Object reference}) => 'Project not found: ${reference}';

	/// en: 'Comment not found: {reference}'
	String notFoundComment({required Object reference}) => 'Comment not found: ${reference}';

	/// en: 'Link not found: {reference}'
	String notFoundLink({required Object reference}) => 'Link not found: ${reference}';

	/// en: 'Device not found: {reference}'
	String notFoundDevice({required Object reference}) => 'Device not found: ${reference}';

	/// en: 'Label not found: '{reference}''
	String notFoundLabel({required Object reference}) => 'Label not found: \'${reference}\'';

	/// en: 'Project path not found: '{reference}''
	String notFoundProjectPath({required Object reference}) => 'Project path not found: \'${reference}\'';

	/// en: 'Dependency not found: {reference}'
	String notFoundDependency({required Object reference}) => 'Dependency not found: ${reference}';

	/// en: 'User not found: {reference}'
	String notFoundUser({required Object reference}) => 'User not found: ${reference}';

	/// en: 'The prefix '{prefix}' matches more than one task'
	String ambiguous({required Object prefix}) => 'The prefix \'${prefix}\' matches more than one task';

	/// en: 'The prefix '{prefix}' matches more than one comment'
	String ambiguousComment({required Object prefix}) => 'The prefix \'${prefix}\' matches more than one comment';

	/// en: 'The prefix '{prefix}' matches more than one link'
	String ambiguousLink({required Object prefix}) => 'The prefix \'${prefix}\' matches more than one link';

	/// en: 'The prefix '{prefix}' matches more than one device'
	String ambiguousDevice({required Object prefix}) => 'The prefix \'${prefix}\' matches more than one device';

	/// en: 'A task title can't contain control characters (found {char})'
	String controlCharacterTitle({required Object char}) => 'A task title can\'t contain control characters (found ${char})';

	/// en: 'Task notes can't contain control characters other than line breaks and tabs (found {char})'
	String controlCharacterNotes({required Object char}) => 'Task notes can\'t contain control characters other than line breaks and tabs (found ${char})';

	/// en: 'A project name can't contain control characters (found {char})'
	String controlCharacterProjectName({required Object char}) => 'A project name can\'t contain control characters (found ${char})';

	/// en: 'A label name can't contain control characters (found {char})'
	String controlCharacterLabel({required Object char}) => 'A label name can\'t contain control characters (found ${char})';

	/// en: 'A comment can't contain control characters other than line breaks and tabs (found {char})'
	String controlCharacterComment({required Object char}) => 'A comment can\'t contain control characters other than line breaks and tabs (found ${char})';

	/// en: 'A comment author can't contain control characters (found {char})'
	String controlCharacterAuthor({required Object char}) => 'A comment author can\'t contain control characters (found ${char})';

	/// en: 'A device name can't contain control characters (found {char})'
	String controlCharacterDeviceName({required Object char}) => 'A device name can\'t contain control characters (found ${char})';

	/// en: 'A stage name can't contain control characters (found {char})'
	String controlCharacterStageName({required Object char}) => 'A stage name can\'t contain control characters (found ${char})';

	/// en: 'A user name can't contain control characters (found {char})'
	String controlCharacterUserName({required Object char}) => 'A user name can\'t contain control characters (found ${char})';

	late final Translations$errors$reason$en reason = Translations$errors$reason$en.internal(_root);

	/// en: 'You are not allowed to do this'
	String get forbidden => 'You are not allowed to do this';

	/// en: 'The task has open questions: answer or withdraw them first'
	String get openQuestions => 'The task has open questions: answer or withdraw them first';
}

// Path: labels
class Translations$labels$en {
	Translations$labels$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Labels'
	String get title => 'Labels';

	/// en: 'This project has no labels yet'
	String get empty => 'This project has no labels yet';

	/// en: 'Edit label'
	String get editTitle => 'Edit label';

	/// en: 'Name'
	String get name => 'Name';

	/// en: 'Color'
	String get color => 'Color';

	/// en: 'Save'
	String get save => 'Save';

	/// en: 'Cancel'
	String get cancel => 'Cancel';

	/// en: 'Delete'
	String get delete => 'Delete';

	/// en: 'Delete {name}?'
	String deleteTitle({required Object name}) => 'Delete ${name}?';

	/// en: 'It has {open}. It will be taken off every task that has it, completed ones too. This cannot be undone.'
	String deleteBody({required Object open}) => 'It has ${open}. It will be taken off every task that has it, completed ones too. This cannot be undone.';

	/// en: 'This project already has a label called {name}'
	String nameTaken({required Object name}) => 'This project already has a label called ${name}';
}

// Path: members
class Translations$members$en {
	Translations$members$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Members'
	String get title => 'Members';

	/// en: 'Members'
	String get action => 'Members';

	/// en: 'Owner'
	String get owner => 'Owner';

	/// en: 'you'
	String get you => 'you';

	/// en: 'Add a member'
	String get add => 'Add a member';

	/// en: 'Share with…'
	String get addTitle => 'Share with…';

	/// en: 'There is nobody else on this server to share with.'
	String get nobody => 'There is nobody else on this server to share with.';

	/// en: 'Invite to your server'
	String get invite => 'Invite to your server';

	/// en: 'Remove {name}'
	String remove({required Object name}) => 'Remove ${name}';

	/// en: 'Remove {name}?'
	String removeTitle({required Object name}) => 'Remove ${name}?';

	/// en: '{name} will lose access to this project.'
	String removeBody({required Object name}) => '${name} will lose access to this project.';

	/// en: 'Remove'
	String get removeConfirm => 'Remove';

	/// en: 'Leave project'
	String get leave => 'Leave project';

	/// en: 'Leave this project?'
	String get leaveTitle => 'Leave this project?';

	/// en: 'You will lose access to it until its owner adds you again.'
	String get leaveBody => 'You will lose access to it until its owner adds you again.';

	/// en: 'Leave'
	String get leaveConfirm => 'Leave';

	/// en: 'Cancel'
	String get cancel => 'Cancel';

	/// en: '{name} already has a project with the key {key}.'
	String keyTaken({required Object name, required Object key}) => '${name} already has a project with the key ${key}.';

	/// en: 'Invited'
	String get invited => 'Invited';

	/// en: 'Take back the invitation to {name}?'
	String takeBackTitle({required Object name}) => 'Take back the invitation to ${name}?';

	/// en: '{name} has not accepted yet.'
	String takeBackBody({required Object name}) => '${name} has not accepted yet.';

	/// en: 'Take back'
	String get takeBackConfirm => 'Take back';

	/// en: '{name} wants to share it with you'
	String invitationFrom({required Object name}) => '${name} wants to share it with you';

	/// en: 'Join {project}?'
	String joinTitle({required Object project}) => 'Join ${project}?';

	/// en: '{name} wants to share this project with you. Your repos with these keys will use it:'
	String joinBody({required Object name}) => '${name} wants to share this project with you. Your repos with these keys will use it:';

	/// en: '{name} wants to share this project with you.'
	String joinBodyNoKeys({required Object name}) => '${name} wants to share this project with you.';

	/// en: 'Accept'
	String get accept => 'Accept';

	/// en: 'Decline'
	String get decline => 'Decline';

	/// en: 'You already have a project with one of these keys.'
	String get joinKeyTaken => 'You already have a project with one of these keys.';
}

// Path: news
class Translations$news$en {
	Translations$news$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'What's new'
	String get title => 'What\'s new';
}

// Path: pairing
class Translations$pairing$en {
	Translations$pairing$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Pair this device'
	String get title => 'Pair this device';

	/// en: 'Or go back to a server you have paired:'
	String get saved => 'Or go back to a server you have paired:';

	/// en: 'Create a pairing code on your computer with `nudo device add`, or use the invitation you were given.'
	String get intro => 'Create a pairing code on your computer with `nudo device add`, or use the invitation you were given.';

	/// en: 'Scan'
	String get tabScan => 'Scan';

	/// en: 'By hand'
	String get tabManual => 'By hand';

	/// en: 'Point the camera at the QR code that `nudo device add` or your invitation shows.'
	String get scanHint => 'Point the camera at the QR code that `nudo device add` or your invitation shows.';

	/// en: 'That QR code is not a nudo pairing code.'
	String get notNudoQr => 'That QR code is not a nudo pairing code.';

	/// en: 'The camera is not available: allow it in the system settings, or type the pairing by hand.'
	String get cameraUnavailable => 'The camera is not available: allow it in the system settings, or type the pairing by hand.';

	/// en: 'Type it by hand'
	String get typeByHand => 'Type it by hand';

	/// en: 'Scan again'
	String get scanAgain => 'Scan again';

	/// en: 'Server address'
	String get serverLabel => 'Server address';

	/// en: 'https://nudo.example'
	String get serverHint => 'https://nudo.example';

	/// en: 'Pairing code'
	String get codeLabel => 'Pairing code';

	/// en: 'ABCD-EFGH'
	String get codeHint => 'ABCD-EFGH';

	/// en: 'Pair'
	String get pair => 'Pair';

	/// en: 'Pairing…'
	String get pairing => 'Pairing…';

	/// en: 'This device was revoked from another one. Pair it again.'
	String get lostRevoked => 'This device was revoked from another one. Pair it again.';

	/// en: 'The server no longer knows this device. Pair it again.'
	String get lostUnknown => 'The server no longer knows this device. Pair it again.';

	/// en: 'The address must be a URL such as https://nudo.example.'
	String get invalidUrl => 'The address must be a URL such as https://nudo.example.';

	/// en: 'The address must start with https://.'
	String get insecureUrl => 'The address must start with https://.';

	/// en: 'Type the pairing code.'
	String get emptyCode => 'Type the pairing code.';

	/// en: 'This code is invalid, expired or already used: ask for another with `nudo device add`, or for a new invitation.'
	String get invalidCode => 'This code is invalid, expired or already used: ask for another with `nudo device add`, or for a new invitation.';
}

// Path: projects
class Translations$projects$en {
	Translations$projects$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Project options'
	String get menu => 'Project options';

	/// en: 'New list'
	String get newList => 'New list';

	/// en: 'Create'
	String get create => 'Create';

	/// en: 'That list has been deleted. Create it again to make a new one.'
	String get newListGone => 'That list has been deleted. Create it again to make a new one.';

	/// en: 'Rename'
	String get rename => 'Rename';

	/// en: 'Delete'
	String get delete => 'Delete';

	/// en: 'Rename project'
	String get renameTitle => 'Rename project';

	/// en: 'Name'
	String get name => 'Name';

	/// en: 'Save'
	String get save => 'Save';

	/// en: 'Cancel'
	String get cancel => 'Cancel';

	/// en: 'Delete {name}?'
	String deleteTitle({required Object name}) => 'Delete ${name}?';

	/// en: 'The project, {open} and {completed} will be deleted for good. This cannot be undone.'
	String deleteBody({required Object open, required Object completed}) => 'The project, ${open} and ${completed} will be deleted for good. This cannot be undone.';

	/// en: 'It is shared: everybody will lose it.'
	String get deleteShared => 'It is shared: everybody will lose it.';

	/// en: '(one) {{n} open task} (other) {{n} open tasks}'
	String openTasks({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} open task',
		other: '${n} open tasks',
	);

	/// en: '(one) {{n} completed task} (other) {{n} completed tasks}'
	String completedTasks({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} completed task',
		other: '${n} completed tasks',
	);

	/// en: 'Delete'
	String get deleteConfirm => 'Delete';
}

// Path: settings
class Translations$settings$en {
	Translations$settings$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Settings'
	String get title => 'Settings';

	/// en: 'Theme'
	String get theme => 'Theme';

	/// en: 'System'
	String get themeSystem => 'System';

	/// en: 'Light'
	String get themeLight => 'Light';

	/// en: 'Dark'
	String get themeDark => 'Dark';

	/// en: 'Language'
	String get language => 'Language';

	/// en: 'Automatic'
	String get languageSystem => 'Automatic';

	/// en: 'Density'
	String get density => 'Density';

	/// en: 'Comfortable'
	String get densityComfortable => 'Comfortable';

	/// en: 'Compact'
	String get densityCompact => 'Compact';

	/// en: 'Name in comments'
	String get commentName => 'Name in comments';

	/// en: 'Signs your comments and answers. Left empty, they use your account name.'
	String get commentNameHelp => 'Signs your comments and answers. Left empty, they use your account name.';

	/// en: 'Server'
	String get server => 'Server';

	/// en: 'Address'
	String get address => 'Address';

	/// en: 'This device'
	String get device => 'This device';

	/// en: 'Account'
	String get account => 'Account';

	/// en: 'App version'
	String get appVersion => 'App version';

	/// en: 'Server version'
	String get serverVersion => 'Server version';

	/// en: '{version} · API level {level}'
	String version({required Object version, required Object level}) => '${version} · API level ${level}';

	/// en: 'Checking…'
	String get checking => 'Checking…';

	/// en: 'Could not reach the server.'
	String get unreachable => 'Could not reach the server.';

	/// en: 'This server is too old for the app: update nudod.'
	String get serverTooOld => 'This server is too old for the app: update nudod.';

	/// en: 'Some features are missing until nudod is updated.'
	String get featuresMissing => 'Some features are missing until nudod is updated.';

	/// en: 'Servers'
	String get servers => 'Servers';

	/// en: 'Add a server'
	String get addServer => 'Add a server';

	/// en: 'Change server?'
	String get switchTitle => 'Change server?';

	/// en: 'Change'
	String get switchConfirm => 'Change';

	/// en: 'Unpair this device'
	String get unpair => 'Unpair this device';

	/// en: 'Unpair this device?'
	String get unpairTitle => 'Unpair this device?';

	/// en: 'The app will end the session of this device on the server and forget it.'
	String get unpairBody => 'The app will end the session of this device on the server and forget it.';

	/// en: 'What you have written and is not saved will be lost.'
	String get unpairDrafts => 'What you have written and is not saved will be lost.';

	/// en: 'Unpair'
	String get unpairConfirm => 'Unpair';

	/// en: 'Cancel'
	String get cancel => 'Cancel';

	/// en: 'Could not end the session'
	String get revokeFailed => 'Could not end the session';

	/// en: 'You can unpair only here. The device stays on the server until you revoke it with `nudo device rm`.'
	String get revokeFailedHint => 'You can unpair only here. The device stays on the server until you revoke it with `nudo device rm`.';

	/// en: 'The server did not say which device this is.'
	String get noCurrentDevice => 'The server did not say which device this is.';

	/// en: 'Unpair only here'
	String get unpairHere => 'Unpair only here';
}

// Path: stages
class Translations$stages$en {
	Translations$stages$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Stages'
	String get title => 'Stages';

	/// en: 'Add stage'
	String get add => 'Add stage';

	/// en: 'New stage'
	String get addTitle => 'New stage';

	/// en: 'Id'
	String get id => 'Id';

	/// en: 'Lowercase letters, digits and hyphens'
	String get idHelp => 'Lowercase letters, digits and hyphens';

	/// en: 'Invalid stage id: use lowercase letters, digits and hyphens (up to 32 characters)'
	String get invalidId => 'Invalid stage id: use lowercase letters, digits and hyphens (up to 32 characters)';

	/// en: 'The project already has a stage {id}'
	String idTaken({required Object id}) => 'The project already has a stage ${id}';

	/// en: 'Add'
	String get addConfirm => 'Add';

	/// en: 'Edit stage'
	String get editTitle => 'Edit stage';

	/// en: 'Name'
	String get name => 'Name';

	/// en: 'Color'
	String get color => 'Color';

	/// en: 'Save'
	String get save => 'Save';

	/// en: 'Cancel'
	String get cancel => 'Cancel';

	/// en: 'Delete'
	String get delete => 'Delete';

	/// en: 'Delete {name}?'
	String deleteTitle({required Object name}) => 'Delete ${name}?';

	/// en: 'It has {open}. Where do they go?'
	String deleteBody({required Object open}) => 'It has ${open}. Where do they go?';

	/// en: 'No stage'
	String get noStage => 'No stage';

	/// en: 'Use the template'
	String get template => 'Use the template';

	/// en: 'Use the template?'
	String get templateTitle => 'Use the template?';

	/// en: 'It replaces the stages of the project. The tasks of the stages that go are left with no stage.'
	String get templateBody => 'It replaces the stages of the project. The tasks of the stages that go are left with no stage.';

	/// en: 'Replace'
	String get templateConfirm => 'Replace';

	/// en: 'Drag to reorder'
	String get drag => 'Drag to reorder';

	/// en: 'The stages are being updated: try again'
	String get busy => 'The stages are being updated: try again';

	/// en: 'The stages had changed: nothing was saved'
	String get changed => 'The stages had changed: nothing was saved';
}

// Path: stats
class Translations$stats$en {
	Translations$stats$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Stats'
	String get title => 'Stats';

	/// en: 'Open'
	String get open => 'Open';

	/// en: 'This week'
	String get week => 'This week';

	/// en: 'This month'
	String get month => 'This month';

	/// en: 'Active days'
	String get activeDays => 'Active days';

	/// en: 'Streak'
	String get streak => 'Streak';

	/// en: '(one) {{n} overdue} (other) {{n} overdue}'
	String overdue({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} overdue',
		other: '${n} overdue',
	);

	/// en: 'The server has no stats; update nudod'
	String get unsupported => 'The server has no stats; update nudod';

	/// en: 'No tasks completed yet'
	String get empty => 'No tasks completed yet';

	/// en: '(one) {{n} task completed} (other) {{n} tasks completed}'
	String tasksCompleted({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} task completed',
		other: '${n} tasks completed',
	);

	/// en: '(one) {{n} day} (other) {{n} days}'
	String days({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} day',
		other: '${n} days',
	);

	/// en: '{date}: {tasks}'
	String day({required Object date, required Object tasks}) => '${date}: ${tasks}';

	/// en: 'Last 53 weeks: {tasks} on {days}'
	String yearSummary({required Object tasks, required Object days}) => 'Last 53 weeks: ${tasks} on ${days}';
}

// Path: tasks
class Translations$tasks$en {
	Translations$tasks$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Add a task'
	String get placeholder => 'Add a task';

	/// en: 'Restore text'
	String get restore => 'Restore text';

	/// en: 'Add'
	String get add => 'Add';

	/// en: 'Completed'
	String get completed => 'Completed';

	/// en: 'Reopened'
	String get reopened => 'Reopened';

	/// en: 'Undo'
	String get undo => 'Undo';

	/// en: 'Title'
	String get title => 'Title';

	/// en: 'Notes'
	String get notes => 'Notes';

	/// en: 'Add notes'
	String get notesPlaceholder => 'Add notes';

	/// en: 'Edit notes'
	String get editNotes => 'Edit notes';

	/// en: 'Done'
	String get doneEditing => 'Done';

	/// en: 'These notes changed elsewhere while you were editing. Which ones do you want to keep?'
	String get notesConflict => 'These notes changed elsewhere while you were editing. Which ones do you want to keep?';

	/// en: 'Save mine'
	String get notesKeepMine => 'Save mine';

	/// en: 'Use the server's'
	String get notesUseTheirs => 'Use the server\'s';

	/// en: 'On the server now'
	String get notesOnServer => 'On the server now';

	/// en: 'This task no longer exists'
	String get gone => 'This task no longer exists';

	/// en: 'Due'
	String get due => 'Due';

	/// en: 'Due date'
	String get dueSheet => 'Due date';

	/// en: 'No date'
	String get noDate => 'No date';

	/// en: 'Due {date}'
	String dueOn({required Object date}) => 'Due ${date}';

	/// en: 'Date removed'
	String get dateRemoved => 'Date removed';

	/// en: 'Due today'
	String get dueToday => 'Due today';

	/// en: 'Postpone one day'
	String get postpone => 'Postpone one day';

	/// en: 'Bring forward one day'
	String get bringForward => 'Bring forward one day';

	/// en: 'Next Monday'
	String get nextMonday => 'Next Monday';

	/// en: 'Pick a date'
	String get pickDate => 'Pick a date';

	/// en: 'Set a time'
	String get setTime => 'Set a time';

	/// en: 'Change time'
	String get changeTime => 'Change time';

	/// en: 'Remove time'
	String get removeTime => 'Remove time';

	/// en: 'Labels'
	String get labels => 'Labels';

	/// en: 'Edit labels'
	String get editLabels => 'Edit labels';

	/// en: 'Labels changed'
	String get labelsChanged => 'Labels changed';

	/// en: 'Search or create a label'
	String get labelSearch => 'Search or create a label';

	/// en: 'Create "{name}"'
	String createLabel({required Object name}) => 'Create "${name}"';

	/// en: 'Subtasks'
	String get subtasks => 'Subtasks';

	/// en: 'Add a subtask'
	String get addSubtask => 'Add a subtask';

	/// en: 'Move'
	String get move => 'Move';

	/// en: 'Search a task or project'
	String get moveSearch => 'Search a task or project';

	/// en: 'No parent task'
	String get noParent => 'No parent task';

	/// en: 'There is nowhere to move it to'
	String get nowhereToMove => 'There is nowhere to move it to';

	/// en: 'Moved to {project}'
	String movedToProject({required Object project}) => 'Moved to ${project}';

	/// en: 'Now a subtask of “{parent}”'
	String movedUnder({required Object parent}) => 'Now a subtask of “${parent}”';

	/// en: 'Now a top-level task'
	String get movedToTopLevel => 'Now a top-level task';

	/// en: 'Depends on'
	String get dependsOn => 'Depends on';

	/// en: 'Waiting for'
	String get waitingFor => 'Waiting for';

	/// en: 'Waiting'
	String get waitingMark => 'Waiting';

	/// en: 'Blocks'
	String get blocks => 'Blocks';

	/// en: 'Add dependency'
	String get addDependency => 'Add dependency';

	/// en: 'Remove dependency'
	String get removeDependency => 'Remove dependency';

	/// en: 'Dependency removed'
	String get dependencyRemoved => 'Dependency removed';

	/// en: 'Search by title or ID'
	String get dependencySearch => 'Search by title or ID';

	/// en: 'No open tasks to choose'
	String get noDependencyCandidates => 'No open tasks to choose';

	/// en: 'Delete'
	String get delete => 'Delete';

	/// en: 'Deleted'
	String get deleted => 'Deleted';

	/// en: '(one) {Deleted with {n} subtask} (other) {Deleted with {n} subtasks}'
	String deletedWithSubtasks({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: 'Deleted with ${n} subtask',
		other: 'Deleted with ${n} subtasks',
	);

	/// en: '(one) {{n} more open subtask below} (other) {{n} more open subtasks below}'
	String hiddenBelow({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} more open subtask below',
		other: '${n} more open subtasks below',
	);

	/// en: 'some overdue'
	String get hiddenOverdue => 'some overdue';

	/// en: 'some waiting for an answer'
	String get hiddenWaiting => 'some waiting for an answer';

	/// en: 'Comments'
	String get comments => 'Comments';

	/// en: 'Comment'
	String get comment => 'Comment';

	/// en: 'Reply'
	String get reply => 'Reply';

	/// en: 'Reply to {author}'
	String replyTo({required Object author}) => 'Reply to ${author}';

	/// en: 'replying to {author}'
	String replyingTo({required Object author}) => 'replying to ${author}';

	/// en: 'Write a comment'
	String get commentHint => 'Write a comment';

	/// en: 'Send'
	String get send => 'Send';

	/// en: 'Comment added'
	String get commentAdded => 'Comment added';

	/// en: 'Reply sent: no questions left, the task goes back to open'
	String get commentAddedOpen => 'Reply sent: no questions left, the task goes back to open';

	/// en: 'Comment added. The task is ready: hand it over to the agents again to send it back to open'
	String get commentAddedReady => 'Comment added. The task is ready: hand it over to the agents again to send it back to open';

	/// en: 'waiting for an answer'
	String get questionOpen => 'waiting for an answer';

	/// en: 'answered'
	String get questionAnswered => 'answered';

	/// en: 'withdrawn'
	String get questionWithdrawn => 'withdrawn';

	/// en: 'Edit comment'
	String get editComment => 'Edit comment';

	/// en: 'Edit'
	String get edit => 'Edit';

	/// en: 'Save'
	String get save => 'Save';

	/// en: 'Cancel'
	String get cancel => 'Cancel';

	/// en: 'Comment edited'
	String get commentEdited => 'Comment edited';

	/// en: 'Comment deleted'
	String get commentDeleted => 'Comment deleted';

	/// en: 'This comment changed elsewhere. Saving replaces it with your text'
	String get commentChanged => 'This comment changed elsewhere. Saving replaces it with your text';

	/// en: 'This comment was deleted elsewhere'
	String get commentGone => 'This comment was deleted elsewhere';

	/// en: 'This comment was deleted elsewhere. Your text is kept: close this and tap “Comment” to send it as a new one'
	String get commentGoneKeepsText => 'This comment was deleted elsewhere. Your text is kept: close this and tap “Comment” to send it as a new one';

	/// en: 'Delete this comment?'
	String get deleteCommentTitle => 'Delete this comment?';

	/// en: 'This can’t be undone.'
	String get deleteCommentBody => 'This can’t be undone.';

	/// en: 'It answers a question: the question will be open again and the task goes back to needs input.'
	String get deleteCommentReopens => 'It answers a question: the question will be open again and the task goes back to needs input.';

	/// en: 'It answers a question: the question will be open again.'
	String get deleteCommentReopensQuestion => 'It answers a question: the question will be open again.';

	/// en: 'This comment changed elsewhere after you asked to delete it.'
	String get deleteCommentChanged => 'This comment changed elsewhere after you asked to delete it.';

	/// en: 'This comment was already deleted.'
	String get deleteCommentGone => 'This comment was already deleted.';

	/// en: 'Close'
	String get close => 'Close';

	/// en: 'Has open questions'
	String get openQuestions => 'Has open questions';

	/// en: 'Hand over to the agents'
	String get handOver => 'Hand over to the agents';

	/// en: 'Take back from the agents'
	String get takeBack => 'Take back from the agents';

	late final Translations$tasks$stageNames$en stageNames = Translations$tasks$stageNames$en.internal(_root);
	late final Translations$tasks$handover$en handover = Translations$tasks$handover$en.internal(_root);

	/// en: 'Fold subtasks'
	String get foldSubtasks => 'Fold subtasks';

	/// en: 'Unfold subtasks'
	String get unfoldSubtasks => 'Unfold subtasks';

	/// en: 'ID {id}'
	String shortId({required Object id}) => 'ID ${id}';

	/// en: 'Copied'
	String get idCopied => 'Copied';

	/// en: 'Subtask of {title}'
	String subtaskOf({required Object title}) => 'Subtask of ${title}';

	/// en: 'Links'
	String get links => 'Links';

	/// en: 'Has links'
	String get linksMark => 'Has links';

	/// en: 'Issue #{id}'
	String issueLink({required Object id}) => 'Issue #${id}';

	/// en: 'PR #{id}'
	String pullRequestLink({required Object id}) => 'PR #${id}';

	late final Translations$tasks$linkState$en linkState = Translations$tasks$linkState$en.internal(_root);

	/// en: 'The place it was in no longer exists'
	String get formerPlaceGone => 'The place it was in no longer exists';

	late final Translations$tasks$selection$en selection = Translations$tasks$selection$en.internal(_root);
}

// Path: users
class Translations$users$en {
	Translations$users$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Invite to your server'
	String get invite => 'Invite to your server';

	/// en: 'Invite to your server'
	String get title => 'Invite to your server';

	/// en: 'They will have their own account on this server and will not see your projects.'
	String get intro => 'They will have their own account on this server and will not see your projects.';

	/// en: 'Name'
	String get nameLabel => 'Name';

	/// en: 'Ana'
	String get nameHint => 'Ana';

	/// en: 'Type a name.'
	String get emptyName => 'Type a name.';

	/// en: 'Create invitation'
	String get create => 'Create invitation';

	/// en: 'There is already someone called {name}.'
	String nameTaken({required Object name}) => 'There is already someone called ${name}.';

	/// en: '{name} can scan this code from the pairing screen of the nudo app.'
	String scanHint({required Object name}) => '${name} can scan this code from the pairing screen of the nudo app.';

	/// en: 'Or type this pairing code:'
	String get codeLabel => 'Or type this pairing code:';

	/// en: 'Valid until {when}.'
	String validUntil({required Object when}) => 'Valid until ${when}.';

	/// en: 'Once they have joined, you can share a project with them from its Members.'
	String get shareHint => 'Once they have joined, you can share a project with them from its Members.';

	/// en: 'Server: {server}'
	String serverLabel({required Object server}) => 'Server: ${server}';

	/// en: 'Another invitation'
	String get another => 'Another invitation';
}

// Path: views
class Translations$views$en {
	Translations$views$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Lists'
	String get lists => 'Lists';

	/// en: 'All'
	String get all => 'All';

	/// en: 'Upcoming'
	String get upcoming => 'Upcoming';

	/// en: 'Overdue'
	String get sectionOverdue => 'Overdue';

	/// en: 'Today'
	String get sectionToday => 'Today';

	/// en: 'Upcoming'
	String get sectionUpcoming => 'Upcoming';

	/// en: 'No date'
	String get sectionNoDate => 'No date';

	/// en: 'Completed today'
	String get sectionCompletedToday => 'Completed today';

	/// en: 'Completed yesterday'
	String get sectionCompletedYesterday => 'Completed yesterday';

	/// en: 'Nothing for today'
	String get emptyToday => 'Nothing for today';

	/// en: 'No tasks here'
	String get emptyProject => 'No tasks here';

	/// en: 'No tasks yet'
	String get emptyAll => 'No tasks yet';

	/// en: 'Nothing upcoming'
	String get emptyUpcoming => 'Nothing upcoming';

	/// en: 'Factory view'
	String get factory => 'Factory view';

	/// en: 'Nothing in the factory'
	String get emptyFactory => 'Nothing in the factory';

	/// en: 'Try again'
	String get retry => 'Try again';

	/// en: 'Offline: showing the last data'
	String get offline => 'Offline: showing the last data';

	/// en: 'Completed'
	String get completedTask => 'Completed';

	/// en: 'Not completed'
	String get openTask => 'Not completed';

	/// en: 'Completed'
	String get sectionCompletedOlder => 'Completed';

	/// en: 'View'
	String get options => 'View';

	/// en: 'Completed tasks'
	String get completedHeading => 'Completed tasks';

	/// en: 'Today'
	String get completedToday => 'Today';

	/// en: 'Today and yesterday'
	String get completedTodayAndYesterday => 'Today and yesterday';

	/// en: 'All'
	String get completedAll => 'All';

	/// en: 'None'
	String get completedNone => 'None';

	/// en: 'Load more ({n} left)'
	String loadMore({required Object n}) => 'Load more (${n} left)';

	/// en: 'Labels'
	String get labelsHeading => 'Labels';

	/// en: 'No labels'
	String get noLabels => 'No labels';

	/// en: 'No tasks with these labels'
	String get emptyLabels => 'No tasks with these labels';

	/// en: 'Stop filtering by {name}'
	String removeLabel({required Object name}) => 'Stop filtering by ${name}';

	late final Translations$views$search$en search = Translations$views$search$en.internal(_root);

	/// en: 'Show ids'
	String get showIds => 'Show ids';
}

// Path: errors.reason
class Translations$errors$reason$en {
	Translations$errors$reason$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'ID '{id}' is too short: use at least {min} characters'
	String idTooShort({required Object id, required Object min}) => 'ID \'${id}\' is too short: use at least ${min} characters';

	/// en: 'Invalid ID: '{id}''
	String invalidId({required Object id}) => 'Invalid ID: \'${id}\'';

	/// en: 'A task needs a title'
	String get titleEmpty => 'A task needs a title';

	/// en: 'A task title can have at most {max} characters (this one has {chars}); put the details in the notes'
	String titleTooLong({required Object max, required Object chars}) => 'A task title can have at most ${max} characters (this one has ${chars}); put the details in the notes';

	/// en: 'A subtask must be in the same project as its parent'
	String get parentInOtherProject => 'A subtask must be in the same project as its parent';

	/// en: 'Only one level of subtasks is supported'
	String get subtaskTooDeep => 'Only one level of subtasks is supported';

	/// en: 'A task cannot be its own parent'
	String get ownParent => 'A task cannot be its own parent';

	/// en: 'A task with subtasks cannot become a subtask'
	String get parentHasSubtasks => 'A task with subtasks cannot become a subtask';

	/// en: 'A task can't go under one of its own subtasks'
	String get underOwnSubtask => 'A task can\'t go under one of its own subtasks';

	/// en: 'A comment can't be empty'
	String get commentEmpty => 'A comment can\'t be empty';

	/// en: 'A label can't be added and removed at once'
	String get labelAddedAndRemoved => 'A label can\'t be added and removed at once';

	/// en: 'Unrecognized date: '{input}''
	String unrecognizedDate({required Object input}) => 'Unrecognized date: \'${input}\'';

	/// en: 'Unrecognized time: '{input}''
	String unrecognizedTime({required Object input}) => 'Unrecognized time: \'${input}\'';
}

// Path: tasks.stageNames
class Translations$tasks$stageNames$en {
	Translations$tasks$stageNames$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'open'
	String get open => 'open';

	/// en: 'planning'
	String get planning => 'planning';

	/// en: 'ready'
	String get ready => 'ready';

	/// en: 'in progress'
	String get inProgress => 'in progress';

	/// en: 'in review'
	String get onReview => 'in review';

	/// en: 'needs input'
	String get needsInput => 'needs input';

	/// en: 'unknown'
	String get unknown => 'unknown';
}

// Path: tasks.handover
class Translations$tasks$handover$en {
	Translations$tasks$handover$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Handed to agents (open)'
	String get open => 'Handed to agents (open)';

	/// en: 'Handed to agents (open); its issue {issue} is still open on the forge'
	String openWithIssue({required Object issue}) => 'Handed to agents (open); its issue ${issue} is still open on the forge';

	/// en: 'Taken back from agents'
	String get takenBack => 'Taken back from agents';

	/// en: 'Back in needs-input: it has open questions'
	String get needsInput => 'Back in needs-input: it has open questions';

	/// en: 'A completed task can't be opened for agents'
	String get completed => 'A completed task can\'t be opened for agents';

	/// en: 'Its stage is “{stage}”: only a task with no stage, one in needs-input, an open one or a ready one can be toggled'
	String inStage({required Object stage}) => 'Its stage is “${stage}”: only a task with no stage, one in needs-input, an open one or a ready one can be toggled';
}

// Path: tasks.linkState
class Translations$tasks$linkState$en {
	Translations$tasks$linkState$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'open'
	String get open => 'open';

	/// en: 'closed'
	String get closed => 'closed';

	/// en: 'merged'
	String get merged => 'merged';

	/// en: 'deleted'
	String get deleted => 'deleted';
}

// Path: tasks.selection
class Translations$tasks$selection$en {
	Translations$tasks$selection$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Move'
	String get move => 'Move';

	/// en: '(one) {{n} task moved} (other) {{n} tasks moved}'
	String moved({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} task moved',
		other: '${n} tasks moved',
	);

	/// en: 'There is nowhere to move them'
	String get nowhereToMove => 'There is nowhere to move them';

	/// en: 'Labels belong to a project: select tasks of only one'
	String get labelsOfOneProject => 'Labels belong to a project: select tasks of only one';

	/// en: 'on some of them'
	String get onSome => 'on some of them';

	/// en: 'Undone, except: {reason}'
	String undoneExcept({required Object reason}) => 'Undone, except: ${reason}';

	/// en: 'Select'
	String get select => 'Select';

	/// en: 'Stop selecting'
	String get close => 'Stop selecting';

	/// en: '(one) {{n} selected} (other) {{n} selected}'
	String count({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} selected',
		other: '${n} selected',
	);

	/// en: '(one) {{n} task deleted} (other) {{n} tasks deleted}'
	String deleted({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} task deleted',
		other: '${n} tasks deleted',
	);

	/// en: '{done} of {total}: {reason}'
	String partial({required Object done, required Object total, required Object reason}) => '${done} of ${total}: ${reason}';

	/// en: '{done} of {total} undone: {reason}'
	String undonePartly({required Object done, required Object total, required Object reason}) => '${done} of ${total} undone: ${reason}';

	/// en: '(one) {{n} handed to agents (open)} (other) {{n} handed to agents (open)}'
	String opened({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} handed to agents (open)',
		other: '${n} handed to agents (open)',
	);

	/// en: '(one) {{n} back in needs-input: it has open questions} (other) {{n} back in needs-input: they have open questions}'
	String held({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} back in needs-input: it has open questions',
		other: '${n} back in needs-input: they have open questions',
	);

	/// en: '(one) {{n} taken back from agents} (other) {{n} taken back from agents}'
	String cleared({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} taken back from agents',
		other: '${n} taken back from agents',
	);

	/// en: '(one) {{n} left as it was} (other) {{n} left as they were}'
	String skipped({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n,
		one: '${n} left as it was',
		other: '${n} left as they were',
	);
}

// Path: views.search
class Translations$views$search$en {
	Translations$views$search$en.internal(this._root);

	final Translations _root; // ignore: unused_field

	// Translations

	/// en: 'Search'
	String get action => 'Search';

	/// en: 'Search tasks and projects'
	String get hint => 'Search tasks and projects';

	/// en: 'Search tasks in this project'
	String get hintProject => 'Search tasks in this project';

	/// en: 'Clear'
	String get clear => 'Clear';

	/// en: 'No matches'
	String get noMatches => 'No matches';

	/// en: 'Completed'
	String get completed => 'Completed';
}

/// The flat map containing all translations for locale <en>.
/// Only for edge cases! For simple maps, use the map function of this library.
///
/// The Dart AOT compiler has issues with very large switch statements,
/// so the map is split into smaller functions (512 entries each).
extension on Translations {
	dynamic _flatMapFunction(String path) {
		return switch (path) {
			'common.today' => 'Today',
			'common.tomorrow' => 'Tomorrow',
			'common.yesterday' => 'Yesterday',
			'common.inbox' => 'Inbox',
			'common.chooseColor' => 'Choose a color',
			'common.hexColor' => 'Hex code',
			'common.hexColorHelp' => 'Six hexadecimal digits',
			'common.useColor' => 'Use',
			'errors.generic' => 'Something went wrong',
			'errors.unreachable' => 'Can\'t reach the server: check the address and your connection',
			'errors.timeout' => 'The server did not answer in time',
			'errors.serverTooOld' => ({required Object have, required Object need}) => 'This server is too old for the app (it speaks API level ${have}, the app needs ${need}): update nudod',
			'errors.badResponse' => 'The server answered something the app doesn\'t understand: check the address',
			'errors.tooManyAttemptsWait' => ({required Object minutes}) => 'Too many failed attempts from this address: try again in ${minutes} min',
			'errors.tooManyAttempts' => 'Too many failed attempts from this address: wait a few minutes and try again',
			'errors.unauthorized' => 'This device has no valid session: the token is missing or unknown',
			'errors.sessionRevoked' => 'This device\'s session was revoked: pair it again',
			'errors.invalidCode' => 'This pairing code is not valid: it may be wrong, expired or already used',
			'errors.authDisabled' => 'This server requires no session, so it has no devices to pair or list',
			'errors.payloadTooLarge' => 'The request is too large for the server (the limit is 1 MiB)',
			'errors.requestTimeout' => 'The request took too long to reach the server and nothing changed',
			'errors.notesChanged' => 'The notes changed elsewhere while you were editing. What you wrote is kept in the task',
			'errors.stageInUse' => ({required Object stage, required Object tasks}) => 'Stage ${stage} still has tasks (${tasks})',
			'errors.dependencyCycle' => 'It cannot depend on that task: it would be a cycle',
			'errors.noProject' => ({required Object path}) => '\'${path}\' is not inside a git repo or an initialized project',
			'errors.notFound' => ({required Object what}) => 'Not found: ${what}',
			'errors.notFoundTask' => ({required Object reference}) => 'Task not found: ${reference}',
			'errors.notFoundProject' => ({required Object reference}) => 'Project not found: ${reference}',
			'errors.notFoundComment' => ({required Object reference}) => 'Comment not found: ${reference}',
			'errors.notFoundLink' => ({required Object reference}) => 'Link not found: ${reference}',
			'errors.notFoundDevice' => ({required Object reference}) => 'Device not found: ${reference}',
			'errors.notFoundLabel' => ({required Object reference}) => 'Label not found: \'${reference}\'',
			'errors.notFoundProjectPath' => ({required Object reference}) => 'Project path not found: \'${reference}\'',
			'errors.notFoundDependency' => ({required Object reference}) => 'Dependency not found: ${reference}',
			'errors.notFoundUser' => ({required Object reference}) => 'User not found: ${reference}',
			'errors.ambiguous' => ({required Object prefix}) => 'The prefix \'${prefix}\' matches more than one task',
			'errors.ambiguousComment' => ({required Object prefix}) => 'The prefix \'${prefix}\' matches more than one comment',
			'errors.ambiguousLink' => ({required Object prefix}) => 'The prefix \'${prefix}\' matches more than one link',
			'errors.ambiguousDevice' => ({required Object prefix}) => 'The prefix \'${prefix}\' matches more than one device',
			'errors.controlCharacterTitle' => ({required Object char}) => 'A task title can\'t contain control characters (found ${char})',
			'errors.controlCharacterNotes' => ({required Object char}) => 'Task notes can\'t contain control characters other than line breaks and tabs (found ${char})',
			'errors.controlCharacterProjectName' => ({required Object char}) => 'A project name can\'t contain control characters (found ${char})',
			'errors.controlCharacterLabel' => ({required Object char}) => 'A label name can\'t contain control characters (found ${char})',
			'errors.controlCharacterComment' => ({required Object char}) => 'A comment can\'t contain control characters other than line breaks and tabs (found ${char})',
			'errors.controlCharacterAuthor' => ({required Object char}) => 'A comment author can\'t contain control characters (found ${char})',
			'errors.controlCharacterDeviceName' => ({required Object char}) => 'A device name can\'t contain control characters (found ${char})',
			'errors.controlCharacterStageName' => ({required Object char}) => 'A stage name can\'t contain control characters (found ${char})',
			'errors.controlCharacterUserName' => ({required Object char}) => 'A user name can\'t contain control characters (found ${char})',
			'errors.reason.idTooShort' => ({required Object id, required Object min}) => 'ID \'${id}\' is too short: use at least ${min} characters',
			'errors.reason.invalidId' => ({required Object id}) => 'Invalid ID: \'${id}\'',
			'errors.reason.titleEmpty' => 'A task needs a title',
			'errors.reason.titleTooLong' => ({required Object max, required Object chars}) => 'A task title can have at most ${max} characters (this one has ${chars}); put the details in the notes',
			'errors.reason.parentInOtherProject' => 'A subtask must be in the same project as its parent',
			'errors.reason.subtaskTooDeep' => 'Only one level of subtasks is supported',
			'errors.reason.ownParent' => 'A task cannot be its own parent',
			'errors.reason.parentHasSubtasks' => 'A task with subtasks cannot become a subtask',
			'errors.reason.underOwnSubtask' => 'A task can\'t go under one of its own subtasks',
			'errors.reason.commentEmpty' => 'A comment can\'t be empty',
			'errors.reason.labelAddedAndRemoved' => 'A label can\'t be added and removed at once',
			'errors.reason.unrecognizedDate' => ({required Object input}) => 'Unrecognized date: \'${input}\'',
			'errors.reason.unrecognizedTime' => ({required Object input}) => 'Unrecognized time: \'${input}\'',
			'errors.forbidden' => 'You are not allowed to do this',
			'errors.openQuestions' => 'The task has open questions: answer or withdraw them first',
			'labels.title' => 'Labels',
			'labels.empty' => 'This project has no labels yet',
			'labels.editTitle' => 'Edit label',
			'labels.name' => 'Name',
			'labels.color' => 'Color',
			'labels.save' => 'Save',
			'labels.cancel' => 'Cancel',
			'labels.delete' => 'Delete',
			'labels.deleteTitle' => ({required Object name}) => 'Delete ${name}?',
			'labels.deleteBody' => ({required Object open}) => 'It has ${open}. It will be taken off every task that has it, completed ones too. This cannot be undone.',
			'labels.nameTaken' => ({required Object name}) => 'This project already has a label called ${name}',
			'members.title' => 'Members',
			'members.action' => 'Members',
			'members.owner' => 'Owner',
			'members.you' => 'you',
			'members.add' => 'Add a member',
			'members.addTitle' => 'Share with…',
			'members.nobody' => 'There is nobody else on this server to share with.',
			'members.invite' => 'Invite to your server',
			'members.remove' => ({required Object name}) => 'Remove ${name}',
			'members.removeTitle' => ({required Object name}) => 'Remove ${name}?',
			'members.removeBody' => ({required Object name}) => '${name} will lose access to this project.',
			'members.removeConfirm' => 'Remove',
			'members.leave' => 'Leave project',
			'members.leaveTitle' => 'Leave this project?',
			'members.leaveBody' => 'You will lose access to it until its owner adds you again.',
			'members.leaveConfirm' => 'Leave',
			'members.cancel' => 'Cancel',
			'members.keyTaken' => ({required Object name, required Object key}) => '${name} already has a project with the key ${key}.',
			'members.invited' => 'Invited',
			'members.takeBackTitle' => ({required Object name}) => 'Take back the invitation to ${name}?',
			'members.takeBackBody' => ({required Object name}) => '${name} has not accepted yet.',
			'members.takeBackConfirm' => 'Take back',
			'members.invitationFrom' => ({required Object name}) => '${name} wants to share it with you',
			'members.joinTitle' => ({required Object project}) => 'Join ${project}?',
			'members.joinBody' => ({required Object name}) => '${name} wants to share this project with you. Your repos with these keys will use it:',
			'members.joinBodyNoKeys' => ({required Object name}) => '${name} wants to share this project with you.',
			'members.accept' => 'Accept',
			'members.decline' => 'Decline',
			'members.joinKeyTaken' => 'You already have a project with one of these keys.',
			'news.title' => 'What\'s new',
			'pairing.title' => 'Pair this device',
			'pairing.saved' => 'Or go back to a server you have paired:',
			'pairing.intro' => 'Create a pairing code on your computer with `nudo device add`, or use the invitation you were given.',
			'pairing.tabScan' => 'Scan',
			'pairing.tabManual' => 'By hand',
			'pairing.scanHint' => 'Point the camera at the QR code that `nudo device add` or your invitation shows.',
			'pairing.notNudoQr' => 'That QR code is not a nudo pairing code.',
			'pairing.cameraUnavailable' => 'The camera is not available: allow it in the system settings, or type the pairing by hand.',
			'pairing.typeByHand' => 'Type it by hand',
			'pairing.scanAgain' => 'Scan again',
			'pairing.serverLabel' => 'Server address',
			'pairing.serverHint' => 'https://nudo.example',
			'pairing.codeLabel' => 'Pairing code',
			'pairing.codeHint' => 'ABCD-EFGH',
			'pairing.pair' => 'Pair',
			'pairing.pairing' => 'Pairing…',
			'pairing.lostRevoked' => 'This device was revoked from another one. Pair it again.',
			'pairing.lostUnknown' => 'The server no longer knows this device. Pair it again.',
			'pairing.invalidUrl' => 'The address must be a URL such as https://nudo.example.',
			'pairing.insecureUrl' => 'The address must start with https://.',
			'pairing.emptyCode' => 'Type the pairing code.',
			'pairing.invalidCode' => 'This code is invalid, expired or already used: ask for another with `nudo device add`, or for a new invitation.',
			'projects.menu' => 'Project options',
			'projects.newList' => 'New list',
			'projects.create' => 'Create',
			'projects.newListGone' => 'That list has been deleted. Create it again to make a new one.',
			'projects.rename' => 'Rename',
			'projects.delete' => 'Delete',
			'projects.renameTitle' => 'Rename project',
			'projects.name' => 'Name',
			'projects.save' => 'Save',
			'projects.cancel' => 'Cancel',
			'projects.deleteTitle' => ({required Object name}) => 'Delete ${name}?',
			'projects.deleteBody' => ({required Object open, required Object completed}) => 'The project, ${open} and ${completed} will be deleted for good. This cannot be undone.',
			'projects.deleteShared' => 'It is shared: everybody will lose it.',
			'projects.openTasks' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} open task', other: '${n} open tasks', ), 
			'projects.completedTasks' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} completed task', other: '${n} completed tasks', ), 
			'projects.deleteConfirm' => 'Delete',
			'settings.title' => 'Settings',
			'settings.theme' => 'Theme',
			'settings.themeSystem' => 'System',
			'settings.themeLight' => 'Light',
			'settings.themeDark' => 'Dark',
			'settings.language' => 'Language',
			'settings.languageSystem' => 'Automatic',
			'settings.density' => 'Density',
			'settings.densityComfortable' => 'Comfortable',
			'settings.densityCompact' => 'Compact',
			'settings.commentName' => 'Name in comments',
			'settings.commentNameHelp' => 'Signs your comments and answers. Left empty, they use your account name.',
			'settings.server' => 'Server',
			'settings.address' => 'Address',
			'settings.device' => 'This device',
			'settings.account' => 'Account',
			'settings.appVersion' => 'App version',
			'settings.serverVersion' => 'Server version',
			'settings.version' => ({required Object version, required Object level}) => '${version} · API level ${level}',
			'settings.checking' => 'Checking…',
			'settings.unreachable' => 'Could not reach the server.',
			'settings.serverTooOld' => 'This server is too old for the app: update nudod.',
			'settings.featuresMissing' => 'Some features are missing until nudod is updated.',
			'settings.servers' => 'Servers',
			'settings.addServer' => 'Add a server',
			'settings.switchTitle' => 'Change server?',
			'settings.switchConfirm' => 'Change',
			'settings.unpair' => 'Unpair this device',
			'settings.unpairTitle' => 'Unpair this device?',
			'settings.unpairBody' => 'The app will end the session of this device on the server and forget it.',
			'settings.unpairDrafts' => 'What you have written and is not saved will be lost.',
			'settings.unpairConfirm' => 'Unpair',
			'settings.cancel' => 'Cancel',
			'settings.revokeFailed' => 'Could not end the session',
			'settings.revokeFailedHint' => 'You can unpair only here. The device stays on the server until you revoke it with `nudo device rm`.',
			'settings.noCurrentDevice' => 'The server did not say which device this is.',
			'settings.unpairHere' => 'Unpair only here',
			'stages.title' => 'Stages',
			'stages.add' => 'Add stage',
			'stages.addTitle' => 'New stage',
			'stages.id' => 'Id',
			'stages.idHelp' => 'Lowercase letters, digits and hyphens',
			'stages.invalidId' => 'Invalid stage id: use lowercase letters, digits and hyphens (up to 32 characters)',
			'stages.idTaken' => ({required Object id}) => 'The project already has a stage ${id}',
			'stages.addConfirm' => 'Add',
			'stages.editTitle' => 'Edit stage',
			'stages.name' => 'Name',
			'stages.color' => 'Color',
			'stages.save' => 'Save',
			'stages.cancel' => 'Cancel',
			'stages.delete' => 'Delete',
			'stages.deleteTitle' => ({required Object name}) => 'Delete ${name}?',
			'stages.deleteBody' => ({required Object open}) => 'It has ${open}. Where do they go?',
			'stages.noStage' => 'No stage',
			'stages.template' => 'Use the template',
			'stages.templateTitle' => 'Use the template?',
			'stages.templateBody' => 'It replaces the stages of the project. The tasks of the stages that go are left with no stage.',
			'stages.templateConfirm' => 'Replace',
			'stages.drag' => 'Drag to reorder',
			'stages.busy' => 'The stages are being updated: try again',
			'stages.changed' => 'The stages had changed: nothing was saved',
			'stats.title' => 'Stats',
			'stats.open' => 'Open',
			'stats.week' => 'This week',
			'stats.month' => 'This month',
			'stats.activeDays' => 'Active days',
			'stats.streak' => 'Streak',
			'stats.overdue' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} overdue', other: '${n} overdue', ), 
			'stats.unsupported' => 'The server has no stats; update nudod',
			'stats.empty' => 'No tasks completed yet',
			'stats.tasksCompleted' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} task completed', other: '${n} tasks completed', ), 
			'stats.days' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} day', other: '${n} days', ), 
			'stats.day' => ({required Object date, required Object tasks}) => '${date}: ${tasks}',
			'stats.yearSummary' => ({required Object tasks, required Object days}) => 'Last 53 weeks: ${tasks} on ${days}',
			'tasks.placeholder' => 'Add a task',
			'tasks.restore' => 'Restore text',
			'tasks.add' => 'Add',
			'tasks.completed' => 'Completed',
			'tasks.reopened' => 'Reopened',
			'tasks.undo' => 'Undo',
			'tasks.title' => 'Title',
			'tasks.notes' => 'Notes',
			'tasks.notesPlaceholder' => 'Add notes',
			'tasks.editNotes' => 'Edit notes',
			'tasks.doneEditing' => 'Done',
			'tasks.notesConflict' => 'These notes changed elsewhere while you were editing. Which ones do you want to keep?',
			'tasks.notesKeepMine' => 'Save mine',
			'tasks.notesUseTheirs' => 'Use the server\'s',
			'tasks.notesOnServer' => 'On the server now',
			'tasks.gone' => 'This task no longer exists',
			'tasks.due' => 'Due',
			'tasks.dueSheet' => 'Due date',
			'tasks.noDate' => 'No date',
			'tasks.dueOn' => ({required Object date}) => 'Due ${date}',
			'tasks.dateRemoved' => 'Date removed',
			'tasks.dueToday' => 'Due today',
			'tasks.postpone' => 'Postpone one day',
			'tasks.bringForward' => 'Bring forward one day',
			'tasks.nextMonday' => 'Next Monday',
			'tasks.pickDate' => 'Pick a date',
			'tasks.setTime' => 'Set a time',
			'tasks.changeTime' => 'Change time',
			'tasks.removeTime' => 'Remove time',
			'tasks.labels' => 'Labels',
			'tasks.editLabels' => 'Edit labels',
			'tasks.labelsChanged' => 'Labels changed',
			'tasks.labelSearch' => 'Search or create a label',
			'tasks.createLabel' => ({required Object name}) => 'Create "${name}"',
			'tasks.subtasks' => 'Subtasks',
			'tasks.addSubtask' => 'Add a subtask',
			'tasks.move' => 'Move',
			'tasks.moveSearch' => 'Search a task or project',
			'tasks.noParent' => 'No parent task',
			'tasks.nowhereToMove' => 'There is nowhere to move it to',
			'tasks.movedToProject' => ({required Object project}) => 'Moved to ${project}',
			'tasks.movedUnder' => ({required Object parent}) => 'Now a subtask of “${parent}”',
			'tasks.movedToTopLevel' => 'Now a top-level task',
			'tasks.dependsOn' => 'Depends on',
			'tasks.waitingFor' => 'Waiting for',
			'tasks.waitingMark' => 'Waiting',
			'tasks.blocks' => 'Blocks',
			'tasks.addDependency' => 'Add dependency',
			'tasks.removeDependency' => 'Remove dependency',
			'tasks.dependencyRemoved' => 'Dependency removed',
			'tasks.dependencySearch' => 'Search by title or ID',
			'tasks.noDependencyCandidates' => 'No open tasks to choose',
			'tasks.delete' => 'Delete',
			'tasks.deleted' => 'Deleted',
			'tasks.deletedWithSubtasks' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: 'Deleted with ${n} subtask', other: 'Deleted with ${n} subtasks', ), 
			'tasks.hiddenBelow' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} more open subtask below', other: '${n} more open subtasks below', ), 
			'tasks.hiddenOverdue' => 'some overdue',
			'tasks.hiddenWaiting' => 'some waiting for an answer',
			'tasks.comments' => 'Comments',
			'tasks.comment' => 'Comment',
			'tasks.reply' => 'Reply',
			'tasks.replyTo' => ({required Object author}) => 'Reply to ${author}',
			'tasks.replyingTo' => ({required Object author}) => 'replying to ${author}',
			'tasks.commentHint' => 'Write a comment',
			'tasks.send' => 'Send',
			'tasks.commentAdded' => 'Comment added',
			'tasks.commentAddedOpen' => 'Reply sent: no questions left, the task goes back to open',
			'tasks.commentAddedReady' => 'Comment added. The task is ready: hand it over to the agents again to send it back to open',
			'tasks.questionOpen' => 'waiting for an answer',
			'tasks.questionAnswered' => 'answered',
			'tasks.questionWithdrawn' => 'withdrawn',
			'tasks.editComment' => 'Edit comment',
			'tasks.edit' => 'Edit',
			'tasks.save' => 'Save',
			'tasks.cancel' => 'Cancel',
			'tasks.commentEdited' => 'Comment edited',
			'tasks.commentDeleted' => 'Comment deleted',
			'tasks.commentChanged' => 'This comment changed elsewhere. Saving replaces it with your text',
			'tasks.commentGone' => 'This comment was deleted elsewhere',
			'tasks.commentGoneKeepsText' => 'This comment was deleted elsewhere. Your text is kept: close this and tap “Comment” to send it as a new one',
			'tasks.deleteCommentTitle' => 'Delete this comment?',
			'tasks.deleteCommentBody' => 'This can’t be undone.',
			'tasks.deleteCommentReopens' => 'It answers a question: the question will be open again and the task goes back to needs input.',
			'tasks.deleteCommentReopensQuestion' => 'It answers a question: the question will be open again.',
			'tasks.deleteCommentChanged' => 'This comment changed elsewhere after you asked to delete it.',
			'tasks.deleteCommentGone' => 'This comment was already deleted.',
			'tasks.close' => 'Close',
			'tasks.openQuestions' => 'Has open questions',
			'tasks.handOver' => 'Hand over to the agents',
			'tasks.takeBack' => 'Take back from the agents',
			'tasks.stageNames.open' => 'open',
			'tasks.stageNames.planning' => 'planning',
			'tasks.stageNames.ready' => 'ready',
			'tasks.stageNames.inProgress' => 'in progress',
			'tasks.stageNames.onReview' => 'in review',
			'tasks.stageNames.needsInput' => 'needs input',
			'tasks.stageNames.unknown' => 'unknown',
			'tasks.handover.open' => 'Handed to agents (open)',
			'tasks.handover.openWithIssue' => ({required Object issue}) => 'Handed to agents (open); its issue ${issue} is still open on the forge',
			'tasks.handover.takenBack' => 'Taken back from agents',
			'tasks.handover.needsInput' => 'Back in needs-input: it has open questions',
			'tasks.handover.completed' => 'A completed task can\'t be opened for agents',
			'tasks.handover.inStage' => ({required Object stage}) => 'Its stage is “${stage}”: only a task with no stage, one in needs-input, an open one or a ready one can be toggled',
			'tasks.foldSubtasks' => 'Fold subtasks',
			'tasks.unfoldSubtasks' => 'Unfold subtasks',
			'tasks.shortId' => ({required Object id}) => 'ID ${id}',
			'tasks.idCopied' => 'Copied',
			'tasks.subtaskOf' => ({required Object title}) => 'Subtask of ${title}',
			'tasks.links' => 'Links',
			'tasks.linksMark' => 'Has links',
			'tasks.issueLink' => ({required Object id}) => 'Issue #${id}',
			'tasks.pullRequestLink' => ({required Object id}) => 'PR #${id}',
			'tasks.linkState.open' => 'open',
			'tasks.linkState.closed' => 'closed',
			'tasks.linkState.merged' => 'merged',
			'tasks.linkState.deleted' => 'deleted',
			'tasks.formerPlaceGone' => 'The place it was in no longer exists',
			'tasks.selection.move' => 'Move',
			'tasks.selection.moved' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} task moved', other: '${n} tasks moved', ), 
			'tasks.selection.nowhereToMove' => 'There is nowhere to move them',
			'tasks.selection.labelsOfOneProject' => 'Labels belong to a project: select tasks of only one',
			'tasks.selection.onSome' => 'on some of them',
			'tasks.selection.undoneExcept' => ({required Object reason}) => 'Undone, except: ${reason}',
			'tasks.selection.select' => 'Select',
			'tasks.selection.close' => 'Stop selecting',
			'tasks.selection.count' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} selected', other: '${n} selected', ), 
			'tasks.selection.deleted' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} task deleted', other: '${n} tasks deleted', ), 
			'tasks.selection.partial' => ({required Object done, required Object total, required Object reason}) => '${done} of ${total}: ${reason}',
			'tasks.selection.undonePartly' => ({required Object done, required Object total, required Object reason}) => '${done} of ${total} undone: ${reason}',
			'tasks.selection.opened' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} handed to agents (open)', other: '${n} handed to agents (open)', ), 
			'tasks.selection.held' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} back in needs-input: it has open questions', other: '${n} back in needs-input: they have open questions', ), 
			'tasks.selection.cleared' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} taken back from agents', other: '${n} taken back from agents', ), 
			'tasks.selection.skipped' => ({required num n}) => (_root.$meta.cardinalResolver ?? PluralResolvers.cardinal('en'))(n, one: '${n} left as it was', other: '${n} left as they were', ), 
			'users.invite' => 'Invite to your server',
			'users.title' => 'Invite to your server',
			'users.intro' => 'They will have their own account on this server and will not see your projects.',
			'users.nameLabel' => 'Name',
			'users.nameHint' => 'Ana',
			'users.emptyName' => 'Type a name.',
			'users.create' => 'Create invitation',
			'users.nameTaken' => ({required Object name}) => 'There is already someone called ${name}.',
			'users.scanHint' => ({required Object name}) => '${name} can scan this code from the pairing screen of the nudo app.',
			'users.codeLabel' => 'Or type this pairing code:',
			'users.validUntil' => ({required Object when}) => 'Valid until ${when}.',
			'users.shareHint' => 'Once they have joined, you can share a project with them from its Members.',
			'users.serverLabel' => ({required Object server}) => 'Server: ${server}',
			'users.another' => 'Another invitation',
			'views.lists' => 'Lists',
			'views.all' => 'All',
			'views.upcoming' => 'Upcoming',
			'views.sectionOverdue' => 'Overdue',
			'views.sectionToday' => 'Today',
			'views.sectionUpcoming' => 'Upcoming',
			'views.sectionNoDate' => 'No date',
			'views.sectionCompletedToday' => 'Completed today',
			'views.sectionCompletedYesterday' => 'Completed yesterday',
			'views.emptyToday' => 'Nothing for today',
			'views.emptyProject' => 'No tasks here',
			'views.emptyAll' => 'No tasks yet',
			'views.emptyUpcoming' => 'Nothing upcoming',
			'views.factory' => 'Factory view',
			'views.emptyFactory' => 'Nothing in the factory',
			'views.retry' => 'Try again',
			'views.offline' => 'Offline: showing the last data',
			'views.completedTask' => 'Completed',
			'views.openTask' => 'Not completed',
			'views.sectionCompletedOlder' => 'Completed',
			'views.options' => 'View',
			'views.completedHeading' => 'Completed tasks',
			'views.completedToday' => 'Today',
			'views.completedTodayAndYesterday' => 'Today and yesterday',
			'views.completedAll' => 'All',
			'views.completedNone' => 'None',
			'views.loadMore' => ({required Object n}) => 'Load more (${n} left)',
			'views.labelsHeading' => 'Labels',
			'views.noLabels' => 'No labels',
			'views.emptyLabels' => 'No tasks with these labels',
			'views.removeLabel' => ({required Object name}) => 'Stop filtering by ${name}',
			'views.search.action' => 'Search',
			'views.search.hint' => 'Search tasks and projects',
			'views.search.hintProject' => 'Search tasks in this project',
			'views.search.clear' => 'Clear',
			'views.search.noMatches' => 'No matches',
			'views.search.completed' => 'Completed',
			'views.showIds' => 'Show ids',
			_ => null,
		};
	}
}
