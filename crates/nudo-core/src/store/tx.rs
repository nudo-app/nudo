//! Transactions of the store. They nest: the outermost one is a `BEGIN IMMEDIATE`, so it
//! takes the write lock when it begins, and one opened inside an open transaction is a
//! savepoint, which commits with the outer one and rolls back alone. That lets a caller
//! group several store methods (an announced write and what is logged with it) in a
//! single transaction.
//!
//! A bare `rusqlite::Connection::savepoint` would begin a `DEFERRED` transaction outside
//! of one and lose that guarantee.

use std::ops::Deref;

use rusqlite::Connection;

use super::Store;
use crate::Result;

/// The name of every savepoint. SQLite resolves a repeated name to the innermost one.
const SAVEPOINT: &str = "nudo_tx";

/// Begins a transaction, or a savepoint inside an open one. Returns whether it is nested.
fn begin(conn: &Connection) -> Result<bool> {
    if conn.is_autocommit() {
        conn.execute_batch("BEGIN IMMEDIATE")?;
        Ok(false)
    } else {
        conn.execute_batch(&format!("SAVEPOINT {SAVEPOINT}"))?;
        Ok(true)
    }
}

fn commit(conn: &Connection, nested: bool) -> Result<()> {
    let sql = if nested {
        format!("RELEASE {SAVEPOINT}")
    } else {
        "COMMIT".to_owned()
    };
    conn.execute_batch(&sql)?;
    Ok(())
}

/// Undoes what the transaction did. A failure is only logged, so that the caller keeps the
/// error (or panic) that made it necessary.
fn rollback_quietly(conn: &Connection, nested: bool) {
    let sql = if nested {
        format!("ROLLBACK TO {SAVEPOINT}; RELEASE {SAVEPOINT}")
    } else {
        "ROLLBACK".to_owned()
    };
    if let Err(err) = conn.execute_batch(&sql) {
        tracing::warn!("rollback of a failed transaction: {err}");
    }
}

/// A transaction (or savepoint) opened by [`Store::tx`]. It rolls back when dropped
/// without a [`Tx::commit`], also while a panic unwinds.
pub(crate) struct Tx<'c> {
    conn: &'c Connection,
    nested: bool,
    open: bool,
}

impl Tx<'_> {
    pub(crate) fn commit(mut self) -> Result<()> {
        commit(self.conn, self.nested)?;
        self.open = false;
        Ok(())
    }
}

impl Deref for Tx<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        self.conn
    }
}

impl Drop for Tx<'_> {
    fn drop(&mut self) {
        if self.open {
            rollback_quietly(self.conn, self.nested);
        }
    }
}

impl Store {
    /// Opens a transaction that borrows the connection, for a method that only needs the
    /// connection. Inside an open transaction it is a savepoint. See [`Tx`].
    pub(crate) fn tx(&mut self) -> Result<Tx<'_>> {
        let nested = begin(&self.conn)?;
        Ok(Tx {
            conn: &self.conn,
            nested,
            open: true,
        })
    }

    /// Runs `body` inside a transaction, committing when it returns `Ok`: a
    /// `BEGIN IMMEDIATE` one, or a savepoint when one is already open (then the
    /// outermost transaction commits it).
    ///
    /// When this returns, the connection is as it was found: if `body` or the commit
    /// fails, the transaction (or the savepoint) is rolled back and that first error is
    /// returned (a failed rollback is only logged). The same happens when `body` panics:
    /// it is rolled back and the panic then goes on. It exists because the bodies call
    /// `&mut self` methods, which a [`Tx`] borrowing the connection would not allow.
    pub fn immediate<T>(&mut self, body: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let nested = begin(&self.conn)?;
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(self)));
        match outcome {
            Ok(result) => result
                .and_then(|value| {
                    commit(&self.conn, nested)?;
                    Ok(value)
                })
                .inspect_err(|_| rollback_quietly(&self.conn, nested)),
            Err(payload) => {
                rollback_quietly(&self.conn, nested);
                std::panic::resume_unwind(payload)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Store;
    use crate::Error;

    fn probe_store() -> Store {
        let store = Store::open_in_memory().unwrap();
        store
            .conn
            .execute_batch("CREATE TABLE probe (n INTEGER NOT NULL)")
            .unwrap();
        store
    }

    fn insert(store: &Store, n: i64) -> crate::Result<()> {
        store
            .conn
            .execute("INSERT INTO probe (n) VALUES (?1)", [n])?;
        Ok(())
    }

    fn rows(store: &Store) -> Vec<i64> {
        let mut stmt = store
            .conn
            .prepare("SELECT n FROM probe ORDER BY n")
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    fn failure() -> Error {
        Error::from(rusqlite::Error::QueryReturnedNoRows)
    }

    #[test]
    fn a_nested_write_that_fails_rolls_back_the_outer_one() {
        let mut store = probe_store();
        let result: crate::Result<()> = store.immediate(|store| {
            insert(store, 1)?;
            store.immediate(|store| {
                insert(store, 2)?;
                Err(failure())
            })
        });
        assert!(matches!(result, Err(Error::Db(_))));
        assert!(store.conn.is_autocommit());
        assert_eq!(rows(&store), Vec::<i64>::new());
    }

    #[test]
    fn a_nested_write_that_succeeds_commits_with_the_outer_one() {
        let mut store = probe_store();
        store
            .immediate(|store| {
                insert(store, 1)?;
                store.immediate(|store| insert(store, 2))?;
                // Not committed yet: the savepoint was only released.
                assert!(!store.conn.is_autocommit());
                Ok(())
            })
            .unwrap();
        assert!(store.conn.is_autocommit());
        assert_eq!(rows(&store), [1, 2]);
    }

    #[test]
    fn a_nested_write_that_succeeds_goes_with_the_outer_one_when_it_fails() {
        let mut store = probe_store();
        let result: crate::Result<()> = store.immediate(|store| {
            store.immediate(|store| insert(store, 1))?;
            Err(failure())
        });
        assert!(result.is_err());
        assert_eq!(rows(&store), Vec::<i64>::new());
    }

    #[test]
    fn a_nested_write_that_fails_alone_leaves_the_rest_of_the_outer_one() {
        let mut store = probe_store();
        store
            .immediate(|store| {
                insert(store, 1)?;
                let inner: crate::Result<()> = store.immediate(|store| {
                    insert(store, 2)?;
                    Err(failure())
                });
                assert!(inner.is_err());
                insert(store, 3)
            })
            .unwrap();
        assert_eq!(rows(&store), [1, 3]);
    }

    #[test]
    fn a_panic_inside_a_savepoint_leaves_the_connection_in_autocommit() {
        let mut store = probe_store();
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            store.immediate(|store| -> crate::Result<()> {
                insert(store, 1)?;
                store.immediate(|store| -> crate::Result<()> {
                    insert(store, 2)?;
                    panic!("boom")
                })
            })
        }));
        assert!(outcome.is_err());
        assert!(store.conn.is_autocommit());
        assert_eq!(rows(&store), Vec::<i64>::new());
        store.immediate(|store| insert(store, 3)).unwrap();
        assert_eq!(rows(&store), [3]);
    }

    #[test]
    fn a_panic_in_a_savepoint_caught_inside_keeps_the_outer_transaction_usable() {
        let mut store = probe_store();
        store
            .immediate(|store| {
                insert(store, 1)?;
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    store.immediate(|store| -> crate::Result<()> {
                        insert(store, 2)?;
                        panic!("boom")
                    })
                }));
                assert!(outcome.is_err());
                assert!(!store.conn.is_autocommit());
                Ok(())
            })
            .unwrap();
        assert_eq!(rows(&store), [1]);
    }

    #[test]
    fn tx_commits_on_commit_and_rolls_back_when_dropped() {
        let mut store = probe_store();
        {
            let tx = store.tx().unwrap();
            tx.execute("INSERT INTO probe (n) VALUES (1)", []).unwrap();
        }
        assert!(store.conn.is_autocommit());
        assert_eq!(rows(&store), Vec::<i64>::new());
        let tx = store.tx().unwrap();
        tx.execute("INSERT INTO probe (n) VALUES (2)", []).unwrap();
        tx.commit().unwrap();
        assert!(store.conn.is_autocommit());
        assert_eq!(rows(&store), [2]);
    }

    #[test]
    fn tx_nests_in_an_open_transaction() {
        let mut store = probe_store();
        let result: crate::Result<()> = store.immediate(|store| {
            let tx = store.tx()?;
            tx.execute("INSERT INTO probe (n) VALUES (1)", [])?;
            tx.commit()?;
            let tx = store.tx()?;
            tx.execute("INSERT INTO probe (n) VALUES (2)", [])?;
            drop(tx);
            assert!(!store.conn.is_autocommit());
            Ok(())
        });
        result.unwrap();
        assert_eq!(rows(&store), [1]);
    }

    /// A second connection holds the write lock, so whatever begins here must wait for it
    /// (and give up at once with the timeout at zero) rather than start `DEFERRED`.
    fn locked_store() -> (Store, rusqlite::Connection, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nudo.db");
        let store = Store::open(&path).unwrap();
        let other = rusqlite::Connection::open(&path).unwrap();
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
        store.conn.busy_timeout(std::time::Duration::ZERO).unwrap();
        (store, other, dir)
    }

    fn is_busy(err: &Error) -> bool {
        matches!(err, Error::Db(e) if e.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy))
    }

    #[test]
    fn a_standalone_immediate_takes_the_write_lock_when_it_begins() {
        let (mut store, _other, _dir) = locked_store();
        let mut ran = false;
        let err = store
            .immediate(|_| {
                ran = true;
                Ok(())
            })
            .unwrap_err();
        assert!(is_busy(&err), "{err}");
        assert!(!ran);
        assert!(store.conn.is_autocommit());
    }

    #[test]
    fn a_standalone_tx_takes_the_write_lock_when_it_begins() {
        let (mut store, _other, _dir) = locked_store();
        match store.tx() {
            Err(err) => assert!(is_busy(&err), "{err}"),
            Ok(_) => panic!("the transaction began without the write lock"),
        }
        assert!(store.conn.is_autocommit());
    }

    #[test]
    fn a_nested_write_runs_under_the_write_lock_of_the_outer_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nudo.db");
        let mut store = Store::open(&path).unwrap();
        let other = rusqlite::Connection::open(&path).unwrap();
        other.busy_timeout(std::time::Duration::ZERO).unwrap();
        store
            .immediate(|store| {
                store.immediate(|_| Ok(()))?;
                let err = other.execute_batch("BEGIN IMMEDIATE").unwrap_err();
                assert_eq!(
                    err.sqlite_error_code(),
                    Some(rusqlite::ErrorCode::DatabaseBusy)
                );
                Ok(())
            })
            .unwrap();
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
    }
}
