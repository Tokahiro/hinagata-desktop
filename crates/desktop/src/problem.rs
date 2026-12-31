use std::error::Error;

use domain::Invalid;
use serde::Serialize;
use ts_rs::TS;

/// The error of a command. Errors from Tauri itself are plain strings.
#[derive(Debug, Serialize, TS)]
#[serde(tag = "code", rename_all = "camelCase")]
#[ts(export, export_to = "commands.ts")]
pub(crate) enum Problem {
    /// `detail` is a message for the user.
    Invalid {
        detail: String,
    },
    PersonNotFound,
    ExpenseNotFound,
    NameTaken,
    /// An internal error. The log has the cause.
    Broken,
}

impl Problem {
    pub(crate) fn broken(cause: &dyn Error) -> Self {
        log::error!("{cause}");
        Self::Broken
    }
}

impl From<application::Error> for Problem {
    fn from(error: application::Error) -> Self {
        use application::Error;
        match error {
            Error::Invalid(invalid) => invalid.into(),
            Error::PersonNotFound => Self::PersonNotFound,
            Error::ExpenseNotFound => Self::ExpenseNotFound,
            Error::NameTaken => Self::NameTaken,
            Error::Store(cause) => Self::broken(&cause),
        }
    }
}

impl From<Invalid> for Problem {
    fn from(invalid: Invalid) -> Self {
        Self::Invalid {
            detail: invalid.to_string(),
        }
    }
}
