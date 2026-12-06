//! The tasks a top-level task moves among with `J`/`K`: those of its section.

use nudo_core::model::TaskId;

use super::{ListView, Row, SectionKey};

/// Where a top-level task is among the tasks of its section, for `J`/`K`.
pub struct Siblings {
    /// The section it is in, if any.
    pub section: Option<SectionKey>,
    /// The top-level tasks of the section, in the order of the list.
    pub ids: Vec<TaskId>,
    /// Where the task is in `ids`.
    pub at: usize,
}

impl ListView {
    /// The section of a top-level task and the other top-level tasks of it, in the order
    /// of the list, if the view lists the task.
    pub fn siblings(&self, id: TaskId) -> Option<Siblings> {
        let at = self.position_of(id)?;
        let section = self.rows[..at]
            .iter()
            .rev()
            .find_map(|r| match r {
                Row::Section { key, .. } => Some(*key),
                Row::Task { .. } => None,
            })
            .or(self.lone);
        let mut ids = Vec::new();
        let mut mine = 0;
        for (i, row) in self.rows.iter().enumerate() {
            match row {
                Row::Section { .. } if i < at => ids.clear(),
                Row::Section { .. } => break,
                Row::Task { id, depth: 0, .. } => {
                    if i == at {
                        mine = ids.len();
                    }
                    ids.push(*id);
                }
                Row::Task { .. } => {}
            }
        }
        Some(Siblings {
            section,
            ids,
            at: mine,
        })
    }
}
