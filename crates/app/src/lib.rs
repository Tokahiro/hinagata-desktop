//! Connects the adapters to the use cases.

mod clock;

use std::fs::DirBuilder;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

use adapter_sqlite::SqliteStore;
use application::UseCases;

use crate::clock::SystemClock;

const DATABASE_FILE: &str = "household.db";

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("cannot create the folder {folder}: {cause}")]
    Folder { folder: String, cause: io::Error },
    #[error("{path}: {cause}")]
    Store {
        path: String,
        cause: adapter_sqlite::OpenError,
    },
}

/// Creates a folder for the data or the log if necessary.
pub fn create_folder(folder: &Path) -> Result<(), OpenError> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    // Keeps other users out, as the XDG Base Directory Specification asks.
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(folder).map_err(|cause| OpenError::Folder {
        folder: folder.display().to_string(),
        cause,
    })
}

/// Opens the store in `folder`. Creates the folder and the database if necessary.
pub fn open(folder: &Path) -> Result<UseCases, OpenError> {
    create_folder(folder)?;
    let path = folder.join(DATABASE_FILE);
    let store = SqliteStore::open(&path).map_err(|cause| OpenError::Store {
        path: path.display().to_string(),
        cause,
    })?;
    Ok(UseCases::new(store, SystemClock))
}
