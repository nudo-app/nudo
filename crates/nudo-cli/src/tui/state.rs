//! What the terminal UI remembers between runs, in `tui.json` under the state folder.
//! Losing it is harmless, so failures to read or write it are ignored.

use std::path::PathBuf;

use nudo_core::config;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub sidebar: bool,
}

impl Default for State {
    fn default() -> Self {
        State { sidebar: true }
    }
}

fn path() -> Option<PathBuf> {
    Some(config::state_dir()?.join("tui.json"))
}

pub fn load() -> State {
    path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(state: &State) {
    let Some(path) = path() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(state) {
        let _ = std::fs::write(path, text + "\n");
    }
}
