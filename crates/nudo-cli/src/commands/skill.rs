//! `nudo skill path`: where the skill of this build is on disk, to link into an agent.

use std::path::PathBuf;

use serde::Serialize;

use crate::cli::{SkillAction, SkillArgs};
use crate::error::{Error, Result};
use crate::output::{self, JsonLayout, JsonOutput};
use crate::skill;

/// `nudo skill path`: the folder that holds `SKILL.md`.
#[derive(Serialize)]
pub(crate) struct Located {
    pub(crate) path: PathBuf,
}

impl JsonOutput for Located {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

/// Not a `Ctx` method: the skill is files, so no server is needed (or started).
pub(crate) fn run(args: &SkillArgs, json: bool) -> Result<()> {
    match args.action {
        SkillAction::Path => path(json),
    }
}

/// Unlike the write at startup, a failure here is an error: the caller asked for the path.
fn path(json: bool) -> Result<()> {
    let dir = skill::dir().ok_or_else(|| Error::Io(fl!("cli-err-skill-no-dir")))?;
    skill::install_into(&dir).map_err(|e| {
        Error::Io(fl!(
            "cli-err-skill-write",
            path = dir.display().to_string(),
            reason = e.to_string()
        ))
    })?;
    let located = Located { path: dir };
    output::emit(json, &located, || located.path.display().to_string())
}
