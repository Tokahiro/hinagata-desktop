use rusqlite::Connection;

#[cfg(test)]
mod tests;

/// In order. Never change a released migration: add a new file at the end.
const MIGRATIONS: &[&str] = &[include_str!("../migrations/0001_household.sql")];

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error(
        "the database has version {found}, but this program knows only versions up to {known}: \
         use a newer program"
    )]
    Newer { found: u32, known: u32 },
    #[error("a migration left references to missing rows, so it was rolled back")]
    Dangling,
    #[error("the database does not open: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

/// Runs the missing migrations and leaves foreign keys off. With them on, a migration that rebuilds
/// a table would delete the rows that reference it. A migration cannot turn them off itself,
/// because SQLite ignores that inside a transaction.
pub(crate) fn migrate(connection: &mut Connection) -> Result<(), OpenError> {
    connection.pragma_update(None, "foreign_keys", false)?;
    apply(connection, MIGRATIONS)
}

/// `user_version` is the number of migrations already applied.
fn apply(connection: &mut Connection, steps: &[&str]) -> Result<(), OpenError> {
    let transaction = connection.transaction()?;
    let found: u32 = transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let mut known = 0;
    for (version, migration) in (1..).zip(steps) {
        if version > found {
            transaction.execute_batch(migration)?;
            transaction.pragma_update(None, "user_version", version)?;
        }
        known = version;
    }
    if found > known {
        return Err(OpenError::Newer { found, known });
    }
    if known > found
        && transaction
            .prepare("PRAGMA foreign_key_check")?
            .exists([])?
    {
        return Err(OpenError::Dangling);
    }
    transaction.commit()?;
    Ok(())
}
