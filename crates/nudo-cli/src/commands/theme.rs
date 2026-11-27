//! `nudo theme`: the themes there are, and whether a theme file is valid.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::cli::{ThemeAction, ThemeArgs};
use crate::error::{Error, Result};
use crate::output::{self, JsonLayout, JsonOutput};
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

/// Not a `Ctx` method: themes are files, so no server is needed (or started).
pub(crate) fn run(args: &ThemeArgs, json: bool) -> Result<()> {
    let dir = theme::user_dir();
    match &args.action {
        ThemeAction::List => list(dir.as_deref(), json),
        ThemeAction::Check { file } => check(dir.as_deref(), file, json),
    }
}

fn list(dir: Option<&Path>, json: bool) -> Result<()> {
    let entries = theme::list(dir).map_err(|e| {
        let shown = dir.map_or_else(String::new, |d| d.display().to_string());
        Error::Io(fl!(
            "cli-err-themes-dir",
            path = shown,
            reason = e.to_string()
        ))
    })?;
    output::emit(json, &entries, || {
        entries.iter().map(line).collect::<Vec<_>>().join("\n")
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
