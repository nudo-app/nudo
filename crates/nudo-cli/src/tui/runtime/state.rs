//! What the terminal UI remembers between runs, in `tui.json` under the state folder.
//! Losing it is harmless, so failures to read or write it are ignored.

use std::path::{Path, PathBuf};

use nudo_core::config;
use nudo_core::model::TaskId;
use serde::{Deserialize, Serialize};

use crate::tui::shared::factory_layout::FactoryLayout;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub sidebar: bool,
    /// Whether the tasks show their short id.
    pub ids: bool,
    /// Whether the list is the factory view, grouped by stage.
    pub factory: bool,
    /// How the factory view is drawn.
    pub factory_layout: FactoryLayout,
    /// The tasks whose subtasks are folded, sorted so that the file is stable.
    pub folded: Vec<TaskId>,
    /// The last version whose release notes were shown; empty before the first run.
    pub last_news_seen: String,
    /// When the TUI last asked GitHub for the latest release, in seconds since the epoch;
    /// 0 before the first time.
    pub last_update_check: i64,
    /// The latest release that answer named, as `X.Y.Z`; empty when none (ADR 0161).
    pub latest_version: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            sidebar: true,
            ids: false,
            factory: false,
            factory_layout: FactoryLayout::Auto,
            folded: Vec::new(),
            last_news_seen: String::new(),
            last_update_check: 0,
            latest_version: String::new(),
        }
    }
}

fn path() -> Option<PathBuf> {
    Some(config::state_dir()?.join("tui.json"))
}

pub fn load() -> State {
    path().map(|path| load_from(&path)).unwrap_or_default()
}

pub fn save(state: &State) {
    if let Some(path) = path() {
        save_to(&path, state);
    }
}

fn load_from(path: &Path) -> State {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_to(path: &Path, state: &State) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(state) {
        let _ = std::fs::write(path, text + "\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_file_with_only_the_sidebar_loads_with_nothing_folded() {
        let dir = std::env::temp_dir().join(format!("nudo-old-state-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tui.json");
        std::fs::write(&file, r#"{"sidebar": false}"#).unwrap();
        let state = load_from(&file);
        let _ = std::fs::remove_dir_all(dir);
        assert_eq!(
            state,
            State {
                sidebar: false,
                ids: false,
                factory: false,
                factory_layout: FactoryLayout::Auto,
                folded: Vec::new(),
                last_news_seen: String::new(),
                last_update_check: 0,
                latest_version: String::new(),
            }
        );
    }

    #[test]
    fn a_file_without_the_ids_loads_with_them_hidden() {
        let dir = std::env::temp_dir().join(format!("nudo-no-ids-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tui.json");
        std::fs::write(&file, r#"{"sidebar": true, "folded": []}"#).unwrap();
        let state = load_from(&file);
        let _ = std::fs::remove_dir_all(dir);
        assert!(!state.ids, "the ids stay hidden");
    }

    #[test]
    fn a_file_without_the_factory_loads_with_the_usual_list_and_the_auto_layout() {
        let dir = std::env::temp_dir().join(format!("nudo-no-factory-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tui.json");
        std::fs::write(&file, r#"{"sidebar": true, "ids": true}"#).unwrap();
        let state = load_from(&file);
        let _ = std::fs::remove_dir_all(dir);
        assert!(!state.factory);
        assert_eq!(state.factory_layout, FactoryLayout::Auto);
    }

    #[test]
    fn a_file_with_the_factory_and_no_layout_loads_as_auto() {
        let dir = std::env::temp_dir().join(format!("nudo-no-layout-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tui.json");
        std::fs::write(&file, r#"{"factory": true}"#).unwrap();
        let state = load_from(&file);
        let _ = std::fs::remove_dir_all(dir);
        assert!(state.factory);
        assert_eq!(state.factory_layout, FactoryLayout::Auto);
    }

    #[test]
    fn an_unknown_layout_loads_as_auto_and_keeps_the_rest_of_the_file() {
        let dir = std::env::temp_dir().join(format!("nudo-other-layout-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tui.json");
        let json = r#"{"ids": true, "factory_layout": "timeline", "last_news_seen": "0.3.0"}"#;
        std::fs::write(&file, json).unwrap();
        let state = load_from(&file);
        assert_eq!(state.factory_layout, FactoryLayout::Auto);
        assert!(state.ids);
        assert_eq!(state.last_news_seen, "0.3.0");

        save_to(&file, &state);
        let saved = std::fs::read_to_string(&file).unwrap();
        let again = load_from(&file);
        let _ = std::fs::remove_dir_all(dir);
        assert!(saved.contains(r#""factory_layout": "auto""#), "{saved}");
        assert_eq!(again, state);
    }

    #[test]
    fn a_file_without_the_news_loads_as_a_first_run() {
        let dir = std::env::temp_dir().join(format!("nudo-no-news-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tui.json");
        std::fs::write(&file, r#"{"sidebar": true, "ids": true, "folded": []}"#).unwrap();
        let state = load_from(&file);
        let _ = std::fs::remove_dir_all(dir);
        assert_eq!(state.last_news_seen, "");
    }

    #[test]
    fn a_file_without_the_update_check_loads_as_never_asked() {
        let dir = std::env::temp_dir().join(format!("nudo-no-update-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tui.json");
        std::fs::write(&file, r#"{"sidebar": true, "last_news_seen": "0.2.0"}"#).unwrap();
        let state = load_from(&file);
        let _ = std::fs::remove_dir_all(dir);
        assert_eq!(
            (state.last_update_check, state.latest_version.as_str()),
            (0, "")
        );
        assert_eq!(state.last_news_seen, "0.2.0");
    }

    #[test]
    fn the_state_round_trips_through_its_file() {
        let dir = std::env::temp_dir().join(format!("nudo-state-{}", std::process::id()));
        let file = dir.join("nested").join("tui.json");
        assert_eq!(load_from(&file), State::default(), "no file yet");
        let state = State {
            sidebar: false,
            ids: true,
            factory: true,
            factory_layout: FactoryLayout::Kanban,
            folded: vec![TaskId::default()],
            last_news_seen: "0.3.0".into(),
            last_update_check: 1_800_000_000,
            latest_version: "0.4.0".into(),
        };
        save_to(&file, &state);
        assert_eq!(load_from(&file), state);
        let _ = std::fs::remove_dir_all(dir);
    }
}
