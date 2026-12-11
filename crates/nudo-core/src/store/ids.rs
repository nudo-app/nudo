//! Task, project, label, comment and link ids in SQLite: TEXT, the hyphenated lowercase UUID, as they
//! were written before they had types of their own. rusqlite's `uuid` feature would store
//! BLOBs instead, and no lookup on an existing database would find anything. Colors are an
//! INTEGER, `0xRRGGBB`.

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};

use crate::model::{
    CommentId, LabelId, LinkId, LinkKind, LinkState, ProjectId, Rgb, StageId, TaskId,
};

/// `ToSql` and `FromSql` for an id type that is a UUID: its hyphenated text.
macro_rules! uuid_text_sql {
    ($($id:ty),* $(,)?) => {$(
        impl ToSql for $id {
            fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
                Ok(ToSqlOutput::from(self.to_string()))
            }
        }

        impl FromSql for $id {
            fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
                value
                    .as_str()?
                    .parse()
                    .map_err(|e| FromSqlError::Other(Box::new(e)))
            }
        }
    )*};
}

uuid_text_sql!(TaskId, ProjectId, LabelId, CommentId, LinkId);

impl ToSql for LinkKind {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

impl FromSql for LinkKind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let text = value.as_str()?;
        Self::parse(text).ok_or_else(|| FromSqlError::Other(format!("link kind '{text}'").into()))
    }
}

impl ToSql for StageId {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str().to_owned()))
    }
}

/// A stage this build does not know reads as unknown, as on the wire.
impl FromSql for StageId {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        Ok(Self::parse(value.as_str()?).unwrap_or(Self::UNKNOWN))
    }
}

/// A state this build does not know reads as unknown, as on the wire.
impl ToSql for LinkState {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

impl FromSql for LinkState {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        value.as_str().map(Self::parse)
    }
}

impl ToSql for Rgb {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(i64::from(self.as_u32())))
    }
}

impl FromSql for Rgb {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let value = value.as_i64()?;
        u32::try_from(value)
            .ok()
            .and_then(Self::from_u32)
            .ok_or(FromSqlError::OutOfRange(value))
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::store_with_task;
    use crate::model::NewTask;

    /// The type SQLite gives a column, and its value as text.
    fn stored(store: &super::super::Store, sql: &str) -> (String, String) {
        store
            .conn
            .query_row(sql, [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
    }

    #[test]
    fn ids_are_stored_as_hyphenated_text() {
        let (store, id) = store_with_task("stored");
        let task = store.task(id).unwrap();
        let (task_id, project_id) = (task.id.to_string(), task.project_id.to_string());
        assert_eq!(task_id.len(), 36, "hyphenated: {task_id}");
        assert_eq!(task_id, task_id.to_lowercase());

        let text = |value: &str| ("text".to_string(), value.to_string());
        let sql = "SELECT typeof(id), id FROM tasks";
        assert_eq!(stored(&store, sql), text(&task_id));
        let sql = "SELECT typeof(project_id), project_id FROM tasks";
        assert_eq!(stored(&store, sql), text(&project_id));
        let sql = "SELECT typeof(id), id FROM projects";
        assert_eq!(stored(&store, sql), text(&project_id));
        let sql = "SELECT typeof(project_id), project_id FROM project_paths";
        assert_eq!(stored(&store, sql), text(&project_id));
    }

    #[test]
    fn a_parent_id_is_stored_as_text_too() {
        let (mut store, parent) = store_with_task("parent");
        let project_id = store.task(parent).unwrap().project_id;
        let child = store
            .add_task(&NewTask {
                project_id,
                parent_id: Some(parent),
                title: "child".into(),
                ..Default::default()
            })
            .unwrap();
        let sql = format!(
            "SELECT typeof(parent_id), parent_id FROM tasks WHERE id = '{}'",
            child.id
        );
        assert_eq!(
            stored(&store, &sql),
            ("text".to_string(), parent.to_string())
        );
        // Read back through the same impl.
        assert_eq!(store.task(child.id).unwrap().parent_id, Some(parent));
    }

    #[test]
    fn every_id_type_round_trips_through_sql() {
        use crate::model::{CommentId, LabelId, LinkId, ProjectId, TaskId};
        use rusqlite::Connection;

        fn round_trip<T>(id: T)
        where
            T: rusqlite::ToSql + rusqlite::types::FromSql + PartialEq + std::fmt::Debug + Copy,
        {
            let conn = Connection::open_in_memory().unwrap();
            let (text, back): (String, T) = conn
                .query_row("SELECT ?1, ?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap();
            assert_eq!(text.len(), 36, "hyphenated text: {text}");
            assert_eq!(back, id);
        }
        round_trip(TaskId::now_v7());
        round_trip(ProjectId::now_v7());
        round_trip(LabelId::now_v7());
        round_trip(CommentId::now_v7());
        round_trip(LinkId::now_v7());
    }

    #[test]
    fn an_id_written_as_text_before_the_types_reads_back() {
        let (store, id) = store_with_task("old");
        // What the store bound before the ids had types of their own: `id.to_string()`.
        let as_text = id.to_string();
        let found: crate::model::TaskId = store
            .conn
            .query_row("SELECT id FROM tasks WHERE id = ?1", [&as_text], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(found, id);
    }

    #[test]
    fn a_malformed_id_reads_back_as_a_conversion_failure() {
        let (store, id) = store_with_task("broken");
        // Foreign keys would refuse an id that is no project's or task's.
        store
            .conn
            .execute_batch("PRAGMA foreign_keys = OFF")
            .unwrap();
        let fails_at = |column: &str, index: usize| {
            store
                .conn
                .execute(
                    &format!("UPDATE tasks SET {column} = 'not-a-uuid' WHERE id = ?1"),
                    [id],
                )
                .unwrap();
            let error = store.task(id).unwrap_err();
            assert!(
                matches!(
                    error,
                    crate::Error::Db(rusqlite::Error::FromSqlConversionFailure(i, _, _))
                        if i == index
                ),
                "{column}: {error:?}"
            );
        };
        // A task id: the parent's, read after the project's.
        fails_at("parent_id", 2);
        // A project id, read first.
        fails_at("project_id", 1);
    }
}
