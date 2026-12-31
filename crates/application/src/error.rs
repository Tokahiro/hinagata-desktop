use domain::Invalid;

use crate::StoreError;

/// Every way a use case can fail.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Invalid(#[from] Invalid),
    #[error("there is no person with this id")]
    PersonNotFound,
    #[error("there is no expense with this id")]
    ExpenseNotFound,
    #[error("the name is already taken")]
    NameTaken,
    #[error(transparent)]
    Store(#[from] StoreError),
}
