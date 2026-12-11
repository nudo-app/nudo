//! Whether Terminal.app draws its windows with a Nerd Font, to pick the default of
//! `tui.icons` (ADR 0109).
//!
//! Terminal.app keeps, per profile, its font as an archived `NSFont` in its preferences.
//! The default is read from the profile in `Default Window Settings` and the one in
//! `Startup Window Settings`; icons are on by default only if both use a Nerd Font. Anything
//! that cannot be read or understood leaves the icons on.

use std::ffi::OsString;
use std::io::Cursor;

use plist::Value;

/// Terminal.app's own default profile, used when the preferences name none.
const FALLBACK_PROFILE: &str = "Basic";

/// The default of `tui.icons` when nothing sets it, decided from `env` and, only inside
/// Terminal.app, from the fonts of its profiles (`fonts`, called at most once).
pub fn icons_by_default(
    env: impl Fn(&str) -> Option<OsString>,
    fonts: impl FnOnce() -> Option<Vec<Option<String>>>,
) -> bool {
    if env("TERM_PROGRAM").as_deref() != Some("Apple_Terminal".as_ref()) {
        return true;
    }
    match fonts() {
        None => true,
        Some(fonts) => fonts
            .iter()
            .all(|font| font.as_deref().is_some_and(is_nerd_font)),
    }
}

/// The detection the CLI and the TUI use, cached for the run so that a hot reload of the
/// settings does not read the preferences again.
pub fn icons_by_default_cached() -> bool {
    static CACHE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CACHE.get_or_init(|| {
        icons_by_default(
            |name| std::env::var_os(name),
            || read_prefs().as_ref().and_then(profile_fonts),
        )
    })
}

/// Whether a PostScript font name is a Nerd Font: it says `nerd`, or a piece of it ends
/// in `NF`, `NFM` or `NFP` (`HackNFM-Regular`, `MesloLGSNF-Regular`).
pub(crate) fn is_nerd_font(name: &str) -> bool {
    name.to_ascii_lowercase().contains("nerd")
        || name
            .split(['-', ' '])
            .any(|piece| ["NF", "NFM", "NFP"].iter().any(|s| piece.ends_with(s)))
}

/// The PostScript name inside an archived `NSFont` (an `NSKeyedArchiver` property list).
pub(crate) fn font_name(archive: &[u8]) -> Option<String> {
    let archive = Value::from_reader(Cursor::new(archive)).ok()?;
    let archive = archive.as_dictionary()?;
    let objects = archive.get("$objects")?.as_array()?;
    let object =
        |uid: &Value| -> Option<&Value> { objects.get(usize::try_from(uid.as_uid()?.get()).ok()?) };
    let root = object(archive.get("$top")?.as_dictionary()?.get("root")?)?;
    let name = object(root.as_dictionary()?.get("NSName")?)?;
    Some(name.as_string()?.to_string())
}

/// The font of each distinct profile Terminal.app opens with: the default one, then the
/// startup one if it is another. A profile that does not exist or has no font is `None`
/// inside (Terminal.app draws it with SF Mono); `None` outside means the preferences are
/// not in a format this understands.
pub(crate) fn profile_fonts(prefs: &Value) -> Option<Vec<Option<String>>> {
    let prefs = prefs.as_dictionary()?;
    let profile = |key: &str| -> Option<Option<&str>> {
        match prefs.get(key) {
            None => Some(None),
            Some(name) => Some(Some(name.as_string()?)),
        }
    };
    let default = profile("Default Window Settings")?.unwrap_or(FALLBACK_PROFILE);
    let mut names = vec![default];
    if let Some(startup) = profile("Startup Window Settings")?
        && startup != default
    {
        names.push(startup);
    }
    let profiles = prefs.get("Window Settings").and_then(Value::as_dictionary);
    names
        .into_iter()
        .map(|name| {
            let font = profiles
                .and_then(|profiles| profiles.get(name))
                .and_then(Value::as_dictionary)
                .and_then(|profile| profile.get("Font"));
            match font {
                None => Some(None),
                Some(font) => Some(Some(font_name(font.as_data()?)?)),
            }
        })
        .collect()
}

/// Terminal.app's preferences, as `defaults` exports them (about 8 ms, no permissions).
#[cfg(target_os = "macos")]
fn read_prefs() -> Option<Value> {
    use std::process::Command;
    let output = Command::new("/usr/bin/defaults")
        .args(["export", "com.apple.Terminal", "-"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Value::from_reader(Cursor::new(output.stdout)).ok()
}

#[cfg(not(target_os = "macos"))]
fn read_prefs() -> Option<Value> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use plist::{Dictionary, Uid};
    use std::cell::Cell;

    const BASIC: &[u8] = include_bytes!("terminal_font_basic.nsfont");

    fn archive(name: &str) -> Vec<u8> {
        let mut font = Dictionary::new();
        font.insert("NSName".into(), Value::Uid(Uid::new(2)));
        let mut top = Dictionary::new();
        top.insert("root".into(), Value::Uid(Uid::new(1)));
        let mut root = Dictionary::new();
        root.insert("$top".into(), Value::Dictionary(top));
        root.insert(
            "$objects".into(),
            Value::Array(vec![
                Value::String("$null".into()),
                Value::Dictionary(font),
                Value::String(name.into()),
            ]),
        );
        let mut out = Vec::new();
        Value::Dictionary(root).to_writer_binary(&mut out).unwrap();
        out
    }

    fn prefs(
        default: Option<&str>,
        startup: Option<&str>,
        fonts: &[(&str, Option<&str>)],
    ) -> Value {
        let mut profiles = Dictionary::new();
        for (name, font) in fonts {
            let mut profile = Dictionary::new();
            if let Some(font) = font {
                profile.insert("Font".into(), Value::Data(archive(font)));
            }
            profiles.insert((*name).into(), Value::Dictionary(profile));
        }
        let mut root = Dictionary::new();
        root.insert("Window Settings".into(), Value::Dictionary(profiles));
        if let Some(default) = default {
            root.insert("Default Window Settings".into(), default.into());
        }
        if let Some(startup) = startup {
            root.insert("Startup Window Settings".into(), startup.into());
        }
        Value::Dictionary(root)
    }

    #[allow(clippy::unnecessary_wraps)]
    fn some(name: &str) -> Option<String> {
        Some(name.to_string())
    }

    #[test]
    fn nerd_fonts_are_told_by_their_postscript_name() {
        for yes in [
            "HackNFM-Regular",
            "JetBrainsMonoNFP-Regular",
            "MesloLGSNF-Regular",
            "HackNerdFontCompleteM-Regular",
            "Hack Nerd Font",
        ] {
            assert!(is_nerd_font(yes), "{yes}");
        }
        for no in [
            "SFMonoTerminal-Regular",
            "Menlo-Regular",
            "Monaco",
            "Courier",
            "AndaleMono",
            "Inconsolata-nf",
        ] {
            assert!(!is_nerd_font(no), "{no}");
        }
    }

    #[test]
    fn the_font_of_the_basic_profile_decodes() {
        assert_eq!(font_name(BASIC), some("SFMonoTerminal-Regular"));
        assert_eq!(
            font_name(&archive("HackNFM-Regular")),
            some("HackNFM-Regular")
        );
    }

    #[test]
    fn a_broken_archive_has_no_font_name() {
        assert_eq!(font_name(b""), None);
        assert_eq!(font_name(b"not a plist"), None);
        assert_eq!(font_name(&BASIC[..BASIC.len() / 2]), None);
        let mut not_an_archive = Vec::new();
        Value::Array(vec![])
            .to_writer_binary(&mut not_an_archive)
            .unwrap();
        assert_eq!(font_name(&not_an_archive), None);
    }

    #[test]
    fn the_default_and_startup_profiles_are_read_in_that_order() {
        let p = prefs(
            Some("Pro"),
            Some("Basic"),
            &[
                ("Pro", Some("HackNFM-Regular")),
                ("Basic", Some("Menlo-Regular")),
            ],
        );
        assert_eq!(
            profile_fonts(&p),
            Some(vec![some("HackNFM-Regular"), some("Menlo-Regular")])
        );
    }

    #[test]
    fn one_profile_is_read_once() {
        let fonts = [("Pro", Some("HackNFM-Regular"))];
        let same = prefs(Some("Pro"), Some("Pro"), &fonts);
        assert_eq!(profile_fonts(&same), Some(vec![some("HackNFM-Regular")]));
        let no_startup = prefs(Some("Pro"), None, &fonts);
        assert_eq!(
            profile_fonts(&no_startup),
            Some(vec![some("HackNFM-Regular")])
        );
    }

    #[test]
    fn without_a_default_profile_basic_is_the_one() {
        let p = prefs(None, None, &[("Basic", Some("Menlo-Regular"))]);
        assert_eq!(profile_fonts(&p), Some(vec![some("Menlo-Regular")]));
    }

    #[test]
    fn a_missing_profile_or_font_counts_as_no_font() {
        let p = prefs(Some("Gone"), Some("Bare"), &[("Bare", None)]);
        assert_eq!(profile_fonts(&p), Some(vec![None, None]));
    }

    #[test]
    fn preferences_in_an_odd_format_are_not_understood() {
        assert_eq!(profile_fonts(&Value::Array(vec![])), None);
        let mut root = Dictionary::new();
        root.insert("Default Window Settings".into(), Value::Integer(1.into()));
        assert_eq!(profile_fonts(&Value::Dictionary(root)), None);
        for font in [Value::Data(b"junk".to_vec()), Value::String("text".into())] {
            let mut profile = Dictionary::new();
            profile.insert("Font".into(), font);
            let mut profiles = Dictionary::new();
            profiles.insert("Basic".into(), Value::Dictionary(profile));
            let mut root = Dictionary::new();
            root.insert("Window Settings".into(), Value::Dictionary(profiles));
            assert_eq!(profile_fonts(&Value::Dictionary(root)), None);
        }
    }

    fn terminal_app(name: &str) -> Option<OsString> {
        (name == "TERM_PROGRAM").then(|| "Apple_Terminal".into())
    }

    #[test]
    fn outside_terminal_app_the_fonts_are_not_read() {
        let called = Cell::new(false);
        let fonts = || {
            called.set(true);
            Some(vec![None])
        };
        assert!(icons_by_default(|_| Some("tmux".into()), fonts));
        assert!(icons_by_default(
            |_| None,
            || {
                called.set(true);
                None
            }
        ));
        assert!(!called.get());
    }

    #[test]
    fn terminal_app_keeps_icons_only_if_every_profile_is_a_nerd_font() {
        let icons = |fonts: Option<Vec<Option<String>>>| icons_by_default(terminal_app, || fonts);
        assert!(icons(None));
        assert!(icons(Some(vec![some("HackNFM-Regular")])));
        assert!(icons(Some(vec![
            some("HackNFM-Regular"),
            some("MesloLGSNF-Regular")
        ])));
        assert!(!icons(Some(vec![some("SFMonoTerminal-Regular")])));
        assert!(!icons(Some(vec![
            some("HackNFM-Regular"),
            some("SFMonoTerminal-Regular")
        ])));
        assert!(!icons(Some(vec![some("HackNFM-Regular"), None])));
    }

    #[test]
    fn the_cached_detection_answers_the_same_twice() {
        assert_eq!(icons_by_default_cached(), icons_by_default_cached());
    }
}
