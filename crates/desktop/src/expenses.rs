use domain::{Cents, ExpenseId, Invalid, PersonId};
use serde::{Deserialize, Serialize};
use tauri::State;
use ts_rs::TS;

use crate::AppState;
use crate::problem::Problem;

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export, export_to = "commands.ts")]
pub(crate) struct NewExpense {
    /// A new UUID from the caller.
    id: String,
    /// Trimmed, 1 to 80 characters.
    what: String,
    /// 1 to 100,000,000.
    cents: i64,
    /// The id of a person.
    paid_by: String,
    /// The ids of the people who share it: at least one, without duplicates.
    shared_by: Vec<String>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "commands.ts")]
pub(crate) struct Expense {
    id: String,
    what: String,
    cents: i64,
    /// The id of a person.
    paid_by: String,
    /// The ids of the people who share it.
    shared_by: Vec<String>,
    /// Milliseconds since 1970-01-01T00:00:00Z.
    added_at: i64,
}

impl TryFrom<NewExpense> for domain::NewExpense {
    type Error = Invalid;

    fn try_from(new: NewExpense) -> Result<Self, Invalid> {
        Ok(Self {
            id: ExpenseId(new.id.parse()?),
            what: new.what,
            cents: Cents(new.cents),
            paid_by: PersonId(new.paid_by.parse()?),
            shared_by: new
                .shared_by
                .iter()
                .map(|id| id.parse().map(PersonId))
                .collect::<Result<_, _>>()?,
        })
    }
}

impl From<&domain::Expense> for Expense {
    fn from(expense: &domain::Expense) -> Self {
        Self {
            id: expense.id().0.to_string(),
            what: expense.what().to_string(),
            cents: expense.cents().0,
            paid_by: expense.paid_by().0.to_string(),
            shared_by: expense
                .shared_by()
                .iter()
                .map(|person| person.0.to_string())
                .collect(),
            added_at: expense.added_at().0,
        }
    }
}

#[tauri::command]
pub(crate) async fn add_expense(
    state: State<'_, AppState>,
    expense: NewExpense,
) -> Result<(), Problem> {
    let new = expense.try_into()?;
    state.run(|use_cases| use_cases.add_expense(new)).await
}

#[tauri::command]
pub(crate) async fn remove_expense(state: State<'_, AppState>, id: String) -> Result<(), Problem> {
    let id = ExpenseId(id.parse()?);
    state
        .run(move |use_cases| use_cases.remove_expense(id))
        .await
}
