use domain::PersonId;
use serde::{Deserialize, Serialize};
use tauri::State;
use ts_rs::TS;

use crate::AppState;
use crate::problem::Problem;

#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export, export_to = "commands.ts")]
pub(crate) struct NewPerson {
    /// A new UUID from the caller.
    id: String,
    /// Trimmed, 1 to 40 characters, and unique without regard to case.
    name: String,
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "commands.ts")]
pub(crate) struct Person {
    id: String,
    name: String,
}

impl From<&domain::Person> for Person {
    fn from(person: &domain::Person) -> Self {
        Self {
            id: person.id.0.to_string(),
            name: person.name.as_str().to_string(),
        }
    }
}

#[tauri::command]
pub(crate) async fn add_person(
    state: State<'_, AppState>,
    person: NewPerson,
) -> Result<(), Problem> {
    let id = PersonId(person.id.parse()?);
    state
        .run(move |use_cases| use_cases.add_person(id, &person.name))
        .await
}
