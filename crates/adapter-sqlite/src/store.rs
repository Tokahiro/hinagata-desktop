use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use application::{HouseholdStore, Records, StoreError};
use domain::{Expense, ExpenseId, Person};
use rusqlite::Connection;

use crate::migrations::{OpenError, migrate};
use crate::{expenses, people};

pub struct SqliteStore(Mutex<Connection>);

impl SqliteStore {
    /// Opens the database at `path`, creates it if necessary, and runs the missing migrations.
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        let mut connection = Connection::open(path)?;
        migrate(&mut connection)?;
        connection.pragma_update(None, "foreign_keys", true)?;
        Ok(Self(Mutex::new(connection)))
    }

    /// A poisoned lock is safe to use: the panic has rolled back the transaction.
    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Rolls back if `work` fails.
    fn write<T>(
        &self,
        work: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, StoreError> {
        let mut connection = self.lock();
        let transaction = connection.transaction().map_err(StoreError::new)?;
        let result = work(&transaction).map_err(StoreError::new)?;
        transaction.commit().map_err(StoreError::new)?;
        Ok(result)
    }

    /// Holds the lock during `work`, so all its queries see the same data.
    fn read<T>(
        &self,
        work: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, StoreError> {
        work(&self.lock()).map_err(StoreError::new)
    }
}

impl HouseholdStore for SqliteStore {
    fn people(&self) -> Result<Vec<Person>, StoreError> {
        self.read(people::all)
    }

    fn add_person(&self, person: &Person) -> Result<bool, StoreError> {
        self.write(|connection| people::add(connection, person))
    }

    fn records(&self) -> Result<Records, StoreError> {
        self.read(|connection| {
            Ok(Records {
                people: people::all(connection)?,
                expenses: expenses::all(connection)?,
            })
        })
    }

    fn add_expense(&self, expense: &Expense) -> Result<(), StoreError> {
        self.write(|connection| expenses::add(connection, expense))
    }

    fn remove_expense(&self, id: ExpenseId) -> Result<bool, StoreError> {
        self.write(|connection| expenses::remove(connection, id))
    }
}
