//! Connects the adapters to the use cases.

mod clock;

use std::path::Path;
use std::{fs, io};

use adapter_sqlite::SqliteStore;
use application::UseCases;

use crate::clock::SystemClock;

const DATABASE_FILE: &str = "household.db";

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("cannot create the data folder {folder}: {cause}")]
    Folder { folder: String, cause: io::Error },
    #[error("{path}: {cause}")]
    Store {
        path: String,
        cause: adapter_sqlite::OpenError,
    },
}

/// Opens the store in `folder`. Creates the folder and the database if necessary.
pub fn open(folder: &Path) -> Result<UseCases, OpenError> {
    fs::create_dir_all(folder).map_err(|cause| OpenError::Folder {
        folder: folder.display().to_string(),
        cause,
    })?;
    let path = folder.join(DATABASE_FILE);
    let store = SqliteStore::open(&path).map_err(|cause| OpenError::Store {
        path: path.display().to_string(),
        cause,
    })?;
    Ok(UseCases::new(store, SystemClock))
}
