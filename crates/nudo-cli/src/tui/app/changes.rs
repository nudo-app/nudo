//! What other clients changed: the changes the server announced, each waiting for the
//! reload that shows it; the tasks of the list that stand out for a while because of
//! one; and the count, per project, of the ones outside the list, for the footer.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use nudo_core::model::{ProjectId, TaskId};

use crate::tui::live::{ChangeKind, TaskChange};

/// How long a task changed elsewhere stands out.
const HIGHLIGHT_FOR: Duration = Duration::from_secs(5);

/// Changes outside the list, counted per project in the order they came, for one line
/// in the footer. It starts over once the footer shows something else.
#[derive(Default)]
struct OffscreenChanges {
    /// Project, tasks created there, tasks changed or deleted there.
    counts: Vec<(ProjectId, usize, usize)>,
    /// When the footer message these counts were last written as was set.
    shown: Option<Instant>,
}

#[derive(Default)]
pub struct Changes {
    /// Changes announced by the server, each waiting for the reload that shows what it
    /// did: the one of that generation or a later one.
    pending: Vec<(u64, TaskChange)>,
    /// Tasks changed elsewhere that stand out in the list, and since when.
    highlights: HashMap<TaskId, Instant>,
    offscreen: OffscreenChanges,
}

impl Changes {
    /// Keeps a change until the reload of generation `shown_by` or a later one lands.
    pub(super) fn queue(&mut self, change: TaskChange, shown_by: u64) {
        self.pending.push((shown_by, change));
    }

    /// The changes that the reload of `generation` shows, in the order they came. The
    /// others wait for a later one.
    pub(super) fn take_shown(&mut self, generation: u64) -> Vec<TaskChange> {
        let (shown, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition(|(shown_by, _)| *shown_by <= generation);
        self.pending = later;
        shown.into_iter().map(|(_, change)| change).collect()
    }

    /// Makes a task of the list stand out from `now`.
    pub(super) fn highlight(&mut self, id: TaskId, now: Instant) {
        self.highlights.insert(id, now);
    }

    pub(super) fn is_highlighted(&self, id: TaskId) -> bool {
        self.highlights.contains_key(&id)
    }

    /// Time left until the next highlight fades.
    pub(super) fn next_expiry(&self, now: Instant) -> Option<Duration> {
        self.highlights
            .values()
            .map(|since| (*since + HIGHLIGHT_FOR).saturating_duration_since(now))
            .min()
    }

    /// Lets the highlights that are over fade. Returns whether any did.
    pub(super) fn fade(&mut self, now: Instant) -> bool {
        let highlighted = self.highlights.len();
        self.highlights
            .retain(|_, since| now.saturating_duration_since(*since) < HIGHLIGHT_FOR);
        self.highlights.len() != highlighted
    }

    /// Starts the counts over unless the footer still shows them: its message was set
    /// at `status_since`, if it has one.
    pub(super) fn count_on_if_shown(&mut self, status_since: Option<Instant>) {
        if status_since != self.offscreen.shown {
            self.offscreen.counts.clear();
        }
    }

    /// Counts a change outside the list.
    pub(super) fn count(&mut self, change: &TaskChange) {
        let counts = &mut self.offscreen.counts;
        let at = counts
            .iter()
            .position(|(project, ..)| *project == change.project_id)
            .unwrap_or_else(|| {
                counts.push((change.project_id, 0, 0));
                counts.len() - 1
            });
        match change.kind {
            ChangeKind::Created => counts[at].1 += 1,
            ChangeKind::Updated | ChangeKind::Deleted => counts[at].2 += 1,
        }
    }

    /// The counts as the footer says them, with the projects named by `name`.
    pub(super) fn counts_text(&self, name: impl Fn(ProjectId) -> String) -> String {
        let mut parts = Vec::new();
        for &(project, created, changed) in &self.offscreen.counts {
            let name = name(project);
            if created > 0 {
                parts.push(fl!(
                    "tui-elsewhere-created",
                    count = created,
                    name = name.as_str()
                ));
            }
            if changed > 0 {
                parts.push(fl!(
                    "tui-elsewhere-changed",
                    count = changed,
                    name = name.as_str()
                ));
            }
        }
        parts.join(", ")
    }

    /// The footer shows the counts, in a message set at `status_since`.
    pub(super) fn counts_shown(&mut self, status_since: Option<Instant>) {
        self.offscreen.shown = status_since;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(kind: ChangeKind, project: ProjectId) -> TaskChange {
        TaskChange {
            id: TaskId::now_v7(),
            project_id: project,
            kind,
        }
    }

    #[test]
    fn a_change_waits_for_the_reload_that_shows_it() {
        let mut changes = Changes::default();
        let p = ProjectId::now_v7();
        let (first, second) = (
            change(ChangeKind::Created, p),
            change(ChangeKind::Updated, p),
        );
        changes.queue(first, 3);
        changes.queue(second, 4);
        assert!(changes.take_shown(2).is_empty());
        assert_eq!(changes.take_shown(3), [first]);
        assert_eq!(changes.take_shown(9), [second]);
        assert!(changes.take_shown(9).is_empty());
    }

    #[test]
    fn a_highlight_fades_after_a_while() {
        let mut changes = Changes::default();
        let (id, now) = (TaskId::now_v7(), Instant::now());
        assert_eq!(changes.next_expiry(now), None);
        changes.highlight(id, now);
        assert!(changes.is_highlighted(id));
        assert_eq!(changes.next_expiry(now), Some(HIGHLIGHT_FOR));
        assert!(!changes.fade(now + HIGHLIGHT_FOR / 2));
        assert!(changes.is_highlighted(id));
        assert!(changes.fade(now + HIGHLIGHT_FOR));
        assert!(!changes.is_highlighted(id));
    }

    #[test]
    fn changes_outside_the_list_are_counted_per_project_while_the_footer_shows_them() {
        let mut changes = Changes::default();
        let (p, q) = (ProjectId::now_v7(), ProjectId::now_v7());
        let name = |id| {
            if id == p {
                "p".to_string()
            } else {
                "q".to_string()
            }
        };
        changes.count_on_if_shown(None);
        for kind in [
            ChangeKind::Created,
            ChangeKind::Deleted,
            ChangeKind::Created,
        ] {
            changes.count(&change(kind, p));
        }
        changes.count(&change(ChangeKind::Updated, q));
        let text = changes.counts_text(name);
        let (created, changed) = (
            fl!("tui-elsewhere-created", count = 2, name = "p"),
            fl!("tui-elsewhere-changed", count = 1, name = "p"),
        );
        let there = fl!("tui-elsewhere-changed", count = 1, name = "q");
        assert_eq!(text, format!("{created}, {changed}, {there}"));

        let since = Some(Instant::now());
        changes.counts_shown(since);
        changes.count_on_if_shown(since);
        changes.count(&change(ChangeKind::Updated, q));
        assert!(changes.counts_text(name).ends_with(&fl!(
            "tui-elsewhere-changed",
            count = 2,
            name = "q"
        )));
        // Another message took the footer: the counts start over.
        changes.count_on_if_shown(Some(Instant::now()));
        assert_eq!(changes.counts_text(name), "");
    }
}
