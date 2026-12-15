//! The generator of the catalog (ADR 0132): from `manifest.toml` and the sheets in `src/` it
//! writes `<name>.toml` for each theme, `table.rs` and `THEMES-LICENSES.md`. `UPDATE_THEMES=1`
//! rewrites them; without it the test compares them with what is committed, with no network.

mod docs;
mod sheet;
mod theme_text;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nudo_core::color::apca_contrast;
use nudo_core::model::Rgb;
use ratatui::style::Color;

use crate::theme::{Source, color_rgb, embedded, list, load, parse};
use sheet::Sheet;
use theme_text::{DIM_MIN, Entry, Manifest, Mode, TEXT_MIN, floor};

fn catalog_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/theme/catalog")
}

fn licences_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../THEMES-LICENSES.md")
}

fn manifest() -> Vec<Entry> {
    let text = std::fs::read_to_string(catalog_dir().join("manifest.toml")).unwrap();
    toml::from_str::<Manifest>(&text).unwrap().theme
}

fn sheet_of(entry: &Entry) -> Sheet {
    let path = catalog_dir().join("src").join(&entry.name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    sheet::parse(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"))
}

/// Every file the generator writes, by path.
fn generated(entries: &[Entry]) -> BTreeMap<PathBuf, String> {
    let mut files = BTreeMap::new();
    for entry in entries {
        let text = theme_text::theme_toml(entry, &sheet_of(entry));
        files.insert(catalog_dir().join(format!("{}.toml", entry.name)), text);
    }
    files.insert(catalog_dir().join("table.rs"), docs::table(entries));
    files.insert(licences_path(), docs::licences(entries));
    files
}

/// The generated `<name>.toml` files that are on disk.
fn stray_themes(files: &BTreeMap<PathBuf, String>) -> Vec<PathBuf> {
    let found = std::fs::read_dir(catalog_dir()).unwrap();
    found
        .map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .filter(|p| p.file_name().is_some_and(|n| n != "manifest.toml"))
        .filter(|p| !files.contains_key(p))
        .collect()
}

#[test]
fn the_committed_catalog_is_what_the_generator_writes() {
    let files = generated(&manifest());
    if std::env::var_os("UPDATE_THEMES").is_some_and(|v| v == "1") {
        for (path, text) in &files {
            std::fs::write(path, text).unwrap();
        }
        for path in stray_themes(&files) {
            std::fs::remove_file(path).unwrap();
        }
        return;
    }
    let differ: Vec<_> = files
        .iter()
        .filter(|(path, text)| std::fs::read_to_string(path).ok().as_ref() != Some(text))
        .map(|(path, _)| path.display().to_string())
        .collect();
    assert!(
        differ.is_empty(),
        "run `UPDATE_THEMES=1 cargo test -p nudo catalog` to rewrite: {differ:#?}"
    );
    assert_eq!(stray_themes(&files), Vec::<PathBuf>::new());
}

#[test]
fn the_manifest_lists_twenty_themes_with_a_licence_a_commit_and_a_sheet_each() {
    let entries = manifest();
    assert_eq!(entries.len(), 20);
    let mut names: Vec<_> = entries.iter().map(|e| e.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 20, "names are unique");
    for entry in &entries {
        assert!(
            ["MIT", "Apache-2.0"].contains(&entry.spdx.as_str()),
            "{}",
            entry.name
        );
        assert!(entry.holder.starts_with("Copyright"), "{}", entry.name);
        assert_eq!(entry.commit.len(), 40, "{}", entry.name);
        assert!(entry.commit.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(catalog_dir().join("src").join(&entry.name).is_file());
    }
    let sheets = std::fs::read_dir(catalog_dir().join("src"))
        .unwrap()
        .count();
    assert_eq!(sheets, 20, "every sheet is in the manifest");
}

#[test]
fn every_theme_of_the_catalog_loads_and_is_listed_with_nothing_but_its_own_name() {
    let listed: Vec<String> = list(None).unwrap().into_iter().map(|e| e.name).collect();
    for entry in manifest() {
        assert!(
            load(None, Source::Name(&entry.name)).is_ok(),
            "{}",
            entry.name
        );
        assert!(listed.contains(&entry.name), "{} is not listed", entry.name);
    }
    assert_eq!(listed.len(), 22);
    assert_eq!(embedded().count(), 22);
}

fn rgb_of(color: Color, name: &str) -> Rgb {
    color_rgb(color).unwrap_or_else(|| panic!("{name}: {color:?} has no RGB"))
}

#[test]
fn every_text_colour_of_a_theme_reaches_its_minimum_contrast_on_its_background() {
    for entry in manifest() {
        let loaded = load(None, Source::Name(&entry.name)).unwrap();
        let styles = loaded.styles(entry.mode == Mode::Light);
        let sheet = sheet_of(&entry);
        let background = sheet.background;
        let fg = |style: ratatui::style::Style| style.fg.unwrap();
        let checks = [
            (styles.palette.accent, TEXT_MIN),
            (styles.palette.danger, TEXT_MIN),
            (styles.palette.warning, TEXT_MIN),
            (styles.palette.success, TEXT_MIN),
            (styles.palette.dim, DIM_MIN),
            (fg(styles.markdown.code), TEXT_MIN),
            (fg(styles.markdown.link_text), TEXT_MIN),
            (fg(styles.markdown.url), TEXT_MIN),
            (fg(styles.syntax.keyword), TEXT_MIN),
            (fg(styles.syntax.string), TEXT_MIN),
            (fg(styles.syntax.number), TEXT_MIN),
            (fg(styles.syntax.r#type), TEXT_MIN),
            (fg(styles.syntax.operator), TEXT_MIN),
        ];
        for (colour, min) in checks {
            let min = floor(&sheet, min);
            let lc = apca_contrast(rgb_of(colour, &entry.name), background).abs();
            assert!(
                lc >= min,
                "{}: {colour:?} has Lc {lc:.1}, under {min}",
                entry.name
            );
        }
    }
}

#[test]
fn the_code_of_a_theme_is_readable_on_the_selected_row_too() {
    for entry in manifest() {
        let loaded = load(None, Source::Name(&entry.name)).unwrap();
        let styles = loaded.styles(entry.mode == Mode::Light);
        let sheet = sheet_of(&entry);
        let selection = styles.surfaces.selection.fallback.unwrap();
        let selection = rgb_of(selection, &entry.name);
        assert_ne!(selection, sheet.background, "{}", entry.name);
        let code = rgb_of(styles.markdown.code.fg.unwrap(), &entry.name);
        let min = floor(&sheet, DIM_MIN);
        let lc = apca_contrast(code, selection).abs();
        assert!(
            lc >= min,
            "{}: code has Lc {lc:.1} on the selection, under {min}",
            entry.name
        );
    }
}

#[test]
fn without_24_bit_colour_the_selection_differs_from_the_popup_and_the_done_pill() {
    for entry in manifest() {
        let loaded = load(None, Source::Name(&entry.name)).unwrap();
        let surfaces = loaded.styles(entry.mode == Mode::Light).surfaces;
        let index = |surface: &crate::theme::Surface| surface.fallback_256;
        let selection = index(&surfaces.selection);
        assert!(selection.is_some(), "{}", entry.name);
        assert_ne!(selection, index(&surfaces.popup), "{}", entry.name);
        assert_ne!(selection, index(&surfaces.pill_done), "{}", entry.name);
    }
}

#[test]
fn a_theme_of_the_catalog_has_its_background_and_the_hand_written_ones_do_not() {
    for (name, text) in embedded() {
        let background = parse(text).unwrap().background;
        match name {
            "default" | "mono" => assert!(background.is_none(), "{name}"),
            _ => {
                let background = background.unwrap_or_else(|| panic!("{name} has none"));
                assert!(
                    background.color.is_some() && background.text.is_some(),
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn a_generated_theme_says_where_it_comes_from_and_that_it_was_modified() {
    for entry in manifest() {
        let text =
            std::fs::read_to_string(catalog_dir().join(format!("{}.toml", entry.name))).unwrap();
        for needed in [
            &entry.repo,
            &entry.commit,
            &entry.holder,
            &entry.spdx,
            "Modified",
        ] {
            assert!(text.contains(needed), "{}: {needed}", entry.name);
        }
    }
    let licences = std::fs::read_to_string(licences_path()).unwrap();
    assert!(licences.contains("Licensed under the Apache License, Version 2.0"));
    assert!(licences.contains("modified from the originals"));
}

#[test]
fn a_catalog_theme_is_a_theme_of_one_variant_that_extends_the_default() {
    for entry in manifest() {
        let text =
            std::fs::read_to_string(catalog_dir().join(format!("{}.toml", entry.name))).unwrap();
        assert!(text.contains("\nextends = \"default\"\n"), "{}", entry.name);
        let loaded = load(None, Source::Name(&entry.name)).unwrap();
        assert_eq!(
            loaded.styles(false).palette.accent,
            loaded.styles(true).palette.accent
        );
    }
}

#[test]
fn the_full_apache_licence_is_kept_beside_the_notice_that_points_to_it() {
    let path = licences_path().with_file_name("LICENSE-APACHE-2.0");
    let text = std::fs::read_to_string(path).unwrap();
    for needed in [
        "Apache License",
        "Version 2.0, January 2004",
        "4. Redistribution.",
    ] {
        assert!(text.contains(needed), "{needed}");
    }
    let licences = std::fs::read_to_string(licences_path()).unwrap();
    assert!(licences.contains("The full text of the licence is in LICENSE-APACHE-2.0"));
}
