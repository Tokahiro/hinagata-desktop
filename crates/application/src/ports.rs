use std::error::Error;

use domain::{Expense, ExpenseId, Person, Timestamp};

/// Stores the household. Each call is atomic, and an id that exists already is an error.
/// Every implementation must pass `adapter_memory::contract`.
pub trait HouseholdStore: Send + Sync {
    /// Sorted by `Name::key`.
    fn people(&self) -> Result<Vec<Person>, StoreError>;

    /// Returns false and changes nothing if the name is taken, even if the id exists too.
    fn add_person(&self, person: &Person) -> Result<bool, StoreError>;

    fn records(&self) -> Result<Records, StoreError>;

    /// All people in the expense must exist.
    fn add_expense(&self, expense: &Expense) -> Result<(), StoreError>;

    /// Returns whether the expense existed.
    fn remove_expense(&self, id: ExpenseId) -> Result<bool, StoreError>;
}

pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}

/// Everything in the store, without the values that are calculated from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Records {
    /// Sorted by `Name::key`.
    pub people: Vec<Person>,
    /// Newest first. Expenses with the same time are sorted by id, highest first.
    pub expenses: Vec<Expense>,
}

/// The store failed. The cause belongs in the log, not in a message to the user.
#[derive(Debug, thiserror::Error)]
#[error("the store failed: {0}")]
pub struct StoreError(#[source] Box<dyn Error + Send + Sync>);

impl StoreError {
    pub fn new(cause: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        Self(cause.into())
    }
}
