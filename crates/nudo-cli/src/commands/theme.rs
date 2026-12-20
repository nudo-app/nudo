//! `nudo theme`: the themes there are, and whether a theme file is valid.

use std::path::{Path, PathBuf};

use serde::Serialize;

use nudo_core::model::Rgb;

use crate::cli::{ThemeAction, ThemeArgs};
use crate::client_settings::Config;
use crate::error::{Error, Result};
use crate::output::table::{Cell, Table};
use crate::output::theme::palette_sample;
use crate::output::{self, JsonLayout, JsonOutput, Style};
use crate::theme::{self, Entry, Source};

/// `nudo theme check`: the file that was checked, which is valid or the command fails.
#[derive(Serialize)]
pub(crate) struct Checked {
    pub(crate) path: PathBuf,
    pub(crate) valid: bool,
}

impl JsonOutput for Checked {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

/// `nudo theme show`: the theme's name and where it comes from, and the background it brings.
#[derive(Serialize)]
pub(crate) struct Shown {
    pub(crate) name: String,
    /// `embedded` or `user`.
    pub(crate) source: &'static str,
    pub(crate) path: Option<PathBuf>,
    /// `None` when the theme has no `[background]` with a `color`.
    pub(crate) background: Option<Rgb>,
    /// Whether that background is a light one; `None` without a background.
    pub(crate) light: Option<bool>,
}

impl JsonOutput for Shown {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

/// Not a `Ctx` method: themes are files, so no server is needed (or started).
pub(crate) fn run(args: &ThemeArgs, config: &Config, json: bool) -> Result<()> {
    let dir = theme::user_dir();
    match &args.action {
        ThemeAction::List => list(dir.as_deref(), &Style::detect(config, json), json),
        ThemeAction::Check { file } => check(dir.as_deref(), file, json),
        ThemeAction::Show { name } => show(
            dir.as_deref(),
            name.as_deref().unwrap_or(config.tui_theme()),
            &Style::detect(config, json),
            json,
        ),
    }
}

fn list(dir: Option<&Path>, style: &Style, json: bool) -> Result<()> {
    let entries = theme::list(dir).map_err(|e| {
        let shown = dir.map_or_else(String::new, |d| d.display().to_string());
        Error::Io(fl!(
            "cli-err-themes-dir",
            path = shown,
            reason = e.to_string()
        ))
    })?;
    output::emit(json, &entries, || {
        let mut table = Table::new(2);
        for entry in &entries {
            let text = line(entry);
            let sample = theme::load(dir, Source::Name(&entry.name))
                .ok()
                .and_then(|loaded| palette_sample(loaded.styles(false), style));
            let mut cells = vec![Cell::new(&text)];
            cells.extend(sample.map(|sample| Cell::painted("", sample)));
            table.row(cells);
        }
        table.render()
    })
}

fn line(entry: &Entry) -> String {
    let name = entry.name.as_str();
    match (&entry.path, entry.replaces_embedded) {
        (None, _) => fl!("cli-theme-embedded", name = name),
        (Some(path), false) => fl!(
            "cli-theme-user",
            name = name,
            path = path.display().to_string()
        ),
        (Some(path), true) => fl!(
            "cli-theme-replaces",
            name = name,
            path = path.display().to_string()
        ),
    }
}

/// Loads the theme the way the TUI does, so what passes here starts there.
fn check(dir: Option<&Path>, file: &Path, json: bool) -> Result<()> {
    theme::load(dir, Source::File(file)).map_err(|e| Error::Config(e.to_string()))?;
    let checked = Checked {
        path: file.to_path_buf(),
        valid: true,
    };
    output::emit(json, &checked, || {
        fl!("cli-theme-valid", path = file.display().to_string())
    })
}

/// Loads the theme by name, as the TUI does, and tells its background: what an outside
/// program needs to match the TUI's, without opening it.
fn show(dir: Option<&Path>, name: &str, style: &Style, json: bool) -> Result<()> {
    let loaded = theme::load(dir, Source::Name(name)).map_err(|e| Error::Config(e.to_string()))?;
    // Loading went through, so the folder was readable enough to find the theme; a listing that
    // fails now just leaves the theme as embedded.
    let user = theme::list(dir)
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.name == name && e.path.is_some());
    let canvas = loaded.background();
    let shown = Shown {
        name: name.to_string(),
        source: if user.is_some() { "user" } else { "embedded" },
        path: user.and_then(|e| e.path),
        background: canvas.map(|c| c.color),
        light: canvas.map(theme::Canvas::is_light),
    };
    let sample = palette_sample(
        loaded.styles(canvas.is_some_and(theme::Canvas::is_light)),
        style,
    );
    output::emit(json, &shown, || {
        let text = show_text(name, canvas);
        match &sample {
            Some(sample) => format!("{text}\n{sample}"),
            None => text,
        }
    })
}

fn show_text(name: &str, canvas: Option<theme::Canvas>) -> String {
    match canvas {
        Some(canvas) => {
            let mode = if canvas.is_light() {
                fl!("cli-theme-mode-light")
            } else {
                fl!("cli-theme-mode-dark")
            };
            fl!(
                "cli-theme-show-background",
                name = name,
                color = format!("#{}", canvas.color),
                mode = mode
            )
        }
        None => fl!("cli-theme-show-none", name = name),
    }
}
