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

use std::sync::LazyLock;

use i18n_embed::fluent::{FluentLanguageLoader, fluent_language_loader};
use i18n_embed::{LanguageLoader, select};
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
    // A region only matters where it changes the language: `es_ES` is just `es`.
    let keeps_region = lang.script.is_some()
        || (lang.language.as_str() == "pt" && lang.region.is_some_and(|r| r.as_str() == "BR"));
    if !keeps_region {
        lang.region = None;
    }
    Some(lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn norm(raw: &str) -> Option<String> {
        normalize(raw).map(|l| l.to_string())
    }

    #[test]
    fn normalizes_locales() {
        assert_eq!(norm("es_ES.UTF-8").as_deref(), Some("es"));
        assert_eq!(norm("pt_BR").as_deref(), Some("pt-BR"));
        assert_eq!(norm("zh_CN").as_deref(), Some("zh-Hans"));
        assert_eq!(norm("zh_TW.UTF-8").as_deref(), Some("zh-Hant"));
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
