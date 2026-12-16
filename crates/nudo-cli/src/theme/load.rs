//! Loading a theme: finding its file among the user's themes and the embedded ones, following
//! its `extends` chain, merging it and checking it resolves for both modes (ADR 0045).
//! The one place that walks the chain, for the TUI and for `nudo theme check`.

use std::fmt;
use std::path::{Path, PathBuf};

use nudo_core::color::text_color;
use nudo_core::model::Rgb;

use super::file::ThemeFile;
use super::{Styles, embedded, parse, resolve};

/// Where a theme to load comes from.
#[derive(Clone, Copy, Debug)]
pub enum Source<'a> {
    /// A name: `<themes folder>/<name>.toml`, else the embedded theme of that name.
    Name(&'a str),
    /// A file, wherever it is. Its `extends` parents are looked up by name as usual.
    File(&'a Path),
}

/// A theme that could not be loaded: the file (or embedded theme) at fault and why, already
/// in the user's language.
#[derive(Debug)]
pub struct LoadError {
    path: String,
    reason: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.reason)
    }
}

impl std::error::Error for LoadError {}

/// A theme, merged with everything it extends and resolved for both modes.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    dark: Styles,
    light: Styles,
    background: Option<Canvas>,
}

/// The background a theme was drawn on and the colour of its text on it (`[background]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Canvas {
    pub color: Rgb,
    pub text: Rgb,
}

impl Canvas {
    /// Whether the background is a light one: the text drawn on it is black.
    pub fn is_light(self) -> bool {
        text_color(self.color) == Rgb::BLACK
    }
}

impl Loaded {
    /// The styles for a light or a dark terminal.
    pub fn styles(&self, light: bool) -> &Styles {
        if light { &self.light } else { &self.dark }
    }

    /// The background the theme brings, for both modes: `None` when it has no `[background]`
    /// with a `color`. Without a `text`, black or white by contrast.
    pub fn background(&self) -> Option<Canvas> {
        self.background
    }
}

/// The folder user themes live in.
pub fn user_dir() -> Option<PathBuf> {
    nudo_core::config::themes_dir()
}

/// One theme of an `extends` chain, as read.
struct Link {
    /// What tells it apart from the others of the chain.
    id: String,
    name: String,
    /// Read from a file of the user's, not embedded.
    user: bool,
    /// How errors name it.
    path: String,
    file: ThemeFile,
}

/// Loads a theme. `dir` is the user themes folder, if the config has a place for one.
pub fn load(dir: Option<&Path>, source: Source<'_>) -> Result<Loaded, LoadError> {
    let first = first_link(dir, source)?;
    let origin = first.path.clone();
    let mut chain: Vec<Link> = Vec::new();
    let mut next = first;
    // The themes that made the merged one, when it is more than one.
    let via: Option<String>;
    let merged = loop {
        if let Some(at) = chain.iter().position(|l| l.id == next.id) {
            let names: Vec<_> = chain[at..]
                .iter()
                .map(|l| l.name.as_str())
                .chain([next.name.as_str()])
                .collect();
            return Err(error(
                &next.path,
                fl!("theme-error-cycle", chain = names.join(" → ")),
            ));
        }
        let parent = match next.file.extends.clone() {
            Some(name) => Some(parent_link(dir, &next, &name)?),
            None => None,
        };
        chain.push(next);
        match parent {
            Some(link) => next = link,
            None => {
                let names: Vec<_> = chain.iter().map(|l| l.name.as_str()).collect();
                via = (names.len() > 1).then(|| names.join(" → "));
                break merge(chain);
            }
        }
    };
    // The merged theme is what is at fault, so a longer chain says which themes made it.
    let styles = |light| {
        resolve::resolve(&merged, light).map_err(|detail| {
            let detail = match &via {
                Some(via) => format!("{detail} ({via})"),
                None => detail,
            };
            error(&origin, fl!("theme-error-invalid", detail = detail))
        })
    };
    let background = merged.background.and_then(|b| {
        let color = b.color?.0;
        Some(Canvas {
            color,
            text: b.text.map_or_else(|| text_color(color), |t| t.0),
        })
    });
    Ok(Loaded {
        dark: styles(false)?,
        light: styles(true)?,
        background,
    })
}

/// The chain (child first) as one theme: each theme's keys over those of the one it extends.
/// The embedded `default` keeps its `[background]` to itself (ADR 0171): a theme that extends
/// it stays on the terminal's background unless it sets one. A user's `default`, which
/// replaces it, still takes it.
fn merge(chain: Vec<Link>) -> ThemeFile {
    let replaces_default = |below: &[Link]| below.iter().all(|l| l.name == "default");
    let keep: Vec<bool> = (0..chain.len())
        .map(|at| {
            at == 0
                || chain[at].user
                || chain[at].name != "default"
                || replaces_default(&chain[..at])
        })
        .collect();
    chain
        .into_iter()
        .zip(keep)
        .map(|(mut link, keep)| {
            if !keep {
                link.file.background = None;
            }
            link
        })
        .rev()
        .fold(ThemeFile::default(), |parent, link| parent.under(link.file))
}

fn error(path: &str, reason: String) -> LoadError {
    LoadError {
        path: path.to_string(),
        reason,
    }
}

/// Whether `name` can be a theme name, which is also a file name.
pub(super) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn user_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.toml"))
}

fn embedded_names() -> String {
    embedded()
        .map(|(name, _)| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn first_link(dir: Option<&Path>, source: Source<'_>) -> Result<Link, LoadError> {
    match source {
        Source::File(path) => {
            let name = path
                .file_stem()
                .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
            read_user(path, name)?
                .ok_or_else(|| error(&path.display().to_string(), fl!("theme-error-no-file")))
        }
        Source::Name(name) => {
            if !valid_name(name) {
                return Err(error(name, fl!("theme-error-name", name = name)));
            }
            find(dir, name, true)?.ok_or_else(|| not_found(dir, name))
        }
    }
}

fn not_found(dir: Option<&Path>, name: &str) -> LoadError {
    let embedded = embedded_names();
    match dir {
        Some(dir) => {
            let file = user_path(dir, name).display().to_string();
            let reason = fl!("theme-error-not-found", name = name, embedded = embedded);
            error(&file, reason)
        }
        None => error(
            name,
            fl!(
                "theme-error-not-found-no-dir",
                name = name,
                embedded = embedded
            ),
        ),
    }
}

/// The theme `child` extends, named `name`. A user theme looks among the user's themes first,
/// except for the embedded one of its own name, which it may replace; an embedded theme
/// only extends embedded ones.
fn parent_link(dir: Option<&Path>, child: &Link, name: &str) -> Result<Link, LoadError> {
    if !valid_name(name) {
        return Err(error(&child.path, fl!("theme-error-name", name = name)));
    }
    // A user theme may replace the embedded one of its name, and then extends that one.
    let own_name = name == child.name && embedded().any(|(known, _)| known == name);
    let user_first = child.user && !own_name;
    find(dir, name, user_first)?
        .ok_or_else(|| error(&child.path, fl!("theme-error-extends-missing", name = name)))
}

/// A theme by name: among the user's (if `user_first`), then the embedded ones.
fn find(dir: Option<&Path>, name: &str, user_first: bool) -> Result<Option<Link>, LoadError> {
    if let Some(dir) = dir.filter(|_| user_first)
        && let Some(link) = read_user(&user_path(dir, name), name.to_string())?
    {
        return Ok(Some(link));
    }
    embedded()
        .find(|(known, _)| *known == name)
        .map(|(_, text)| {
            let path = fl!("theme-embedded", name = name);
            let file = parse(text).map_err(|e| error(&path, e.to_string()))?;
            Ok(Link {
                id: format!("embedded:{name}"),
                name: name.to_string(),
                user: false,
                path,
                file,
            })
        })
        .transpose()
}

/// A theme file of the user's; `None` if there is no such file.
fn read_user(path: &Path, name: String) -> Result<Option<Link>, LoadError> {
    let shown = path.display().to_string();
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(error(
                &shown,
                fl!("theme-error-read", error = e.to_string()),
            ));
        }
    };
    let file = parse(&text).map_err(|e| error(&shown, e.to_string()))?;
    Ok(Some(Link {
        id: shown.clone(),
        name,
        user: true,
        path: shown,
        file,
    }))
}

#[cfg(test)]
mod tests {
    use ratatui::style::{Color, Modifier, Style};

    use super::*;
    use crate::theme::default_styles;

    /// A themes folder with `files` (name, text) in it.
    fn themes(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (name, text) in files {
            std::fs::write(dir.path().join(format!("{name}.toml")), text).unwrap();
        }
        dir
    }

    fn load_name(dir: &tempfile::TempDir, name: &str) -> Result<Loaded, LoadError> {
        load(Some(dir.path()), Source::Name(name))
    }

    const RED: &str = "extends = \"default\"\n[palette]\naccent = \"red\"\n";

    #[test]
    fn the_default_theme_loads_with_or_without_a_folder() {
        let dir = themes(&[]);
        for loaded in [
            load(None, Source::Name("default")).unwrap(),
            load_name(&dir, "default").unwrap(),
        ] {
            assert_eq!(loaded.dark, *default_styles(false));
            assert_eq!(loaded.light, *default_styles(true));
        }
    }

    #[test]
    fn every_embedded_theme_loads_and_mono_has_nothing_but_gray() {
        for (name, _) in embedded() {
            assert!(load(None, Source::Name(name)).is_ok(), "{name}");
        }
        let mono = load(None, Source::Name("mono")).unwrap();
        assert_eq!(mono.dark.palette.accent, Color::White);
        assert_eq!(mono.light.palette.accent, Color::Black);
        assert_eq!(mono.dark.palette.success, Color::Reset);
        // What it does not set is the default's.
        assert_eq!(mono.dark.palette.text, default_styles(false).palette.text);
        // The code of the notes is a gray, and not the default's colour.
        assert_eq!(mono.dark.markdown.code, Style::new().fg(Color::Gray));
        assert_ne!(mono.dark.markdown.code, default_styles(false).markdown.code);
    }

    #[test]
    fn the_default_background_is_not_inherited() {
        let logo = Canvas {
            color: Rgb::new(0x15, 0x20, 0x26),
            text: Rgb::new(0xe6, 0xed, 0xf0),
        };
        let dir = themes(&[
            ("red", RED),
            (
                "navy",
                "extends = \"default\"\n[background]\ncolor = \"#000080\"\n",
            ),
            (
                "navy-red",
                "extends = \"navy\"\n[palette]\naccent = \"red\"\n",
            ),
        ]);
        assert_eq!(
            load(None, Source::Name("default")).unwrap().background(),
            Some(logo)
        );
        assert_eq!(load(None, Source::Name("mono")).unwrap().background(), None);
        assert_eq!(load_name(&dir, "red").unwrap().background(), None);
        // Any other theme's background is inherited as before.
        let navy = load_name(&dir, "navy").unwrap().background();
        assert_eq!(navy.map(|c| c.color), Some(Rgb::new(0, 0, 0x80)));
        assert_eq!(load_name(&dir, "navy-red").unwrap().background(), navy);
        // A user's `default` replaces the embedded one, so it keeps the logo's background,
        // and a theme that extends it does not.
        let replaced = themes(&[
            (
                "default",
                "extends = \"default\"\n[palette]\naccent = \"red\"\n",
            ),
            ("red", RED),
        ]);
        assert_eq!(
            load_name(&replaced, "default").unwrap().background(),
            Some(logo)
        );
        assert_eq!(load_name(&replaced, "red").unwrap().background(), None);
    }

    #[test]
    fn dim_matches_no_stage_tone_in_a_bundled_theme() {
        use nudo_core::model::StageTone;
        let roles = [
            StageTone::Accent,
            StageTone::Success,
            StageTone::Warning,
            StageTone::Danger,
        ];
        for (name, _) in embedded() {
            let loaded = load(None, Source::Name(name)).unwrap();
            for (mode, styles) in [("dark", &loaded.dark), ("light", &loaded.light)] {
                for tone in StageTone::ANSI.into_iter().chain(roles) {
                    assert_ne!(
                        styles.palette.dim,
                        styles.tones.get(tone),
                        "{name} {mode} {tone:?}"
                    );
                }
            }
        }
    }

    /// A colour with no hue: the terminal's own, an ANSI gray, black or white, a gray of the
    /// 256-colour palette or an RGB value whose channels agree.
    fn is_gray(color: Color) -> bool {
        match color {
            Color::Reset | Color::Black | Color::White | Color::Gray | Color::DarkGray => true,
            Color::Rgb(r, g, b) => r == g && g == b,
            Color::Indexed(i) => matches!(i, 0 | 7 | 8 | 15 | 16 | 231 | 232..=255),
            _ => false,
        }
    }

    #[test]
    fn every_colour_of_mono_is_a_gray_in_both_modes() {
        let mono = load(None, Source::Name("mono")).unwrap();
        for (mode, styles) in [("dark", &mono.dark), ("light", &mono.light)] {
            let palette = styles.palette;
            let mut colours = vec![
                ("accent", palette.accent),
                ("text", palette.text),
                ("dim", palette.dim),
                ("danger", palette.danger),
                ("warning", palette.warning),
                ("success", palette.success),
            ];
            for glow in palette.glow {
                colours.push(("glow", Color::Indexed(glow)));
            }
            let s = styles.surfaces;
            for (_, surface) in s.named() {
                for colour in [surface.fallback, surface.fallback_256, surface.fallback_fg] {
                    colours.extend(colour.map(|c| ("surface", c)));
                }
            }
            let m = styles.markdown;
            for style in [
                m.heading,
                m.url,
                m.task_link,
                m.link_text,
                m.link_url,
                m.rule,
                m.quote,
                m.list_marker,
                m.html,
                m.checklist_done,
                m.table_border,
                m.table_header,
                m.code,
            ] {
                colours.extend(style.fg.map(|c| ("markdown fg", c)));
                colours.extend(style.bg.map(|c| ("markdown bg", c)));
            }
            let y = styles.syntax;
            for style in [
                y.comment,
                y.keyword,
                y.function,
                y.variable,
                y.string,
                y.number,
                y.r#type,
                y.operator,
                y.punctuation,
            ] {
                colours.extend(style.fg.map(|c| ("syntax fg", c)));
                colours.extend(style.bg.map(|c| ("syntax bg", c)));
            }
            for (what, colour) in colours {
                assert!(is_gray(colour), "{mode} {what}: {colour:?}");
            }
        }
        // Selection and highlight differ, with and without 24-bit colour.
        let (sel, hi) = (mono.light.surfaces.selection, mono.light.surfaces.highlight);
        assert_ne!(sel.fallback, hi.fallback);
        assert_ne!(sel.fallback_256, hi.fallback_256);
    }

    #[test]
    fn a_theme_inherits_what_it_does_not_set_and_overrides_the_rest() {
        let dir = themes(&[(
            "red",
            "extends = \"default\"\n\
             [palette]\naccent = \"red\"\nglow = { dark = [1, 2, 3, 4, 5], light = [6, 7, 8, 9, 10] }\n\
             [surfaces.pill]\namount = 0.5\n\
             [markdown]\nheading = { fg = \"accent\", italic = true }\n",
        )]);
        let loaded = load_name(&dir, "red").unwrap();
        let base = default_styles(false);
        assert_eq!(loaded.dark.palette.accent, Color::Red);
        assert_eq!(loaded.dark.palette.glow, [1, 2, 3, 4, 5]);
        assert_eq!(loaded.light.palette.glow, [6, 7, 8, 9, 10]);
        assert_eq!(loaded.dark.palette.dim, base.palette.dim);
        // A palette name in a style is the child's colour.
        assert_eq!(
            loaded.dark.markdown.heading,
            Style::new().fg(Color::Red).add_modifier(Modifier::ITALIC)
        );
        // A style the child leaves out is the parent's.
        assert_eq!(loaded.dark.markdown.url, base.markdown.url);
        // A surface keeps the keys the child leaves out.
        assert_eq!(loaded.dark.surfaces.pill.amount, 0.5);
        assert_eq!(
            loaded.dark.surfaces.pill.fallback_fg,
            base.surfaces.pill.fallback_fg
        );
    }

    #[test]
    fn a_mixed_tone_is_the_pair_in_the_default_theme_and_a_mix_where_a_theme_changes_its_neighbours()
     {
        use nudo_core::model::{Rgb, StageTone};
        let default = load(None, Source::Name("default")).unwrap();
        for light in [false, true] {
            for tone in StageTone::PICKABLE {
                let pair = nudo_core::color::tone_colors(tone);
                let [r, g, b] = if light { pair.light } else { pair.dark }.channels();
                assert_eq!(
                    if light { &default.light } else { &default.dark }
                        .tones
                        .get(tone),
                    Color::Rgb(r, g, b),
                    "{tone} light: {light}"
                );
            }
        }
        let dir = themes(&[
            (
                "warm",
                "extends = \"default\"\n[tones]\nred = \"#ff0000\"\nyellow = \"#ffff00\"\n\
                 blue = \"#0000ff\"\nmagenta = \"#ff00ff\"\npink = \"#123456\"\n",
            ),
            ("reset", "extends = \"default\"\n[tones]\nred = \"reset\"\n"),
        ]);
        let warm = load_name(&dir, "warm").unwrap();
        for styles in [&warm.dark, &warm.light] {
            // Red and yellow are written, so orange is halfway between them.
            assert_eq!(styles.tones.get(StageTone::Orange), Color::Rgb(255, 128, 0));
            // Blue and magenta too; the key a theme writes beats the mix.
            assert_eq!(styles.tones.get(StageTone::Violet), Color::Rgb(128, 0, 255));
            let pink = Rgb::new(0x12, 0x34, 0x56).channels();
            assert_eq!(
                styles.tones.get(StageTone::Pink),
                Color::Rgb(pink[0], pink[1], pink[2])
            );
        }
        // A neighbour with no RGB gives the fixed pair of the tone.
        let reset = load_name(&dir, "reset").unwrap();
        let pair = nudo_core::color::tone_colors(StageTone::Orange)
            .dark
            .channels();
        assert_eq!(
            reset.dark.tones.get(StageTone::Orange),
            Color::Rgb(pair[0], pair[1], pair[2])
        );
    }

    #[test]
    fn every_embedded_theme_gives_at_least_twelve_distinct_tones_among_the_pickable_ones() {
        use nudo_core::model::StageTone;
        for (name, _) in embedded() {
            let loaded = load(None, Source::Name(name)).unwrap();
            for styles in [&loaded.dark, &loaded.light] {
                let mut seen: Vec<Color> = Vec::new();
                for tone in StageTone::PICKABLE {
                    let color = styles.tones.get(tone);
                    if !seen.contains(&color) {
                        seen.push(color);
                    }
                }
                assert!(seen.len() >= 12, "{name}: {} distinct", seen.len());
            }
        }
    }

    #[test]
    fn a_surface_amount_can_differ_with_the_mode() {
        let dir = themes(&[(
            "split",
            "extends = \"default\"\n[surfaces.pill]\namount = { dark = 0.3, light = 0.4 }\n",
        )]);
        let loaded = load_name(&dir, "split").unwrap();
        assert_eq!(loaded.dark.surfaces.pill.amount, 0.3);
        assert_eq!(loaded.light.surfaces.pill.amount, 0.4);
    }

    #[test]
    fn a_chain_is_merged_from_the_far_end() {
        let dir = themes(&[
            ("a", "extends = \"b\"\n[palette]\ndim = \"blue\"\n"),
            (
                "b",
                "extends = \"c\"\n[palette]\ndim = \"green\"\naccent = \"magenta\"\n",
            ),
            ("c", RED),
        ]);
        let loaded = load_name(&dir, "a").unwrap();
        assert_eq!(loaded.dark.palette.dim, Color::Blue);
        assert_eq!(loaded.dark.palette.accent, Color::Magenta);
        assert_eq!(
            loaded.dark.palette.danger,
            default_styles(false).palette.danger
        );
    }

    #[test]
    fn a_cycle_is_an_error_that_shows_the_chain() {
        let dir = themes(&[
            ("a", "extends = \"b\"\n"),
            ("b", "extends = \"c\"\n"),
            ("c", "extends = \"b\"\n"),
        ]);
        let error = load_name(&dir, "a").unwrap_err().to_string();
        assert!(error.contains("b → c → b"), "{error}");
        assert!(error.contains("b.toml"), "{error}");
    }

    #[test]
    fn a_theme_that_extends_its_own_name_is_a_cycle_unless_an_embedded_one_has_it() {
        let dir = themes(&[("a", "extends = \"a\"\n")]);
        let error = load_name(&dir, "a").unwrap_err().to_string();
        assert!(error.contains("a → a"), "{error}");
        // A file elsewhere reaches the one of the folder of the same name.
        let elsewhere = themes(&[("a", "extends = \"a\"\n")]);
        let file = elsewhere.path().join("a.toml");
        let error = load(Some(dir.path()), Source::File(&file))
            .unwrap_err()
            .to_string();
        assert!(error.contains("a → a"), "{error}");
    }

    #[test]
    fn a_missing_key_of_a_chain_says_which_themes_made_it() {
        let dir = themes(&[
            ("kid", "extends = \"half\"\n"),
            ("half", "[palette]\naccent = \"red\"\n"),
        ]);
        let error = load_name(&dir, "kid").unwrap_err().to_string();
        assert!(error.contains("kid.toml"), "{error}");
        assert!(error.contains("kid → half"), "{error}");
    }

    #[test]
    fn a_missing_base_is_an_error_with_the_path_of_the_child() {
        let dir = themes(&[("kid", "extends = \"nope\"\n")]);
        let error = load_name(&dir, "kid").unwrap_err().to_string();
        assert!(error.contains("kid.toml"), "{error}");
        assert!(error.contains("`nope`"), "{error}");
    }

    #[test]
    fn a_missing_theme_names_the_file_it_looked_for() {
        let dir = themes(&[]);
        let error = load_name(&dir, "nope").unwrap_err().to_string();
        assert!(error.contains("nope.toml"), "{error}");
        assert!(error.contains("`default`"), "{error}");
        let error = load(None, Source::Name("nope")).unwrap_err().to_string();
        assert!(error.contains("`default`"), "{error}");
    }

    #[test]
    fn a_user_theme_replaces_the_embedded_one_of_its_name() {
        let dir = themes(&[("default", RED)]);
        let loaded = load_name(&dir, "default").unwrap();
        // Its `extends = "default"` is the embedded theme, not itself.
        assert_eq!(loaded.dark.palette.accent, Color::Red);
        assert_eq!(loaded.dark.palette.dim, default_styles(false).palette.dim);
    }

    #[test]
    fn a_theme_that_names_another_prefers_the_users_over_the_embedded() {
        let dir = themes(&[
            ("default", RED),
            ("kid", "extends = \"default\"\n[palette]\ndim = \"blue\"\n"),
        ]);
        let loaded = load_name(&dir, "kid").unwrap();
        assert_eq!(loaded.dark.palette.accent, Color::Red);
        assert_eq!(loaded.dark.palette.dim, Color::Blue);
    }

    #[test]
    fn a_typo_is_an_error_with_the_path_and_the_key() {
        let dir = themes(&[(
            "typo",
            "extends = \"default\"\n[palette]\nacent = \"red\"\n",
        )]);
        let error = load_name(&dir, "typo").unwrap_err().to_string();
        assert!(error.starts_with(&dir.path().join("typo.toml").display().to_string()));
        assert!(error.contains("unknown field `acent`"), "{error}");
        assert!(error.contains("line 3"), "{error}");
        let dir = themes(&[(
            "bad",
            "extends = \"default\"\n[palette]\naccent = \"nope\"\n",
        )]);
        let error = load_name(&dir, "bad").unwrap_err().to_string();
        assert!(error.contains("expected a colour or { dark"), "{error}");
    }

    #[test]
    fn a_theme_that_leaves_keys_out_names_them() {
        let dir = themes(&[("half", "[palette]\naccent = \"red\"\n")]);
        let error = load_name(&dir, "half").unwrap_err().to_string();
        assert!(error.contains("half.toml"), "{error}");
        assert!(error.contains("palette.text"), "{error}");
    }

    #[test]
    fn a_task_link_style_must_have_a_colour_or_an_effect() {
        let text = "extends = \"default\"\n[markdown]\ntask_link = { bg = \"red\" }\n";
        let dir = themes(&[("flat", text)]);
        let error = load_name(&dir, "flat").unwrap_err().to_string();
        assert!(error.contains("markdown.task_link"), "{error}");
        let bold = "extends = \"default\"\n[markdown]\ntask_link = { bold = true }\n";
        assert!(load_name(&themes(&[("bold", bold)]), "bold").is_ok());
    }

    #[test]
    fn a_name_is_letters_digits_dashes_and_underscores() {
        let dir = themes(&[]);
        for name in ["", "../x", "a/b", "a.b", "a b", "é"] {
            let error = load_name(&dir, name).unwrap_err().to_string();
            assert!(error.contains("not a valid theme name"), "{name}: {error}");
        }
        let dir = themes(&[("kid", "extends = \"../up\"\n")]);
        let error = load_name(&dir, "kid").unwrap_err().to_string();
        assert!(error.contains("not a valid theme name"), "{error}");
        assert!(load_name(&themes(&[("my-theme_2", RED)]), "my-theme_2").is_ok());
    }

    #[test]
    fn a_file_loads_wherever_it_is_and_finds_its_parents_in_the_folder() {
        let dir = themes(&[("base", "extends = \"default\"\n[palette]\ndim = \"blue\"\n")]);
        let elsewhere = themes(&[("mine", "extends = \"base\"\n[palette]\naccent = \"red\"\n")]);
        let file = elsewhere.path().join("mine.toml");
        let loaded = load(Some(dir.path()), Source::File(&file)).unwrap();
        assert_eq!(loaded.dark.palette.accent, Color::Red);
        assert_eq!(loaded.dark.palette.dim, Color::Blue);
        let gone = elsewhere.path().join("gone.toml");
        let error = load(Some(dir.path()), Source::File(&gone))
            .unwrap_err()
            .to_string();
        assert!(error.contains("gone.toml"), "{error}");
    }
}
