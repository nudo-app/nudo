//! Full-text search over task titles and notes, and search by task ID.

use uuid::Uuid;

use super::access::hide_unreachable;
use super::attach_details;
use super::{
    SqlArgs, Store, TASK_COL_COUNT, TASK_COLS, is_id_fragment, task_conditions, task_from_row,
};
use crate::Result;
use crate::model::{SHORT_ID_LEN, SearchHit, TaskFilter};

/// Relative weights of title and notes when ranking search results that match in the
/// same place. bm25 penalises long rows, so no weight alone keeps title matches first.
const TITLE_WEIGHT: f64 = 10.0;
const NOTES_WEIGHT: f64 = 1.0;
/// Match markers in the raw notes snippet, and its length in words (FTS5 caps it at 64).
/// The markers are Unicode noncharacters, reserved for internal use, so unlike ASCII
/// control characters they don't turn up in pasted text, where they would read as matches.
const SNIPPET_OPEN: &str = "\u{FDD0}";
const SNIPPET_CLOSE: &str = "\u{FDD1}";
const SNIPPET_TOKENS: u32 = 12;

impl Store {
    /// Full-text search over title and notes, ignoring case and accents. Every word must
    /// match the start of a word in the task (`docker` finds "Dockerfile"). Takes the same
    /// filter as [`Self::list_tasks`] (so open tasks by default), best matches first:
    /// tasks that match in the title, then those that match only in the notes. A query
    /// that is a task ID, or a prefix of a short ID (see [`crate::model::short_id`]), also
    /// returns that task, ahead of the text matches.
    pub fn search(&self, query: &str, filter: &TaskFilter) -> Result<Vec<SearchHit>> {
        self.search_scoped(None, query, filter)
    }

    /// Like [`Self::search`], over the tasks of the projects `user` can reach.
    pub fn search_for(
        &self,
        user: Uuid,
        query: &str,
        filter: &TaskFilter,
    ) -> Result<Vec<SearchHit>> {
        self.search_scoped(Some(user), query, filter)
    }

    fn search_scoped(
        &self,
        viewer: Option<Uuid>,
        query: &str,
        filter: &TaskFilter,
    ) -> Result<Vec<SearchHit>> {
        let mut hits = self.search_by_id(viewer, query, filter)?;
        // Quote each word so user input is never parsed as FTS5 syntax (`C++`, `-x`, `"`).
        // FTS5 reads a query up to its first NUL, so a NUL separates words too.
        let query = query
            .split(|c: char| c.is_whitespace() || c == '\0')
            .filter(|word| !word.is_empty())
            .map(|word| format!("\"{}\"*", word.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" ");
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let mut args: SqlArgs = vec![Box::new(query)];
        let conditions = task_conditions(filter, viewer, &mut args)?;
        // `highlight` changes a column only if it matched.
        let mut sql = format!(
            "SELECT {TASK_COLS},
                    CASE WHEN highlight(tasks_fts, 1, '{SNIPPET_OPEN}', '') <> t.notes_md
                         THEN snippet(tasks_fts, 1, '{SNIPPET_OPEN}', '{SNIPPET_CLOSE}', '…', {SNIPPET_TOKENS})
                    END
             FROM tasks_fts f JOIN tasks t ON t.rowid = f.rowid
             WHERE tasks_fts MATCH ?1 AND {conditions}
             ORDER BY highlight(tasks_fts, 0, '{SNIPPET_OPEN}', '') = t.title,
                      bm25(tasks_fts, {TITLE_WEIGHT}, {NOTES_WEIGHT})"
        );
        if let Some(limit) = filter.limit {
            args.push(Box::new(i64::try_from(limit).unwrap_or(i64::MAX)));
            sql += &format!(" LIMIT ?{}", args.len());
        }

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), search_hit_from_row)?;
        for hit in rows {
            let hit = hit?;
            if !hits.iter().any(|h| h.task.id == hit.task.id) {
                hits.push(hit);
            }
        }
        if let Some(limit) = filter.limit {
            hits.truncate(limit.try_into().unwrap_or(usize::MAX));
        }
        attach_details(&self.conn, &mut hits)?;
        if let Some(user) = viewer {
            hide_unreachable(&self.conn, user, &mut hits)?;
        }
        Ok(hits)
    }

    /// Tasks matching the filter whose full ID is `query`, or whose short ID starts with
    /// it; nothing if `query` doesn't look like an ID (as in [`Self::find_task`]).
    fn search_by_id(
        &self,
        viewer: Option<Uuid>,
        query: &str,
        filter: &TaskFilter,
    ) -> Result<Vec<SearchHit>> {
        let fragment = query.trim().to_lowercase();
        if !is_id_fragment(&fragment) {
            return Ok(Vec::new());
        }
        // Only hex digits and `-` get here, so `LIKE` sees no `%` or `_` from the user.
        let mut args: SqlArgs = vec![Box::new(fragment)];
        let conditions = task_conditions(filter, viewer, &mut args)?;
        let mut sql = format!(
            "SELECT {TASK_COLS}, NULL FROM tasks t
             WHERE (t.id = ?1 OR substr(t.id, -{SHORT_ID_LEN}) LIKE ?1 || '%') AND {conditions}
             ORDER BY t.id"
        );
        if let Some(limit) = filter.limit {
            args.push(Box::new(i64::try_from(limit).unwrap_or(i64::MAX)));
            sql += &format!(" LIMIT ?{}", args.len());
        }
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), search_hit_from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

/// A search result from a row of task columns followed by the raw notes snippet, if any.
fn search_hit_from_row(r: &rusqlite::Row) -> rusqlite::Result<SearchHit> {
    Ok(SearchHit {
        task: task_from_row(r)?,
        snippet: r
            .get::<_, Option<String>>(TASK_COL_COUNT)?
            .as_deref()
            .map(notes_snippet),
    })
}

/// Turns FTS5's snippet of the notes into one line with the matches in `**bold**`.
fn notes_snippet(raw: &str) -> String {
    // In the result `**` means a match and nothing else, so the notes' own Markdown
    // emphasis goes, including a single `*` touching a match. That can leave two matches
    // touching, as in `docker*compose`, so they get a space.
    let text = raw
        .replace("**", "")
        .replace(&format!("*{SNIPPET_OPEN}"), SNIPPET_OPEN)
        .replace(&format!("{SNIPPET_CLOSE}*"), SNIPPET_CLOSE)
        .replace(
            &format!("{SNIPPET_CLOSE}{SNIPPET_OPEN}"),
            &format!("{SNIPPET_CLOSE} {SNIPPET_OPEN}"),
        );
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    line.replace(SNIPPET_OPEN, "**")
        .replace(SNIPPET_CLOSE, "**")
}

#[cfg(test)]
mod tests {
    use super::super::testing::store_with_task;
    use super::*;

    #[test]
    fn search_snippet_ignores_control_characters_in_the_notes() {
        let (store, _) = store_with_task("Deploy");
        // The store no longer takes them, but older rows may have them.
        store
            .conn
            .execute(
                "UPDATE tasks SET notes_md = ?1",
                ["unrelated \u{2} text \u{3}"],
            )
            .unwrap();

        let hits = store.search("deploy", &TaskFilter::default()).unwrap();
        assert_eq!(hits[0].snippet, None);
    }
}
