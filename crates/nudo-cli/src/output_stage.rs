//! What a task's stage looks like in `nudo ls` and `nudo show` (ADR 0072). The name is
//! translated; `--json` carries the stage as stored.

use nudo_core::model::Task;

use crate::output::Style;

/// The stage of `task` for a list line, dimmed and after a space: ` (in review)`. Empty when
/// it has none.
pub(crate) fn mark(task: &Task, style: &Style) -> String {
    task.stage.map_or_else(String::new, |stage| {
        format!(
            " {}",
            style.dim(&format!("({})", crate::i18n::stage_name(stage)))
        )
    })
}

/// The name of the stage of `task`, for its detail; `None` when it has none.
pub(crate) fn name(task: &Task) -> Option<String> {
    task.stage.map(crate::i18n::stage_name)
}
