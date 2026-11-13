//! Links between tasks: the short ids written in a task's notes and comments that name
//! another task the TUI knows, which the detail underlines. Only what is loaded or was
//! found counts, so nothing goes to the server: every open task of every project is
//! loaded, and a word that happens to read as hex (`decade`) is a link only when a known
//! task's id really ends in it.

use nudo_core::model::Task;

use super::App;
use crate::tui::shared::links::{self, TaskRefs};

impl App {
    /// The short ids in `task`'s notes and comments that name one other task, loaded or
    /// found, each with that task. One that names no task, more than one, or `task` itself
    /// is left out.
    pub(in crate::tui) fn task_refs(&self, task: &Task) -> TaskRefs {
        let texts = std::iter::once(task.notes_md.as_str())
            .chain(task.comments.iter().map(|c| c.body_md.as_str()));
        let mut refs = TaskRefs::default();
        let mut seen = Vec::new();
        for short in texts.flat_map(links::short_ids) {
            if seen.contains(&short) {
                continue;
            }
            seen.push(short);
            match self.data.with_short_id(short) {
                Some(found) if found.id != task.id => refs.insert(short, found.id),
                _ => {}
            }
        }
        refs
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::{ProjectId, TaskCount, TaskId};
    use uuid::Uuid;

    use super::*;
    use crate::tui::tests::fixture::{comment, local_noon, project, task};

    fn with_id(title: &str, project: ProjectId, id: u128) -> Task {
        Task {
            id: TaskId::from_uuid(Uuid::from_u128(id)),
            ..task(title, project, None, None)
        }
    }

    #[test]
    fn the_short_ids_of_known_tasks_in_notes_and_comments_are_links() {
        let here = project("here", nudo_core::model::ProjectKind::Git);
        let p = here.project.id;
        let mut open = with_id("open", p, 0x1_00aa_a001);
        let target = with_id("target", p, 0x1_00bb_b002);
        let in_comment = with_id("in a comment", p, 0x1_00cc_c003);
        let twin = with_id("twin", p, 0x1_00dd_d004);
        let other_twin = with_id("other twin", p, 0x2_00dd_d004);
        open.notes_md = "Depends on bbb002 and bbb002, and on decade.\n\
                         Not aaa001 (itself), nor ddd004 (two tasks), nor eee005."
            .into();
        open.comments = vec![comment(open.id, "Also #ccc003.", local_noon("2026-10-17"))];
        let mut app = App::new(
            Some(p),
            local_noon("2026-10-19").date_naive(),
            "test".into(),
        );
        let tasks = vec![
            open.clone(),
            target.clone(),
            in_comment.clone(),
            twin,
            other_twin,
        ];
        app.set_data(vec![here], tasks, TaskCount::default());

        let refs = app.task_refs(&open);
        let mut expected = TaskRefs::default();
        expected.insert("bbb002", target.id);
        expected.insert("ccc003", in_comment.id);
        assert_eq!(refs, expected);
    }

    #[test]
    fn a_task_with_no_short_ids_has_no_links() {
        let app = App::new(None, local_noon("2026-10-19").date_naive(), "test".into());
        let lonely = task("lonely", ProjectId::now_v7(), None, None);
        assert!(app.task_refs(&lonely).is_empty());
    }
}
