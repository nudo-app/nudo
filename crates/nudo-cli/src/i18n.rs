//! Translation of nudo's user-visible text, with Fluent.
//!
//! Text lives in `i18n/<lang>/nudo.ftl`, embedded in the binary; English is the
//! fallback. Use [`fl!`] from any module: `fl!("id")` or `fl!("id", name = value)`.
//! `fl!` checks ids and arguments against the English catalog at compile time. To add
//! a message, add it to `i18n/en/nudo.ftl` and call `fl!`.
//!
//! The language is resolved once at startup by [`init`]; until then (and in unit
//! tests, which never call it) the loader speaks English. `--json` is never translated:
//! `main` does not call [`init`] when it is set, so every message stays in English.

use std::borrow::Cow;
use std::sync::LazyLock;

use i18n_embed::fluent::{FluentLanguageLoader, fluent_language_loader};
use i18n_embed::{LanguageLoader, select};
use nudo_core::model::{Project, ProjectKind, StageDef, StageId};
use rust_embed::RustEmbed;
use unic_langid::LanguageIdentifier;

#[derive(RustEmbed)]
#[folder = "i18n"]
struct Localizations;

pub static LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let loader = fluent_language_loader!();
    loader
        .load_fallback_language(&Localizations)
        .expect("the embedded English catalog loads");
    // Isolation marks are invisible characters that do not belong in a terminal.
    loader.set_use_isolating(false);
    loader
});

/// Looks up a message of the catalog: `fl!("id")` or `fl!("id", name = value)`.
macro_rules! fl {
    ($id:literal) => {
        ::i18n_embed_fl::fl!(*$crate::i18n::LOADER, $id)
    };
    ($id:literal, $($args:tt)*) => {
        ::i18n_embed_fl::fl!(*$crate::i18n::LOADER, $id, $($args)*)
    };
}

/// The name to show for a project, in the CLI and in the TUI. The inbox is stored as
/// `Inbox` whatever the language, so it is the only one translated. Control characters
/// that an old name may still have are escaped ([`nudo_core::text::escape_line`]). For
/// display only: lookups, sorting and `--json` keep the stored name.
pub fn project_name(project: &Project) -> Cow<'_, str> {
    if project.kind == ProjectKind::Inbox {
        Cow::Owned(fl!("inbox-name"))
    } else {
        nudo_core::text::escape_line(&project.name)
    }
}

/// The name to show for a stage, in the CLI and in the TUI. For display only: `--json` and
/// the command line use [`StageId::as_str`].
pub fn stage_name(stage: StageId) -> String {
    match stage {
        StageId::OPEN => fl!("stage-open"),
        StageId::NEEDS_INPUT => fl!("stage-needs-input"),
        StageId::PLANNING => fl!("stage-planning"),
        StageId::READY => fl!("stage-ready"),
        StageId::IN_PROGRESS => fl!("stage-in-progress"),
        StageId::ON_REVIEW => fl!("stage-on-review"),
        StageId::UNKNOWN => fl!("stage-unknown"),
        other => other.to_string(),
    }
}

/// The name to show for a stage of a project: the name the project gave it, also for the
/// mandatory ones; else, for the stages this build knows, [`stage_name`]'s text; else its
/// id. `def` is the stage's definition in the project, if the project has it.
pub fn stage_label(stage: StageId, def: Option<&StageDef>) -> String {
    match def.and_then(|def| def.name.as_deref()) {
        Some(name) => name.to_owned(),
        None => stage_name(stage),
    }
}

/// Whether `wanted`, typed by the user, names the inbox in this language or in English.
pub fn is_inbox_name(wanted: &str) -> bool {
    let wanted = wanted.to_lowercase();
    wanted == "inbox" || wanted == fl!("inbox-name").to_lowercase()
}

/// What goes with a project in a deletion question: `its 12 tasks (3 open, 9 completed)`.
pub fn project_tasks(open: u64, completed: u64) -> String {
    let total = open + completed;
    fl!(
        "tui-project-tasks",
        total = total,
        parts = count_parts(open, completed)
    )
}

/// The counts that are not zero: `3 open, 9 completed`.
pub fn count_parts(open: u64, completed: u64) -> String {
    let mut parts = Vec::new();
    if open > 0 {
        parts.push(fl!("tui-count-open", count = open));
    }
    if completed > 0 {
        parts.push(fl!("tui-count-completed", count = completed));
    }
    parts.join(", ")
}

/// The catalogs bundled in `i18n/`, each as its tag and its name in its own language, in the
/// order the settings tab offers them. The names are proper names that the language picker
/// shows whatever the language in use (a reader who cannot read the current one must still
/// find theirs), so they are never translated: the one exception to the `fl!` rule.
pub const LANGUAGES: [(&str, &str); 8] = [
    ("de", "Deutsch"),
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("ja", "日本語"),
    ("pt-BR", "Português (Brasil)"),
    ("ru", "Русский"),
    ("zh-Hans", "简体中文"),
];

/// Selects the language from `NUDO_LANG`, the `lang` setting and the locale
/// variables. Never fails: a language that is not bundled means English.
pub fn init(config_lang: Option<&str>) {
    let env = |name| std::env::var(name).ok();
    let lang = resolve(
        env("NUDO_LANG").as_deref(),
        config_lang,
        env("LC_ALL").as_deref(),
        env("LC_MESSAGES").as_deref(),
        env("LANG").as_deref(),
    );
    // Selecting a language with no catalog keeps the fallback.
    let _ = select(&*LOADER, &Localizations, &[lang]);
    // Selecting a language builds its bundles again, with isolation marks back on.
    LOADER.set_use_isolating(false);
}

fn english() -> LanguageIdentifier {
    "en".parse().expect("valid language")
}

/// The language to use, highest priority first: `NUDO_LANG`, the config `lang`,
/// `LC_ALL`, `LC_MESSAGES`, `LANG`, English. Unset and empty values are skipped;
/// `C` and `POSIX` mean English and stop the search, as in POSIX.
pub fn resolve(
    nudo_lang: Option<&str>,
    config_lang: Option<&str>,
    lc_all: Option<&str>,
    lc_messages: Option<&str>,
    lang: Option<&str>,
) -> LanguageIdentifier {
    [nudo_lang, config_lang, lc_all, lc_messages, lang]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|raw| !raw.is_empty())
        .and_then(normalize)
        .unwrap_or_else(english)
}

/// Turns a locale value (`es_ES.UTF-8`, `pt_BR`, `zh_CN`, `C`) into a language tag.
/// `None` for English-by-convention (`C`, `POSIX`) and for values that are not a locale.
pub fn normalize(raw: &str) -> Option<LanguageIdentifier> {
    let base = raw.split(['.', '@']).next().unwrap_or_default();
    let tag = base.replace('_', "-");
    if matches!(tag.as_str(), "" | "C" | "POSIX") {
        return None;
    }
    let tag = match tag.to_ascii_lowercase().as_str() {
        "zh-cn" | "zh-sg" => "zh-Hans".to_string(),
        "zh-tw" | "zh-hk" => "zh-Hant".to_string(),
        _ => tag,
    };
    let mut lang: LanguageIdentifier = tag.parse().ok()?;
    // A region only matters where it changes the language: `es_ES` is just `es`, and
    // `zh-Hans-CN` is `zh-Hans` (the script already says it).
    let keeps_region =
        lang.language.as_str() == "pt" && lang.region.is_some_and(|r| r.as_str() == "BR");
    if !keeps_region {
        lang.region = None;
    }
    Some(lang)
}

#[cfg(test)]
mod context_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stage_is_called_by_its_projects_name_then_the_translated_one_then_its_id() {
        let mut def = StageDef::TEMPLATE[1].clone();
        assert_eq!(stage_label(def.id, Some(&def)), "ready");
        assert_eq!(stage_label(def.id, None), "ready");
        def.name = Some("Good to go".into());
        assert_eq!(stage_label(def.id, Some(&def)), "Good to go");
        // A mandatory stage takes a name too.
        let mut open = StageDef::MANDATORY[0].clone();
        open.name = Some("Backlog".into());
        assert_eq!(stage_label(open.id, Some(&open)), "Backlog");
        for (id, text) in [
            (StageId::OPEN, "open"),
            (StageId::NEEDS_INPUT, "needs input"),
            (StageId::IN_PROGRESS, "in progress"),
            (StageId::ON_REVIEW, "in review"),
            (StageId::UNKNOWN, "unknown"),
        ] {
            assert_eq!(stage_label(id, None), text);
        }
        let custom = StageId::parse("qa-pass").unwrap();
        assert_eq!(stage_label(custom, None), "qa-pass");
        let named = StageDef {
            name: None,
            ..StageDef::TEMPLATE[0].clone()
        };
        assert_eq!(stage_label(custom, Some(&named)), "qa-pass");
    }

    #[test]
    fn every_listed_language_has_a_catalog_and_every_catalog_is_listed() {
        for (tag, _) in LANGUAGES {
            assert!(
                Localizations::get(&format!("{tag}/nudo.ftl")).is_some(),
                "{tag} has no catalog"
            );
            assert_eq!(normalize(tag).unwrap().to_string(), tag);
        }
        let catalogs: std::collections::BTreeSet<_> = Localizations::iter()
            .filter_map(|path| path.split_once('/').map(|(dir, _)| dir.to_owned()))
            .collect();
        let listed: std::collections::BTreeSet<_> =
            LANGUAGES.iter().map(|(tag, _)| (*tag).to_owned()).collect();
        assert_eq!(catalogs, listed);
    }

    fn norm(raw: &str) -> Option<String> {
        normalize(raw).map(|l| l.to_string())
    }

    #[test]
    fn normalizes_locales() {
        assert_eq!(norm("es_ES.UTF-8").as_deref(), Some("es"));
        assert_eq!(norm("pt_BR").as_deref(), Some("pt-BR"));
        assert_eq!(norm("zh_CN").as_deref(), Some("zh-Hans"));
        assert_eq!(norm("zh_TW.UTF-8").as_deref(), Some("zh-Hant"));
        assert_eq!(norm("ja_JP.UTF-8").as_deref(), Some("ja"));
        assert_eq!(norm("ja_JP").as_deref(), Some("ja"));
        assert_eq!(norm("en_US.UTF-8@euro").as_deref(), Some("en"));
        assert_eq!(norm("ru").as_deref(), Some("ru"));
        assert_eq!(norm("C"), None);
        assert_eq!(norm("POSIX"), None);
        assert_eq!(norm("C.UTF-8"), None);
        assert_eq!(norm(""), None);
        assert_eq!(norm("not a locale!"), None);
    }

    fn pick(values: [Option<&str>; 5]) -> String {
        resolve(values[0], values[1], values[2], values[3], values[4]).to_string()
    }

    #[test]
    fn resolves_in_priority_order() {
        let all = [
            Some("de"),
            Some("fr"),
            Some("it"),
            Some("nl"),
            Some("es_ES.UTF-8"),
        ];
        assert_eq!(pick(all), "de");
        assert_eq!(pick([None, all[1], all[2], all[3], all[4]]), "fr");
        assert_eq!(pick([None, None, all[2], all[3], all[4]]), "it");
        assert_eq!(pick([None, None, None, all[3], all[4]]), "nl");
        assert_eq!(pick([None, None, None, None, all[4]]), "es");
        assert_eq!(pick([None; 5]), "en");
    }

    #[test]
    fn empty_values_fall_through_and_c_stops_the_search() {
        assert_eq!(pick([Some(""), None, Some(""), None, Some("es")]), "es");
        assert_eq!(pick([None, None, Some("C"), None, Some("es_ES")]), "en");
        assert_eq!(pick([None, Some("es"), Some("C"), None, None]), "es");
    }

    #[test]
    fn an_unsupported_language_selects_english() {
        let loader = fluent_language_loader!();
        loader.load_fallback_language(&Localizations).unwrap();
        let xx: LanguageIdentifier = "xx".parse().unwrap();
        select(&loader, &Localizations, &[xx]).unwrap();
        assert_eq!(loader.current_language().to_string(), "en");
    }

    use std::collections::{BTreeMap, BTreeSet};

    use fluent_syntax::ast::{
        CallArguments, Entry, Expression, InlineExpression, Pattern, PatternElement,
    };

    fn collect_inline(expr: &InlineExpression<&str>, vars: &mut BTreeSet<String>) {
        match expr {
            InlineExpression::VariableReference { id } => {
                vars.insert(id.name.to_string());
            }
            InlineExpression::FunctionReference { arguments, .. } => collect_args(arguments, vars),
            InlineExpression::TermReference {
                arguments: Some(arguments),
                ..
            } => collect_args(arguments, vars),
            InlineExpression::Placeable { expression } => collect_expression(expression, vars),
            _ => {}
        }
    }

    fn collect_args(arguments: &CallArguments<&str>, vars: &mut BTreeSet<String>) {
        for arg in &arguments.positional {
            collect_inline(arg, vars);
        }
        for arg in &arguments.named {
            collect_inline(&arg.value, vars);
        }
    }

    fn collect_expression(expr: &Expression<&str>, vars: &mut BTreeSet<String>) {
        match expr {
            Expression::Inline(inline) => collect_inline(inline, vars),
            Expression::Select { selector, variants } => {
                collect_inline(selector, vars);
                for variant in variants {
                    collect_pattern(&variant.value, vars);
                }
            }
        }
    }

    fn collect_pattern(pattern: &Pattern<&str>, vars: &mut BTreeSet<String>) {
        for element in &pattern.elements {
            if let PatternElement::Placeable { expression } = element {
                collect_expression(expression, vars);
            }
        }
    }

    /// The messages and terms of a catalog with the `$variables` each one uses, keyed by
    /// id (attributes as `id.attribute`, terms as `-id`).
    fn catalog(path: &std::path::Path) -> BTreeMap<String, BTreeSet<String>> {
        let source = std::fs::read_to_string(path).unwrap();
        let resource = fluent_syntax::parser::parse(source.as_str())
            .unwrap_or_else(|(_, errors)| panic!("{} does not parse: {errors:?}", path.display()));
        let mut entries = BTreeMap::new();
        for entry in &resource.body {
            let (id, value, attributes) = match entry {
                Entry::Message(m) => (m.id.name.to_string(), m.value.as_ref(), &m.attributes),
                Entry::Term(t) => (format!("-{}", t.id.name), Some(&t.value), &t.attributes),
                Entry::Junk { content } => panic!("{}: junk: {content}", path.display()),
                _ => continue,
            };
            let mut vars = BTreeSet::new();
            if let Some(value) = value {
                collect_pattern(value, &mut vars);
            }
            for attribute in attributes {
                collect_pattern(&attribute.value, &mut vars);
            }
            assert!(
                entries.insert(id.clone(), vars).is_none(),
                "{}: duplicate id {id}",
                path.display()
            );
        }
        entries
    }

    /// Every language folder has the ids of English and the same `$variables` in each.
    /// Folders are found by themselves: a new language needs no change here.
    #[test]
    fn every_language_matches_the_english_ids_and_variables() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n");
        let english = catalog(&root.join("en/nudo.ftl"));
        let mut checked = 0;
        let mut problems = Vec::new();
        for dir in std::fs::read_dir(&root).unwrap() {
            let dir = dir.unwrap().path();
            if !dir.is_dir() || dir.file_name().is_some_and(|n| n == "en") {
                continue;
            }
            let lang = dir.file_name().unwrap().to_string_lossy().into_owned();
            let other = catalog(&dir.join("nudo.ftl"));
            checked += 1;
            for (id, vars) in &english {
                match other.get(id) {
                    None => problems.push(format!("{lang}: missing {id}")),
                    Some(got) if got != vars => {
                        problems.push(format!("{lang}: {id} uses {got:?}, English uses {vars:?}"));
                    }
                    Some(_) => {}
                }
            }
            for id in other.keys().filter(|id| !english.contains_key(*id)) {
                problems.push(format!("{lang}: extra {id}"));
            }
        }
        assert!(checked > 0, "no language besides English was found");
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// The stage names are shown translated: only English keeps the ids' own words.
    #[test]
    fn every_catalog_but_english_translates_the_stage_names() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n");
        let mut checked = 0;
        for dir in std::fs::read_dir(&root).unwrap() {
            let dir = dir.unwrap().path();
            if !dir.is_dir() || dir.file_name().is_some_and(|n| n == "en") {
                continue;
            }
            let source = std::fs::read_to_string(dir.join("nudo.ftl")).unwrap();
            let line = source
                .lines()
                .find(|line| line.starts_with("stage-open = "))
                .unwrap_or_else(|| panic!("{}: no stage-open", dir.display()));
            assert_ne!(line, "stage-open = open", "{}", dir.display());
            checked += 1;
        }
        assert!(checked > 0, "no language besides English was found");
    }

    #[test]
    fn spanish_translates_with_plurals() {
        let loader = fluent_language_loader!();
        loader.load_fallback_language(&Localizations).unwrap();
        loader.set_use_isolating(false);
        let es: LanguageIdentifier = "es".parse().unwrap();
        select(&loader, &Localizations, &[es]).unwrap();
        loader.set_use_isolating(false);
        assert_eq!(loader.current_language().to_string(), "es");
        assert_eq!(loader.get("cli-no-tasks"), "Sin tareas.");
        let days = |n: i32| loader.get_args("tui-in-days", [("count", n)].into());
        assert_eq!(days(1), "en 1 día");
        assert_eq!(days(3), "en 3 días");
    }

    /// A loader on `lang`, which must have its own catalog.
    fn speaking(lang: &str) -> FluentLanguageLoader {
        let loader = fluent_language_loader!();
        loader.load_fallback_language(&Localizations).unwrap();
        let wanted: LanguageIdentifier = lang.parse().unwrap();
        select(&loader, &Localizations, &[wanted]).unwrap();
        loader.set_use_isolating(false);
        assert_eq!(loader.current_language().to_string(), lang);
        loader
    }

    fn days(loader: &FluentLanguageLoader, id: &str, count: i32) -> String {
        loader.get_args(id, [("count", count)].into())
    }

    #[test]
    fn russian_uses_one_few_and_many() {
        let ru = speaking("ru");
        for (count, want) in [
            (0, "через 0 дней"),
            (1, "через 1 день"),
            (2, "через 2 дня"),
            (5, "через 5 дней"),
            (11, "через 11 дней"),
            (21, "через 21 день"),
            (22, "через 22 дня"),
        ] {
            assert_eq!(days(&ru, "tui-in-days", count), want);
        }
        assert_eq!(days(&ru, "tui-days-ago", 2), "2 дня назад");
        assert_eq!(days(&ru, "tui-days-ago", 5), "5 дней назад");
        let tasks =
            |total: i32| ru.get_args("tui-project-tasks", [("total", total), ("parts", 0)].into());
        assert!(tasks(1).starts_with("его 1 задачу"), "{}", tasks(1));
        assert!(tasks(3).starts_with("его 3 задачи"), "{}", tasks(3));
        assert!(tasks(5).starts_with("его 5 задач "), "{}", tasks(5));
        assert!(tasks(21).starts_with("его 21 задачу"), "{}", tasks(21));
    }

    #[test]
    fn french_counts_zero_as_one() {
        let fr = speaking("fr");
        assert_eq!(days(&fr, "tui-in-days", 0), "dans 0 jour");
        assert_eq!(days(&fr, "tui-in-days", 1), "dans 1 jour");
        assert_eq!(days(&fr, "tui-in-days", 2), "dans 2 jours");
        assert_eq!(days(&fr, "tui-days-ago", 2), "il y a 2 jours");
    }

    #[test]
    fn portuguese_german_and_chinese_plurals() {
        let pt = speaking("pt-BR");
        assert_eq!(days(&pt, "tui-in-days", 0), "em 0 dia");
        assert_eq!(days(&pt, "tui-in-days", 1), "em 1 dia");
        assert_eq!(days(&pt, "tui-in-days", 2), "em 2 dias");
        let de = speaking("de");
        assert_eq!(days(&de, "tui-in-days", 1), "in 1 Tag");
        assert_eq!(days(&de, "tui-in-days", 2), "in 2 Tagen");
        assert_eq!(days(&de, "tui-days-ago", 1), "vor 1 Tag");
        assert_eq!(days(&de, "tui-days-ago", 3), "vor 3 Tagen");
        let zh = speaking("zh-Hans");
        assert_eq!(days(&zh, "tui-in-days", 1), "1 天后");
        assert_eq!(days(&zh, "tui-in-days", 5), "5 天后");
        let ja = speaking("ja");
        assert_eq!(days(&ja, "tui-in-days", 1), "1 日後");
        assert_eq!(days(&ja, "tui-days-ago", 5), "5 日前");
    }

    /// The new languages get their own catalog from the locale values of a shell.
    #[test]
    fn locales_select_the_bundled_languages() {
        for (locale, want) in [
            ("zh_CN", "zh-Hans"),
            ("zh_CN.UTF-8", "zh-Hans"),
            ("zh-Hans-CN", "zh-Hans"),
            ("pt_BR", "pt-BR"),
            ("pt_BR.UTF-8", "pt-BR"),
            ("de_DE.UTF-8", "de"),
            ("de_AT", "de"),
            ("fr_FR@euro", "fr"),
            ("fr_CA.UTF-8", "fr"),
            ("ru_RU.UTF-8", "ru"),
            ("ja_JP.UTF-8", "ja"),
            ("ja_JP", "ja"),
            // Plain Portuguese matches the only Portuguese catalog.
            ("pt_PT", "pt-BR"),
            ("es_ES.UTF-8", "es"),
        ] {
            let lang = resolve(None, None, Some(locale), None, None);
            let loader = fluent_language_loader!();
            loader.load_fallback_language(&Localizations).unwrap();
            select(&loader, &Localizations, &[lang]).unwrap();
            assert_eq!(loader.current_language().to_string(), want, "{locale}");
        }
        // Traditional Chinese and languages without a catalog: English.
        for locale in ["zh_TW", "zh_HK.UTF-8", "it_IT", "ko_KR.UTF-8"] {
            let lang = resolve(None, None, Some(locale), None, None);
            let loader = fluent_language_loader!();
            loader.load_fallback_language(&Localizations).unwrap();
            select(&loader, &Localizations, &[lang]).unwrap();
            assert_eq!(loader.current_language().to_string(), "en", "{locale}");
        }
    }

    #[test]
    fn the_catalog_is_in_english() {
        assert_eq!(fl!("cli-no-tasks"), "No tasks.");
        assert_eq!(
            fl!("tui-empty-list"),
            "Nothing here. Press a to add a task."
        );
        assert_eq!(fl!("tui-empty-search"), "No tasks match the search.");
    }
}
