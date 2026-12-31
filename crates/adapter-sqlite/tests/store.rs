use std::path::PathBuf;

use adapter_memory::contract;
use adapter_sqlite::{OpenError, SqliteStore};
use rusqlite::Connection;
use tempfile::TempDir;

fn folder() -> (TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("household.db");
    (folder, path)
}

#[test]
fn the_store_meets_the_contract() {
    let folder = tempfile::tempdir().unwrap();
    let count = std::cell::Cell::new(0);
    contract::check(|| {
        count.set(count.get() + 1);
        SqliteStore::open(&folder.path().join(format!("{}.db", count.get()))).unwrap()
    });
}

#[test]
fn a_database_of_a_newer_version_is_rejected() {
    let (_folder, path) = folder();
    let raw = Connection::open(&path).unwrap();
    raw.pragma_update(None, "user_version", 99).unwrap();

    let refused = SqliteStore::open(&path).err().unwrap();
    assert!(
        matches!(
            refused,
            OpenError::Newer {
                found: 99,
                known: 1
            }
        ),
        "{refused}"
    );
}
